//! What goes on round the arch of a race all morning: people who gather there and set out group
//! by group, a table with water, and those who are home already and watch.
//!
//! Who runs along the paths is the town's (`town/race.rs`). Here are only those who wait at the
//! arch, and who are gone once they have run out of sight.

use super::occasions::{Figure, from_there, is_in_reach, nearest_m};
use super::town::market::{is_by_tree, solid_of};
use super::town::race::{AtArch, SHIRT};
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_agents::{RaceMorning, RunRules};
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_math::{SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

/// How often it is looked who comes, in ticks.
const LOOK_EVERY_TICKS: u64 = 20;
/// How those who wait stand: how many beside one another, how far apart, how far the first stand
/// behind the arch, and how far each row is behind the one before, in metres.
const ABREAST: usize = 4;
const BESIDE_M: f64 = 0.95;
const FIRST_BACK_M: f64 = 1.8;
const ROWS_M: f64 = 1.15;
/// How long after one another they set out, in seconds.
const SETS_OUT_EVERY_S: f64 = 0.4;
/// From how far back they come, in metres, how fast they walk, in metres per second, and how near
/// nobody may be to where they come from, in metres.
const COMES_FROM_M: f64 = 140.0;
const WALKS_M_S: f64 = 1.45;
const UNSEEN_M: f64 = 45.0;
/// How early before they set out all of them are there, as a share of the time between two
/// groups, and of the gathering.
const THERE_BY: f64 = 0.35;
/// Where a table with water can stand: how far along the path from the arch, and how far from the
/// middle of the path, in metres, and how much higher or lower the ground may be there.
const TABLE_AHEAD_M: [f64; 6] = [7.0, 10.0, 13.0, -7.0, -10.0, 16.0];
const TABLE_ASIDE_M: f64 = 3.9;
const TABLE_LEVEL_M: f64 = 0.3;
const TABLE_CLEAR_M: f64 = 1.3;
const TABLE_COLOR: [f32; 4] = [0.75, 0.75, 0.72, 1.0];
const WATER_COLOR: [f32; 4] = [0.42, 0.62, 0.75, 1.0];
const FRUIT_COLOR: [f32; 4] = [0.75, 0.52, 0.05, 1.0];
/// Where on the table what stands, in metres to the side, and what it is.
const ON_TABLE: [(f64, Prop); 5] = [
    (-0.95, Prop::CupStack),
    (-0.6, Prop::CupStack),
    (-0.25, Prop::CupStack),
    (0.35, Prop::Bananas),
    (0.75, Prop::Bananas),
];
/// How near one has to be to take a cup, in metres.
const TABLE_REACH_M: f64 = 2.0;
/// The colour of the shirts of those who help.
const HELPER_SHIRT: [f32; 4] = [0.02, 0.3, 0.14, 1.0];
/// How many stand beside the path and watch, where they stand ahead of the arch and to its side,
/// in metres, and how many of them jump about.
const WATCHING: usize = 9;
const WATCH_AHEAD_M: (f64, f64) = (2.5, 24.0);
const WATCH_ASIDE_M: (f64, f64) = (3.3, 4.6);
const CHEERS: f64 = 0.4;
/// What they wear.
const CLOTHES: [[f32; 4]; 5] = [
    [0.45, 0.45, 0.48, 1.0],
    [0.12, 0.2, 0.38, 1.0],
    [0.5, 0.14, 0.14, 1.0],
    [0.3, 0.36, 0.2, 1.0],
    [0.62, 0.58, 0.5, 1.0],
];
/// Mixed into the number of a race for who is there.
const THERE_SALT: u64 = 0x7468_6572;

/// What somebody at the arch is about.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Doing {
    /// They come to their place, or wait there.
    Waits,
    /// They are off, in so many seconds.
    SetsOut { in_s: f64, m_s: f64 },
}

/// Somebody who runs, or is about to.
struct Runner {
    figure: Figure,
    who: u64,
    /// Where they stand before the start: behind the arch and to its right, in metres.
    back_m: f64,
    right_m: f64,
    /// How far along the way they are from the arch, in metres, below 0 before it.
    along_m: f64,
    doing: Doing,
}

