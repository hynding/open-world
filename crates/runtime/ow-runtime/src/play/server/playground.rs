//! Playgrounds in use: anybody may sit down on a swing, go down a slide or take an end of a
//! seesaw, and by day people of the town do.
//!
//! What stands still of them is part of the mesh of the tile. The seats of the swings and the
//! planks of the seesaws are things of the world, set up near players and moved here.

use super::offered::{BARS_M, DOME_M, SEESAW_M, SLIDE_M, SWINGS_M, Sight};
use super::{PlayServer, Player};
use crate::ring_mesh::HAND_UP_M;
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_built::{
    BARS_ASIDE_M, BARS_HALF_M, DOME_RINGS_M, Plaything, PlaythingKind, SEESAW_PIVOT_M,
    SEESAW_SEAT_M, SLIDE_END_M, SLIDE_FOOT_M, SLIDE_HALF_M, SLIDE_LEDGE_M, SLIDE_PLATFORM_M,
    SWING_ASIDE_M, SWING_BEAM_M, SWING_SEAT_M,
};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{PlaygroundRules, SeatSwing, SeesawPlank, SlideRun};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DQuat, DVec3, SeededRng, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PlayerActivity, PrimitiveShape, StandIn};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_PI_2, PI};

mod frames;

use frames::{Along, Over};

/// How near a player a thing is set up, and beyond which it is taken away, in metres.
const SET_UP_WITHIN_M: f64 = 120.0;
const TAKEN_BEYOND_M: f64 = 150.0;
/// How near a player has to be for whoever plays there to stay on after hours, in metres.
const STAY_WITHIN_M: f64 = 40.0;
/// How near the place under a seat one has to be to sit down on it, and how near the middle of
/// the platform of a slide or the foot of its steps, in metres.
const SEAT_REACH_M: f64 = 1.5;
const REACH_M: f64 = 1.2;
/// How far under the top of a seat the feet of somebody who sits on it are, in metres.
const SEAT_OVER_FEET_M: f64 = 0.45;
/// How far under the pivot of a seesaw the plank of the model has its zero, how high the middle
/// of the model is over that, and how high its seats are, in metres.
const PLANK_UNDER_M: f64 = 0.05;
const PLANK_MIDDLE_M: f64 = 0.1;
const PLANK_SEAT_M: f64 = 0.12;
/// A swing that goes no farther than this to a side has whoever is on it sit still, in radians.
const SITS_STILL_RAD: f64 = 0.12;
/// Whoever gets off slower than this only stands up, in metres per second.
const STANDS_UP_M_S: f64 = 1.0;
/// How far before the seat they stand then, and how far beyond the ledge of a slide, in metres.
const STANDS_AHEAD_M: f64 = 0.55;
/// How far along the platform of a slide somebody sits down, from its middle, in metres.
const SITS_DOWN_AT_M: f64 = 0.45;
/// How heavy somebody is, and somebody of the town, in kilograms.
const PLAYER_KG: f64 = 76.0;
const VISITOR_KG: f64 = 72.0;
/// Rain above this has nobody play there, in millimetres an hour.
const RAINED_OFF_MM_H: f64 = 0.3;
/// How long somebody of the town stays on a swing, in seconds, at least and at most.
const SWINGS_FOR_S: (f64, f64) = (35.0, 80.0);
/// How fast they walk round a slide and up its steps, in metres per second.
const WALKS_M_S: f64 = 1.2;
/// How far aside of a slide they go round it, in metres.
const ROUND_M: f64 = 1.3;
/// A stick pushed less than this is no push.
const PUSHES_FROM: f32 = 0.2;
/// Whoever is farther than this from where they were put has been taken elsewhere, in metres.
const TAKEN_AWAY_M: f64 = 3.0;
/// How often what stands near players is looked at, in ticks.
const LOOKS_EVERY_TICKS: u64 = 30;
/// Mixed into the session's number for who plays where and when.
const PLAYGROUND_SALT: u64 = 0x0070_6c61_7967;
/// The colours those who play there wear.
const COATS: [[f32; 4]; 5] = [
    [0.55, 0.12, 0.2, 1.0],
    [0.1, 0.32, 0.36, 1.0],
    [0.62, 0.42, 0.08, 1.0],
    [0.2, 0.2, 0.42, 1.0],
    [0.5, 0.5, 0.48, 1.0],
];

/// One thing to play on: the tile it is in and its number there.
type Key = (TileId, usize);

/// A place at a thing: along the way it runs, to its left and over the ground, in metres.
type Spot = (f64, f64, f64);

/// What a player plays on, and how they are seen there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct AtPlay {
    pub(super) on: On,
    /// Where their body is and how it leans.
    pub(super) shown: Transform,
    /// The figure they make.
    pub(super) figure: StandIn,
}

impl AtPlay {
    /// Where somebody in a tree would stand at its foot. `None` for what they can stand up
    /// from.
    pub(super) fn stands_under(&self, ground: &crate::play::GroundTiles) -> Option<Geodetic> {
        match self.on {
            On::Branch(seat) => {
                let at = seat.under();
                let height_m = ground.height_m(at.latitude_rad, at.longitude_rad)?;
                Some(Geodetic { height_m, ..at })
            }
            _ => None,
        }
    }
}

/// What somebody plays on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum On {
    /// A seat of a pair of swings, 0 or 1.
    Swing(Key, usize),
    /// A slide, on the way down.
    Slide(Key, SlideRun),
    /// An end of a seesaw, 0 for the back one and 1 for the front one.
    Seesaw(Key, usize),
    /// The bars, hand over hand.
    Bars(Key, Along),
    /// The climbing dome.
    Dome(Key, Over),
    /// A branch of a tree.
    Branch(super::treetops::Seat),
    /// Nothing: they are in a storm drain.
    Drain(super::drains::Below),
    /// A diving board, or the air before it.
    Board(super::diving::BoardKey, super::diving::Diver),
    /// Nothing: they exercise among others, on a mat of a lawn, for so many seconds by now.
    Mat(super::exercise::Key, usize, f64),
}

