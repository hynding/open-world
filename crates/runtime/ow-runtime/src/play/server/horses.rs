//! Horses that wait at the stables for whoever wants a ride.
//!
//! They stand side by side in the yard. Whoever likes takes one and leaves it where
//! they like: once everybody has gone from it, it finds its own way home and waits
//! there again.

use super::PlayServer;
use super::craft::Craft;
use crate::ServerContext;
use ow_character::heading_vector;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_vehicles::{Bike, Leap};
use std::collections::BTreeSet;

/// How near a player comes before the horses of a stable are put out, in metres.
const PUT_OUT_WITHIN_M: f64 = 250.0;
/// How far everybody has gone before a horse goes home, in metres.
const GOES_HOME_BEYOND_M: f64 = 350.0;
/// How often the stables are looked at, in ticks.
const LOOKED_AT_EVERY_TICKS: u64 = 30;
/// How far apart the horses stand, side by side, in metres.
const APART_M: f64 = 1.9;
/// The most that wait at one stable.
const MOST: u32 = 8;

/// A yard where horses wait, side by side.
#[derive(Debug, Clone, PartialEq)]
pub struct Stable {
    /// What it is called.
    pub name: String,
    /// The middle of the row they stand in. Its height is not used: they stand on
    /// the ground there.
    pub place: Geodetic,
    /// The compass direction they face, in radians.
    pub heading_rad: f64,
    /// How many wait there.
    pub horses: u32,
}

/// The horses that are out.
#[derive(Default)]
pub(super) struct Horses {
    /// Which of the stables have theirs out.
    out: Vec<bool>,
    /// Who has jumped with one, and so need not be told how.
    pub(super) jumped: BTreeSet<PeerId>,
    watch: HorseWatch,
}

/// How the horses do, kept as a resource of the server's world for checks and tools to
/// read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HorseWatch {
    /// Where every horse is.
    pub places: Vec<Geodetic>,
    /// How many times one was mounted.
    pub mounted: u32,
}

impl PlayServer {
    /// Puts horses out at the stables that players come near, and has those that have
    /// been left behind go home.
    pub(super) fn step_horses(&mut self, context: &mut ServerContext<'_>) {
        if self.config.stables.is_empty()
            || !context.clock.tick().0.is_multiple_of(LOOKED_AT_EVERY_TICKS)
        {
            return;
        }
        if self.gear.horse.present >= 0.5 && !self.scenario_brings_its_own() {
            self.send_horses_home(context);
            self.put_horses_out(context);
        }
        let players = &self.players;
        self.horses.jumped.retain(|peer| players.contains_key(peer));
        self.horses.watch.places = self
            .crafts
            .iter()
            .filter(|unit| matches!(unit.craft, Craft::Horse { .. }))
            .map(|unit| unit.place)
            .collect();
        context.world.insert_resource(self.horses.watch.clone());
    }

    /// Notes that a player got on a horse.
    pub(super) fn mounted_a_horse(&mut self, context: &mut ServerContext<'_>) {
        self.horses.watch.mounted += 1;
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player got on a horse");
    }

    fn send_horses_home(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let is_left = |at: DVec3| {
            watchers
                .iter()
                .all(|watcher| watcher.distance(at) > GOES_HOME_BEYOND_M)
        };
        let left: Vec<usize> = (0..self.crafts.len())
            .rev()
            .filter(|index| {
                self.crafts.get(*index).is_some_and(|unit| {
                    matches!(unit.craft, Craft::Horse { .. })
                        && unit.rider.is_none()
                        && is_left(unit.place.to_ecef())
                })
            })
            .collect();
        // From the last on, so that the numbers of those to come stay.
        for index in left {
            self.send_off_craft(index, context);
        }
        for (stable, out) in self.config.stables.iter().zip(&mut self.horses.out) {
            *out = *out && !is_left(stable.place.to_ecef());
        }
    }

    fn put_horses_out(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        self.horses.out.resize(self.config.stables.len(), false);
        for index in 0..self.config.stables.len() {
            let Some(stable) = self.config.stables.get(index).cloned() else {
                continue;
            };
            let at = stable.place;
            let middle = at.to_ecef();
            let is_out = self.horses.out.get(index).copied().unwrap_or(true);
            let is_near = |watcher: &DVec3| watcher.distance(middle) < PUT_OUT_WITHIN_M;
            if is_out
                || !watchers.iter().any(is_near)
                || !self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
            {
                continue;
            }
            if let Some(out) = self.horses.out.get_mut(index) {
                *out = true;
            }
            let frame = LocalFrame::at(at);
            let aside = heading_vector(stable.heading_rad + std::f64::consts::FRAC_PI_2);
            let count = stable.horses.min(MOST);
            for number in 0..count {
                let along_m = (f64::from(number) - f64::from(count - 1) * 0.5) * APART_M;
                let spot = Geodetic::from_ecef(frame.to_world(aside * along_m));
                let ground = self.ground.height_m(spot.latitude_rad, spot.longitude_rad);
                let Some(height_m) = ground else {
                    continue;
                };
                let craft = Craft::Horse {
                    horse: Bike::new(stable.heading_rad),
                    coat: number as u8,
                    leap: Leap::default(),
                };
                self.add_craft(
                    context,
                    craft,
                    Geodetic { height_m, ..spot },
                    stable.heading_rad,
                );
            }
        }
    }
}