/// What there is round one arch.
struct Site {
    at_arch: AtArch,
    runners: Vec<Runner>,
    still: Vec<Figure>,
    things: Vec<Entity>,
    table: Option<Geodetic>,
    solid: Option<BodyId>,
    waves_gone: u32,
    /// How many have come so far, to number the next.
    came: u64,
}

/// What goes on round the arches of races.
#[derive(Default)]
pub(super) struct FunRuns {
    sites: BTreeMap<u64, Site>,
    ticks: u64,
    watch: FunRunWatch,
}

/// What there has been at the arches in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FunRunWatch {
    /// How many wait to set out now, and how many that waited are on their way.
    pub waiting: usize,
    /// The same of those who are on their way.
    pub set_out: usize,
    /// Where there are tables with water.
    pub tables: Vec<Geodetic>,
    /// How many cups players have taken.
    pub cups: u32,
    /// How many groups have set out before the eyes of players.
    pub waves: u32,
}

/// A place so far along a line, in metres to the right and ahead, and which way that leads, as a
/// direction in radians from ahead to the right; or nothing past its end.
fn on_line(line: &[(f64, f64)], mut metres: f64) -> Option<((f64, f64), f64)> {
    for pair in line.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let way = (to.0 - from.0, to.1 - from.1);
        let long_m = way.0.hypot(way.1);
        if long_m > 1e-6 && metres <= long_m {
            let share = metres / long_m;
            let at = (from.0 + way.0 * share, from.1 + way.1 * share);
            return Some((at, way.0.atan2(way.1)));
        }
        metres -= long_m;
    }
    None
}

impl AtArch {
    /// Where somebody is who is so far along the way and so far to the right of its middle, both
    /// in metres, and the compass direction they go in, in radians; or nothing where the way ends.
    fn place(&self, along_m: f64, right_m: f64) -> Option<(Geodetic, f64)> {
        let (at, leads_rad) = if along_m >= 0.0 {
            on_line(&self.course, along_m)?
        } else {
            let (at, back_rad) = on_line(&self.before, -along_m)?;
            (at, back_rad + PI)
        };
        let (sin, cos) = leads_rad.sin_cos();
        let at = (at.0 + cos * right_m, at.1 - sin * right_m);
        let place = from_there(self.at, self.faces_rad, at);
        Some((place, (self.faces_rad + leads_rad).rem_euclid(TAU)))
    }
}

/// How many are at the arch by now who wait for the next group to set out.
fn waiting_by(morning: &RaceMorning, rules: &RunRules) -> usize {
    let Some(next_in_h) = morning.next_in_h else {
        return 0;
    };
    let whole_h = if morning.waves_gone == 0 {
        rules.race_gathers_h
    } else {
        rules.race_waves_apart_min / 60.0
    };
    let passed = 1.0 - next_in_h / whole_h.max(1e-3);
    let share = (passed / (1.0 - THERE_BY)).clamp(0.0, 1.0);
    (rules.race_waiting.clamp(0.0, 60.0) * share).round() as usize
}

impl Site {
    /// Where the one of a number stands before the start: how far behind the arch, and how far to
    /// the right of its middle, in metres.
    fn spot(number: usize) -> (f64, f64) {
        let (row, column) = (number / ABREAST, number % ABREAST);
        let aside = column as f64 - (ABREAST as f64 - 1.0) * 0.5;
        // Every other row stands between those before it.
        let shift = if row.is_multiple_of(2) { 0.2 } else { -0.2 };
        (
            FIRST_BACK_M + row as f64 * ROWS_M,
            (aside + shift) * BESIDE_M,
        )
    }

    fn clear(self, physics: &mut dyn PhysicsPort, world: &mut World) {
        let runners = self.runners.into_iter().map(|runner| runner.figure);
        for figure in runners.chain(self.still) {
            world.despawn(figure.entity);
        }
        for thing in self.things {
            world.despawn(thing);
        }
        if let Some(body) = self.solid {
            let _ = physics.remove_body(body);
        }
    }

    fn waiting(&self) -> usize {
        let waits = |runner: &&Runner| runner.doing == Doing::Waits;
        self.runners.iter().filter(waits).count()
    }