impl AtPlay {
    /// What they are said to do.
    pub(super) fn activity(&self) -> PlayerActivity {
        match self.on {
            On::Swing(..) => PlayerActivity::OnSwing,
            On::Slide(..) => PlayerActivity::OnSlide,
            On::Seesaw(..) => PlayerActivity::OnSeesaw,
            On::Bars(..) => PlayerActivity::OnBars,
            On::Dome(..) => PlayerActivity::OnDome,
            On::Branch(_) => PlayerActivity::InTree,
            On::Drain(below) => below.activity(),
            On::Mat(..) => PlayerActivity::Exercising,
            On::Board(..) => PlayerActivity::OnBoard,
        }
    }
}

/// What somebody of the town does at a thing to play on.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    /// They stand about for so many seconds more.
    Rests(f64),
    /// They swing for so many more.
    Swings(f64),
    /// They go round a slide and up on it, and have come so many metres of the way.
    Walks(f64),
    /// They go down it.
    Slides(SlideRun),
    /// They sit on the front end of a seesaw.
    Sits,
}

struct Visitor {
    entity: Entity,
    color: [f32; 4],
    /// The seat they take, if there are two.
    seat: usize,
    does: Does,
}

/// A thing to play on that is set up.
struct Thing {
    laid: Plaything,
    /// The seats of swings, or the plank of a seesaw.
    parts: Vec<Entity>,
    seats: [SeatSwing; 2],
    plank: SeesawPlank,
    visitor: Option<Visitor>,
    /// The number of the day somebody was last looked for.
    day: i64,
}

/// What there is to play on near players.
pub(super) struct Playgrounds {
    pub(super) rules: PlaygroundRules,
    settled: BTreeSet<TileId>,
    all: Vec<(Key, Plaything)>,
    out: BTreeMap<Key, Thing>,
    watch: PlaygroundWatch,
}

/// What goes on at the playgrounds near players, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaygroundWatch {
    /// What is set up: its kind, the place on the ground under its middle, the compass
    /// direction it runs in radians, and how far each of its seats is off straight down or its
    /// plank is tilted, in radians.
    pub things: Vec<(PlaythingKind, Geodetic, f64, [f64; 2])>,
    /// How many people of the town are at them.
    pub visitors: usize,
    /// How many times a player leapt off a swing at speed in this session.
    pub leaps: u32,
    /// How many times a player came down a slide.
    pub slides: u32,
    /// How many times a player's end of a seesaw came down after it had been up.
    pub ups_and_downs: u32,
    /// How many times a player went along the bars from one end to the other.
    pub bars: u32,
    /// How many times a player came to the top of a dome.
    pub domes: u32,
    /// How many times somebody of the town came down a slide.
    pub slides_by_town: u32,
    /// The farthest off straight down somebody of the town has swung, in radians.
    pub swung_by_town_rad: f64,
}

impl Playgrounds {
    pub(super) fn new(rules: PlaygroundRules) -> Self {
        Self {
            rules,
            settled: BTreeSet::new(),
            all: Vec::new(),
            out: BTreeMap::new(),
            watch: PlaygroundWatch::default(),
        }
    }
}

/// How far down the chute of a slide goes, in radians, and how long the way down it is from
/// where somebody sits down, in metres: first along the platform and then down the chute.
fn chute() -> Spot {
    let (long, high) = (
        SLIDE_END_M.0 - SLIDE_HALF_M,
        SLIDE_PLATFORM_M - SLIDE_END_M.1,
    );
    (
        high.atan2(long),
        SLIDE_HALF_M - SITS_DOWN_AT_M,
        long.hypot(high),
    )
}

/// The way round a slide from its end to the middle of its platform: places along its way, to
/// its left and over the ground, in metres.
const ROUND_A_SLIDE: [Spot; 6] = [
    (SLIDE_END_M.0 + SLIDE_LEDGE_M + STANDS_AHEAD_M, 0.0, 0.0),
    (SLIDE_END_M.0 + SLIDE_LEDGE_M, ROUND_M, 0.0),
    (-SLIDE_FOOT_M - 0.3, ROUND_M, 0.0),
    (-SLIDE_FOOT_M - 0.3, 0.0, 0.0),
    (-SLIDE_HALF_M - 0.15, 0.0, SLIDE_PLATFORM_M),
    (SITS_DOWN_AT_M, 0.0, SLIDE_PLATFORM_M),
];

/// Where on that way somebody is who has come so many metres, and which way they go, along it
/// and to its left. `None` once they are there.
fn on_the_way_round(gone_m: f64) -> Option<(Spot, (f64, f64))> {
    let mut left_m = gone_m;
    for ends in ROUND_A_SLIDE.windows(2) {
        let [from, to] = ends else { continue };
        let go = DVec3::new(to.0 - from.0, to.1 - from.1, to.2 - from.2);
        let long_m = go.length();
        if left_m < long_m {
            let share = left_m / long_m;
            let at = (
                from.0 + go.x * share,
                from.1 + go.y * share,
                from.2 + go.z * share,
            );
            return Some((at, (go.x, go.y)));
        }
        left_m -= long_m;
    }
    None
}

