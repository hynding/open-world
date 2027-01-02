//! Bus lines: which roads they take, how their buses keep to them and turn round at the
//! ends, what their stops are called, and the buses that come for somebody who waits.

use super::buses::Goes;
use super::emergency::LaneKey;
use super::{
    JOIN_WITHIN_M, Lane, PutOut, Ride, SHORTEST_LANE_M, Shapes, Traffic, TrafficCar, put_out,
};
use crate::bus_sign::bus_paint;
use crate::play::near_tiles::NearTiles;
use crate::play::server::{PlayServer, Player};
use ow_built::BuiltTile;
use ow_character::Mode;
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::{DVec3, wrap_angle};
use ow_port_physics::PhysicsPort;
use ow_session::Appearance;
use ow_traffic::{Along, BusLine, RoadClass, corner_name};
use std::collections::BTreeMap;

/// A bus this near the end of its line turns back at the next junction, in metres.
const TURNS_WITHIN_M: f64 = 60.0;
/// How far behind a bus a road of its line may begin and still be one to go back to it by,
/// in metres, and how many of them are looked at.
const BEHIND_M: f64 = 30.0;
const ROADS_TRIED: usize = 6;
/// How far from the edge of the road, and from the place its door comes to along the road,
/// somebody may stand to wait for a bus, in metres.
const WAITS_BESIDE_M: f64 = 7.0;
const WAITS_ALONG_M: f64 = 9.0;
/// How far behind the front of a bus that stands its front door is, in metres.
const DOOR_BEHIND_M: f64 = 1.0;
/// How far from a stop the corner is that it is named after, at most, in metres.
const NAMED_WITHIN_M: f64 = 110.0;
/// How fast a bus gets on, stops and lights and all, in metres per second.
const PACE_M_S: f64 = 5.5;
/// How far along its line from a stop a bus that comes for somebody sets out, in metres: at
/// best, and at the least and the most.
const SETS_OUT_M: f64 = 270.0;
const SETS_OUT_FROM_M: (f64, f64) = (110.0, 290.0);
/// How far from every player it does, and from what else drives, in metres.
const UNSEEN_M: f64 = 100.0;
const ROOM_M: f64 = 16.0;
/// How near the ends of a lane it does not, in metres.
const FROM_LANE_ENDS_M: f64 = 8.0;
/// The front of a bus this far past a stop has the next one to come to, in metres.
const PAST_STOP_M: f64 = 6.0;
/// A bus that takes less than this is said to be coming, in seconds.
const COMING_S: f64 = 25.0;
/// A platform has the name of the nearest tram station within so many metres.
const STATION_WITHIN_M: f64 = 120.0;
/// What the numbers of the buses that are sent have and no others.
const BUS_IDS: u64 = 0x6275_7300_0000_0000;

/// A line by its number in the list of them, and which way: whether from the first end on.
type Way = (usize, bool);

/// How a lane is part of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Serves {
    line: usize,
    along: Along,
}

impl Serves {
    fn way(&self) -> Way {
        (self.line, self.along.onward)
    }
}

/// What a bus of a line does.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Service {
    way: Way,
    /// How far it is from the start of each lane back to the line, while it is off it, in
    /// metres.
    back: BTreeMap<LaneKey, f64>,
}

/// Where two streets with names cross.
pub(super) struct Corner {
    at: DVec3,
    names: [(String, f64); 2],
}

/// The buses that somebody waits for and that are not on the road yet.
#[derive(Debug, Default)]
pub(super) struct Called {
    /// How long until the bus of each sets out, in seconds.
    due_s: BTreeMap<Way, f64>,
    /// How many have been sent.
    sent: u64,
}

/// The lines a stretch of road is part of.
pub(super) fn served_by(
    lines: &[BusLine],
    class: RoadClass,
    start: DVec3,
    end: DVec3,
) -> Vec<Serves> {
    if class == RoadClass::Motorway {
        return Vec::new();
    }
    lines
        .iter()
        .enumerate()
        .filter_map(|(line, way)| {
            let along = way.runs_along(start, end)?;
            Some(Serves { line, along })
        })
        .collect()
}

/// Where streets cross in a tile.
pub(super) fn corners_of(tile: &BuiltTile) -> Vec<Corner> {
    let corners = tile.crossroads.iter().map(|corner| Corner {
        at: Geodetic::from_degrees(corner.point.latitude_deg, corner.point.longitude_deg, 0.0)
            .to_ecef(),
        names: corner.names.clone(),
    });
    corners.collect()
}