    /// Sends those who wait off with a group, 0 for the first.
    fn set_out(&mut self, wave: u32, rules: &RunRules) {
        let waiting = self
            .runners
            .iter_mut()
            .filter(|runner| runner.doing == Doing::Waits);
        for (number, runner) in waiting.enumerate() {
            runner.doing = Doing::SetsOut {
                in_s: number as f64 * SETS_OUT_EVERY_S,
                m_s: rules.wave_pace_m_s(runner.who, wave),
            };
        }
    }
}

impl PlayServer {
    /// One tick of what goes on round the arches of races.
    pub(super) fn step_fun_runs(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.fun_runs.ticks += 1;
        if self.fun_runs.ticks % LOOK_EVERY_TICKS == 1 {
            self.look_at_arches(context);
        }
        if self.fun_runs.sites.is_empty() {
            return;
        }
        let world = &mut *context.world;
        let ground = &self.ground;
        for site in self.fun_runs.sites.values_mut() {
            let at_arch = &site.at_arch;
            site.runners.retain_mut(|runner| {
                match &mut runner.doing {
                    Doing::Waits => {
                        runner.along_m = (runner.along_m + WALKS_M_S * dt).min(-runner.back_m);
                    }
                    Doing::SetsOut { in_s, m_s } => {
                        *in_s -= dt;
                        if *in_s <= 0.0 {
                            runner.along_m += *m_s * dt;
                        }
                    }
                }
                let Some((place, heading_rad)) = at_arch.place(runner.along_m, runner.right_m)
                else {
                    world.despawn(runner.figure.entity);
                    return false;
                };
                runner.figure.goes(place, heading_rad, ground, world);
                true
            });
        }
        let sites = || self.fun_runs.sites.values();
        let waiting = sites().map(Site::waiting).sum();
        let all: usize = sites().map(|site| site.runners.len()).sum();
        let tables = sites().filter_map(|site| site.table).collect();
        let watch = &mut self.fun_runs.watch;
        (watch.waiting, watch.set_out) = (waiting, all - waiting);
        watch.tables = tables;
        context.world.insert_resource(watch.clone());
    }

    /// Puts out what belongs to the arches that stand, takes away what belongs to those that do
    /// not, and has groups come and set out.
    fn look_at_arches(&mut self, context: &mut ServerContext<'_>) {
        let arches = self.town.at_arches();
        let gone: Vec<u64> = self
            .fun_runs
            .sites
            .keys()
            .filter(|race| !arches.iter().any(|arch| arch.race == **race))
            .copied()
            .collect();
        for race in gone {
            if let Some(site) = self.fun_runs.sites.remove(&race) {
                site.clear(context.ports.physics.as_mut(), context.world);
            }
        }
        let Some(morning) = self.town.race_morning() else {
            return;
        };
        let (rules, players) = (self.town.run_rules(), self.watchers());
        let person = self.person_size();
        let wanted = waiting_by(&morning, &rules);
        for arch in arches {
            let race = arch.race;
            let is_new = !self.fun_runs.sites.contains_key(&race);
            if is_new {
                let site = self.site_at(arch, &morning, context);
                self.fun_runs.sites.insert(race, site);
            }
            let Some(site) = self.fun_runs.sites.get_mut(&race) else {
                continue;
            };
            if morning.waves_gone > site.waves_gone {
                site.set_out(morning.waves_gone - 1, &rules);
                site.waves_gone = morning.waves_gone;
                let arch = site.at_arch.at.to_ecef();
                self.noise.make(NoiseKind::AirHorn, arch, 0.0);
                self.noise.make(NoiseKind::Cheer, arch, 0.0);
                self.fun_runs.watch.waves += 1;
                let what = format!("group {} of a race sets out", morning.waves_gone);
                Self::log_occasion(&what, site.at_arch.at, context);
            }
            let waiting = site.waiting();
            // Whoever finds them there finds all of them; then they come one after another.
            let more = wanted.saturating_sub(waiting);
            for _ in 0..if is_new { more } else { more.min(1) } {
                let (back_m, right_m) = Site::spot(site.waiting());
                let from_m = if is_new { back_m } else { COMES_FROM_M };
                let Some((at, heading_rad)) = site.at_arch.place(-from_m, right_m) else {
                    break;
                };
                if !is_new && nearest_m(&players, at.to_ecef()) < UNSEEN_M {
                    break;
                }
                site.came += 1;
                let who = SeededRng::new(race ^ THERE_SALT).fork(site.came).next_u64();
                let look = (StandIn::Person, person, SHIRT);
                let mut figure = Figure::new(context.world, look, (at, heading_rad));
                figure.goes(at, heading_rad, &self.ground, context.world);
                site.runners.push(Runner {
                    figure,
                    who,
                    back_m,
                    right_m,
                    along_m: -from_m,
                    doing: Doing::Waits,
                });
            }
        }
    }