impl Thing {
    fn foot(&self) -> Geodetic {
        let point = self.laid.point;
        Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, self.laid.ground_m)
    }

    /// A place so far along its way, to its left and over the ground under its middle.
    fn at(&self, (along_m, left_m, up_m): Spot) -> Geodetic {
        let turned = DQuat::from_rotation_y(-self.laid.heading_rad);
        let way = turned * DVec3::new(-left_m, up_m, -along_m);
        Geodetic::from_ecef(LocalFrame::at(self.foot()).to_world(way))
    }

    /// Something at such a place that is turned to its left by so many radians and then with
    /// its front up by so many.
    fn placed(&self, at: Spot, (left_rad, up_rad): (f64, f64)) -> Transform {
        let frame = LocalFrame::at(self.foot());
        let turned = frame.orientation()
            * DQuat::from_rotation_y(left_rad - self.laid.heading_rad)
            * DQuat::from_rotation_x(up_rad);
        Transform::from_translation(self.at(at).to_ecef()).with_rotation(turned.as_quat())
    }

    /// Where what hangs `under_m` metres under the beam on a seat's chains is.
    fn hangs(&self, seat: usize, under_m: f64) -> Transform {
        let angle_rad = self.seats[seat.min(1)].angle_rad;
        let (sin, cos) = angle_rad.sin_cos();
        let at = (under_m * sin, aside_m(seat), SWING_BEAM_M - under_m * cos);
        self.placed(at, (0.0, angle_rad))
    }

    fn seat(&self, seat: usize) -> Transform {
        // The model goes from the seat up to the beam.
        self.hangs(seat, f64::from(Prop::SwingSeat.size_m().y) * 0.5)
    }

    /// Somebody on a seat, and the figure they make.
    fn on_seat(&self, seat: usize) -> (Transform, StandIn) {
        let swing = self.seats[seat.min(1)];
        let figure = if swing.highest_rad() < SITS_STILL_RAD {
            StandIn::Sitting
        } else if swing.turn_rad_s > 0.0 {
            StandIn::SwingingOut
        } else {
            StandIn::SwingingBack
        };
        let under_m = SWING_BEAM_M - SWING_SEAT_M + SEAT_OVER_FEET_M;
        (self.hangs(seat, under_m), figure)
    }

    /// Somebody so far down a slide.
    fn on_chute(&self, run: &SlideRun) -> Transform {
        let (down_rad, before_m, _) = chute();
        let down_m = run.gone_m - before_m;
        let tilt_rad = if down_m > 0.0 { down_rad } else { 0.0 };
        let (sin, cos) = tilt_rad.sin_cos();
        let (along_m, up_m) = if down_m > 0.0 {
            (SLIDE_HALF_M + down_m * cos, SLIDE_PLATFORM_M - down_m * sin)
        } else {
            (SLIDE_HALF_M + down_m, SLIDE_PLATFORM_M)
        };
        let feet = (
            along_m - SEAT_OVER_FEET_M * sin,
            0.0,
            up_m - SEAT_OVER_FEET_M * cos,
        );
        self.placed(feet, (0.0, -tilt_rad))
    }

    /// The plank of a seesaw.
    fn plank(&self) -> Transform {
        let (sin, cos) = self.plank.tilt_rad.sin_cos();
        let at = (
            -PLANK_MIDDLE_M * sin,
            0.0,
            SEESAW_PIVOT_M - PLANK_UNDER_M + PLANK_MIDDLE_M * cos,
        );
        self.placed(at, (0.0, self.plank.tilt_rad))
    }

    /// Somebody on an end of it, who faces its middle.
    fn on_plank(&self, end: usize) -> Transform {
        let (sin, cos) = self.plank.tilt_rad.sin_cos();
        let out_m = if end == 0 {
            -SEESAW_SEAT_M
        } else {
            SEESAW_SEAT_M
        };
        let up_m = PLANK_SEAT_M - SEAT_OVER_FEET_M;
        let at = (
            out_m * cos - up_m * sin,
            0.0,
            SEESAW_PIVOT_M - PLANK_UNDER_M + out_m * sin + up_m * cos,
        );
        if end == 0 {
            self.placed(at, (0.0, self.plank.tilt_rad))
        } else {
            self.placed(at, (PI, -self.plank.tilt_rad))
        }
    }

    /// Where somebody of the town stands who does not play just now, and which way they look,
    /// as a turn to the left from the way it runs, in radians.
    fn rests_at(&self, seat: usize) -> (Spot, f64) {
        match self.laid.kind {
            PlaythingKind::Swings => ((0.75, aside_m(seat) * 1.5, 0.0), PI),
            PlaythingKind::Slide => (ROUND_A_SLIDE[0], PI),
            _ => ((SEESAW_SEAT_M, 0.75, 0.0), -FRAC_PI_2),
        }
    }

    fn vanish(self, world: &mut World) {
        for part in self.parts {
            world.despawn(part);
        }
        if let Some(visitor) = self.visitor {
            world.despawn(visitor.entity);
        }
    }
}

fn aside_m(seat: usize) -> f64 {
    if seat == 0 {
        -SWING_ASIDE_M
    } else {
        SWING_ASIDE_M
    }
}

fn model(prop: Prop, color: [f32; 4]) -> Appearance {
    Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        size: prop.size_m(),
        color,
    }
}

impl PlayServer {
    /// Whether nobody has a seat of a thing yet.
    fn is_free(&self, key: Key, seat: usize) -> bool {
        let by_town = self.playgrounds.out.get(&key).is_some_and(|thing| {
            thing.visitor.as_ref().is_some_and(|visitor| {
                visitor.seat == seat
                    && matches!(visitor.does, Does::Swings(_) | Does::Sits | Does::Slides(_))
            })
        });
        !by_town
            && !self.players.values().any(|player| {
                player.at_play.is_some_and(|play| match play.on {
                    On::Swing(on, its) | On::Seesaw(on, its) => on == key && its == seat,
                    On::Slide(on, _) | On::Bars(on, _) => on == key,
                    // There is room for many on a dome.
                    On::Dome(..) => false,
                    On::Branch(_) | On::Drain(_) | On::Mat(..) | On::Board(..) => false,
                })
            })
    }

