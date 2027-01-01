//! Runners, and races on the paths that bicycles and runners have to themselves.
//!
//! On some mornings a stream of people in shirts of one colour runs out along these paths
//! and back again, through an arch at the start. A player may join: out to the turn and
//! back through the arch, against the clock. The first three are paid.

use super::market::{is_by_tree, solid_of};
use super::turns::Turns;
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, Stretch, Town, VANISH_BEYOND_M, apart, buskers, offset,
};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::{PlayServer, Player};
use crate::race_arch_mesh::arch_solids;
use crate::spawn_replicated;
use ow_agents::Walker;
use ow_built::RoadKind;
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, ServerArea, StandIn};

/// How far from its middle people walk on a path that is wide enough for runners to have
/// it to themselves, at least, in metres.
pub(super) const WIDE_SIDE_M: f64 = 1.2;
/// The colour of the shirts, and of the arch, linear.
pub(super) const SHIRT: [f32; 4] = [0.85, 0.24, 0.03, 1.0];
const CLOTH: [f32; 4] = [0.02, 0.16, 0.5, 1.0];
/// The arch over a path: its width, height and depth, in metres.
const ARCH_M: Vec3 = Vec3::new(7.2, 4.4, 1.0);
/// The shortest stretch of path an arch stands on, in metres.
const ARCH_ON_M: f64 = 90.0;
/// How far an arch stays from trees, in metres.
const CLEAR_OF_TREES_M: f64 = 4.5;
/// The most the ground rises from under one leg to under the other, in metres.
const LEVEL_WITHIN_M: f64 = 0.6;
/// How near the arch a player starts and finishes, in metres, and how far up or down.
const AT_ARCH_M: f64 = 3.6;
const LEVEL_M: f64 = 2.5;
/// How far from the path a player may be, in metres, and for how long, in seconds.
const OFF_PATH_M: f64 = 9.0;
const OFF_FOR_S: f64 = 6.0;
/// How long what is said at the arch is shown, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// Mixed into a tile's number for the race there.
const ARCH_SALT: u64 = 0x6172_6368;
/// A player who takes longer than this is no longer waited for, in seconds.
const WAITED_FOR_S: f64 = 1_800.0;

/// Where a race can start.
pub(super) struct Arch {
    pub(super) tile: TileId,
    id: u64,
    at: Geodetic,
    faces_rad: f64,
    /// Whether it has been looked at since a player came near, and if so whether there was
    /// a race then.
    pub(super) seen: Option<bool>,
    entity: Option<Entity>,
    solid: Option<BodyId>,
}

impl Arch {
    /// Takes the arch down.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        if let Some(entity) = self.entity.take() {
            world.despawn(entity);
        }
        if let Some(body) = self.solid.take() {
            let _ = physics.remove_body(body);
        }
    }
}

/// A player in a race, or one who has been in one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Entrant {
    /// The number of the race and where its arch stands.
    race: u64,
    arch: Geodetic,
    /// The day it was, counted in days of the world.
    day: i64,
    /// How long they have run, in seconds; none once they have finished.
    clock_s: Option<f64>,
    /// Whether they have been to the turn.
    has_turned: bool,
    /// How long they have been off the path, in seconds.
    off_s: f64,
}

/// What there has been of running in a session, for checks and tools.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RunWatch {
    /// How many of the people on the streets run for their health now.
    pub jogging: usize,
    /// How many run in a race now.
    pub racing: usize,
    /// How many times an arch was put up.
    pub arches: u32,
    /// How many times a player has finished a race.
    pub finished: u32,
}

impl Stretch {
    /// Whether it is a path wide enough for runners to have it to themselves.
    pub(super) fn is_wide_path(&self) -> bool {
        self.kind == RoadKind::Path && self.side_m >= WIDE_SIDE_M
    }
}

/// How far to the right of the middle of a wide path a runner of a number keeps, in metres.
pub(super) fn keeps_aside_m(who: u64, side_m: f64) -> f64 {
    SeededRng::new(who)
        .fork(ARCH_SALT)
        .range(side_m * 0.25, side_m)
}

