//! A driver who runs from the police: through the streets round a player, over red lights, with
//! police cars behind. They give up after a while, or are boxed in, or get away. A player who
//! stops them with a car of their own is thanked for it.

use super::super::PlayServer;
use super::super::occasions::{Figure, from_there, nearest_m};
use super::super::town::festive::way_to;
use super::super::town::law::{OFFICER_COLOR, POLICE_CAR_IDS};
use super::super::traffic::{BESIDE_ROAD_M, Service};
use super::{Due, Surprise};
use crate::ServerContext;
use crate::play::server::far_rescue::spots::direction_words;
use crate::play::server::traffic::runaway::Runaway;
use ow_agents::{GetawayRules, Outcome, Run};
use ow_geo::Geodetic;
use ow_math::Vec3;
use ow_port_net::PeerId;
use ow_session::StandIn;
use std::f64::consts::{FRAC_PI_2, PI};

/// The numbers of the police cars that go after them.
const CHASING_IDS: u64 = POLICE_CAR_IDS + 0x2_0000_0000;
/// How often the police are told where they are, in seconds, and how far ahead of them that is,
/// in seconds of their way.
const TOLD_EVERY_S: f64 = 1.0;
const LEADS_S: f64 = 1.2;
/// How near a police car on patrol goes after them rather than another that is sent, in metres.
const PATROL_WITHIN_M: f64 = 250.0;
/// How long after the first car the next may set out, in seconds.
const NEXT_CAR_AFTER_S: f64 = 6.0;
/// How near a player's car has to be to have stopped them, in metres from middle to middle.
const STOPPED_BY_M: f64 = 7.5;
/// How near a police car has to stand for an officer to get out, in metres, and how long they
/// wait for one at the most, in seconds.
const HELD_WITHIN_M: f64 = 24.0;
const WAITS_FOR_POLICE_S: f64 = 45.0;
/// How long they are held there before they are driven off, in seconds.
const HELD_S: f64 = 22.0;
/// How far from every player and for how long nobody minds any more, in metres.
const LOST_BEYOND_M: f64 = 650.0;
const PERSON_M: Vec3 = Vec3::new(0.46, 1.76, 0.28);
const CLOTHES: [[f32; 4]; 3] = [
    [0.3, 0.05, 0.04, 1.0],
    [0.06, 0.1, 0.2, 1.0],
    [0.2, 0.18, 0.15, 1.0],
];

enum Stage {
    /// They run.
    Runs,
    /// They stand, and the police come up to them.
    Stands { since_s: f64 },
    /// An officer has them kneel beside the car.
    Held {
        since_s: f64,
        driver: Figure,
        officer: Figure,
    },
}

struct Chase {
    car: u64,
    last: Runaway,
    police: Vec<u64>,
    since_s: f64,
    told_s: f64,
    /// Whoever drove into them last.
    stopped_by: Option<PeerId>,
    stage: Stage,
}

/// The one who runs, if anybody does.
#[derive(Default)]
pub(super) struct Getaways {
    now: Option<Chase>,
    due: Due,
    sent: u64,
}

impl Getaways {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

impl PlayServer {
    /// Has somebody run from the police when that is due.
    pub(super) fn look_for_getaways(
        &mut self,
        asked: Option<Surprise>,
        looked_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.surprises.getaways.now.is_some() {
            return;
        }
        let players = self.watchers();
        let rules = self.surprises.rules.getaway;
        let is_asked = asked == Some(Surprise::Getaway);
        // The police have enough to do while they are after a player.
        let can = rules.enabled >= 0.5
            && self.town.law.cars >= 0.5
            && self.town.law.enabled >= 0.5
            && !self.players.is_empty()
            && self.town.is_law_idle();
        let lot = self.surprises.rng.next_f64();
        let when = (rules.every_s, rules.not_before_s);
        let is_due = can && self.surprises.getaways.due.step(looked_s, when, lot);
        if !is_asked && !is_due {
            return;
        }
        let rng = &mut self.surprises.rng;
        let Some(car) = self.traffic.begins_to_run(&players, rng) else {
            return;
        };
        let Some(last) = self.traffic.runaway(car, &players, rng) else {
            return;
        };
        let next_s = self.surprises.waits_s(rules.every_s);
        self.surprises.getaways.due.in_s = Some(next_s);
        let mut chase = Chase {
            car,
            last,
            police: Vec::new(),
            since_s: 0.0,
            told_s: 0.0,
            stopped_by: None,
            stage: Stage::Runs,
        };
        self.sends_after(&mut chase, context);
        self.surprises.watch.getaways += 1;
        Self::log_occasion("a driver runs from the police", last.place, context);
        self.tell_around(last.place, context, |player| {
            let (away_m, way_rad) = way_to(player.place, last.place);
            format!(
                "The police are after a car, {away_m:.0} m to the {}. Keep out of its way, or stop it.",
                direction_words(way_rad)
            )
        });
        self.surprises.getaways.now = Some(chase);
    }

