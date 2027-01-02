//! Earthquakes.
//!
//! An earthquake starts under the first player. The ground moves for a
//! time that grows with the magnitude; the players are told and their
//! view shakes. As it swells, people lose their footing or run, and
//! over its strongest seconds a share of the walls around give way,
//! masonry before timber, some small buildings fall whole and some large ones lose a wing. More of the windows of shops break, a little sooner.
//! Which walls is drawn from the session's
//! number, the buildings and the count of earthquakes so far, so the
//! same earthquake in the same world does the same damage. What comes
//! down is written in the damage book like any other damage, and so
//! outlives the tiles being unloaded and the game being saved.
//!
//! Smaller shocks follow in the minutes after it, each an earthquake of its
//! own. Another earthquake that is asked for ends the ones still to come.

use super::PlayServer;
use super::breach::{BuildingKey, wall_of};
use super::collapse::falls_whole;
use super::damage::{Glass, PaneKey};
use crate::ServerContext;
use ow_built::{GeoPoint, WALL_SECTIONS, is_large, wall_section_near};
use ow_destruction::{Material, Quake, aftershocks, share_failing};
use ow_math::{DVec3, SeededRng};
use ow_port_telemetry::Severity;
use std::collections::{BTreeMap, BTreeSet};

/// Walls this near a player come down as rubble; farther off they are
/// only written in the book, in metres.
const RUBBLE_WITHIN_M: f64 = 120.0;
/// The most wall sections one earthquake brings down as rubble.
const MOST_RUBBLE_SECTIONS: u32 = 10;
/// The share of the shaking's time, from its start, in which walls
/// begin to give way, and the share by which they have all gone.
const WALLS_GO_BETWEEN: (f64, f64) = (0.15, 0.7);
/// The same for the windows of shops.
const WINDOWS_GO_BETWEEN: (f64, f64) = (0.08, 0.5);
/// The most windows one earthquake is seen and heard to break.
const MOST_SEEN_WINDOWS: u32 = 12;
/// How loud a window is that breaks by itself, as the energy of an impact
/// in joules.
const WINDOW_J: f64 = 60.0;
/// The share of the shaking's time at which people lose their footing.
const PEOPLE_FALL_AT: f64 = 0.2;
/// The same at which a water main bursts.
const MAINS_GO_AT: f64 = 0.6;
/// How long people run for after an earthquake, in seconds.
const RUN_SECONDS: f64 = 20.0;
/// How long a player is told about an earthquake, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// The chance that a building losing one section loses a second.
const SECOND_SECTION_CHANCE: f64 = 0.3;
/// The chance that what a shop loses is the wall about one of its windows, which has
/// the least to hold it up.
const FRONT_GOES_CHANCE: f64 = 0.7;
/// The share of the shaking's time in which buildings fall whole.
const BUILDINGS_FALL_BETWEEN: (f64, f64) = (0.3, 0.85);
/// Mixed into the seed of which buildings do.
const FALL_SALT: u64 = 0x6661_6c6c;
/// Mixed into the seed of which walls give way.
const QUAKE_SALT: u64 = 0x0071_7561_6b65;
/// Mixed into the seed of the aftershocks.
const AFTER_SALT: u64 = 0x6166_7465;
/// Mixed into the seed of which windows break.
const GLASS_SALT: u64 = 0x676c_6173;

/// A request for an earthquake, put in the server's world as a
/// resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shake {
    /// The magnitude asked for.
    pub magnitude: f64,
}

/// What earthquakes have done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct QuakeWatch {
    /// How many earthquakes there have been, aftershocks left out.
    pub quakes: u32,
    /// How many aftershocks there have been.
    pub aftershocks: u32,
    /// How many aftershocks are still to come.
    pub to_come: u32,
    /// How fast the ground is moving now, in metres per second.
    pub shaking_m_s: f64,
    /// The fastest the ground moved in the last earthquake, in metres
    /// per second.
    pub peak_m_s: f64,
    /// How long the last earthquake's strong shaking lasts, in seconds.
    pub seconds: f64,
    /// How many wall sections earthquakes have brought down.
    pub sections_lost: u32,
    /// How many small buildings the last earthquake is strong enough to bring down whole, and
    /// large ones to bring a wing down of.
    pub buildings_to_fall: u32,
    /// How many shop windows earthquakes have broken.
    pub windows_broken: u32,
    /// How many buildings lost a section to the last earthquake.
    pub buildings_damaged: u32,
    /// How many buildings stood in reach of the last earthquake.
    pub buildings_shaken: u32,
    /// How many people lost their footing in the last earthquake.
    pub people_fell: u32,
    /// How many people ran from the last earthquake.
    pub people_ran: u32,
    /// How many players lost their footing in the last earthquake.
    pub players_fell: u32,
}

