//! What is told of a vehicle in traffic that is looked at: what it does, and why its driver
//! does that.

use super::riders::Ride;
use super::{Traffic, TrafficCar, Way};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::inspect::tell::car_words;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::Readout;
use ow_traffic::Lamp;

/// Below this speed a vehicle counts as standing, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.3;
/// How near its stop line a driver minds the light or the sign there, in metres.
const MINDS_WITHIN_M: f64 = 14.0;
/// How far ahead and how far to either side of its front something is that it stands for, in
/// metres.
const STANDS_FOR_M: (f64, f64) = (12.0, 1.6);
/// How much slower than they would like a driver goes who is held up by what is before them.
const HELD_UP_SHARE: f64 = 0.7;

/// How fast something goes, for a reader.
pub(in crate::play::server) fn speed_text(m_s: f64) -> String {
    format!("{:.0} km/h", m_s.abs() * 3.6)
}

impl TrafficCar {
    /// Whether something else is right before it: how far before its front, in metres.
    fn before_it_m(&self, place: Geodetic) -> Option<f64> {
        let to = LocalFrame::at(self.place).to_local(place.to_ecef());
        let (sin, cos) = self.heading_rad.sin_cos();
        let (ahead_m, aside_m) = (to.x * sin - to.z * cos, to.x * cos + to.z * sin);
        let gap_m = ahead_m - self.half_m.1;
        let is_before =
            gap_m > 0.0 && gap_m < STANDS_FOR_M.0 && aside_m.abs() < STANDS_FOR_M.1 + self.half_m.0;
        (is_before && to.y.abs() < 4.0).then_some(gap_m)
    }

    /// What it is, as a title.
    fn title(&self) -> String {
        if self.ride == Ride::Car {
            format!("{} in traffic", car_words(self.kind))
        } else {
            self.ride.name().to_owned()
        }
    }
}

impl Traffic {
    /// What a vehicle does and why. `before` is what is nearest before it, if anything is.
    fn doing(&self, car: &TrafficCar, before: Option<&str>, seconds: f64) -> (String, Vec<String>) {
        let mut why = Vec::new();
        let is_still = car.driver.speed_m_s < STANDS_BELOW_M_S;
        if let Some(wreck_s) = car.wreck_s {
            why.push("it was hit so hard that it does not go any more".to_owned());
            return (format!("stands as a wreck, for {wreck_s:.0} s so far"), why);
        }
        if car.is_broken {
            let doing = if is_still {
                "has broken down"
            } else {
                "pulls over"
            };
            why.push("something is wrong with it".to_owned());
            return (doing.to_owned(), why);
        }
        if car.halted_s > 0.0 {
            why.push(if car.halted_s > HALTED_BY_THE_CONSOLE_S {
                "it was told to by the console".to_owned()
            } else {
                format!(
                    "it was in a crash, and its driver sits there for {:.0} s more",
                    car.halted_s
                )
            });
            return ("stands still".to_owned(), why);
        }
        if let Some(yard) = &car.yard {
            let _ = yard;
            why.push("it belongs to a station".to_owned());
            return ("drives out of its bay or back into it".to_owned(), why);
        }
        if let Some(visit) = car.fills.as_ref() {
            why.push(format!("it has {:.0}% left", car.energy * 100.0));
            return (visit.told(), why);
        }
        if let Some(parks) = &car.parks {
            why.push("its driver has somewhere to go here, or is done".to_owned());
            return (parks.told().to_owned(), why);
        }
        if car.makes_way_s > 0.0 {
            why.push("there is a siren behind it".to_owned());
            return ("makes way at the side of the road".to_owned(), why);
        }
        if let Some(errand) = &car.errand {
            why.push("somebody called for it".to_owned());
            if is_still && let Some(before) = before {
                why.push(format!("{before} is before it"));
            }
            return (errand.told().to_owned(), why);
        }
        if let Some(stood_s) = car.stood_s() {
            why.push(
                match car.ride {
                    Ride::Bus => "people get on and off",
                    Ride::GarbageTruck => "the bins here are emptied today",
                    Ride::IceCreamTruck => "it sells ice cream here",
                    _ => "somebody gets in or out",
                }
                .to_owned(),
            );
            return (format!("stands at a stop, for {stood_s:.0} s so far"), why);
        }
        if car.passing.is_some() {
            why.push("something slow is before it, and the other side is clear".to_owned());
            return ("passes something slow".to_owned(), why);
        }
        if car.rounding {
            why.push("something stands in its lane".to_owned());
            return ("goes round what stands in its way".to_owned(), why);
        }
        if let Some(reason) = self.at_the_line(car, seconds) {
            why.push(reason);
            if let Some(before) = before {
                why.push(format!("{before} is before it"));
            }
        } else if let Some(before) = before {
            why.push(format!("{before} is before it"));
        } else if car.turn.is_some() {
            why.push("it takes a corner".to_owned());
        }
        if is_still {
            if why.is_empty() {
                why.push("it gives way, or has only just stopped".to_owned());
            }
            if car.held_s > 0.0 {
                why.push(format!(
                    "its driver has been held up for {:.0} s, and looks for a way round",
                    car.held_s
                ));
            }
            return ("stands in the street".to_owned(), why);
        }
        if car.is_flat {
            why.push("it has a flat tyre".to_owned());
        }
        if why.is_empty() {
            why.push("the road is clear".to_owned());
        }
        ("drives along".to_owned(), why)
    }