    /// What a player could sit down on, and what for.
    fn to_play_on(&self, player: &Player) -> Option<On> {
        if self.playgrounds.out.is_empty() || !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        let mut nearest: Option<(f64, On)> = None;
        for (key, thing) in &self.playgrounds.out {
            let foot = thing.foot();
            if foot.to_ecef().distance(here) > SLIDE_FOOT_M + SWING_BEAM_M {
                continue;
            }
            let there = |at: Spot| thing.at(at).to_ecef().distance(here);
            let mut offer = |away_m: f64, on: On, seat: usize| {
                let reach_m = match on {
                    On::Slide(..) => REACH_M,
                    _ => SEAT_REACH_M,
                };
                if away_m < reach_m
                    && nearest.is_none_or(|(least, _)| away_m < least)
                    && self.is_free(*key, seat)
                {
                    nearest = Some((away_m, on));
                }
            };
            match thing.laid.kind {
                PlaythingKind::Swings => {
                    for seat in 0..2 {
                        offer(
                            there((0.0, aside_m(seat), 0.0)),
                            On::Swing(*key, seat),
                            seat,
                        );
                    }
                }
                PlaythingKind::Slide => offer(
                    there((0.0, 0.0, SLIDE_PLATFORM_M)),
                    On::Slide(*key, SlideRun::default()),
                    0,
                ),
                PlaythingKind::Seesaw => {
                    for (seat, out_m) in [(0, -SEESAW_SEAT_M), (1, SEESAW_SEAT_M)] {
                        offer(there((out_m, 0.0, 0.0)), On::Seesaw(*key, seat), seat);
                    }
                }
                PlaythingKind::Bars => {
                    let (along_m, left_m) = thing.stands(here);
                    let (out_m, side_m) = (along_m.abs(), left_m.abs());
                    if out_m < BARS_HALF_M + REACH_M && side_m < BARS_ASIDE_M + REACH_M * 0.5 {
                        let faces_rad = player.character.facing_rad - thing.laid.heading_rad;
                        let on = Along::from(along_m, faces_rad);
                        offer(side_m.max(out_m - BARS_HALF_M), On::Bars(*key, on), 0);
                    }
                }
                PlaythingKind::Dome => {
                    let (along_m, left_m) = thing.stands(here);
                    let out_m = along_m.hypot(left_m) - DOME_RINGS_M[0].0;
                    let on = Over::from(left_m.atan2(along_m));
                    offer(out_m.max(0.0), On::Dome(*key, on), 0);
                }
            }
        }
        nearest.map(|(_, on)| on)
    }

    /// What a player could play on.
    pub(super) fn playground_sight(&self, player: &Player) -> Option<Sight> {
        let key = match self.to_play_on(player)? {
            On::Swing(key, _) | On::Slide(key, _) | On::Seesaw(key, _) => key,
            On::Bars(key, _) | On::Dome(key, _) => key,
            _ => return None,
        };
        let thing = self.playgrounds.out.get(&key)?;
        let size_m = match thing.laid.kind {
            PlaythingKind::Swings => SWINGS_M,
            PlaythingKind::Slide => SLIDE_M,
            PlaythingKind::Seesaw => SEESAW_M,
            PlaythingKind::Bars => BARS_M,
            PlaythingKind::Dome => DOME_M,
        };
        Some(Sight::spot(thing.foot(), thing.laid.heading_rad, size_m))
    }

    /// Whether a player stands at a swing, a seesaw or the top of a slide with room for them.
    pub(super) fn stands_at_a_plaything(&self, player: &Player) -> bool {
        player.at_play.is_none() && self.to_play_on(player).is_some()
    }

    /// What the use control would do at a playground.
    pub(super) fn playground_prompt(&self, player: &Player) -> Option<String> {
        if let Some(play) = player.at_play {
            let words = match play.on {
                On::Swing(..) => {
                    "Hold forward to swing higher. Press Space to leap off, or E to get off"
                }
                On::Slide(..) => "",
                On::Seesaw(key, end) if self.is_free(key, 1 - end.min(1)) => {
                    "Somebody has to sit at the other end. Press E to get off"
                }
                On::Seesaw(..) => "Hold forward to kick off the ground. Press E to get off",
                On::Bars(_, along) if along.can_go_on() => {
                    "Keep going forward to go on hand over hand. Press E to let go"
                }
                On::Bars(..) => "Press E to let go",
                On::Dome(_, over) if over.is_on_top() => "Press E to climb down",
                On::Dome(..) => "Hold forward to climb up. Press E to jump down",
                On::Branch(_) => "Press E to climb down, or Space to jump off",
                On::Drain(_) | On::Mat(..) => "",
                On::Board(..) => return None,
            };
            return Some(words.to_owned());
        }
        let words = match self.to_play_on(player) {
            Some(On::Swing(..)) => "Press E to sit down on the swing",
            Some(On::Slide(..)) => "Press E to go down the slide",
            Some(On::Seesaw(..)) => "Press E to sit down on the seesaw",
            Some(On::Bars(..)) => "Press E to take hold of the bars",
            Some(On::Dome(..)) => "Press E to climb the dome",
            Some(On::Branch(_) | On::Drain(_) | On::Mat(..) | On::Board(..)) => return None,
            None => return self.slide_hint(player),
        };
        Some(words.to_owned())
    }

    /// Whoever stands at the foot of the steps of a slide reads how it goes on.
    fn slide_hint(&self, player: &Player) -> Option<String> {
        if self.playgrounds.out.is_empty() || !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        let mut slides =
            (self.playgrounds.out.values()).filter(|thing| thing.laid.kind == PlaythingKind::Slide);
        slides
            .any(|slide| {
                let foot = slide.at((-SLIDE_FOOT_M - 0.4, 0.0, 0.0));
                foot.to_ecef().distance(here) < REACH_M
            })
            .then(|| "Walk up the steps to go down the slide".to_owned())
    }

