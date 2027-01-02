//! A storm surge.
//!
//! Asked for by a scenario's script or a tool, the sea rises over its
//! level, stands and falls back (`ow_ocean::Surge`). The sea's level is
//! the one thing changed: everything that asks how deep the water is
//! finds out for itself, so people on the sand are afloat and the surf
//! runs further up the beach. The townspeople run when it begins. The players are told, and
//! their clients draw the water over the land the sea has come over.
//!
//! A tsunami (`ow_ocean::Tsunami`) changes the sea's level in the same way, but
//! everyone is warned a while before, and the sea draws back before each wave.

use super::PlayServer;
use crate::ServerContext;
use crate::play::ground::GroundTiles;
use crate::sea::sea_map;
use ow_character::Mode;
use ow_geo::{Geodetic, LocalFrame, great_circle_distance_m};
use ow_math::DVec3;
use ow_ocean::{
    CurrentRules, Drift, RipRules, StreamRules, SurfRules, Surge, SurgeRules, TideNow, Tsunami,
    TsunamiRules,
};
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use ow_weather::{MOST_SPOUTS, Spout, SpoutRules};

/// How long a player is told about a surge, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// How long a rip current has to have let go of a swimmer for them to be told, in seconds,
/// and how much of it there is at a place that counts as beside it.
const OUT_OF_IT_S: f64 = 1.5;
const BESIDE_IT: f64 = 0.2;
/// How long the townspeople run when the sea begins to rise, in seconds.
const RUN_SECONDS: f64 = 30.0;
/// The sirens along the coast wail this often when the sea comes up, each time anew after so
/// many seconds, which is a little before the sound of one wail ends, and are heard at the
/// lifeguards' stations.
const WAILS: u32 = 8;
const WAILS_EVERY_S: f64 = 6.0;
/// How high over those who hear it a siren is, in metres.
const SIREN_UP_M: f64 = 8.0;

/// A request for a storm surge, put in the server's world as a resource
/// by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flood {
    /// How far the sea is asked to rise over its level, in metres.
    pub metres: f64,
}

/// A request for a tsunami, put in the server's world as a resource by a tool or a
/// check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TsunamiWave {
    /// How high the first wave is asked to come over the sea's level, in metres.
    pub metres: f64,
}

/// What storm surges have done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SurgeWatch {
    /// How many surges there have been.
    pub surges: u32,
    /// How far the sea stands over its level now, in metres.
    pub rise_m: f64,
    /// How many tsunamis people have been warned of.
    pub tsunamis: u32,
    /// How high the surge under way, or the last one, rises, in metres.
    pub peak_m: f64,
    /// How many townspeople ran when the last surge began.
    pub people_ran: u32,
}

/// Why the sea leaves its level.
#[derive(Clone, Copy)]
enum Moved {
    Surge(Surge),
    Tsunami(Tsunami),
}

/// The storm surges and tsunamis of a session.
pub(super) struct Surges {
    pub(super) rules: SurgeRules,
    pub(super) tsunami_rules: TsunamiRules,
    now: Option<Moved>,
    /// The tsunami asked for: when people are warned, in seconds of play, and how high
    /// it comes, in metres.
    tsunami_due: Option<(f64, f64)>,
    /// How the water runs because of it.
    pub(super) inflow: Inflow,
    /// Whether people have run from the first wave.
    has_begun: bool,
    /// The height a script has asked for, taken on the next tick.
    asked: Option<f64>,
    /// The sea's own level, to which it goes back, in metres.
    level_m: f64,
    /// How often the sirens of the coast still wail, and when they do next, in seconds of play.
    wails: (u32, f64),
    watch: SurgeWatch,
}

