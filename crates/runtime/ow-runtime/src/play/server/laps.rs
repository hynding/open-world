//! People who run laps on the running tracks of the map, and the clock of a player who runs
//! there.
//!
//! The runners go round by the time everybody shares, so nothing about them is kept but who
//! there is. They stop for nobody. A player who crosses the finishing line on foot has their
//! laps timed, with nothing to press.

use super::volley::{HOURS, RAINED_OFF_MM_H, dressed};
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_built::running_tracks;
use ow_character::Mode;
use ow_entity::Entity;
use ow_games::{LapClock, LapNews, LapRules, Runner};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DQuat, DVec3, SeededRng, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use std::collections::{BTreeMap, BTreeSet};

/// People run on a track when a player is this near its middle, in metres, and go when the last
/// player has gone half as far again.
const OUT_WITHIN_M: f64 = 260.0;
/// The most tracks people run on at once near one another.
const MOST_TRACKS: usize = 2;
/// How long what is said of a lap is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// How far over or under the ground of a track somebody may be and still be on it, in metres.
const ON_IT_M: f64 = 4.0;
/// A runner looks so far ahead, in metres.
const AHEAD_M: f64 = 1.5;
/// How long the same people run, in hours.
const RUN_FOR_H: f64 = 2.0;
/// Mixed into the session's seed so that who runs differs from other chance.
const LAPS_SALT: u64 = 0x1A95_0077_52C3_9E11;
const SHIRTS: [[f32; 4]; 6] = [
    [0.8, 0.82, 0.05, 1.0],
    [0.75, 0.75, 0.73, 1.0],
    [0.02, 0.02, 0.025, 1.0],
    [0.65, 0.08, 0.25, 1.0],
    [0.03, 0.22, 0.5, 1.0],
    [0.1, 0.35, 0.3, 1.0],
];

/// How the running on the map's tracks has gone, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LapWatch {
    /// How many tracks have people on them now, and how many people.
    pub running: (usize, usize),
    /// How many laps players have finished, and how long the last one took, in seconds.
    pub laps: (u32, f64),
}

/// A track that goes all the way round.
struct Oval {
    /// The middle of its field, at the height of the ellipsoid.
    middle: Geodetic,
    frame: LocalFrame,
    /// Its inner and outer edge in metres east and north of the middle, and how far round each
    /// pair is along the inner lane, in metres.
    edges: Vec<(Plan, Plan, f64)>,
    /// The length of a lap in the inner lane, and how wide it is at its narrowest, in metres.
    lap_m: f64,
    wide_m: f64,
}

type Plan = (f64, f64);