/// An earthquake in progress.
struct Shaking {
    quake: Quake,
    /// The second of play it began.
    began_s: f64,
    /// The fastest the ground moves where the players are, in metres
    /// per second.
    peak_m_s: f64,
    /// The wall sections that will give way, each with the seconds
    /// after the start at which it does, soonest last.
    due: Vec<(f64, BuildingKey, u32)>,
    /// The buildings that will fall whole, or lose a wing if they are large, in the same way.
    falls_due: Vec<(f64, BuildingKey)>,
    /// The shop windows that will break and where they are, in Earth-centred
    /// metres, in the same way.
    glass_due: Vec<(f64, PaneKey, DVec3)>,
    /// How many windows were seen to break.
    windows_seen: u32,
    /// Whether people have been thrown off their feet yet.
    people_done: bool,
    /// How many sections have come down as rubble.
    rubble: u32,
    /// The buildings that have lost a section to it.
    damaged: BTreeSet<BuildingKey>,
}

/// The earthquakes of a session.
#[derive(Default)]
pub(super) struct Quakes {
    pub(super) rules: ow_destruction::QuakeRules,
    now: Option<Shaking>,
    /// The magnitude a script has asked for, taken on the next tick.
    asked: Option<f64>,
    /// The aftershocks to come: the second of play each begins and its
    /// magnitude, soonest last.
    to_come: Vec<(f64, f64)>,
    watch: QuakeWatch,
}

impl Quakes {
    pub(super) fn new(rules: ow_destruction::QuakeRules) -> Self {
        Self {
            rules,
            now: None,
            asked: None,
            to_come: Vec::new(),
            watch: QuakeWatch::default(),
        }
    }

    /// Asks for an earthquake on the next tick. Returns false when one
    /// is going on or asked for already, or the rules allow none.
    pub(super) fn ask(&mut self, magnitude: f64) -> bool {
        if self.now.is_some()
            || self.asked.is_some()
            || Quake::new(magnitude, &self.rules).is_none()
        {
            return false;
        }
        self.asked = Some(magnitude);
        true
    }

    /// How fast the ground is moving now, in metres per second.
    pub(super) fn shaking_m_s(&self) -> f64 {
        self.watch.shaking_m_s
    }
}

/// A place in Earth-centred metres as the map has it.
pub(super) fn on_map(at: DVec3) -> GeoPoint {
    let place = ow_geo::Geodetic::from_ecef(at);
    GeoPoint {
        longitude_deg: place.longitude_rad.to_degrees(),
        latitude_deg: place.latitude_rad.to_degrees(),
    }
}

impl PlayServer {
    /// Starts an earthquake of `magnitude` under the first player.
    /// Returns false when one is already going on, when the rules switch
    /// earthquakes off, or when nobody is playing.
    pub fn start_quake(&mut self, magnitude: f64, context: &mut ServerContext<'_>) -> bool {
        self.shake(magnitude, false, context)
    }