impl Surges {
    pub(super) fn new(
        rules: SurgeRules,
        tsunami_rules: TsunamiRules,
        current_rules: CurrentRules,
        (rips, stream): (RipRules, StreamRules),
        surf: SurfRules,
    ) -> Self {
        Self {
            rules,
            tsunami_rules,
            inflow: Inflow {
                rules: current_rules,
                rises_m_s: 0.0,
                rips,
                stream,
                tide: TideNow::default(),
                surf,
                waves_m: 0.0,
                seconds: 0.0,
                spouts: [None; MOST_SPOUTS],
                spout_rules: SpoutRules::default(),
            },
            now: None,
            tsunami_due: None,
            has_begun: false,
            asked: None,
            level_m: 0.0,
            wails: (0, 0.0),
            watch: SurgeWatch::default(),
        }
    }

    /// Asks for a surge on the next tick. Returns false when one is
    /// under way or asked for already, or the rules allow none.
    pub(super) fn ask(&mut self, metres: f64) -> bool {
        if self.now.is_some()
            || self.asked.is_some()
            || Surge::new(metres, 0.0, &self.rules).is_none()
        {
            return false;
        }
        self.asked = Some(metres);
        true
    }

    /// Asks for people to be warned of a tsunami at a moment, in seconds of play.
    /// Returns false when the sea is off its level or about to be, or the rules allow
    /// none.
    pub(super) fn ask_tsunami(&mut self, metres: f64, at_s: f64) -> bool {
        if self.now.is_some()
            || self.asked.is_some()
            || self.tsunami_due.is_some()
            || Tsunami::new(metres, at_s, &self.tsunami_rules).is_none()
        {
            return false;
        }
        self.tsunami_due = Some((at_s, metres));
        true
    }

    /// How far the sea stands over its level now, in metres.
    pub(super) fn rise_m(&self) -> f64 {
        self.watch.rise_m
    }
}

/// How the water runs: with a sea that rises or falls, along the coast with the tide, and by
/// the shore because of the waves that break there.
#[derive(Debug, Clone, Copy)]
pub(super) struct Inflow {
    pub(super) rules: CurrentRules,
    /// How fast the sea rises, in metres per second: less than 0 while it falls.
    rises_m_s: f64,
    pub(super) rips: RipRules,
    pub(super) stream: StreamRules,
    /// How the tide is now.
    pub(super) tide: TideNow,
    /// Which way the breakers run, and with them how the shore lies.
    surf: SurfRules,
    /// How high the waves are, trough to crest, in metres.
    pub(super) waves_m: f64,
    /// The time, in seconds of play.
    pub(super) seconds: f64,
    /// The waterspouts there are, toward which the sea runs, and how hard they pull.
    pub(super) spouts: [Option<Spout>; MOST_SPOUTS],
    pub(super) spout_rules: SpoutRules,
}

/// How far each way the ground is looked at to tell where the land is, in
/// metres.
const LOOKS_M: f64 = 40.0;
/// Ground that climbs less than this lies level: water has no way to run
/// over it, in metres up for each metre along.
const LEVEL_BELOW: f64 = 0.002;
/// How far out to sea there has to be water for the waves of the sea and its currents to come to
/// a place, in metres: none do in a harbour.
const OPEN_FOR_M: [f64; 3] = [150.0, 400.0, 800.0];
/// Where the sea is shallower than this the current of the tide follows the shore, in metres.
const FOLLOWS_SHORE_M: f64 = 12.0;

impl Inflow {
    /// How the water at a place runs, in metres per second east and south, with
    /// the sea at `level_m`.
    pub(super) fn at(&self, place: Geodetic, ground: &GroundTiles, level_m: f64) -> DVec3 {
        let Some(depth_m) = sea_depth_m(place, ground, level_m) else {
            return DVec3::ZERO;
        };
        self.round_spouts_m_s(place) + self.along_shore_m_s(place, depth_m, ground, level_m)
    }

    /// How the water at a place runs because of the waterspouts about, in metres per second
    /// east and south.
    fn round_spouts_m_s(&self, place: Geodetic) -> DVec3 {
        let here = (place.latitude_rad, place.longitude_rad);
        let each = self.spouts.iter().flatten().map(|spout| {
            let (east, north) = spout.water_m_s(here, self.seconds, &self.spout_rules);
            DVec3::new(east, 0.0, -north)
        });
        each.fold(DVec3::ZERO, |sum, one| sum + one)
    }