fn between(a: Plan, b: Plan, share: f64) -> Plan {
    (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
}

fn apart_m(a: Plan, b: Plan) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

impl Oval {
    fn new(track: &ow_built::RunningTrack) -> Option<Self> {
        let point = |at: &ow_built::GeoPoint| {
            Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0)
        };
        let many = track.edges.len() as f64;
        let sum = track.edges.iter().map(|(inner, _)| point(inner));
        let sum = sum.fold((0.0, 0.0), |sum, at| {
            (sum.0 + at.latitude_rad, sum.1 + at.longitude_rad)
        });
        let middle = Geodetic::new(sum.0 / many.max(1.0), sum.1 / many.max(1.0), 0.0);
        let frame = LocalFrame::at(middle);
        let plan = |at: &ow_built::GeoPoint| {
            let at = frame.to_local(point(at).to_ecef());
            (at.x, -at.z)
        };
        let mut edges: Vec<(Plan, Plan, f64)> = Vec::new();
        let (mut lap_m, mut wide_m) = (0.0, f64::INFINITY);
        for (inner, outer) in &track.edges {
            let (inner, outer) = (plan(inner), plan(outer));
            if let Some((was, ..)) = edges.last() {
                lap_m += apart_m(*was, inner);
            }
            wide_m = wide_m.min(apart_m(inner, outer));
            edges.push((inner, outer, lap_m));
        }
        (lap_m > 50.0 && wide_m > 0.5).then_some(Self {
            middle,
            frame,
            edges,
            lap_m,
            wide_m,
        })
    }

    /// The place `round` the track, from 0 to 1, and `out_m` metres out from its inner edge.
    fn place(&self, round: f64, out_m: f64) -> Plan {
        let along_m = round.rem_euclid(1.0) * self.lap_m;
        let next = self.edges.partition_point(|(.., at_m)| *at_m <= along_m);
        let next = next.clamp(1, self.edges.len().saturating_sub(1).max(1));
        let (Some(from), Some(to)) = (self.edges.get(next - 1), self.edges.get(next)) else {
            return (0.0, 0.0);
        };
        let share = (along_m - from.2) / (to.2 - from.2).max(1e-6);
        let inner = between(from.0, to.0, share);
        let outer = between(from.1, to.1, share);
        between(inner, outer, out_m / apart_m(inner, outer).max(1e-6))
    }

    /// How far round a place is, from 0 to 1, if it is on the track or no more than so many
    /// metres beside it.
    fn round_of(&self, at: Plan, beside_m: f64) -> Option<f64> {
        let mut best: Option<(f64, f64)> = None;
        for pair in self.edges.windows(2) {
            let [from, to] = pair else { continue };
            let way = (to.0.0 - from.0.0, to.0.1 - from.0.1);
            let long2 = (way.0 * way.0 + way.1 * way.1).max(1e-9);
            let off = (at.0 - from.0.0, at.1 - from.0.1);
            let share = ((off.0 * way.0 + off.1 * way.1) / long2).clamp(0.0, 1.0);
            let inner = between(from.0, to.0, share);
            let away_m = apart_m(at, inner);
            if best.is_some_and(|(nearest_m, _)| nearest_m <= away_m) {
                continue;
            }
            let outer = between(from.1, to.1, share);
            let wide_m = apart_m(inner, outer);
            // How far out of the inner edge it is, toward the outer one.
            let out = (outer.0 - inner.0, outer.1 - inner.1);
            let out_m = ((at.0 - inner.0) * out.0 + (at.1 - inner.1) * out.1) / wide_m.max(1e-6);
            let round = (from.2 + (to.2 - from.2) * share) / self.lap_m;
            let is_on = out_m > -beside_m && out_m < wide_m + beside_m;
            best = Some((away_m, if is_on { round } else { f64::NAN }));
        }
        best.map(|(_, round)| round).filter(|round| !round.is_nan())
    }
}

/// People on a track.
struct Out {
    tile: TileId,
    index: usize,
    /// Which stretch of hours they run in.
    turn: i64,
    runners: Vec<(Runner, Entity)>,
}

/// The laps on the map's tracks.
pub(super) struct Laps {
    pub(super) rules: LapRules,
    seed: u64,
    known: BTreeMap<TileId, Vec<Oval>>,
    out: Vec<Out>,
    clocks: BTreeMap<PeerId, (TileId, usize, LapClock)>,
    watch: LapWatch,
}

impl Laps {
    pub(super) fn new(rules: LapRules, seed: u64) -> Self {
        Self {
            rules,
            seed: seed ^ LAPS_SALT,
            known: BTreeMap::new(),
            out: Vec::new(),
            clocks: BTreeMap::new(),
            watch: LapWatch::default(),
        }
    }

    fn oval(&self, tile: TileId, index: usize) -> Option<&Oval> {
        self.known.get(&tile)?.get(index)
    }

    fn all(&self) -> impl Iterator<Item = (TileId, usize, &Oval)> {
        self.known.iter().flat_map(|(tile, ovals)| {
            let each = ovals.iter().enumerate();
            each.map(|(index, oval)| (*tile, index, oval))
        })
    }

    /// The track a player is on and how far round it.
    fn is_on(&self, player: &Player, ground_m: Option<f64>) -> Option<(TileId, usize, f64)> {
        let is_low =
            ground_m.is_some_and(|ground_m| (player.place.height_m - ground_m).abs() < ON_IT_M);
        let is_running = is_low
            && matches!(player.character.mode, Mode::OnFoot | Mode::Falling)
            && player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none();
        if !is_running {
            return None;
        }
        self.all().find_map(|(tile, index, oval)| {
            let at = oval.frame.to_local(player.place.to_ecef());
            if at.x.hypot(at.z) > oval.lap_m {
                return None;
            }
            let round = oval.round_of((at.x, -at.z), self.rules.beside_m)?;
            Some((tile, index, round))
        })
    }
}