/// The place at height 0 under or over another, in Earth-centred metres.
fn level(place: Geodetic) -> DVec3 {
    Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0).to_ecef()
}

impl Lane {
    fn on(&self, way: Way) -> Option<Along> {
        let serves = self.serves.iter().find(|serves| serves.way() == way)?;
        Some(serves.along)
    }

    /// How far from the first end of a line a place `gone_m` along the lane is, in metres.
    fn on_line_m(&self, along: Along, gone_m: f64) -> f64 {
        along.from_m + (along.to_m - along.from_m) * gone_m / self.length_m.max(1e-3)
    }

    /// Where that is on the lane's own line, and the compass direction there.
    fn at_gone(&self, gone_m: f64) -> Option<(f64, Geodetic, f64)> {
        let along_m = if self.forward {
            gone_m
        } else {
            self.length_m - gone_m
        };
        let (place, heading_rad) = self.place(along_m, self.height_m(along_m))?;
        Some((along_m, place, heading_rad))
    }
}

impl TrafficCar {
    /// Whether it is a bus that was sent because somebody waited for it.
    pub(super) fn is_sent_for(&self) -> bool {
        self.line.is_some() && self.home.2 == usize::MAX
    }

    /// Has a bus run on one of the lines of the lane it is on.
    pub(super) fn take_line(&mut self, serves: &[Serves], lines: &[BusLine], world: &mut World) {
        let pick = (self.id >> 7) as usize % serves.len().max(1);
        let Some(serves) = serves.get(pick) else {
            return;
        };
        self.run_on(serves.way(), lines, world);
    }

    fn run_on(&mut self, way: Way, lines: &[BusLine], world: &mut World) {
        self.line = Some(Service {
            way,
            back: BTreeMap::new(),
        });
        let number = lines.get(way.0).map(|line| line.number);
        if let Some(Appearance::Figure { color, .. }) = world.get_mut::<Appearance>(self.entity) {
            *color = bus_paint(number);
        }
    }
}

impl Traffic {
    fn lane(&self, key: LaneKey) -> Option<&Lane> {
        self.lanes.get(&key.0)?.get(key.1)
    }

    /// Every lane that is part of a line, one way.
    fn lanes_on(&self, way: Way) -> impl Iterator<Item = (LaneKey, &Lane, Along)> {
        self.lanes.iter().flat_map(move |(tile, list)| {
            let lanes = list.iter().enumerate();
            lanes.filter_map(move |(number, lane)| Some(((*tile, number), lane, lane.on(way)?)))
        })
    }