    /// Why its driver slows down for the end of the road they are on, if they are near it.
    fn at_the_line(&self, car: &TrafficCar, seconds: f64) -> Option<String> {
        let lane = self.lanes.get(&car.tile)?.get(car.lane)?;
        let stop = lane.stop.as_ref()?.run(&self.dark);
        let left_m = lane.left_m(car.driver.along_m) - car.half_m.1;
        if car.turn.is_some() || left_m > MINDS_WITHIN_M + car.driver.speed_m_s * 2.0 {
            return None;
        }
        let now = self.lights_at(seconds);
        let is_left = self.way_ahead(car) == Some(Way::Left);
        match stop.lamp_for(is_left, &now) {
            Some(Lamp::Red) => {
                let red_s = stop.red_left_s(&now).unwrap_or(0.0);
                Some(format!("the light is red for {red_s:.0} s more"))
            }
            Some(Lamp::Yellow) => Some("the light is yellow".to_owned()),
            Some(Lamp::Green) => None,
            None if car.let_go => None,
            None if car.waited_s > 0.0 => Some(format!(
                "it waits its turn at a junction, for {:.0} s so far",
                car.waited_s
            )),
            None => Some("a junction is before it where it has to look".to_owned()),
        }
    }
}

/// A vehicle that is to stand still for longer than this is stopped by the console, in seconds.
const HALTED_BY_THE_CONSOLE_S: f64 = 3_600.0;

impl PlayServer {
    /// Everything in traffic: its number, what shows it, where it is and what it is.
    pub(in crate::play::server) fn vehicles_in_traffic(
        &self,
    ) -> impl Iterator<Item = (u64, Entity, Geodetic, &'static str)> {
        let cars = self.traffic.cars.iter();
        cars.map(|car| (car.id, car.entity, car.place, car.ride.name()))
    }

    /// What is told of one of them.
    pub(in crate::play::server) fn tells_of_traffic(
        &self,
        id: u64,
        seconds: f64,
    ) -> Option<Readout> {
        let car = self.traffic.cars.iter().find(|car| car.id == id)?;
        let usual_m_s = self.traffic.lanes.get(&car.tile).and_then(|lanes| {
            let lane = lanes.get(car.lane)?;
            Some(lane.class.speed_m_s() * self.traffic.rules.speed_scale)
        });
        let is_held_up = usual_m_s.is_none_or(|usual| car.driver.speed_m_s < usual * HELD_UP_SHARE);
        let before = is_held_up.then(|| self.nearest_before(car)).flatten();
        let (doing, why) = self.traffic.doing(car, before, seconds);
        let mut readout = Readout::of(car.title(), doing);
        readout.why = why;
        readout.fact("speed", speed_text(car.driver.speed_m_s));
        if let Some(usual_m_s) = usual_m_s {
            readout.fact(
                "road",
                format!("usually driven at {}", speed_text(usual_m_s)),
            );
        }
        readout.fact("strength", format!("{:.0}%", car.health * 100.0));
        if car.ride == Ride::Car {
            let what = if car.kind.is_electric() {
                "battery"
            } else {
                "tank"
            };
            readout.fact(what, format!("{:.0}%", car.energy * 100.0));
        }
        let manner = car.driver.manner;
        readout.fact(
            "driver",
            format!(
                "goes {:.0}% of the usual speed, keeps {:.1} times the usual distance",
                manner.keenness * 100.0,
                manner.headway
            ),
        );
        if let Some(line) = &car.line {
            let _ = line;
            readout.fact("runs", "on a bus line");
        }
        readout.fact("lanes driven", car.lanes_driven.to_string());
        readout.fact("number", format!("{:x}", car.id));
        Some(readout)
    }