fn number_of(oval: &Oval) -> u64 {
    let units = |radians: f64| (radians * 1e7).round() as i64 as u64;
    units(oval.middle.latitude_rad).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ units(oval.middle.longitude_rad).rotate_left(31)
}

fn clock_text(seconds: f64) -> String {
    let tenths = (seconds.max(0.0) * 10.0).floor() as u64;
    let (minutes, seconds) = (tenths / 600, tenths % 600);
    format!("{minutes}:{:02}.{}", seconds / 10, seconds % 10)
}

impl PlayServer {
    /// One tick of the laps on the map's tracks.
    pub(super) fn step_laps(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.find_tracks();
        self.runners_come_and_go(context);
        self.run_laps(context);
        self.time_laps(dt, context);
        self.laps.watch.running = (
            self.laps
                .out
                .iter()
                .filter(|out| !out.runners.is_empty())
                .count(),
            self.laps.out.iter().map(|out| out.runners.len()).sum(),
        );
        context.world.insert_resource(self.laps.watch);
    }

    /// Looks through the built tiles that have come for tracks, one a tick.
    fn find_tracks(&mut self) {
        let mut held = BTreeSet::new();
        let mut has_looked = false;
        for tile in self.ground.built_tiles() {
            held.insert(tile.id);
            if !has_looked && !self.laps.known.contains_key(&tile.id) {
                let ovals = running_tracks(tile).iter().filter_map(Oval::new).collect();
                self.laps.known.insert(tile.id, ovals);
                has_looked = true;
            }
        }
        self.laps.known.retain(|id, _| held.contains(id));
    }