/// A time as minutes and seconds.
fn clock_text(seconds: f64) -> String {
    let whole = seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}

/// A place in a race, as it is said.
fn place_text(place: u32) -> String {
    let ending = match (place % 10, place % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{place}{ending}")
}

impl Town {
    /// The arches that stand now.
    fn arches_up(&self) -> impl Iterator<Item = &Arch> {
        self.arches.iter().filter(|arch| arch.entity.is_some())
    }

    /// Whether a place is this near the middle of a wide path, in metres.
    fn is_by_wide_path(&self, at: Geodetic, within_m: f64) -> bool {
        let place = at.to_ecef();
        self.stretches
            .values()
            .flatten()
            .any(|stretch| stretch.is_wide_path() && stretch.is_near(place, within_m))
    }

    /// Notes whether there is a race now. Whoever is to run in one that begins comes from
    /// out of sight.
    pub(super) fn set_race(&mut self, is_on: bool) {
        if is_on && !self.race_is_on && self.has_looked_for_races {
            let slots = self
                .stretches
                .values_mut()
                .flatten()
                .flat_map(|stretch| &mut stretch.slots);
            for slot in slots.filter(|slot| slot.races) {
                slot.has_left = true;
            }
        }
        self.has_looked_for_races = true;
        self.race_is_on = is_on;
    }

    /// Puts the arches near `players` up while there is a race, and takes them down after.
    /// Nobody sees either happen. Returns where one was put up, if one was.
    pub(super) fn set_arches_up(
        &mut self,
        turns: &Turns,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<Geodetic> {
        if self.race_is_on {
            self.look_for_arches(ceded, ground);
        }
        let mut put_up = None;
        for arch in &mut self.arches {
            let at = arch.at.to_ecef();
            let near_m = players
                .iter()
                .map(|player| player.distance(at))
                .fold(f64::MAX, f64::min);
            let is_on = turns.at(at).has_race;
            let first_seen = arch.seen.is_none();
            arch.seen = (near_m < APPEAR_WITHIN_M).then_some(is_on);
            let unseen = near_m > INDOORS_BEYOND_M;
            let is_up = arch.entity.is_some();
            if is_up && (near_m > VANISH_BEYOND_M || (!is_on && unseen)) {
                arch.clear(physics, world);
            } else if is_on && !is_up && near_m < APPEAR_WITHIN_M && (first_seen || unseen) {
                let look = Appearance::Figure {
                    kind: StandIn::RaceArch,
                    size: ARCH_M,
                    color: CLOTH,
                    ground_drop: 0.0,
                    dents: ow_session::Dents::NONE,
                };
                let place = PlayServer::person_transform(arch.at, arch.faces_rad);
                arch.entity = Some(spawn_replicated(world, place, look).0);
                arch.solid = solid_of(physics, arch.at, arch.faces_rad, &arch_solids(ARCH_M));
                self.run_watch.arches += 1;
                put_up = Some(arch.at);
            }
        }
        put_up
    }

    /// Finds where an arch can stand in the tiles that may have one.
    fn look_for_arches(&mut self, ceded: &[ServerArea], ground: &GroundTiles) {
        let turn_m = self.running.race_turn_m;
        let one_in = self.running.race_one_tile_in.max(1.0) as u64;
        for (tile, stretches) in &self.stretches {
            let salted = (u64::from(tile.x) << 32) ^ u64::from(tile.y) ^ ARCH_SALT;
            let id = SeededRng::new(salted).next_u64();
            let is_known = self.arches.iter().any(|arch| arch.tile == *tile);
            if is_known || !id.is_multiple_of(one_in) {
                continue;
            }
            let longest = stretches
                .iter()
                .filter(|stretch| stretch.is_wide_path())
                .map(|stretch| (ow_traffic::length_of(&stretch.line), stretch))
                .filter(|(length_m, _)| *length_m >= ARCH_ON_M)
                .max_by(|(one_m, _), (other_m, _)| one_m.total_cmp(other_m));
            let Some((length_m, stretch)) = longest else {
                continue;
            };
            // From the middle of the stretch outwards.
            let found = [0.5, 0.4, 0.6, 0.3, 0.7]
                .into_iter()
                .find_map(|share| arch_at(stretch, length_m * share, ground));
            let Some((at, faces_rad)) = found else {
                continue;
            };
            let place = at.to_ecef();
            // There has to be a path that goes as far off as the turn.
            let reaches = self
                .stretches
                .values()
                .flatten()
                .filter(|stretch| stretch.is_wide_path() && stretch.is_near(place, turn_m))
                .any(|stretch| {
                    stretch.line.iter().any(|(east, north)| {
                        let there = stretch.frame.to_world(DVec3::new(*east, 0.0, -north));
                        there.distance(place) >= turn_m
                    })
                });
            if !reaches || PlayServer::is_ceded(ceded, place) {
                continue;
            }
            self.arches.push(Arch {
                tile: *tile,
                id,
                at,
                faces_rad,
                seen: None,
                entity: None,
                solid: None,
            });
        }
    }

    /// Counts who runs now, for checks and tools.
    pub(super) fn count_runners(&mut self) {
        let count = |races: bool| {
            let runners = self.people.iter().filter(|person| person.runs);
            runners.filter(|person| person.races == races).count()
        };
        (self.run_watch.jogging, self.run_watch.racing) = (count(false), count(true));
    }
}

/// Where an arch over a path stands so far along it, in metres, and which way it faces, if
/// there is room for one.
fn arch_at(stretch: &Stretch, along_m: f64, ground: &GroundTiles) -> Option<(Geodetic, f64)> {
    let middle = Walker {
        along_m,
        forward: true,
        side_m: 0.0,
        short_m: (0.0, 0.0),
        speed_m_s: 0.0,
    };
    let ((east, north), heading_rad) = middle.place(&stretch.line)?;
    let height_m = ow_traffic::height_on(&stretch.line, &stretch.heights, along_m)?;
    let on_ground = |right_m: f64| {
        let (east_m, north_m) = (heading_rad.cos() * right_m, -heading_rad.sin() * right_m);
        let mut at = offset(&stretch.frame, east + east_m, north + north_m, height_m);
        at.height_m = ground.surface_m(at.latitude_rad, at.longitude_rad, height_m)?;
        Some(at)
    };
    let at = on_ground(0.0)?;
    let half_m = f64::from(ARCH_M.x) * 0.5;
    let has_room = [-half_m, half_m].into_iter().all(|right_m| {
        on_ground(right_m).is_some_and(|leg| {
            (leg.height_m - at.height_m).abs() < LEVEL_WITHIN_M
                && !buskers::is_in_building(ground, leg)
        })
    });
    (has_room && !is_by_tree(ground, at, CLEAR_OF_TREES_M)).then_some((at, heading_rad))
}

impl PlayServer {
    /// Whether a player is on their own feet.
    fn is_on_own_feet(player: &Player) -> bool {
        player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && player.hoist.is_none()
            && !player.is_carried()
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive()
    }

    /// The arch a player stands under who may start now, if they do.
    fn race_to_join(&self, player: &Player, seconds: f64) -> Option<(u64, Geodetic)> {
        let day = self.film_day(seconds);
        let arch = self
            .town
            .arches_up()
            .filter(|_| self.town.race_is_on && Self::is_on_own_feet(player))
            .find(|arch| {
                let (away_m, up_m) = apart(player.place, arch.at);
                away_m < AT_ARCH_M && up_m.abs() < LEVEL_M
            })?;
        let has_run = player
            .race
            .is_some_and(|entrant| entrant.clock_s.is_some() || entrant.day == day);
        (!has_run).then_some((arch.id, arch.at))
    }

    /// What a player in a race, or under the arch of one, is told.
    pub(in crate::play::server) fn race_prompt(
        &self,
        player: &Player,
        seconds: f64,
    ) -> Option<String> {
        if let Some(Entrant {
            clock_s: Some(clock_s),
            has_turned,
            arch,
            ..
        }) = player.race
        {
            let away_m = apart(player.place, arch).0;
            let clock = clock_text(clock_s);
            return Some(if has_turned {
                format!("Race {clock}. {away_m:.0} m back to the arch")
            } else {
                let left_m = (self.town.running.race_turn_m - away_m).max(0.0);
                format!("Race {clock}. {left_m:.0} m along the path to the turn")
            });
        }
        self.race_to_join(player, seconds)?;
        let pay = money_text(self.town.running.result(0, 0.0).cents);
        Some(format!("Press E to run the race. The first gets {pay}"))
    }

    /// The use key under the arch of a race. Returns whether it was for that.
    pub(in crate::play::server) fn use_race(&mut self, peer: PeerId, seconds: f64) -> bool {
        let joined = self
            .players
            .get(&peer)
            .and_then(|player| self.race_to_join(player, seconds));
        let Some((race, arch)) = joined else {
            return false;
        };
        let day = self.film_day(seconds);
        if let Some(player) = self.players.get_mut(&peer) {
            player.race = Some(Entrant {
                race,
                arch,
                day,
                clock_s: Some(0.0),
                has_turned: false,
                off_s: 0.0,
            });
            let said = "Go! Along the path to the turn, and back.".to_owned();
            player.said = Some((said, seconds + TOLD_FOR_S));
        }
        true
    }

    /// One tick of the races that players are in.
    pub(in crate::play::server) fn step_races(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let turn_m = self.town.running.race_turn_m;
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(player) = self.players.get(&peer) else {
                continue;
            };
            let Some((mut entrant, clock_s)) = player
                .race
                .and_then(|entrant| Some((entrant, entrant.clock_s? + dt)))
            else {
                continue;
            };
            let on_feet = Self::is_on_own_feet(player);
            let is_off = !self.town.is_by_wide_path(player.place, OFF_PATH_M);
            let away_m = apart(player.place, entrant.arch).0;
            entrant.clock_s = Some(clock_s);
            entrant.off_s = if is_off { entrant.off_s + dt } else { 0.0 };
            let turns = !entrant.has_turned && away_m >= turn_m;
            entrant.has_turned |= turns;
            let mut said = turns.then(|| "That is the turn. Now back to the arch!".to_owned());
            if !on_feet || entrant.off_s > OFF_FOR_S || clock_s > WAITED_FOR_S {
                said = Some("You have left the race.".to_owned());
                entrant.clock_s = None;
            } else if entrant.has_turned && away_m < AT_ARCH_M {
                entrant.clock_s = None;
                // Each day somebody else is fast.
                let number = SeededRng::new(entrant.race)
                    .fork(entrant.day.unsigned_abs())
                    .next_u64();
                let result = self.town.running.result(number, clock_s);
                let (place, clock) = (place_text(result.place), clock_text(clock_s));
                let mut told = format!("{place} of {} in {clock}.", result.of);
                if result.cents > 0 {
                    told.push_str(&format!(" Here is {}.", money_text(result.cents)));
                } else {
                    told.push_str(" Well run!");
                }
                if let Some(player) = self.players.get_mut(&peer) {
                    let money = &mut player.inventory.money_cents;
                    *money = money.saturating_add(result.cents);
                }
                self.town.run_watch.finished += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a player finished a race: {told}"),
                );
                said = Some(told);
            }
            if let Some(player) = self.players.get_mut(&peer) {
                player.race = Some(entrant);
                if let Some(said) = said {
                    player.said = Some((said, until_s));
                }
            }
        }
        self.town.count_runners();
        context.world.insert_resource(self.town.run_watch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_and_times_are_said_as_people_say_them() {
        let said: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 42, 61]
            .into_iter()
            .map(place_text)
            .collect();
        assert_eq!(
            said,
            [
                "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "42nd", "61st"
            ]
        );
        assert_eq!(clock_text(125.9), "2:05");
    }
}