    /// The use control at a playground. Returns whether the press was used up.
    pub(super) fn use_playground(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if let Some(play) = player.at_play {
            match play.on {
                On::Slide(..) | On::Drain(_) | On::Mat(..) | On::Board(..) => {}
                On::Branch(seat) => self.climbs_down(peer, seat),
                On::Dome(key, over) if over.is_on_top() => self.goes_over(peer, key, over.back()),
                On::Swing(..) | On::Seesaw(..) | On::Bars(..) | On::Dome(..) => {
                    self.gets_off(peer, false);
                }
            }
            return true;
        }
        let Some(on) = self.to_play_on(player) else {
            return false;
        };
        let words = match on {
            On::Swing(..) => "a player sat down on a swing",
            On::Slide(..) => "a player goes down a slide",
            On::Bars(..) => "a player took hold of the bars",
            On::Dome(..) => "a player climbs the dome",
            _ => "a player sat down on a seesaw",
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.at_play = Some(AtPlay {
                on,
                shown: Self::person_transform(player.place, player.character.facing_rad),
                figure: StandIn::Sitting,
            });
            player.fighter.bout.call_off();
        }
        self.show_at_play(peer);
        context.ports.telemetry.log(Severity::Info, "play", words);
        true
    }

    /// Has a player leave what they play on. Whoever leaps, or is thrown, goes on as fast as
    /// it moved; others stand up before it.
    pub(super) fn gets_off(&mut self, peer: PeerId, leaps: bool) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(play) = player.at_play.take() else {
            return;
        };
        player.character.velocity = DVec3::ZERO;
        player.character.mode = Mode::Falling;
        let (key, ahead) = match play.on {
            On::Swing(key, seat) => (key, (STANDS_AHEAD_M, aside_m(seat))),
            On::Seesaw(key, end) => {
                let out_m = if end == 0 {
                    -SEESAW_SEAT_M
                } else {
                    SEESAW_SEAT_M
                };
                (key, (out_m, 0.7))
            }
            On::Slide(key, _) => (key, (SLIDE_END_M.0 + SLIDE_LEDGE_M + STANDS_AHEAD_M, 0.0)),
            On::Bars(key, along) => (key, (along.along_m, 0.0)),
            On::Dome(key, over) => (key, over.lands()),
            On::Branch(_) | On::Drain(_) | On::Mat(..) | On::Board(..) => return,
        };
        let Some(thing) = self.playgrounds.out.get(&key) else {
            return;
        };
        let way = ow_character::heading_vector(thing.laid.heading_rad);
        if let On::Swing(_, seat) = play.on {
            let (along_m_s, up_m_s) = thing.seats[seat.min(1)].speed_m_s();
            if along_m_s.hypot(up_m_s) > STANDS_UP_M_S {
                player.character.velocity = way * along_m_s + DVec3::Y * up_m_s.max(0.0);
                if leaps {
                    // A push off the seat, which is what it takes to come free of it.
                    player.character.velocity += DVec3::Y * STANDS_UP_M_S;
                    self.playgrounds.watch.leaps += 1;
                }
                return;
            }
        }
        if let On::Slide(_, run) = play.on {
            player.character.velocity = way * (run.speed_m_s * 0.4);
        }
        let stands = thing.at((ahead.0, ahead.1, 0.0));
        let height_m = self
            .ground
            .surface_m(
                stands.latitude_rad,
                stands.longitude_rad,
                thing.laid.ground_m,
            )
            .unwrap_or(thing.laid.ground_m);
        // From the end of a seesaw that is up they drop down.
        let up_m = match play.on {
            On::Seesaw(..) | On::Bars(..) | On::Dome(..) => {
                (player.place.height_m - height_m).max(0.0)
            }
            _ => 0.0,
        };
        player.place = Geodetic::new(
            stands.latitude_rad,
            stands.longitude_rad,
            height_m + up_m + 0.02,
        );
    }

    /// Puts a player where what they play on has them now.
    fn show_at_play(&mut self, peer: PeerId) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(play) = &mut player.at_play else {
            return;
        };
        let (key, turned_rad) = match play.on {
            On::Swing(key, _) | On::Slide(key, _) | On::Seesaw(key, 0) => (key, 0.0),
            On::Seesaw(key, _) => (key, PI),
            On::Bars(key, along) => (key, along.turned_rad()),
            On::Dome(key, over) => (key, over.turned_rad()),
            On::Branch(_) | On::Drain(_) | On::Mat(..) | On::Board(..) => return,
        };
        let Some(thing) = self.playgrounds.out.get(&key) else {
            return;
        };
        (play.shown, play.figure) = match play.on {
            On::Swing(_, seat) => thing.on_seat(seat),
            On::Slide(_, run) => (thing.on_chute(&run), StandIn::GoingDown),
            On::Seesaw(_, end) => (thing.on_plank(end), StandIn::Riding),
            On::Bars(_, along) => (thing.on_bars(&along), StandIn::OnRings),
            On::Dome(_, over) => thing.on_dome(&over),
            On::Branch(_) | On::Drain(_) | On::Mat(..) | On::Board(..) => return,
        };
        player.place = Geodetic::from_ecef(play.shown.translation);
        player.character.facing_rad = thing.laid.heading_rad + turned_rad;
        player.character.velocity = DVec3::ZERO;
        player.climb_m_s = 0.0;
        player.above_m = 0.0;
        player.speed_m_s = match play.on {
            On::Swing(_, seat) => {
                let (along_m_s, up_m_s) = thing.seats[seat.min(1)].speed_m_s();
                along_m_s.hypot(up_m_s) as f32
            }
            On::Slide(_, run) => run.speed_m_s as f32,
            _ => 0.0,
        };
    }

    /// One tick of the playgrounds.
    pub(super) fn step_playgrounds(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.playgrounds.rules.enabled < 0.5 {
            return;
        }
        if context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            self.settle_playgrounds();
            self.set_playgrounds_up(context);
        }
        if self.playgrounds.out.is_empty() {
            return;
        }
        // How hard each seat is pushed by the player on it.
        let mut pushed: BTreeMap<(Key, usize), f64> = BTreeMap::new();
        let on: Vec<PeerId> = (self.players.iter())
            .filter(|(_, player)| player.at_play.is_some())
            .map(|(peer, _)| *peer)
            .collect();
        for peer in &on {
            self.plays(*peer, inputs, dt, &mut pushed, context);
        }
        let keys: Vec<Key> = self.playgrounds.out.keys().copied().collect();
        for key in keys {
            self.step_thing(key, &pushed, dt, context);
        }
        for peer in on {
            self.show_at_play(peer);
        }
        let things = self.playgrounds.out.values();
        self.playgrounds.watch.visitors = things.filter(|it| it.visitor.is_some()).count();
        self.playgrounds.watch.things = (self.playgrounds.out.values())
            .map(|thing| {
                let leans = match thing.laid.kind {
                    PlaythingKind::Seesaw => [thing.plank.tilt_rad; 2],
                    _ => thing.seats.map(|seat| seat.angle_rad),
                };
                (thing.laid.kind, thing.foot(), thing.laid.heading_rad, leans)
            })
            .collect();
        context
            .world
            .insert_resource(self.playgrounds.watch.clone());
    }

    /// What a player on something does for a tick.
    fn plays(
        &mut self,
        peer: PeerId,
        inputs: &PlayerInputs,
        dt: f64,
        pushed: &mut BTreeMap<(Key, usize), f64>,
        context: &mut ServerContext<'_>,
    ) {
        let input = inputs.of(peer).copied().unwrap_or_default();
        let rules = self.playgrounds.rules;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let falls = player.composure.is_down() || !player.character.is_alive();
        let Some(play) = &mut player.at_play else {
            return;
        };
        let key = match play.on {
            On::Swing(key, _)
            | On::Slide(key, _)
            | On::Seesaw(key, _)
            | On::Bars(key, _)
            | On::Dome(key, _) => key,
            On::Branch(_) | On::Drain(_) | On::Mat(..) | On::Board(..) => return,
        };
        let there = play.shown.translation;
        if !self.playgrounds.out.contains_key(&key)
            || player.place.to_ecef().distance(there) > TAKEN_AWAY_M
        {
            player.at_play = None;
            return;
        }
        if falls || (input.jump && !matches!(play.on, On::Slide(..))) {
            self.gets_off(peer, true);
            return;
        }
        let push = if input.forward.abs() > PUSHES_FROM {
            f64::from(input.forward)
        } else {
            0.0
        };
        match &mut play.on {
            On::Swing(_, seat) | On::Seesaw(_, seat) => {
                pushed.insert((key, *seat), push);
            }
            On::Bars(_, along) => {
                if along.goes(push, rules.bars_m_s, dt) {
                    self.playgrounds.watch.bars += 1;
                    (context.ports.telemetry).log(
                        Severity::Info,
                        "play",
                        "a player went along all the bars",
                    );
                }
            }
            On::Dome(_, over) => {
                let round = f64::from(input.right);
                let was_on_top = over.is_on_top();
                if over.goes((push, round), rules.dome_m_s, dt) {
                    self.gets_off(peer, false);
                } else if over.is_on_top() && !was_on_top {
                    self.playgrounds.watch.domes += 1;
                }
            }
            On::Slide(_, run) => {
                if goes_down(run, &rules, dt) {
                    self.gets_off(peer, false);
                    self.playgrounds.watch.slides += 1;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a player came down a slide",
                    );
                }
            }
            On::Branch(_) | On::Drain(_) | On::Mat(..) | On::Board(..) => {}
        }
    }

    /// One tick of a thing: whoever of the town is there, and what moves on it.
    fn step_thing(
        &mut self,
        key: Key,
        pushed: &BTreeMap<(Key, usize), f64>,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.playgrounds.rules;
        let person_m = self.person_size();
        let by_player = [0, 1].map(|seat| pushed.get(&(key, seat)).copied());
        let has_player = by_player.iter().any(Option::is_some)
            || self.players.values().any(|player| {
                (player.at_play)
                    .is_some_and(|play| matches!(play.on, On::Slide(on, _) if on == key))
            });
        let tick = context.clock.tick().0;
        let seed = self.config.weather_seed ^ PLAYGROUND_SALT;
        let Some(thing) = self.playgrounds.out.get_mut(&key) else {
            return;
        };
        let mut rng = SeededRng::new(seed)
            .fork(u64::from(key.0.x) << 32 | u64::from(key.0.y))
            .fork(key.1 as u64)
            .fork(tick);
        if let Some(mut visitor) = thing.visitor.take() {
            let before = visitor.does;
            visitor.does = next(before, thing, &visitor, by_player, &rules, dt, &mut rng);
            if matches!(before, Does::Slides(_)) && matches!(visitor.does, Does::Rests(_)) {
                self.playgrounds.watch.slides_by_town += 1;
            }
            // Whoever is on the platform waits for the player before them.
            let waits = has_player
                && thing.laid.kind == PlaythingKind::Slide
                && matches!(visitor.does, Does::Slides(run) if run.gone_m < 0.1);
            if waits {
                visitor.does = before;
            }
            thing.visitor = Some(visitor);
        }
        // What moves.
        let by_town = thing.visitor.as_ref().map(|one| (one.seat, one.does));
        match thing.laid.kind {
            PlaythingKind::Swings => {
                for seat in 0..2 {
                    let was = thing.seats[seat];
                    let push = match by_town {
                        Some((its, Does::Swings(for_s))) if its == seat => {
                            Some(if for_s > 6.0 { 1.0 } else { -0.7 })
                        }
                        _ => by_player[seat],
                    };
                    match push {
                        Some(push) => thing.seats[seat].step(push, &rules, dt),
                        None => thing.seats[seat].step_empty(dt),
                    }
                    if was != thing.seats[seat]
                        && let Some(part) = thing.parts.get(seat)
                    {
                        let _ = context.world.insert(*part, thing.seat(seat));
                    }
                }
                if let Some((seat, Does::Swings(_))) = by_town {
                    let far = thing.seats[seat.min(1)].angle_rad.abs();
                    let most = &mut self.playgrounds.watch.swung_by_town_rad;
                    *most = most.max(far);
                }
            }
            PlaythingKind::Seesaw => {
                let was = thing.plank;
                let ends = [0, 1].map(|end| match (by_player[end], by_town) {
                    (Some(push), _) => (PLAYER_KG, push > 0.0),
                    (None, Some((its, Does::Sits))) if its == end => (VISITOR_KG, true),
                    _ => (0.0, false),
                });
                thing.plank.step(ends, &rules, dt);
                let comes_down = (0..2).any(|end| {
                    by_player[end].is_some() && thing.plank.is_down(end) && !was.is_down(end)
                });
                self.playgrounds.watch.ups_and_downs += u32::from(comes_down);
                if was != thing.plank
                    && let Some(part) = thing.parts.first()
                {
                    let _ = context.world.insert(*part, thing.plank());
                }
            }
            _ => {}
        }
        // And where whoever of the town is there is seen.
        let Some(visitor) = &thing.visitor else {
            return;
        };
        let ground_m = |at: Geodetic| {
            self.ground
                .surface_m(at.latitude_rad, at.longitude_rad, thing.laid.ground_m)
                .unwrap_or(thing.laid.ground_m)
        };
        let stands = |at: Spot, left_rad: f64| {
            let place = thing.at(at);
            let height_m = if at.2 > 0.0 {
                place.height_m
            } else {
                ground_m(place)
            };
            let place = Geodetic::new(place.latitude_rad, place.longitude_rad, height_m);
            Self::person_transform(place, thing.laid.heading_rad - left_rad)
        };
        let (shown, kind) = match visitor.does {
            Does::Rests(_) => {
                let (at, left_rad) = thing.rests_at(visitor.seat);
                (stands(at, left_rad), StandIn::Person)
            }
            Does::Swings(_) => thing.on_seat(visitor.seat),
            Does::Walks(gone_m) => match on_the_way_round(gone_m) {
                Some((at, way)) => (stands(at, way.1.atan2(way.0)), StandIn::Person),
                None => (stands(ROUND_A_SLIDE[5], 0.0), StandIn::Person),
            },
            Does::Slides(run) => (thing.on_chute(&run), StandIn::GoingDown),
            Does::Sits => (thing.on_plank(visitor.seat), StandIn::Riding),
        };
        let _ = context.world.insert(visitor.entity, shown);
        let look = Appearance::figure(kind, person_m, visitor.color);
        if context.world.get::<Appearance>(visitor.entity) != Some(&look) {
            let _ = context.world.insert(visitor.entity, look);
        }
    }

    /// Learns of the playgrounds in the tiles that are here.
    fn settle_playgrounds(&mut self) {
        let count = self.ground.built_tiles().count();
        let mut tiles = self.ground.built_tiles();
        if count == self.playgrounds.settled.len()
            && tiles.all(|tile| self.playgrounds.settled.contains(&tile.id))
        {
            return;
        }
        // A tile whose things are known is not looked over again.
        let here: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        self.playgrounds
            .all
            .retain(|((tile, _), _)| here.contains(tile));
        for tile in self.ground.built_tiles() {
            if !self.playgrounds.settled.contains(&tile.id) {
                let found = ow_built::playthings(tile).into_iter().enumerate();
                (self.playgrounds.all)
                    .extend(found.map(|(index, thing)| ((tile.id, index), thing)));
            }
        }
        self.playgrounds.settled = here;
    }

    /// Sets up what is near players, has people come to it and go home, and takes the rest
    /// away.
    fn set_playgrounds_up(&mut self, context: &mut ServerContext<'_>) {
        if self.playgrounds.all.is_empty() && self.playgrounds.out.is_empty() {
            return;
        }
        let local_hours = self.local_hours(context.clock.simulated_seconds());
        let day = (local_hours / 24.0).floor() as i64;
        let rules = self.playgrounds.rules;
        let is_day = (rules.from_hour..rules.until_hour).contains(&local_hours.rem_euclid(24.0));
        let wet: Vec<Key> = (self.playgrounds.out.iter())
            .filter(|(_, thing)| {
                self.weather_near(thing.foot().to_ecef()).rain_mm_h >= RAINED_OFF_MM_H
            })
            .map(|(key, _)| *key)
            .collect();
        let watchers = self.watchers();
        let away_m = |at: Geodetic| {
            let at = at.to_ecef();
            let far = watchers.iter().map(|watcher| watcher.distance(at));
            far.fold(f64::MAX, f64::min)
        };
        let here = &self.playgrounds.settled;
        let gone: Vec<Key> = (self.playgrounds.out.iter())
            .filter(|(key, thing)| away_m(thing.foot()) > TAKEN_BEYOND_M || !here.contains(&key.0))
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            if let Some(thing) = self.playgrounds.out.remove(&key) {
                thing.vanish(context.world);
            }
        }
        for (key, laid) in &self.playgrounds.all {
            if self.playgrounds.out.contains_key(key) {
                continue;
            }
            let mut thing = Thing {
                laid: *laid,
                parts: Vec::new(),
                seats: [SeatSwing::default(); 2],
                plank: SeesawPlank::default(),
                visitor: None,
                day: day - 1,
            };
            let foot = thing.foot();
            if away_m(foot) > SET_UP_WITHIN_M || Self::is_ceded(&self.ceded, foot.to_ecef()) {
                continue;
            }
            match laid.kind {
                PlaythingKind::Swings => {
                    for seat in 0..2 {
                        let look = model(Prop::SwingSeat, laid.color);
                        let part = spawn_replicated(context.world, thing.seat(seat), look).0;
                        thing.parts.push(part);
                    }
                }
                PlaythingKind::Seesaw => {
                    let look = model(Prop::SeesawPlank, laid.color);
                    let part = spawn_replicated(context.world, thing.plank(), look).0;
                    thing.parts.push(part);
                }
                _ => {}
            }
            self.playgrounds.out.insert(*key, thing);
        }
        let person_m = self.person_size();
        let seed = self.config.weather_seed ^ PLAYGROUND_SALT;
        for (key, thing) in &mut self.playgrounds.out {
            let is_open = is_day && !wet.contains(key);
            let rests = matches!(&thing.visitor, Some(one) if matches!(one.does, Does::Rests(_)));
            if !is_open
                && rests
                && away_m(thing.foot()) > STAY_WITHIN_M
                && let Some(visitor) = thing.visitor.take()
            {
                context.world.despawn(visitor.entity);
            }
            if !is_open || thing.day == day || thing.visitor.is_some() {
                continue;
            }
            thing.day = day;
            let mut rng = SeededRng::new(seed)
                .fork(u64::from(key.0.x) << 32 | u64::from(key.0.y))
                .fork(key.1 as u64)
                .fork(day as u64);
            let (share, what) = match thing.laid.kind {
                PlaythingKind::Dome | PlaythingKind::Bars => continue,
                PlaythingKind::Seesaw => (rules.waits_share, "waits by a seesaw"),
                PlaythingKind::Swings => (rules.used_share, "is at the swings"),
                _ => (rules.used_share, "is at a slide"),
            };
            if !rng.chance(share) {
                continue;
            }
            let color = COATS[rng.index(COATS.len())];
            let seat = match thing.laid.kind {
                PlaythingKind::Seesaw => 1,
                PlaythingKind::Swings => rng.index(2),
                _ => 0,
            };
            let (at, left_rad) = thing.rests_at(seat);
            let stands = Self::person_transform(thing.at(at), thing.laid.heading_rad - left_rad);
            let look = Appearance::figure(StandIn::Person, person_m, color);
            thing.visitor = Some(Visitor {
                entity: spawn_replicated(context.world, stands, look).0,
                color,
                seat,
                does: Does::Rests(rules.rests_least_s * rng.next_f64()),
            });
            let foot = thing.foot();
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "somebody {what} at {:.6}, {:.6}",
                    foot.latitude_deg(),
                    foot.longitude_deg()
                ),
            );
        }
    }
}