    /// Whether something can stand at a place beside a path, and how high the ground is there, in
    /// metres.
    fn beside_path(&self, at: Geodetic) -> Option<Geodetic> {
        let height_m = self
            .ground
            .surface_m(at.latitude_rad, at.longitude_rad, at.height_m)?;
        let there = Geodetic { height_m, ..at };
        let is_free = (height_m - at.height_m).abs() < TABLE_LEVEL_M
            && self.is_clear_of_buildings(there, TABLE_CLEAR_M)
            && !self.town.is_driven(there)
            && !is_by_tree(&self.ground, there, TABLE_CLEAR_M);
        is_free.then_some(there)
    }

    /// Puts out the table and those who stand about.
    fn site_at(
        &self,
        at_arch: AtArch,
        morning: &RaceMorning,
        context: &mut ServerContext<'_>,
    ) -> Site {
        let mut rng = SeededRng::new(at_arch.race ^ THERE_SALT);
        let person = self.person_size();
        let (at, faces_rad) = (at_arch.at, at_arch.faces_rad);
        // On either side of the path, looking over it.
        let by_path = |ahead_m: f64, right_m: f64| {
            let (place, leads_rad) = at_arch.place(ahead_m, right_m)?;
            let place = self.beside_path(place)?;
            Some((place, leads_rad - right_m.signum() * PI * 0.5))
        };
        let table = TABLE_AHEAD_M
            .iter()
            .flat_map(|ahead_m| [(*ahead_m, TABLE_ASIDE_M), (*ahead_m, -TABLE_ASIDE_M)])
            .find_map(|(ahead_m, right_m)| by_path(ahead_m, right_m));
        let mut site = Site {
            runners: Vec::new(),
            still: Vec::new(),
            things: Vec::new(),
            table: table.map(|(place, _)| place),
            solid: None,
            waves_gone: morning.waves_gone,
            came: 0,
            at_arch,
        };
        let world = &mut *context.world;
        if let Some((place, looks_rad)) = table {
            let mut put = |prop: Prop, aside_m: f64, foot_m: f64, color| {
                let size = prop.size_m();
                let mut there = from_there(place, looks_rad, (aside_m, 0.0));
                there.height_m = place.height_m + foot_m + f64::from(size.y) * 0.5;
                let look = Appearance::Primitive {
                    shape: PrimitiveShape::Prop(prop),
                    size,
                    color,
                };
                let transform = Self::person_transform(there, looks_rad);
                site.things.push(spawn_replicated(world, transform, look).0);
            };
            let top = Prop::StallTable.size_m();
            put(Prop::StallTable, 0.0, 0.0, TABLE_COLOR);
            for (aside_m, prop) in ON_TABLE {
                let color = match prop {
                    Prop::Bananas => FRUIT_COLOR,
                    _ => WATER_COLOR,
                };
                put(prop, aside_m, f64::from(top.y), color);
            }
            let solid = [(Vec3::new(0.0, top.y * 0.5, 0.0), top)];
            let physics = context.ports.physics.as_mut();
            site.solid = solid_of(physics, place, looks_rad, &solid);
            for aside_m in [-0.6, 0.55] {
                let behind = from_there(place, looks_rad, (aside_m, -0.75));
                let look = (StandIn::Person, person, HELPER_SHIRT);
                site.still
                    .push(Figure::new(world, look, (behind, looks_rad)));
            }
        }
        for _ in 0..WATCHING {
            let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
            let right_m = side * rng.range(WATCH_ASIDE_M.0, WATCH_ASIDE_M.1);
            let ahead_m = rng.range(WATCH_AHEAD_M.0, WATCH_AHEAD_M.1);
            let (is_loud, color) = (rng.chance(CHEERS), CLOTHES[rng.index(CLOTHES.len())]);
            let spot = site.at_arch.place(ahead_m, right_m);
            let spot = spot.and_then(|(place, leads_rad)| {
                Some((self.beside_path(place)?, leads_rad - side * PI * 0.5))
            });
            let Some((place, looks_rad)) = spot else {
                continue;
            };
            let is_apart = site
                .still
                .iter()
                .all(|other| other.place.to_ecef().distance(place.to_ecef()) > 0.8)
                && table.is_none_or(|(table, _)| {
                    table.to_ecef().distance(place.to_ecef()) > f64::from(person.y) + 0.4
                });
            if is_apart {
                let kind = if is_loud && morning.waves_gone > 0 {
                    StandIn::Dancing
                } else {
                    StandIn::Person
                };
                let look = (kind, person, color);
                site.still
                    .push(Figure::new(world, look, (place, looks_rad)));
            }
        }
        let what = format!(
            "a race keeps {} people at its arch, which faces {:.0} degrees,",
            site.still.len(),
            faces_rad.to_degrees()
        );
        Self::log_occasion(&what, at, context);
        site
    }

