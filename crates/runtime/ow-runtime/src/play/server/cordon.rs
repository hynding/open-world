//! Tape round the places where fire, ambulance and police crews work.
//!
//! Once a crew is out it puts up tape on posts in a circle, one length after another, but
//! not through buildings, trees or vehicles. Drivers stop before it or take another street,
//! people on foot turn back, and players who go under it are told to leave. A car that
//! drives through it tears it. It comes down when the crew leaves.

use super::PlayServer;
use super::town::apart;
use crate::{ServerContext, spawn_replicated};
use ow_destruction::{CordonRules, tape_round};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

/// How high a post is and how thick its foot, in metres.
const POST_M: f32 = 1.05;
const FOOT_M: f32 = 0.3;
/// What is nearer to a length of tape than this has it left out, in metres.
const CLEAR_M: f64 = 0.7;
/// How much higher one end of a length may stand than the other, in metres.
const LEVEL_M: f64 = 0.8;
/// How often it is looked who goes through it, in ticks.
const LOOK_EVERY_TICKS: u64 = 6;
/// A car that goes faster than this tears tape, in metres per second.
const TEARS_FROM_M_S: f64 = 1.0;
/// How long a player is shown that they are to leave, in seconds.
const TOLD_FOR_S: f64 = 4.0;
/// The colour of the tape, as linear red, green, blue and alpha.
const YELLOW: [f32; 4] = [0.9, 0.62, 0.02, 1.0];

/// How places were closed off in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CordonWatch {
    /// How many places are closed off now, and how many lengths of tape hang.
    pub closed: usize,
    /// See [`CordonWatch::closed`].
    pub lengths: usize,
    /// How many places have been closed off, and how many lengths were torn.
    pub put_up: u32,
    /// See [`CordonWatch::put_up`].
    pub torn: u32,
    /// The middle of the last one.
    pub place: Option<Geodetic>,
}

/// One length of tape between two posts.
struct Length {
    middle: Geodetic,
    entity: Entity,
}

/// A place closed off.
struct Cordon {
    number: u64,
    place: Geodetic,
    /// How far from there the tape runs, in metres.
    radius_m: f64,
    /// The lengths that are not up yet, the next one last.
    to_come: Vec<(Geodetic, Transform, f64)>,
    next_in_s: f64,
    lengths: Vec<Length>,
    /// When each player was last asked to leave.
    told_s: BTreeMap<PeerId, f64>,
}

/// The places closed off in a session.
#[derive(Default)]
pub(super) struct Cordons {
    pub(super) rules: CordonRules,
    now: Vec<Cordon>,
    watch: CordonWatch,
}

impl Cordons {
    pub(super) fn new(rules: CordonRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Where places are closed off, each with how far from it, in metres.
    pub(super) fn places(&self) -> impl Iterator<Item = (Geodetic, f64)> + '_ {
        self.now.iter().map(|one| (one.place, one.radius_m))
    }
}