    /// How strong the waterspout is whose middle a place lies in, 0 to 1, if it lies in one.
    pub(super) fn in_spout(&self, place: Geodetic) -> Option<f64> {
        let here = (place.latitude_rad, place.longitude_rad);
        let mut spouts = self.spouts.iter().flatten();
        spouts
            .find(|spout| spout.holds(here, self.seconds))
            .map(|spout| spout.share_at(self.seconds))
    }

    /// How the water at a place runs because of everything else.
    fn along_shore_m_s(
        &self,
        place: Geodetic,
        depth_m: f64,
        ground: &GroundTiles,
        level_m: f64,
    ) -> DVec3 {
        let (drift, floods_m_s) = if self.is_open(place, ground, level_m) {
            let floods_m_s = self.stream.floods_m_s(&self.tide, depth_m);
            (self.drift(place, depth_m), floods_m_s)
        } else {
            (Drift::default(), 0.0)
        };
        if self.rises_m_s == 0.0 && drift == Drift::default() && floods_m_s == 0.0 {
            return DVec3::ZERO;
        }
        let frame = LocalFrame::at(place);
        let height_m = |east_m: f64, south_m: f64| {
            let to = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, south_m)));
            ground.height_m(to.latitude_rad, to.longitude_rad)
        };
        let climb = |from: Option<f64>, to: Option<f64>| Some((to? - from?) / (2.0 * LOOKS_M));
        let (Some(east), Some(south)) = (
            climb(height_m(-LOOKS_M, 0.0), height_m(LOOKS_M, 0.0)),
            climb(height_m(0.0, -LOOKS_M), height_m(0.0, LOOKS_M)),
        ) else {
            return DVec3::ZERO;
        };
        let uphill = DVec3::new(east, 0.0, south);
        let climb = uphill.length();
        let ashore = (climb >= LEVEL_BELOW).then(|| uphill * (1.0 / climb));
        let stream = if floods_m_s == 0.0 {
            DVec3::ZERO
        } else {
            let (east, north) = self.stream.floods_toward();
            let along = DVec3::new(east, 0.0, -north) * floods_m_s;
            match ashore {
                // Water does not run into a beach.
                Some(ashore) => {
                    let near = (1.0 - depth_m / FOLLOWS_SHORE_M).clamp(0.0, 1.0);
                    along - ashore * (along.dot(ashore) * near)
                }
                None => along,
            }
        };
        let Some(ashore) = ashore else {
            return stream;
        };
        let runs_m_s = self.rules.inflow_m_s(self.rises_m_s, climb, depth_m);
        let right = DVec3::new(-ashore.z, 0.0, ashore.x);
        stream + ashore * (runs_m_s - drift.out_m_s) + right * drift.along_m_s
    }

    /// Whether the open sea lies before a place, with the sea at `level_m`: the way the waves
    /// come from there is water. What is not known counts as water.
    pub(super) fn is_open(&self, place: Geodetic, ground: &GroundTiles, level_m: f64) -> bool {
        let bed_m = |latitude_rad, longitude_rad| ground.height_m(latitude_rad, longitude_rad);
        lies_open(place, self.surf.toward(), level_m, &bed_m)
    }

    /// What the breaking waves make of the water at a place where the sea is `depth_m` metres
    /// deep.
    fn drift(&self, place: Geodetic, depth_m: f64) -> Drift {
        if self.waves_m <= 0.0 || self.rips.enabled < 0.5 {
            return Drift::default();
        }
        let (across_m, seconds) = (self.across_m(place), self.seconds);
        self.rips
            .drift(across_m, depth_m, self.waves_m, seconds, &self.tide)
    }

    /// How far along the shore a place is, as the rips count it, in metres.
    fn across_m(&self, place: Geodetic) -> f64 {
        let (east_m, north_m) = sea_map(place);
        self.surf.along_across_m(east_m, north_m).1
    }

    /// How much of the way out to sea of a rip a place lies in, 0 to 1, as strong as it is now
    /// against one that is told of.
    pub(super) fn holds_waves(&self, place: Geodetic) -> f64 {
        let strongest_m_s = self.rips.strongest_m_s(self.waves_m, &self.tide);
        let strong = (strongest_m_s / self.rips.tells_from_m_s.max(0.05)).min(1.0);
        self.rips.within(self.across_m(place)) * strong
    }

    /// How fast the breaking waves carry the water at a place out to sea, in metres per second,
    /// with the sea at `level_m`.
    pub(super) fn out_m_s(&self, place: Geodetic, ground: &GroundTiles, level_m: f64) -> f64 {
        if !self.is_open(place, ground, level_m) {
            return 0.0;
        }
        sea_depth_m(place, ground, level_m).map_or(0.0, |m| self.drift(place, m).out_m_s)
    }

    /// Whether a rip current carries a swimmer at a place out fast enough for them to be
    /// told, with the sea at `level_m`.
    pub(super) fn pulls_out(&self, place: Geodetic, ground: &GroundTiles, level_m: f64) -> bool {
        self.out_m_s(place, ground, level_m) >= self.rips.tells_from_m_s
    }
}