    /// Sends one more police car after somebody.
    fn sends_after(&mut self, chase: &mut Chase, context: &mut ServerContext<'_>) {
        let to = chase.last.place;
        let patrol = (self.traffic.patrols_near(to, PATROL_WITHIN_M).into_iter())
            .find(|id| self.traffic.redirect_near(*id, to, BESIDE_ROAD_M));
        let sent = patrol.or_else(|| {
            let number = CHASING_IDS + self.surprises.getaways.sent;
            let (players, shapes) = (self.watchers(), self.traffic_shapes());
            self.traffic.send_responder(
                Service::Police,
                (number, to.to_ecef(), BESIDE_ROAD_M),
                &players,
                &shapes,
                context.world,
                &mut *context.ports.physics,
            )
        });
        if let Some(id) = sent {
            self.surprises.getaways.sent += 1;
            chase.police.push(id);
        }
    }

    pub(super) fn getaway_goes_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let Some(chase) = self.surprises.getaways.now.take() else {
            return;
        };
        self.surprises.getaways.now = self.chase_on(chase, dt, context);
        let now = self.surprises.getaways.now.as_ref();
        self.surprises.watch.getaway = now.map(|chase| {
            let is_held = matches!(chase.stage, Stage::Held { .. });
            (chase.last.place, is_held)
        });
        self.surprises.watch.chasing = now.map_or(0, |chase| chase.police.len());
    }