    /// Whether a player can take a cup of water at a table.
    fn is_at_cups(&self, player: &Player) -> bool {
        let by_arches = self.fun_runs.sites.values().filter_map(|site| site.table);
        let mut tables = by_arches.chain(self.street_race.tables());
        player.driving.is_none()
            && Self::has_hands_free(player)
            && tables.any(|table| is_in_reach(player, table, TABLE_REACH_M))
            && self.wants_drink(player)
    }

    /// What a player at a table with water is told.
    pub(super) fn cup_prompt(&self, player: &Player) -> Option<String> {
        self.is_at_cups(player)
            .then(|| "Press E to take a cup of water".to_owned())
    }

    /// The use control at a table with water. Returns whether the press was used up.
    pub(super) fn use_cup(&mut self, peer: PeerId) -> bool {
        let takes = (self.players.get(&peer)).is_some_and(|player| self.is_at_cups(player));
        if takes {
            self.drinks_up(peer);
            self.fun_runs.watch.cups += 1;
        }
        takes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::DVec3;

    #[test]
    fn they_come_while_it_is_early_and_nobody_waits_after_the_last() {
        let rules = RunRules::default();
        let by = |hour: f64| {
            let morning = rules.race_morning(20_079.0 * 24.0 + hour, 1.0);
            waiting_by(&morning.unwrap(), &rules)
        };
        assert_eq!(by(7.25), 0);
        assert!((1..18).contains(&by(7.5)));
        assert_eq!(by(7.95), 18);
        assert!(by(8.01) < 3, "the first have gone");
        assert_eq!(by(8.24), 18);
        assert_eq!(by(10.0), 0);
    }

    #[test]
    fn nobody_waits_on_the_feet_of_another() {
        for (one, other) in (0..18).flat_map(|one| (0..one).map(move |other| (one, other))) {
            let (a, b) = (Site::spot(one), Site::spot(other));
            assert!((a.0 - b.0).hypot(a.1 - b.1) > 0.9, "{one} and {other}");
        }
    }

    #[test]
    fn whoever_runs_goes_from_behind_the_arch_along_the_path() {
        let at = Geodetic::from_degrees(34.01, -118.5, 5.0);
        let at_arch = AtArch {
            race: 1,
            at,
            faces_rad: 1.0,
            course: vec![(0.0, 0.0), (0.0, 50.0), (30.0, 50.0)],
            before: vec![(0.0, 0.0), (0.0, -40.0)],
        };
        let away = |along_m: f64| {
            let (place, _) = at_arch.place(along_m, 0.0).unwrap();
            place.to_ecef().distance(at.to_ecef())
        };
        assert!((away(-10.0) - 10.0).abs() < 0.01 && (away(20.0) - 20.0).abs() < 0.01);
        let heading = |along_m: f64| at_arch.place(along_m, 0.0).unwrap().1;
        assert!((heading(-10.0) - 1.0).abs() < 1e-6 && (heading(20.0) - 1.0).abs() < 1e-6);
        assert!((heading(60.0) - 1.0 - PI * 0.5).abs() < 1e-6);
        assert!(at_arch.place(90.0, 0.0).is_none());
        let aside: DVec3 = at_arch.place(20.0, 2.0).unwrap().0.to_ecef();
        assert!((aside.distance(at.to_ecef()) - 404.0_f64.sqrt()).abs() < 0.02);
    }
}