/// Whether there is water before a place as far as [`OPEN_FOR_M`], with the sea at `level_m`.
/// `toward` is the way the waves run, as shares of a metre east and north, and `bed_m` how high
/// the ground is at a latitude and longitude in radians, in metres, where that is known.
pub(crate) fn lies_open(
    place: Geodetic,
    (east, north): (f64, f64),
    level_m: f64,
    bed_m: &dyn Fn(f64, f64) -> Option<f64>,
) -> bool {
    let frame = LocalFrame::at(place);
    OPEN_FOR_M.iter().all(|far_m| {
        let out = DVec3::new(-east * far_m, 0.0, north * far_m);
        let to = Geodetic::from_ecef(frame.to_world(out));
        bed_m(to.latitude_rad, to.longitude_rad).is_none_or(|bed_m| bed_m < level_m)
    })
}

/// How deep the sea is at a place with its surface at `level_m`, in metres, if the ground is
/// known there and it is not in a pool or a pond.
fn sea_depth_m(place: Geodetic, ground: &GroundTiles, level_m: f64) -> Option<f64> {
    let (latitude_rad, longitude_rad) = (place.latitude_rad, place.longitude_rad);
    let floor_m = ground.height_m(latitude_rad, longitude_rad)?;
    let is_basin = ground.basin_at(latitude_rad, longitude_rad).is_some();
    (!is_basin).then_some(level_m - floor_m)
}

impl PlayServer {
    /// How the sea runs at a place, in metres per second east and south.
    pub(super) fn sea_runs_m_s(&self, place: Geodetic) -> DVec3 {
        let level_m = self.config.ocean.level_m();
        self.surges.inflow.at(place, &self.ground, level_m)
    }

    /// Whether waves come in from the open sea to a place: none do in a harbour.
    pub(super) fn has_surf_at(&self, place: Geodetic) -> bool {
        let level_m = self.config.ocean.level_m();
        self.surges.inflow.is_open(place, &self.ground, level_m)
    }

    /// How fast a rip current runs out to sea at a place, in metres per second.
    pub(super) fn rip_m_s(&self, place: Geodetic) -> f64 {
        let level_m = self.config.ocean.level_m();
        self.surges.inflow.out_m_s(place, &self.ground, level_m)
    }

    /// Whether a rip current at a place carries a swimmer out fast enough to be told of.
    pub(super) fn is_rip_at(&self, place: Geodetic) -> bool {
        self.rip_m_s(place) >= self.surges.inflow.rips.tells_from_m_s
    }