    fn runners_come_and_go(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let is_open = (HOURS.0..HOURS.1).contains(&hour) && self.laps.rules.enabled >= 0.5;
        let skies = self.skies();
        let is_dry = |oval: &Oval| skies.at(oval.middle.to_ecef()).rain_mm_h < RAINED_OFF_MM_H;
        let turn = (hour / RUN_FOR_H).floor() as i64;
        let players: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        let nearest_m = |oval: &Oval| {
            let away = players.iter().map(|place| {
                let at = oval.frame.to_local(place.to_ecef());
                at.x.hypot(at.z)
            });
            away.fold(f64::INFINITY, f64::min)
        };
        let mut out = std::mem::take(&mut self.laps.out);
        out.retain(|one| {
            let oval = self.laps.oval(one.tile, one.index);
            let stays = is_open
                && one.turn == turn
                && oval.is_some_and(|oval| is_dry(oval) && nearest_m(oval) < OUT_WITHIN_M * 1.5);
            if !stays {
                for (_, entity) in &one.runners {
                    context.world.despawn(*entity);
                }
            }
            stays
        });
        let next = self
            .laps
            .all()
            .filter(|(tile, index, oval)| {
                is_open
                    && is_dry(oval)
                    && out.len() < MOST_TRACKS
                    && !out
                        .iter()
                        .any(|one| (one.tile, one.index) == (*tile, *index))
            })
            .map(|(tile, index, oval)| (nearest_m(oval), tile, index, oval))
            .filter(|(away_m, ..)| *away_m < OUT_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, tile, index, oval)) = next {
            let lanes = (oval.wide_m / self.laps.rules.lane_m).floor().max(1.0) as u32;
            let seed = self.laps.seed ^ number_of(oval) ^ ((turn as u64) << 9);
            let person = self.person_appearance();
            let start = Transform::from_translation(oval.middle.to_ecef());
            let mut shirts = SeededRng::new(seed).fork(2);
            let runners = self.laps.rules.runners(seed, lanes);
            let runners = runners.into_iter().map(|runner| {
                let shirt = SHIRTS[shirts.index(SHIRTS.len())];
                let look = dressed(&person, shirt);
                (runner, spawn_replicated(context.world, start, look).0)
            });
            out.push(Out {
                tile,
                index,
                turn,
                runners: runners.collect(),
            });
        }
        self.laps.out = out;
    }

    /// Puts everybody who runs where they are by now.
    fn run_laps(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        for one in &self.laps.out {
            let Some(oval) = self.laps.oval(one.tile, one.index) else {
                continue;
            };
            for (runner, entity) in &one.runners {
                let lane_m = (f64::from(runner.lane) + 0.5) * self.laps.rules.lane_m;
                let round = runner.round_at(seconds, oval.lap_m);
                let (at, next) = (
                    oval.place(round, lane_m),
                    oval.place(round + AHEAD_M / oval.lap_m, lane_m),
                );
                let mut stands =
                    Geodetic::from_ecef(oval.frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
                let ground = self
                    .ground
                    .height_m(stands.latitude_rad, stands.longitude_rad);
                let Some(ground_m) = ground else { continue };
                stands.height_m = ground_m;
                let heading_rad = (next.0 - at.0).atan2(next.1 - at.1);
                let frame = LocalFrame::at(stands);
                let turned = frame.orientation() * DQuat::from_rotation_y(-heading_rad);
                if let Some(transform) = context.world.get_mut::<Transform>(*entity) {
                    *transform =
                        Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
                }
            }
        }
    }

    /// Times the players on the tracks.
    fn time_laps(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let players = &self.players;
        self.laps
            .clocks
            .retain(|peer, _| players.contains_key(peer));
        if self.laps.rules.enabled < 0.5 || self.laps.known.values().all(Vec::is_empty) {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        for (peer, player) in &mut self.players {
            let place = player.place;
            let ground_m = self
                .ground
                .height_m(place.latitude_rad, place.longitude_rad);
            let Some((tile, index, round)) = self.laps.is_on(player, ground_m) else {
                self.laps.clocks.remove(peer);
                continue;
            };
            let fresh = (tile, index, LapClock::new(round));
            let held = self.laps.clocks.entry(*peer).or_insert(fresh);
            if (held.0, held.1) != (tile, index) {
                *held = fresh;
            }
            let said = match held.2.step(round, dt) {
                None => continue,
                Some(LapNews::Started) => "Your lap is timed. Run round to this line.".to_owned(),
                Some(LapNews::Lap { seconds, is_best }) => {
                    self.laps.watch.laps = (self.laps.watch.laps.0 + 1, seconds);
                    let time = clock_text(seconds);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!("a player ran a lap in {seconds:.1} s"),
                    );
                    match held.2.best_s() {
                        Some(best_s) if !is_best => {
                            format!("Lap: {time}. Your best is {}.", clock_text(best_s))
                        }
                        _ => format!("Lap: {time}. That is your best here."),
                    }
                }
            };
            player.said = Some((said, seconds + TOLD_FOR_S));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, RunningTrack};

    #[test]
    fn a_track_knows_how_far_round_a_place_is() {
        let ring = |radius_deg: f64, step: u32| {
            let turn = f64::from(step) / 40.0 * std::f64::consts::TAU;
            let north = radius_deg * turn.sin();
            GeoPoint::new(-118.5 + radius_deg * turn.cos() / 0.829, 34.0 + north)
        };
        let edges = (0..=40).map(|step| (ring(5.4e-4, step), ring(6.2e-4, step)));
        let track = RunningTrack {
            edges: edges.collect(),
        };
        let oval = Oval::new(&track).unwrap();
        assert!((oval.lap_m - 376.0).abs() < 5.0, "{}", oval.lap_m);
        for round in [0.02, 0.3, 0.55, 0.97] {
            let at = oval.place(round, 3.0);
            let back = oval.round_of(at, 1.0).unwrap();
            assert!((back - round).abs() < 0.01, "{round} {back}");
        }
        assert_eq!(oval.round_of((0.0, 0.0), 3.0), None);
        assert_eq!(oval.round_of((100.0, 0.0), 3.0), None);
        assert_eq!(clock_text(83.46), "1:23.4");
    }
}