    /// Which of these lanes the bus of a line takes: the one that takes it farthest along the
    /// line, the lane by the edge of that road, or the shortest way back to the line.
    pub(super) fn way_along_line(
        &self,
        car: &TrafficCar,
        lanes: impl Iterator<Item = LaneKey> + Clone,
    ) -> Option<LaneKey> {
        let service = car.line.as_ref()?;
        let on_it = lanes.clone().filter_map(|key| {
            let lane = self.lane(key)?;
            let along = lane.on(service.way)?;
            Some((key, (along.to_m - along.from_m).abs(), lane.index))
        });
        on_it
            .max_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)))
            .map(|(key, ..)| key)
            .or_else(|| {
                lanes
                    .filter_map(|key| Some((key, *service.back.get(&key)?)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(key, _)| key)
            })
    }

    /// What a bus does that comes to the end of a lane from which its line does not go on:
    /// turns back at the end of the line, or finds its way back to it. Nothing if it need not.
    pub(super) fn back_to_line(&self, car: &TrafficCar) -> Option<Service> {
        let service = car.line.as_ref()?;
        let line = self.bus_lines.get(service.way.0)?;
        let here = (car.tile, car.lane);
        let lane = self.lane(here)?;
        let (at_m, _) = line.beside(level(car.place));
        let (number, onward) = service.way;
        let end_m = if onward { line.length_m() } else { 0.0 };
        let is_on_it = lane.on(service.way).is_some();
        let turns = is_on_it && BusLine::left_m(onward, at_m, end_m) < TURNS_WITHIN_M;
        let way = (number, onward != turns);
        let goes_on = self
            .lanes_on(way)
            .any(|(key, next, _)| key != here && next.start.distance(lane.end) <= JOIN_WITHIN_M);
        if goes_on {
            return turns.then(|| Service {
                way,
                back: BTreeMap::new(),
            });
        }
        if !turns && service.back.contains_key(&here) {
            return None;
        }
        let mut roads: Vec<(f64, LaneKey)> = self
            .lanes_on(way)
            .filter(|(key, ..)| *key != here)
            .filter_map(|(key, _, along)| {
                let left_m = BusLine::left_m(way.1, at_m, along.from_m);
                (left_m > -BEHIND_M).then_some((left_m, key))
            })
            .collect();
        roads.sort_by(|a, b| a.0.total_cmp(&b.0));
        let back = roads.into_iter().take(ROADS_TRIED).find_map(|(_, key)| {
            let ways = self.ways_to(key, 0.0);
            ways.contains_key(&here).then_some(ways)
        });
        (turns || back.is_some()).then(|| Service {
            way,
            back: back.unwrap_or_default(),
        })
    }

    /// What the stop at a place on a lane is called: the corner it is by.
    fn stop_name(&self, lane: &Lane, gone_m: f64) -> Option<String> {
        let (_, place, heading_rad) = lane.at_gone(gone_m)?;
        let at = level(place);
        let corner = self
            .corners
            .values()
            .flatten()
            .map(|corner| (corner.at.distance(at), corner))
            .filter(|(away_m, _)| *away_m <= NAMED_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        let [one, other] = &corner.names;
        // How nearly a street runs the way the lane does, either way along it.
        let off = |way_rad: f64| wrap_angle((way_rad - heading_rad) * 2.0).abs();
        Some(if off(one.1) <= off(other.1) {
            corner_name(&one.0, &other.0)
        } else {
            corner_name(&other.0, &one.0)
        })
    }

    /// Where the bus of a number goes.
    fn bus_goes(&self, id: u64) -> Goes {
        let Some(car) = self.cars.iter().find(|car| car.id == id) else {
            return Goes::default();
        };
        let Some(lane) = self.lane((car.tile, car.lane)) else {
            return Goes::default();
        };
        let Some((service, line)) = car
            .line
            .as_ref()
            .and_then(|service| Some((service, self.bus_lines.get(service.way.0)?)))
        else {
            let next = car.stop_ahead(lane, &lane.bus_stops);
            let next = next.filter(|_| !car.at_stop());
            let at_m = next.and_then(|(number, _)| lane.bus_stops.get(number));
            return Goes {
                line: None,
                next: at_m.and_then(|at_m| self.stop_name(lane, *at_m)),
            };
        };
        let (_, onward) = service.way;
        let front_m = {
            let (at_m, _) = line.beside(level(car.place));
            at_m + if onward { car.half_m.1 } else { -car.half_m.1 }
        };
        let past_m = if car.at_stop() {
            PAST_STOP_M
        } else {
            -PAST_STOP_M
        };
        let end = line.towards(onward).to_owned();
        let next = self
            .lanes_on(service.way)
            .flat_map(|(_, lane, along)| {
                lane.bus_stops.iter().map(move |stop_m| {
                    let at_m = lane.on_line_m(along, *stop_m);
                    (BusLine::left_m(onward, front_m, at_m), lane, *stop_m)
                })
            })
            .filter(|(left_m, ..)| *left_m > past_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .and_then(|(_, lane, stop_m)| self.stop_name(lane, stop_m));
        Goes {
            line: Some((line.number, end)),
            next,
        }
    }

    /// The bus stop somebody at a place waits at: its lane, and how far along it, in metres.
    fn stop_by(&self, at: DVec3) -> Option<(LaneKey, f64)> {
        let near = NearTiles::new(Geodetic::from_ecef(at), WAITS_BESIDE_M + WAITS_ALONG_M);
        let mut tiles = self.lanes.iter().filter(|(tile, _)| near.has(**tile));
        tiles.find_map(|(tile, list)| {
            list.iter().enumerate().find_map(|(number, lane)| {
                if lane.bus_stops.is_empty()
                    || lane.start.distance(at) > lane.length_m + WAITS_BESIDE_M * 2.0 + 500.0
                {
                    return None;
                }
                let (gone_m, right_m) = lane.beside(at)?;
                let is_beside = (0.0..WAITS_BESIDE_M).contains(&(right_m - lane.edge_m()));
                let stop_m = lane
                    .bus_stops
                    .iter()
                    .find(|stop_m| (*stop_m - DOOR_BEHIND_M - gone_m).abs() < WAITS_ALONG_M)?;
                is_beside.then_some(((*tile, number), *stop_m))
            })
        })
    }

    /// How long the next bus of a line takes to a place on it, in seconds, if one is on its
    /// way there.
    fn comes_in_s(&self, way: Way, stop_m: f64) -> Option<f64> {
        let line = self.bus_lines.get(way.0)?;
        self.cars
            .iter()
            .filter(|car| car.wreck_s.is_none())
            .filter(|car| car.line.as_ref().is_some_and(|service| service.way == way))
            .map(|car| {
                let (at_m, _) = line.beside(level(car.place));
                BusLine::left_m(way.1, at_m, stop_m) - car.half_m.1
            })
            .filter(|left_m| *left_m > -PAST_STOP_M)
            .min_by(f64::total_cmp)
            .map(|left_m| left_m.max(0.0) / PACE_M_S)
    }

    /// The lines whose buses stop at a place on a lane, and how far along each that is.
    fn lines_at(&self, (key, gone_m): (LaneKey, f64)) -> Vec<(Way, f64)> {
        self.lane(key).map_or(Vec::new(), |lane| {
            let serves = lane.serves.iter();
            serves
                .map(|serves| (serves.way(), lane.on_line_m(serves.along, gone_m)))
                .collect()
        })
    }

    /// Sends the buses that those who stand at `waits`, in Earth-centred metres, wait for and
    /// that are not on their way, out of sight of `eyes`. `dt` seconds have passed.
    pub(super) fn send_buses(
        &mut self,
        waits: &[DVec3],
        eyes: &[DVec3],
        shapes: &Shapes,
        dt: f64,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let within_s = self.rules.bus_comes_within_s;
        if self.bus_lines.is_empty() || self.rules.density <= 0.0 || within_s <= 0.0 {
            return;
        }
        let mut wanted: BTreeMap<Way, f64> = BTreeMap::new();
        for at in waits {
            let stop = self.stop_by(*at);
            wanted.extend(stop.into_iter().flat_map(|stop| self.lines_at(stop)));
        }
        self.called.due_s.retain(|way, _| wanted.contains_key(way));
        let takes_s = SETS_OUT_M / PACE_M_S;
        for (way, stop_m) in wanted {
            if self
                .comes_in_s(way, stop_m)
                .is_some_and(|in_s| in_s < within_s)
            {
                self.called.due_s.remove(&way);
                continue;
            }
            // Those of several lines do not come all at once.
            let first_s = {
                let share = ow_math::SeededRng::new(self.called.sent)
                    .fork(way.0 as u64)
                    .next_f64();
                (within_s - takes_s).max(0.0) * share
            };
            let due_s = self.called.due_s.entry(way).or_insert(first_s);
            *due_s -= dt;
            if *due_s > 0.0 {
                continue;
            }
            if let Some(car) = self.set_out(way, stop_m, eyes, shapes, world, physics) {
                self.cars.push(car);
                self.called.due_s.remove(&way);
            }
        }
    }

    /// Puts a bus of a line on the road so that it comes to a place on it.
    fn set_out(
        &mut self,
        way: Way,
        stop_m: f64,
        eyes: &[DVec3],
        shapes: &Shapes,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) -> Option<TrafficCar> {
        let (number, onward) = way;
        let taken: Vec<DVec3> = self.cars.iter().map(|car| level(car.place)).collect();
        // From where it comes along the line, or by the end of it, where buses turn back.
        let best = [(way, 1.0), ((number, !onward), -1.0)]
            .into_iter()
            .find_map(|(from, side)| {
                self.lanes_on(from)
                    .filter(|(key, lane, _)| {
                        lane.length_m >= SHORTEST_LANE_M
                            && lane.index + 1 == lane.of
                            && !self.is_shut(*key)
                    })
                    .filter_map(|(key, lane, along)| {
                        let last_m = lane.length_m - lane.end_back_m - FROM_LANE_ENDS_M;
                        // How far along the lane it is as far off as it is best.
                        let rate = (along.to_m - along.from_m) / lane.length_m;
                        let sign = if onward { -1.0 } else { 1.0 };
                        let ideal_m = stop_m + sign * SETS_OUT_M * side;
                        let gone_m = ((ideal_m - along.from_m) / rate)
                            .clamp(FROM_LANE_ENDS_M, last_m.max(FROM_LANE_ENDS_M));
                        let on_m = lane.on_line_m(along, gone_m);
                        let left_m = BusLine::left_m(onward, on_m, stop_m) * side;
                        let (along_m, place, heading_rad) = lane.at_gone(gone_m)?;
                        let at = level(place);
                        let is_free = (SETS_OUT_FROM_M.0..=SETS_OUT_FROM_M.1).contains(&left_m)
                            && eyes.iter().all(|eye| eye.distance(at) > UNSEEN_M)
                            && taken.iter().all(|car| car.distance(at) > ROOM_M);
                        let off_m = (left_m - SETS_OUT_M).abs();
                        is_free.then_some((off_m, from, key, along_m, place, heading_rad))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            });
        let (_, from, key, along_m, place, heading_rad) = best?;
        self.called.sent += 1;
        let lane = self.lanes.get(&key.0)?.get(key.1)?;
        let mut car = put_out(
            PutOut {
                id: BUS_IDS | self.called.sent,
                home: (key.0, key.1, usize::MAX),
                ride: Ride::Bus,
                shape: super::buses::shape(shapes.car.ground_drop),
                person_m: shapes.person,
            },
            lane,
            (along_m, place, heading_rad),
            &self.rules,
            None,
            world,
            physics,
        );
        car.run_on(from, &self.bus_lines, world);
        Some(car)
    }
}

/// How long something takes, as somebody at a stop is told.
fn in_minutes(seconds: f64) -> String {
    if seconds < COMING_S {
        "now".to_owned()
    } else {
        format!("in {} min", (seconds / 60.0).ceil().max(1.0) as u32)
    }
}

impl PlayServer {
    /// Whether a player stands about on foot, as somebody does who waits.
    fn may_wait(player: &Player) -> bool {
        player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.is_carried()
            && player.character.mode == Mode::OnFoot
    }

    /// Where the players on foot are, for the stops they may wait at.
    pub(super) fn who_waits_for_buses(&self) -> Vec<DVec3> {
        let players = self.players.values();
        players
            .filter(|player| Self::may_wait(player))
            .map(|player| level(player.place))
            .collect()
    }

    /// Where the bus or tram of a number goes.
    pub(in crate::play::server) fn goes_of(&self, id: u64) -> Goes {
        let station = self
            .trams
            .next_station(id, &self.config.tram_stations)
            .or_else(|| {
                let next = self.railway.next_station(id, &self.config.train_stations);
                next.map(|(name, _)| name)
            });
        match station {
            Some(_) => Goes {
                line: None,
                next: station,
            },
            None => self.traffic.bus_goes(id),
        }
    }

    /// What somebody on a platform reads: where they are and when a tram comes.
    fn platform_prompt(&self, player: &Player) -> Option<String> {
        let in_s = self.trams.comes_in_s(player.place)?;
        let here = player.place.to_ecef();
        let name = self
            .config
            .tram_stations
            .iter()
            .map(|(name, at)| (name, at.to_ecef().distance(here)))
            .filter(|(_, away_m)| *away_m < STATION_WITHIN_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or("Tram stop".to_owned(), |(name, _)| format!("{name} stop"));
        Some(match in_s {
            None => format!("{name}. Trams stop here"),
            Some((in_s, false)) if in_s <= 0.0 => format!("{name}. A tram is in: walk to a door"),
            Some((in_s, true)) if in_s <= 0.0 => {
                format!("{name}. A tram is in at the other platform")
            }
            Some((in_s, false)) => format!("{name}. The next tram comes {}", in_minutes(in_s)),
            Some((in_s, true)) => {
                let when = in_minutes(in_s);
                format!("{name}. The next tram comes {when} at the other platform")
            }
        })
    }

    /// What somebody at a stop reads: which buses or trams stop there and when they come.
    pub(in crate::play::server) fn bus_stop_prompt(&self, player: &Player) -> Option<String> {
        if Self::may_wait(player)
            && let Some(told) = self.platform_prompt(player)
        {
            return Some(told);
        }
        if self.traffic.bus_lines.is_empty() || !Self::may_wait(player) {
            return None;
        }
        let stop = self.traffic.stop_by(level(player.place))?;
        let lines = self.traffic.lines_at(stop);
        let buses: Vec<String> = lines
            .into_iter()
            .filter_map(|(way, at_m)| {
                let line = self.traffic.bus_lines.get(way.0)?;
                let due_s = self.traffic.called.due_s.get(&way);
                let in_s = (self.traffic.comes_in_s(way, at_m))
                    .or_else(|| due_s.map(|due_s| due_s.max(0.0) + SETS_OUT_M / PACE_M_S));
                let when = in_s.map_or(String::new(), |in_s| format!(" {}", in_minutes(in_s)));
                Some(format!("{} to {}{when}", line.number, line.towards(way.1)))
            })
            .collect();
        let named = self
            .traffic
            .lane(stop.0)
            .and_then(|lane| self.traffic.stop_name(lane, stop.1));
        (!buses.is_empty()).then(|| {
            let name = named.map_or("Bus stop".to_owned(), |name| format!("{name} stop"));
            format!("{name}. Buses: {}", buses.join(", "))
        })
    }
}