    /// One tick of it. Returns it unless it is over.
    fn chase_on(
        &mut self,
        mut chase: Chase,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Chase> {
        let rules = self.surprises.rules.getaway;
        let players = self.watchers();
        chase.since_s += dt;
        chase.told_s += dt;
        chase
            .police
            .retain(|id| self.traffic.responder(*id).is_some());
        if matches!(chase.stage, Stage::Runs) {
            let rng = &mut self.surprises.rng;
            let Some(car) = self.traffic.runaway(chase.car, &players, rng) else {
                return self.ends_chase(chase, false, context);
            };
            chase.last = car;
        }
        let at = chase.last.place;
        let police_m = (chase.police.iter())
            .filter_map(|id| self.traffic.responder(*id))
            .map(|car| car.place.to_ecef().distance(at.to_ecef()))
            .min_by(f64::total_cmp);
        if chase.told_s >= TOLD_EVERY_S && !matches!(chase.stage, Stage::Held { .. }) {
            chase.told_s = 0.0;
            self.leads_police(&mut chase, &rules, context);
        }
        match &mut chase.stage {
            Stage::Runs => {
                chase.stopped_by = self.drives_into(&chase).or(chase.stopped_by);
                let run = Run {
                    run_s: chase.since_s,
                    stood_s: chase.last.stood_s,
                    police_m,
                    is_wrecked: chase.last.is_wrecked,
                };
                match rules.outcome(run) {
                    Outcome::Runs => {
                        if nearest_m(&players, at.to_ecef()) > LOST_BEYOND_M {
                            return self.ends_chase(chase, false, context);
                        }
                    }
                    Outcome::GetsAway => return self.ends_chase(chase, false, context),
                    Outcome::GivesUp => {
                        chase.stopped_by = None;
                        self.traffic.pull_up(chase.car);
                        if chase.last.speed_m_s < 0.5 || chase.last.is_there {
                            self.stands_still(&mut chase);
                        }
                    }
                    Outcome::Stopped => self.stands_still(&mut chase),
                }
            }
            Stage::Stands { since_s } => {
                *since_s += dt;
                let waited_s = *since_s;
                let is_near = police_m.is_some_and(|away_m| away_m < HELD_WITHIN_M);
                if is_near && waited_s > 1.5 {
                    self.holds_driver(&mut chase, context);
                } else if waited_s > WAITS_FOR_POLICE_S {
                    return self.ends_chase(chase, false, context);
                }
            }
            Stage::Held { since_s, .. } => {
                *since_s += dt;
                if *since_s > HELD_S {
                    return self.ends_chase(chase, true, context);
                }
            }
        }
        Some(chase)
    }

    fn stands_still(&mut self, chase: &mut Chase) {
        self.traffic.halt_responder(chase.car);
        chase.stage = Stage::Stands { since_s: 0.0 };
    }

    /// Tells the police where to go, and sends the next car.
    fn leads_police(
        &mut self,
        chase: &mut Chase,
        rules: &GetawayRules,
        context: &mut ServerContext<'_>,
    ) {
        let at = chase.last.place;
        let ahead_m = match chase.stage {
            Stage::Runs => chase.last.speed_m_s * LEADS_S,
            _ => 0.0,
        };
        let ahead = from_there(at, chase.last.heading_rad, (0.0, ahead_m));
        for id in &chase.police {
            // One that is there stays; the others come up beside it.
            let is_by_it = self.traffic.responder(*id).is_some_and(|car| {
                let away_m = car.place.to_ecef().distance(at.to_ecef());
                !matches!(chase.stage, Stage::Runs) && away_m < HELD_WITHIN_M * 0.7
            });
            if is_by_it {
                self.traffic.halt_responder(*id);
            } else if !self.traffic.redirect_near(*id, ahead, BESIDE_ROAD_M) {
                self.traffic.redirect_near(*id, at, BESIDE_ROAD_M);
            }
        }
        let wanted = rules.cars.clamp(0.0, 4.0) as usize;
        let is_time = chase.since_s >= chase.police.len() as f64 * NEXT_CAR_AFTER_S;
        if chase.police.len() < wanted && is_time {
            self.sends_after(chase, context);
        }
    }

    /// Whichever player is at the wheel of something right at the car that runs.
    fn drives_into(&self, chase: &Chase) -> Option<PeerId> {
        let at = chase.last.place.to_ecef();
        (self.players.iter())
            .filter_map(|(peer, player)| {
                let unit = self.cars.get(player.driving?)?;
                let away_m = unit.place.to_ecef().distance(at);
                (away_m < STOPPED_BY_M).then_some((away_m, *peer))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, peer)| peer)
    }

    /// The driver gets out and kneels, with an officer behind them.
    fn holds_driver(&mut self, chase: &mut Chase, context: &mut ServerContext<'_>) {
        for id in &chase.police {
            self.traffic.halt_responder(*id);
        }
        let (at, faces_rad) = (chase.last.place, chase.last.heading_rad);
        // On the side away from the road.
        let side_m = chase.last.half_m.0 + 1.0;
        let clothes = CLOTHES[(chase.car % CLOTHES.len() as u64) as usize];
        let mut figure = |kind, color, (right_m, ahead_m), way_rad: f64| {
            let place = from_there(at, faces_rad, (right_m, ahead_m));
            let (kind, size) = (kind, PERSON_M);
            let mut figure = Figure::new(context.world, (kind, size, color), (place, way_rad));
            let ground =
                self.ground
                    .surface_m(place.latitude_rad, place.longitude_rad, place.height_m);
            let height_m = ground.unwrap_or(place.height_m);
            figure.is_at(Geodetic { height_m, ..place }, way_rad, context.world);
            figure
        };
        let outward_rad = faces_rad + FRAC_PI_2;
        chase.stage = Stage::Held {
            since_s: 0.0,
            driver: figure(StandIn::Kneeling, clothes, (side_m, 0.4), outward_rad),
            officer: figure(
                StandIn::Person,
                OFFICER_COLOR,
                (side_m + 0.1, -0.9),
                outward_rad - FRAC_PI_2 * 0.9 + PI * 2.0,
            ),
        };
        self.surprises.watch.getaways_stopped += 1;
        Self::log_occasion("the police hold a driver who ran from them", at, context);
        let thanked = chase.stopped_by;
        self.tell_around(at, context, |_| {
            "The police have stopped the driver who ran from them.".to_owned()
        });
        if let Some(peer) = thanked {
            self.surprises.watch.getaways_by_players += 1;
            // Whoever rode along with them had their share in it, and is given as much.
            let along: Vec<PeerId> = (self.players.iter())
                .filter(|(_, player)| self.driver_of(player) == Some(peer))
                .map(|(peer, _)| *peer)
                .collect();
            self.is_thanked(peer, context);
            for friend in along {
                self.is_thanked(friend, context);
            }
        }
    }

    fn is_thanked(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let cents = (self.surprises.rules.getaway.reward_dollars.max(0.0) * 100.0).round() as i64;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.inventory.money_cents += cents;
        let said = format!(
            "You stopped the driver who ran from the police. They give you {}.",
            ow_inventory::money_text(cents)
        );
        self.tell_of_occasion(peer, said, context);
    }

    /// Lets everybody go. Returns nothing: it is over.
    fn ends_chase(
        &mut self,
        chase: Chase,
        is_caught: bool,
        context: &mut ServerContext<'_>,
    ) -> Option<Chase> {
        for id in &chase.police {
            self.traffic.dismiss_responder(*id);
        }
        // An officer drives it off, or nobody is after it any more.
        self.traffic.dismiss_responder(chase.car);
        if let Stage::Held {
            driver, officer, ..
        } = chase.stage
        {
            context.world.despawn(driver.entity);
            context.world.despawn(officer.entity);
        }
        if !is_caught {
            self.surprises.watch.getaways_lost += 1;
            let at = chase.last.place;
            Self::log_occasion("a driver gets away from the police", at, context);
            self.tell_around(at, context, |_| {
                "The driver has got away from the police.".to_owned()
            });
        }
        None
    }
}