impl PlayServer {
    /// Has a crew begin to close off a place for so many metres round it, under a number.
    pub(super) fn close_off(
        &mut self,
        number: u64,
        (place, radius_m): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.cordons.rules;
        if rules.enabled < 0.5 || self.cordons.now.iter().any(|one| one.number == number) {
            return;
        }
        let radius_m = radius_m.max(1.0);
        self.traffic
            .close_off(number, place, (radius_m, rules.stops_before_m.max(0.0)));
        let to_come = self.tape_about(place, radius_m);
        self.cordons.watch.put_up += 1;
        self.cordons.watch.place = Some(place);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a crew closes off {radius_m:.0} m round its work with {} lengths of tape, at {:.6}, {:.6}",
                to_come.len(),
                place.latitude_rad.to_degrees(),
                place.longitude_rad.to_degrees()
            ),
        );
        self.cordons.now.push(Cordon {
            number,
            place,
            radius_m,
            to_come,
            next_in_s: 0.0,
            lengths: Vec::new(),
            told_s: BTreeMap::new(),
        });
    }

    /// Takes the tape of a number down.
    pub(super) fn open_up(&mut self, number: u64, context: &mut ServerContext<'_>) {
        self.traffic.open_up(number);
        self.cordons.now.retain_mut(|one| {
            if one.number == number {
                for length in one.lengths.drain(..) {
                    context.world.despawn(length.entity);
                }
            }
            one.number != number
        });
    }

    /// Where lengths of tape go about a place: the middle of each, how it stands and how long
    /// it is, in metres.
    fn tape_about(&self, place: Geodetic, radius_m: f64) -> Vec<(Geodetic, Transform, f64)> {
        let (count, long_m) = tape_round(radius_m);
        let frame = LocalFrame::at(place);
        let sea = super::open_ground::level(place);
        let taken = self.clear_around(&sea, radius_m + long_m);
        let post = |number: u32| {
            let turn = TAU * f64::from(number) / f64::from(count);
            let at = frame.to_world(ow_math::DVec3::new(
                turn.sin() * radius_m,
                0.0,
                -turn.cos() * radius_m,
            ));
            let at = Geodetic::from_ecef(at);
            let height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            Some(Geodetic { height_m, ..at })
        };
        let mut lengths = Vec::new();
        for number in 0..count {
            let (Some(from), Some(to)) = (post(number), post(number + 1)) else {
                continue;
            };
            if (from.height_m - to.height_m).abs() > LEVEL_M
                || (from.height_m - place.height_m).abs() > radius_m * 0.25
            {
                continue;
            }
            let (from_at, to_at) = (from.to_ecef(), to.to_ecef());
            let middle = Geodetic::from_ecef((from_at + to_at) * 0.5);
            let is_free = [from, middle, to].iter().all(|at| {
                !taken.is_indoors(&sea, at.to_ecef()) && taken.is_free_of_trees(&sea, *at, CLEAR_M)
            });
            if !is_free {
                continue;
            }
            // Along X from post to post, and level with both.
            let here = LocalFrame::at(middle);
            let way = here.direction_to_local(to_at - from_at);
            let heading_rad = way.x.atan2(-way.z);
            let rises_rad = way.y.atan2(way.x.hypot(way.z));
            let turned = here.orientation()
                * DQuat::from_rotation_y(std::f64::consts::FRAC_PI_2 - heading_rad)
                * DQuat::from_rotation_z(rises_rad);
            let stands = Transform::from_translation(here.origin).with_rotation(turned.as_quat());
            lengths.push((middle, stands, long_m));
        }
        lengths
    }

    /// One tick of the tape there is.
    pub(super) fn step_cordons(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.cordons.rules;
        let now_s = context.clock.simulated_seconds();
        let looks = context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS);
        let mut all = std::mem::take(&mut self.cordons.now);
        // Nothing is hung through a vehicle, and one that drives on tears what hangs.
        let hulls = if all.is_empty() {
            Vec::new()
        } else {
            self.all_hulls()
        };
        for one in &mut all {
            one.next_in_s -= dt;
            if one.next_in_s <= 0.0
                && let Some((middle, stands, long_m)) = one.to_come.pop()
            {
                one.next_in_s = rules.puts_up_s.max(0.0);
                let is_free = hulls
                    .iter()
                    .all(|(_, hull)| hull.off_m(middle) > long_m * 0.5);
                if is_free {
                    let (entity, _) = spawn_replicated(context.world, stands, tape(long_m));
                    one.lengths.push(Length { middle, entity });
                }
            }
            if !looks {
                continue;
            }
            one.lengths.retain(|length| {
                let is_torn = hulls.iter().any(|(_, hull)| {
                    hull.speed_m_s.abs() > TEARS_FROM_M_S && hull.off_m(length.middle) < CLEAR_M
                });
                if is_torn {
                    context.world.despawn(length.entity);
                    self.cordons.watch.torn += 1;
                }
                !is_torn
            });
            // Each for themselves: whoever follows a friend under the tape is told as well.
            one.told_s
                .retain(|_, told_s| now_s - *told_s < rules.told_every_s);
            let within_m = one.radius_m - 1.0;
            let helps = self.medics.helps_at(one.place);
            for (peer, player) in &mut self.players {
                // Not to whoever lies there or gives first aid.
                if helps.contains(peer) {
                    continue;
                }
                let (off_m, up_m) = apart(one.place, player.place);
                let is_within = off_m < within_m && up_m.abs() < 4.0 && player.world_known;
                if is_within
                    && !player.is_below()
                    && player.hurt.is_none()
                    && !one.told_s.contains_key(peer)
                {
                    one.told_s.insert(*peer, now_s);
                    player.said = Some((
                        "Stay behind the tape, please.".to_owned(),
                        now_s + TOLD_FOR_S,
                    ));
                }
            }
        }
        self.cordons.now = all;
        let now = &self.cordons.now;
        self.cordons.watch.closed = now.len();
        self.cordons.watch.lengths = now.iter().map(|one| one.lengths.len()).sum();
        context.world.insert_resource(self.cordons.watch);
    }
}

/// A length of tape so long, in metres, with a post at each end.
fn tape(long_m: f64) -> Appearance {
    Appearance::Figure {
        kind: StandIn::Tape,
        size: Vec3::new(long_m as f32, POST_M, FOOT_M),
        color: YELLOW,
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    }
}