/// One tick down a slide. Returns whether they have come to its end.
fn goes_down(run: &mut SlideRun, rules: &PlaygroundRules, dt: f64) -> bool {
    let (down_rad, before_m, long_m) = chute();
    if run.gone_m < before_m {
        // They push themselves over the edge.
        run.gone_m += run.speed_m_s * dt;
        return false;
    }
    run.step(down_rad, before_m + long_m, rules, dt)
}

/// What somebody of the town does after a tick of what they did.
fn next(
    does: Does,
    thing: &Thing,
    visitor: &Visitor,
    by_player: [Option<f64>; 2],
    rules: &PlaygroundRules,
    dt: f64,
    rng: &mut SeededRng,
) -> Does {
    let taken = by_player[visitor.seat.min(1)].is_some();
    let company = by_player[1 - visitor.seat.min(1)].is_some();
    let mut rests = || {
        let more_s = (rules.rests_most_s - rules.rests_least_s).max(0.0);
        Does::Rests(rules.rests_least_s + more_s * rng.next_f64())
    };
    match (thing.laid.kind, does) {
        (PlaythingKind::Seesaw, Does::Rests(_)) if company && !taken => Does::Sits,
        (PlaythingKind::Seesaw, Does::Sits) if !company => rests(),
        (PlaythingKind::Seesaw, _) => does,
        (PlaythingKind::Swings, Does::Rests(left_s)) if left_s <= 0.0 && !taken => {
            let (least, most) = SWINGS_FOR_S;
            Does::Swings(least + (most - least) * rng.next_f64())
        }
        (_, Does::Rests(left_s)) if left_s <= 0.0 && thing.laid.kind == PlaythingKind::Slide => {
            Does::Walks(0.0)
        }
        (_, Does::Rests(left_s)) => Does::Rests((left_s - dt).max(0.0)),
        (_, Does::Swings(left_s)) => {
            let seat = thing.seats[visitor.seat.min(1)];
            if left_s < 0.0 && seat.highest_rad() < SITS_STILL_RAD {
                rests()
            } else {
                Does::Swings(left_s - dt)
            }
        }
        (_, Does::Walks(gone_m)) => {
            if on_the_way_round(gone_m).is_none() {
                Does::Slides(SlideRun::default())
            } else {
                Does::Walks(gone_m + WALKS_M_S * dt)
            }
        }
        (_, Does::Slides(mut run)) => {
            if goes_down(&mut run, rules, dt) {
                rests()
            } else {
                Does::Slides(run)
            }
        }
        (_, Does::Sits) => rests(),
    }
}