    /// Tells whoever a rip current had once it has let go of them, and how to get back from
    /// there.
    pub(super) fn step_rips(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let level_m = self.config.ocean.level_m();
        let peers: Vec<_> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(player) = self.players.get(&peer) else {
                continue;
            };
            let swims = player.character.mode == Mode::Swimming && player.riding.is_none();
            let pulled = if !swims {
                None
            } else if self.is_pulled_out(player) {
                let from = player.pulled.map_or(player.place, |(from, _)| from);
                Some((from, seconds))
            } else {
                player.pulled
            };
            let is_out = pulled.is_some_and(|(_, at_s)| seconds - at_s > OUT_OF_IT_S);
            if let Some((from, _)) = pulled
                && is_out
            {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a rip current let go of a player {:.0} m from where it took them",
                        great_circle_distance_m(from, player.place)
                    ),
                );
            }
            let words = is_out.then(|| {
                let inflow = &self.surges.inflow;
                // Beside it, or past its end with it still between them and the beach.
                if inflow.holds_waves(player.place) < BESIDE_IT {
                    return "You are out of the rip current. Swim in from here";
                }
                match sea_depth_m(player.place, &self.ground, level_m) {
                    Some(depth_m) if depth_m > inflow.rips.from_depth_m => {
                        "The rip current ends here. Swim along the shore before you swim in"
                    }
                    _ => "You are out of the rip current. Swim in from here",
                }
            });
            if let Some(player) = self.players.get_mut(&peer) {
                player.pulled = pulled.filter(|_| !is_out);
                if let Some(words) = words {
                    player.said = Some((words.to_owned(), seconds + TOLD_FOR_S));
                }
            }
        }
    }

    /// Shows every player some words until a moment, in seconds of play.
    pub(super) fn tell_everyone(&mut self, said: &str, until: f64) {
        for player in self.players.values_mut() {
            player.said = Some((said.to_owned(), until));
        }
    }

    /// One tick of the storm surge, if there is one or one is asked for.
    pub(super) fn step_surge(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let rules = self.surges.rules;
        let request = context
            .world
            .remove_resource::<Flood>()
            .map(|flood| flood.metres)
            .or(self.surges.asked.take());
        if let Some(metres) = request
            && self.surges.now.is_none()
            && !self.players.is_empty()
            && let Some(surge) = Surge::new(metres, seconds, &rules)
        {
            self.surges.level_m = self.config.ocean.mean_level_m;
            self.surges.now = Some(Moved::Surge(surge));
            self.surges.watch.surges += 1;
            self.surges.wails = (WAILS, seconds);
            self.surges.watch.peak_m = surge.peak_m;
            let (_, ran) = self.town.shaken(false, true, RUN_SECONDS, context.world);
            self.surges.watch.people_ran = ran as u32;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a storm surge began: the sea rises {:.1} m over {:.0} s, stands for {:.0} s \
                     and falls back over {:.0} s",
                    surge.peak_m, rules.rise_seconds, rules.hold_seconds, rules.fall_seconds
                ),
            );
            self.tell_everyone(
                "The sea is rising. Get to higher ground.",
                seconds + TOLD_FOR_S,
            );
        }
        self.warn_of_tsunami(seconds, context);
        self.sound_sirens(seconds);
        let Some(moved) = self.surges.now else {
            return;
        };
        let tsunami_rules = self.surges.tsunami_rules;
        let (over, rise, peak_m) = match moved {
            Moved::Surge(surge) => (
                surge.is_over(seconds, &rules),
                surge.rise_m(seconds, &rules),
                surge.peak_m,
            ),
            Moved::Tsunami(tsunami) => (
                tsunami.is_over(seconds, &tsunami_rules),
                tsunami.rise_m(seconds, &tsunami_rules),
                tsunami.peak_m,
            ),
        };
        let rise = if over { 0.0 } else { rise };
        if let Moved::Tsunami(tsunami) = moved
            && seconds >= tsunami.begins_s
            && !self.surges.has_begun
        {
            self.surges.has_begun = true;
            let (_, ran) = self.town.shaken(false, true, RUN_SECONDS, context.world);
            self.surges.watch.people_ran = ran as u32;
            self.tell_everyone(
                "The sea is drawing back. Waves are coming.",
                seconds + TOLD_FOR_S,
            );
        }
        self.config.ocean.mean_level_m = self.surges.level_m + rise;
        if over {
            self.surges.now = None;
            let what = match moved {
                Moved::Surge(_) => "storm surge",
                Moved::Tsunami(_) => "tsunami",
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("the {what} is over: the sea stood {peak_m:.1} m over its level"),
            );
            self.tell_everyone("The sea has gone back.", seconds + TOLD_FOR_S);
        }

        let dt = context.clock.scaled_step_seconds();
        self.surges.inflow.rises_m_s = if over || dt <= 0.0 {
            0.0
        } else {
            (rise - self.surges.watch.rise_m) / dt
        };
        self.surges.watch.rise_m = rise;
        context.world.insert_resource(self.surges.watch);
    }

    /// The sirens of the coast, each time anew while they wail: every player hears the one
    /// nearest to them.
    fn sound_sirens(&mut self, seconds: f64) {
        let (left, next_s) = self.surges.wails;
        if left == 0 || seconds < next_s {
            return;
        }
        self.surges.wails = (left - 1, seconds + WAILS_EVERY_S);
        for player in self.players.values() {
            let here = player.place;
            let posts = self.config.lifeguard_posts.iter().map(|post| {
                // The height of a post does not matter, and is not known.
                let height_m = here.height_m + SIREN_UP_M;
                Geodetic {
                    height_m,
                    ..post.place
                }
                .to_ecef()
            });
            let ear = here.to_ecef();
            let nearest = posts.min_by(|a, b| a.distance(ear).total_cmp(&b.distance(ear)));
            if let Some(post) = nearest {
                self.noise.make(NoiseKind::CoastSiren, post, 0.0);
            }
        }
    }

    /// Warns everyone of a tsunami that is asked for, once it is time.
    fn warn_of_tsunami(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        if let Some(TsunamiWave { metres }) = context.world.remove_resource::<TsunamiWave>() {
            self.surges.ask_tsunami(metres, seconds);
        }
        let rules = self.surges.tsunami_rules;
        let is_time = |(at_s, _): &(f64, f64)| *at_s <= seconds;
        if self.surges.now.is_some() || self.players.is_empty() {
            return;
        }
        let due = self.surges.tsunami_due.take_if(|due| is_time(due));
        let Some(tsunami) = due.and_then(|(_, metres)| Tsunami::new(metres, seconds, &rules))
        else {
            return;
        };
        self.surges.level_m = self.config.ocean.mean_level_m;
        self.surges.now = Some(Moved::Tsunami(tsunami));
        self.surges.has_begun = false;
        self.surges.watch.tsunamis += 1;
        self.surges.wails = (WAILS, seconds);
        self.surges.watch.peak_m = tsunami.peak_m;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a tsunami advisory: in {:.0} s the sea begins to rise, up to {:.1} m over \
                 its level",
                tsunami.begins_s - seconds,
                tsunami.peak_m
            ),
        );
        self.tell_everyone(
            "Tsunami advisory: leave the beach and the water, and get to higher ground.",
            seconds + TOLD_FOR_S * 2.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_come_to_an_open_beach_and_not_into_a_harbour() {
        // Waves run east, to a shore that lies north and south. A harbour south of the
        // beach has a mole 120 to 200 m out.
        let beach = Geodetic::from_degrees(34.01, -118.49, 0.0);
        let harbour = Geodetic::from_degrees(33.99, -118.49, 0.0);
        let bed_m = |latitude_rad: f64, longitude_rad: f64| {
            let out_m = (beach.longitude_rad - longitude_rad) * 5_290_000.0;
            let is_mole = latitude_rad < 34.0_f64.to_radians() && (120.0..200.0).contains(&out_m);
            Some(if is_mole || out_m < -5.0 { 3.0 } else { -4.0 })
        };
        assert!(lies_open(beach, (1.0, 0.0), 0.0, &bed_m));
        assert!(!lies_open(harbour, (1.0, 0.0), 0.0, &bed_m));
        // With the mole under water the sea comes in.
        assert!(lies_open(harbour, (1.0, 0.0), 3.5, &bed_m));
        assert!(lies_open(harbour, (1.0, 0.0), 0.0, &|_, _| None));
    }
}