    /// What is nearest before a vehicle in traffic.
    fn nearest_before(&self, car: &TrafficCar) -> Option<&'static str> {
        let others = self.traffic.cars.iter().filter(|other| other.id != car.id);
        let others = others.map(|other| (other.place, other.ride.name()));
        let cars = self.cars.iter().filter(|unit| !unit.gone);
        let cars = cars.map(|unit| {
            let driven = unit.driver.is_some();
            let words = if driven {
                "a player's car"
            } else {
                "a parked car"
            };
            (unit.place, words)
        });
        let people = self
            .townspeople()
            .map(|(_, _, place, _)| (place, "somebody on foot"));
        let players = self.players.values().map(|it| (it.place, "a player"));
        others
            .chain(cars)
            .chain(people)
            .chain(players)
            .filter_map(|(place, words)| Some((car.before_it_m(place)?, words)))
            .min_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, words)| words)
    }

    /// Changes one vehicle in traffic. Returns whether it is there.
    fn with_traffic_car(&mut self, id: u64, change: impl FnOnce(&mut TrafficCar)) -> bool {
        let car = self.traffic.cars.iter_mut().find(|car| car.id == id);
        car.is_some_and(|car| {
            change(car);
            true
        })
    }

    /// Has one of them stand still from now on, or drive on.
    pub(in crate::play::server) fn halt_traffic(&mut self, id: u64, is_held: bool) -> bool {
        self.with_traffic_car(id, |car| {
            car.halted_s = if is_held { f64::MAX } else { 0.0 };
            car.held_s = 0.0;
        })
    }

    /// Has the engine of one of them give up.
    pub(in crate::play::server) fn break_traffic_down(&mut self, id: u64) -> Result<(), String> {
        let is_car = |car: &TrafficCar| car.ride == Ride::Car && car.wreck_s.is_none();
        if !self
            .traffic
            .cars
            .iter()
            .any(|car| car.id == id && is_car(car))
        {
            return Err("Only a car breaks down".to_owned());
        }
        if !self.begin_breakdown(id) {
            return Err("Another car has broken down near by, and one is all there is".to_owned());
        }
        Ok(())
    }

    /// Gives one of them a flat tyre.
    pub(in crate::play::server) fn flatten_traffic(&mut self, id: u64) -> bool {
        self.with_traffic_car(id, |car| car.is_flat = true)
    }

    /// Makes one of them as good as new.
    pub(in crate::play::server) fn mend_traffic(&mut self, id: u64) -> Result<(), String> {
        let Some(car) = self.traffic.cars.iter_mut().find(|car| car.id == id) else {
            return Err("It is not there any more".to_owned());
        };
        if car.wreck_s.is_some() {
            return Err("It is a wreck; the town takes it away".to_owned());
        }
        if car.is_broken {
            return Err("Somebody has to see to what is wrong with it".to_owned());
        }
        car.health = 1.0;
        car.blows = [0.0; 4];
        car.fixings = None;
        car.is_flat = false;
        Ok(())
    }

    /// Sets what is left in its tank, as a share of a full one, or how whole it is, or its
    /// speed in metres per second.
    pub(in crate::play::server) fn set_traffic(
        &mut self,
        id: u64,
        field: ow_inspect::Field,
        value: f64,
    ) -> bool {
        use ow_inspect::Field;
        self.with_traffic_car(id, |car| match field {
            Field::Fuel => car.energy = value,
            Field::Health => car.health = value,
            Field::Speed => car.driver.speed_m_s = value,
            Field::Walk | Field::Tame => {}
        }) && matches!(field, Field::Fuel | Field::Health | Field::Speed)
    }

    /// Takes one of them out of the world.
    pub(in crate::play::server) fn remove_traffic(
        &mut self,
        id: u64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        self.traffic
            .take_out(id, context.world, context.ports.physics.as_mut())
    }
}