    /// Starts an earthquake, or an aftershock of the last one.
    fn shake(&mut self, magnitude: f64, is_after: bool, context: &mut ServerContext<'_>) -> bool {
        if self.quakes.now.is_some() {
            return false;
        }
        let rules = self.quakes.rules;
        let Some(quake) = Quake::new(magnitude, &rules) else {
            return false;
        };
        if self.players.is_empty() {
            return false;
        }
        // It starts straight below, so the whole of what is loaded is
        // as good as the same distance from it.
        let peak_m_s = quake.peak_m_s(0.0);
        let number = self.quakes.watch.quakes + self.quakes.watch.aftershocks;
        let rng = SeededRng::new(self.config.weather_seed ^ QUAKE_SALT).fork(u64::from(number));
        let mut due = Vec::new();
        let mut falls_due = Vec::new();
        let structure = *self.collapses.rules();
        let (mut shaken, mut damaged) = (0_u32, BTreeSet::new());
        // The wide openings of shops, by building: the wall about them is the weakest.
        let mut fronts: BTreeMap<BuildingKey, Vec<DVec3>> = BTreeMap::new();
        for (tile, worked) in self.ground.built_worked() {
            for window in &worked.windows {
                let of_it = fronts.entry((tile.id, window.building)).or_default();
                of_it.push(window.middle);
            }
        }
        for tile in self.ground.built_tiles() {
            for (index, building) in tile.buildings.iter().enumerate() {
                shaken += 1;
                let half_m_s = match wall_of(building).0 {
                    Material::Wood => rules.timber_half_m_s,
                    _ => rules.masonry_half_m_s,
                };
                let each = share_failing(peak_m_s, half_m_s, rules.spread);
                let any = 1.0 - (1.0 - each).powi(WALL_SECTIONS as i32);
                let mut rng = rng
                    .fork(u64::from(tile.id.x) << 32 | u64::from(tile.id.y))
                    .fork(index as u64);
                let is_small = falls_whole(building, &structure);
                if is_small || is_large(building) && structure.lets_wings_fall() {
                    let half_m_s = if is_small {
                        structure.falls_at_m_s(wall_of(building).0)
                    } else {
                        structure.quake_frame_m_s
                    };
                    let mut rng = rng.fork(FALL_SALT);
                    if rng.chance(share_failing(peak_m_s, half_m_s, rules.spread)) {
                        let (from, to) = BUILDINGS_FALL_BETWEEN;
                        let after_s = quake.seconds * rng.range(from, to);
                        falls_due.push((after_s, (tile.id, index as u32)));
                    }
                }
                if !rng.chance(any) {
                    continue;
                }
                let key = (tile.id, index as u32);
                damaged.insert(key);
                let sections = 1 + u32::from(rng.chance(SECOND_SECTION_CHANCE));
                for _ in 0..sections {
                    let anywhere = rng.index(WALL_SECTIONS as usize) as u32;
                    let section = fronts
                        .get(&key)
                        .filter(|_| rng.chance(FRONT_GOES_CHANCE))
                        .and_then(|openings| openings.get(rng.index(openings.len())))
                        .and_then(|middle| wall_section_near(building, on_map(*middle)))
                        .map_or(anywhere, |(section, _)| section);
                    let after_s = quake.seconds * rng.range(WALLS_GO_BETWEEN.0, WALLS_GO_BETWEEN.1);
                    due.push((after_s, key, section));
                }
            }
        }
        due.sort_by(|a, b| b.0.total_cmp(&a.0));
        falls_due.sort_by(|a, b| b.0.total_cmp(&a.0));
        let glass_due = self.windows_to_break(&quake, peak_m_s, &rng);
        let now = context.clock.simulated_seconds();
        self.note_quake(now);
        for player in self.players.values_mut() {
            let words = if is_after {
                "An aftershock!"
            } else {
                "An earthquake!"
            };
            player.said = Some((words.to_owned(), now + TOLD_FOR_S));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "{} of magnitude {:.1} began {:.0} km below the players: the ground \
                 moves at up to {peak_m_s:.2} m/s for {:.0} s; {shaken} buildings \
                 are in reach, {} will lose part of a wall, {} may fall and {} shop windows will break",
                if is_after {
                    "an aftershock"
                } else {
                    "an earthquake"
                },
                quake.magnitude,
                quake.depth_km,
                quake.seconds,
                damaged.len(),
                falls_due.len(),
                glass_due.len()
            ),
        );
        if !is_after {
            let mut to_come = aftershocks(&quake, &rules, &mut rng.fork(AFTER_SALT));
            for (at_s, _) in &mut to_come {
                *at_s += now;
            }
            to_come.reverse();
            self.quakes.to_come = to_come;
        }
        if peak_m_s >= self.water_mains.rules.quake_m_s {
            self.water_mains.ask(now + quake.seconds * MAINS_GO_AT);
        }
        if peak_m_s >= self.gas.rules.quake_m_s {
            self.gas.ask(now + quake.seconds * MAINS_GO_AT);
        }
        self.supplies.shaken(peak_m_s, &self.signal_rules);
        self.quake_supply(peak_m_s, context);
        self.shake_bridges(&quake, peak_m_s, now, number);
        let tsunami = self.surges.tsunami_rules;
        if !is_after && quake.magnitude >= tsunami.after_magnitude {
            self.surges
                .ask_tsunami(tsunami.after_quake_m, now + quake.seconds);
        }
        let watch = &mut self.quakes.watch;
        if is_after {
            watch.aftershocks += 1;
        } else {
            watch.quakes += 1;
        }
        watch.to_come = self.quakes.to_come.len() as u32;
        watch.peak_m_s = peak_m_s;
        watch.seconds = quake.seconds;
        watch.buildings_shaken = shaken;
        watch.buildings_damaged = 0;
        watch.buildings_to_fall = falls_due.len() as u32;
        watch.people_fell = 0;
        watch.people_ran = 0;
        watch.players_fell = 0;
        self.quakes.now = Some(Shaking {
            quake,
            began_s: now,
            peak_m_s,
            due,
            falls_due,
            glass_due,
            windows_seen: 0,
            people_done: false,
            rubble: 0,
            damaged: BTreeSet::new(),
        });
        true
    }

    /// Which shop windows break when the ground moves at up to `peak_m_s` in
    /// `quake`, each with the seconds after the start, soonest last.
    fn windows_to_break(
        &self,
        quake: &Quake,
        peak_m_s: f64,
        rng: &SeededRng,
    ) -> Vec<(f64, PaneKey, DVec3)> {
        let rules = &self.quakes.rules;
        let share = share_failing(peak_m_s, rules.glass_half_m_s, rules.spread);
        let mut due = Vec::new();
        for (tile, worked) in self.ground.built_worked() {
            let rng = rng
                .fork(GLASS_SALT)
                .fork(u64::from(tile.id.x) << 32 | u64::from(tile.id.y));
            for window in &worked.windows {
                let mut rng =
                    rng.fork(u64::from(window.building) << 32 | u64::from(window.section));
                if !rng.chance(share) {
                    continue;
                }
                let after_s = quake.seconds * rng.range(WINDOWS_GO_BETWEEN.0, WINDOWS_GO_BETWEEN.1);
                let pane = PaneKey {
                    tile: tile.id,
                    building: window.building,
                    glass: Glass::Shop(window.section),
                };
                due.push((after_s, pane, window.middle));
            }
        }
        due.sort_by(|a, b| b.0.total_cmp(&a.0));
        due
    }

    /// Breaks the windows whose time has come `after_s` seconds after the
    /// start, near `players` with glass coming down.
    fn windows_go(
        &mut self,
        shaking: &mut Shaking,
        after_s: f64,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) {
        let mut broke = false;
        while shaking
            .glass_due
            .last()
            .is_some_and(|(at, _, _)| *at <= after_s)
        {
            let Some((_, pane, at)) = shaking.glass_due.pop() else {
                break;
            };
            let near = players
                .iter()
                .any(|player| player.distance(at) <= RUBBLE_WITHIN_M);
            let seen = near && shaking.windows_seen < MOST_SEEN_WINDOWS;
            if self.break_window(pane, at, WINDOW_J, seen, context) {
                broke = true;
                shaking.windows_seen += u32::from(seen);
                self.quakes.watch.windows_broken += 1;
            }
        }
        if broke {
            self.let_through_broken_windows();
        }
    }

    /// One tick of the earthquake, if there is one.
    pub(super) fn step_quake(&mut self, context: &mut ServerContext<'_>) {
        if let Some(request) = context.world.remove_resource::<Shake>() {
            self.start_quake(request.magnitude, context);
        }
        if let Some(magnitude) = self.quakes.asked.take() {
            self.start_quake(magnitude, context);
        }
        let now = context.clock.simulated_seconds();
        if self.quakes.now.is_none()
            && let Some((_, magnitude)) = self.quakes.to_come.pop_if(|(at_s, _)| *at_s <= now)
        {
            self.shake(magnitude, true, context);
        }
        let Some(mut shaking) = self.quakes.now.take() else {
            return;
        };
        let rules = self.quakes.rules;
        let after_s = now - shaking.began_s;
        self.quakes.watch.shaking_m_s = shaking.peak_m_s * shaking.quake.strength(after_s);

        // People lose their footing, or run.
        if !shaking.people_done && after_s >= shaking.quake.seconds * PEOPLE_FALL_AT {
            shaking.people_done = true;
            let throws = shaking.peak_m_s >= rules.throws_people_m_s;
            let frightens = shaking.peak_m_s >= rules.frightens_m_s;
            let (fell, ran) = self
                .town
                .shaken(throws, frightens, RUN_SECONDS, context.world);
            let conflict = self.town.conflict;
            let mut players_fell = 0;
            if throws {
                for player in self.players.values_mut() {
                    let on_foot =
                        player.driving.is_none() && player.riding.is_none() && player.air.is_none();
                    if on_foot && player.composure.fall(&conflict) {
                        players_fell += 1;
                        player.fall = Some(super::town::stumble(
                            &ow_geo::LocalFrame::at(player.place),
                            player.character.facing_rad,
                            players_fell.into(),
                        ));
                    }
                }
            }
            let watch = &mut self.quakes.watch;
            watch.people_fell = fell as u32;
            watch.people_ran = ran as u32;
            watch.players_fell = players_fell;
            self.shake_rooms(shaking.peak_m_s, context);
        }

        // Walls whose time has come.
        let players: Vec<_> = self.players.values().map(|p| p.place.to_ecef()).collect();
        self.windows_go(&mut shaking, after_s, &players, context);
        while shaking.due.last().is_some_and(|(at, _, _)| *at <= after_s) {
            let Some((_, key, section)) = shaking.due.pop() else {
                break;
            };
            let Some(building) = self
                .ground
                .built_tile(key.0)
                .and_then(|tile| tile.buildings.get(key.1 as usize))
                .cloned()
            else {
                // Its tile has gone: nothing to bring down this time.
                continue;
            };
            let near = ow_built::breach_of(&building, section).is_some_and(|hole| {
                let at = ow_geo::Geodetic::from_degrees(
                    hole.point.latitude_deg,
                    hole.point.longitude_deg,
                    f64::from(hole.base_m),
                )
                .to_ecef();
                players
                    .iter()
                    .any(|player| player.distance(at) <= RUBBLE_WITHIN_M)
            });
            let rubble = near && shaking.rubble < MOST_RUBBLE_SECTIONS;
            if self.bring_down(context, key, &building, section, rubble) {
                shaking.rubble += u32::from(rubble);
                self.quakes.watch.sections_lost += 1;
                shaking.damaged.insert(key);
            }
        }
        while let Some((_, key)) = shaking.falls_due.pop_if(|(at_s, _)| *at_s <= after_s) {
            if let Some(building) = self.building(key).cloned() {
                // Too many may fall for a line in the log each.
                let _ = if falls_whole(&building, self.collapses.rules()) {
                    self.fall(key, &building, context)
                } else {
                    let seed = u64::from(key.0.x) << 32 | u64::from(key.0.y);
                    let mut rng = SeededRng::new(seed ^ FALL_SALT).fork(u64::from(key.1));
                    self.fall_of_one(key, &building, &mut rng, context)
                };
            }
        }
        self.quakes.watch.buildings_damaged = shaking.damaged.len() as u32;

        if after_s < shaking.quake.seconds {
            self.quakes.now = Some(shaking);
        } else {
            let watch = &mut self.quakes.watch;
            watch.shaking_m_s = 0.0;
            for player in self.players.values_mut() {
                player.said = Some(("The shaking has stopped.".to_owned(), now + TOLD_FOR_S));
            }
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "the earthquake is over: {} wall sections have come down in this session \
                     and {} whole buildings and {} wings of large ones, {} people lost their \
                     footing and {} ran; {} shop windows are broken",
                    watch.sections_lost,
                    self.collapses.fallen(),
                    self.collapses.wings_fallen(),
                    watch.people_fell,
                    watch.people_ran,
                    watch.windows_broken
                ),
            );
        }
        context.world.insert_resource(self.quakes.watch);
    }
}
