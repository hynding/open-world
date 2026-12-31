//! Where something is put down: what a look meets, and where a thing goes there.

use super::own::{Own, boxes_of, reaches_of};
use crate::LandmarkModel;
use crate::mods::landmark_of;
use ow_assembly::{PieceShape, Solid};
use ow_built::Added;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Vec3};
use ow_mods::{Content, Does, Layout, Put};
use ow_props::Prop;

/// How far away something can be aimed at, in metres.
pub(super) const REACH_M: f64 = 160.0;
/// How far apart the ground is looked at along a look, as a share of how far that is, and at
/// least, in metres.
const STEP_SHARE: f64 = 0.02;
const STEP_LEAST_M: f64 = 0.4;
/// How many times the place where a look meets the ground is halved.
const HALVINGS: u32 = 10;
/// A side that looks up by more than this is one to stand on: the upward part of what is one
/// metre long and looks away from it.
const LEVEL_FROM: f64 = 0.7;
/// What stands in line does so by this much, in metres.
pub(super) const GRID_M: f64 = 0.5;
/// Something that is smaller than `SMALL_M` metres across and along does so by this much, so
/// that several find room on a table.
const SMALL_GRID_M: f64 = 0.1;
const SMALL_M: f32 = 0.5;
/// What is met this near a flat roof is met on it, in metres.
const ON_TOP_WITHIN_M: f64 = 0.4;
/// The box somebody fills, in metres.
const PERSON_M: Vec3 = Vec3::new(0.6, 1.8, 0.6);
/// How high the seat is that somebody sits on, in metres.
const SEAT_M: f64 = 0.45;

/// How high the ground is somewhere, in metres above the ellipsoid, given the latitude and the
/// longitude in radians.
pub(crate) type GroundM<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// What there is of the map where a place is built.
#[derive(Clone, Copy)]
pub(crate) struct Site<'a> {
    /// How high the ground is.
    pub(crate) ground_m: GroundM<'a>,
    /// How far from one place towards another the first wall or roof of the map is, in metres.
    pub(crate) wall_m: &'a dyn Fn(Geodetic, Geodetic) -> Option<f64>,
    /// How high the flat roof or the deck is, in metres above the ellipsoid, that somebody
    /// stands on whose feet are at a place.
    pub(crate) top_m: &'a dyn Fn(Geodetic) -> Option<f64>,
    /// What of the map's own a look from an eye along one metre of the way meets first within
    /// so many metres.
    pub(crate) own: &'a dyn Fn(DVec3, DVec3, f64) -> Option<Own>,
    /// Whether something of the map that was put down is drawn where it is.
    pub(crate) stands: &'a dyn Fn(&Added) -> bool,
}

/// What a look meets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Met {
    /// Where, in Earth-centred metres.
    at: DVec3,
    /// How far away, in metres.
    pub(super) far_m: f64,
    /// The thing of the layout it is part of, by its number, or the ground.
    pub(crate) item: Option<usize>,
    /// Whether it is a building of the map.
    is_map: bool,
    /// The way its side looks, by the axes of the place, one metre long.
    out: DVec3,
}

/// An eye nearer than this to what is put down is taken to be in it, in metres.
const TOUCHES_M: f64 = 0.4;
/// How far from it the eye goes, as a share of its longest side, and in what steps of so many
/// metres that is looked for.
const SEEN_FROM_SHARE: f64 = 1.2;
const OUT_STEPS: u32 = 160;
const OUT_STEP_M: f64 = 0.5;

/// The box round a piece of something that is put down, in the world.
#[derive(Debug, Clone)]
struct Block {
    /// The thing, by its number.
    item: usize,
    frame: LocalFrame,
    turn: DQuat,
    solid: Solid,
    /// The model of the library that is in it, if any. The box of a chair is mostly air.
    prop: Option<Prop>,
}

/// The boxes round everything that is put down.
#[derive(Debug, Clone, Default)]
pub(super) struct Blocks(Vec<Block>);

/// Where the foot of something is, once the ground there is known.
pub(crate) fn foot_of(put: &Put, ground_m: GroundM<'_>) -> Option<Geodetic> {
    let foot = Geodetic::from_degrees(put.at_deg.0, put.at_deg.1, 0.0);
    // What is like the map's says itself how high it is.
    if let Content::Map { base_m, .. } = &put.content {
        return Some(Geodetic {
            height_m: *base_m,
            ..foot
        });
    }
    let height_m = ground_m(foot.latitude_rad, foot.longitude_rad)? + put.raised_m;
    Some(Geodetic { height_m, ..foot })
}

/// What a thing looks like as it is put up. `None` for somebody.
pub(crate) fn shape_of(layout: &Layout, put: &Put) -> Option<LandmarkModel> {
    let Content::Thing(word) = &put.content else {
        return None;
    };
    let model = layout.model(word)?;
    Some(landmark_of(&model.as_put_up(put.sized as f32, put.color)))
}

/// How far something reaches from its foot along each of its own axes, in metres.
fn reaches_m(layout: &Layout, put: &Put) -> (Vec3, Vec3) {
    let model = match &put.content {
        Content::Thing(word) => layout.model(word),
        Content::Map { thing, .. } => return reaches_of(&boxes_of(thing)),
        Content::Person { .. } | Content::Without(_) => None,
    };
    match model {
        Some(model) => {
            let (low, high) = model.bounds_m();
            (low * put.sized as f32, high * put.sized as f32)
        }
        None => {
            let half = Vec3::new(PERSON_M.x, 0.0, PERSON_M.z) * 0.5;
            (-half, half + Vec3::Y * PERSON_M.y)
        }
    }
}

/// Where an eye goes that something was put down around, so that it can be seen: back the way
/// it does not look until it is out, and a little further for a larger thing. `None` for an eye
/// that is outside already.
pub(super) fn out_of(
    layout: &Layout,
    put: &Put,
    eye: DVec3,
    back: DVec3,
    ground_m: GroundM<'_>,
) -> Option<DVec3> {
    let frame = LocalFrame::at(foot_of(put, ground_m)?);
    let own = turned(put.facing_deg).inverse();
    let (low, high) = reaches_m(layout, put);
    let size_m = (high - low).as_dvec3();
    let is_in = |at: DVec3, room_m: f64| {
        let at = own.rotate(frame.to_local(at));
        let (low, high) = (low.as_dvec3(), high.as_dvec3());
        (at.x > low.x - room_m && at.x < high.x + room_m)
            && (at.y > low.y - room_m && at.y < high.y + room_m)
            && (at.z > low.z - room_m && at.z < high.z + room_m)
    };
    if !is_in(eye, TOUCHES_M) {
        return None;
    }
    let room_m = size_m.x.max(size_m.y).max(size_m.z) * SEEN_FROM_SHARE;
    (1..=OUT_STEPS)
        .map(|step| eye + back * (f64::from(step) * OUT_STEP_M))
        .find(|at| !is_in(*at, room_m))
}

/// How something that faces so is turned in the frame of its foot.
fn turned(facing_deg: f64) -> DQuat {
    DQuat::from_rotation_y(-facing_deg.to_radians())
}

impl Blocks {
    /// Those of everything in a layout but the thing of one number.
    pub(super) fn of(layout: &Layout, but: Option<usize>, ground_m: GroundM<'_>) -> Self {
        let mut blocks = Vec::new();
        for (number, put) in layout.puts().iter().enumerate() {
            let Some(foot) = foot_of(put, ground_m).filter(|_| Some(number) != but) else {
                continue;
            };
            let (frame, turn) = (LocalFrame::at(foot), turned(put.facing_deg));
            let model = match &put.content {
                Content::Thing(word) => layout.model(word),
                Content::Person { .. } => None,
                // There is nothing to meet where something was.
                Content::Without(_) => continue,
                Content::Map { thing, .. } => {
                    let boxes = boxes_of(thing).into_iter();
                    blocks.extend(boxes.map(|solid| Block {
                        item: number,
                        frame,
                        turn,
                        solid,
                        prop: None,
                    }));
                    continue;
                }
            };
            match model {
                Some(model) => {
                    let sized = put.sized as f32;
                    blocks.extend(model.pieces.iter().map(|piece| {
                        let mut solid = Solid::of(piece);
                        solid.middle *= sized;
                        solid.half *= sized;
                        Block {
                            item: number,
                            frame,
                            turn,
                            solid,
                            prop: match piece.shape {
                                PieceShape::Prop(prop) => Some(prop),
                                _ => None,
                            },
                        }
                    }));
                }
                None => {
                    let (low, high) = reaches_m(layout, put);
                    let solid = Solid {
                        middle: (low + high) * 0.5,
                        rotation: ow_math::Quat::IDENTITY,
                        half: (high - low) * 0.5,
                    };
                    blocks.push(Block {
                        item: number,
                        frame,
                        turn,
                        solid,
                        prop: None,
                    });
                }
            }
        }
        Self(blocks)
    }

    /// The nearest of them along a look of so many metres. A model of the library is met where
    /// its own faces are, or with `anywhere` as soon as its box is.
    fn met(&self, eye: DVec3, along: DVec3, far_m: f64, anywhere: bool) -> Option<Met> {
        let mut nearest: Option<Met> = None;
        for block in &self.0 {
            let (frame, turn, solid) = (&block.frame, block.turn, &block.solid);
            let own = turn.inverse();
            let (from, to) = (
                own.rotate(frame.to_local(eye)),
                own.rotate(frame.to_local(eye + along * far_m)),
            );
            let Some(mut entered) = enters(solid, from, to) else {
                continue;
            };
            if let Some(prop) = block.prop.filter(|_| !anywhere) {
                let Some(face) = meets_model(prop, solid, from, to) else {
                    continue;
                };
                entered = face;
            }
            let (share, side) = entered;
            let far_m = far_m * share;
            if nearest.is_none_or(|met| far_m < met.far_m) {
                nearest = Some(Met {
                    at: eye + along * far_m,
                    far_m,
                    item: Some(block.item),
                    is_map: false,
                    out: turn.rotate(side),
                });
            }
        }
        nearest
    }
}

/// The share of the way from one place to another at which a box is entered, and the way the
/// side looks through which that is.
pub(super) fn enters(solid: &Solid, from: DVec3, to: DVec3) -> Option<(f64, DVec3)> {
    let back = solid.rotation.inverse();
    let own = |at: DVec3| {
        back.rotate((at - solid.middle.as_dvec3()).as_vec3())
            .as_dvec3()
    };
    let (start, end, half) = (own(from), own(to), solid.half.as_dvec3());
    let way = end - start;
    let (mut enters, mut leaves) = (f64::MIN, f64::MAX);
    let mut side = DVec3::Y;
    for (start, way, half, axis) in [
        (start.x, way.x, half.x, DVec3::X),
        (start.y, way.y, half.y, DVec3::Y),
        (start.z, way.z, half.z, DVec3::Z),
    ] {
        if way.abs() < 1e-9 {
            if start.abs() > half {
                return None;
            }
            continue;
        }
        let (a, b) = ((-half - start) / way, (half - start) / way);
        if a.min(b) > enters {
            enters = a.min(b);
            side = axis * -way.signum();
        }
        leaves = leaves.min(a.max(b));
    }
    let is_met = enters <= leaves && (0.0..=1.0).contains(&enters);
    is_met.then(|| (enters, solid.rotation.rotate(side.as_vec3()).as_dvec3()))
}

/// The share of the way from one place to another at which a model of the library is met that
/// fills a box, and the way the face looks that is met there.
fn meets_model(prop: Prop, solid: &Solid, from: DVec3, to: DVec3) -> Option<(f64, DVec3)> {
    let it = prop.measure();
    let (middle, made) = ((it.low + it.high) * 0.5, (it.high - it.low).to_array());
    let [x, y, z] = solid.half.to_array();
    let times = |half: f32, made: f32| f64::from(half) * 2.0 / f64::from(made.max(1e-6));
    let times = DVec3::new(times(x, made[0]), times(y, made[1]), times(z, made[2]));
    let back = solid.rotation.inverse();
    // By the axes of the model, in its own size.
    let own = |at: DVec3| {
        let at = back.rotate((at - solid.middle.as_dvec3()).as_vec3());
        let at = at.as_dvec3();
        DVec3::new(at.x / times.x, at.y / times.y, at.z / times.z) + middle.as_dvec3()
    };
    let start = own(from);
    let way = own(to) - start;
    let shape = prop.shape();
    let corner = |index: u32| {
        let at = shape.positions.get(index as usize);
        at.map_or(DVec3::ZERO, |at| Vec3::from_array(*at).as_dvec3())
    };
    let mut nearest: Option<(f64, DVec3)> = None;
    for triangle in shape.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(corner);
        let (ab, ac) = (b - a, c - a);
        let across = way.cross(ac);
        let slant = ab.dot(across);
        if slant.abs() < 1e-15 {
            continue;
        }
        let off = start - a;
        let u = off.dot(across) / slant;
        let over = off.cross(ab);
        let v = way.dot(over) / slant;
        let share = ac.dot(over) / slant;
        let is_met = u >= 0.0 && v >= 0.0 && u + v <= 1.0 && (0.0..=1.0).contains(&share);
        if is_met && nearest.is_none_or(|(before, _)| share < before) {
            let out = ab.cross(ac);
            nearest = Some((share, out * -out.dot(way).signum()));
        }
    }
    let (share, out) = nearest?;
    let out = DVec3::new(out.x / times.x, out.y / times.y, out.z / times.z);
    let out = out.try_normalize()?;
    Some((share, solid.rotation.rotate(out.as_vec3()).as_dvec3()))
}

/// What a look from `eye` meets, one metre of which is `along`: something that is put down, or
/// the ground, or a building of the map. Whoever holds nothing is looking for something to
/// take, and need not aim at a thin leg of it.
pub(super) fn meet(
    eye: DVec3,
    along: DVec3,
    blocks: &Blocks,
    site: &Site<'_>,
    is_holding: bool,
) -> Option<Met> {
    let ground_m = site.ground_m;
    let over_m = |far_m: f64| {
        let at = Geodetic::from_ecef(eye + along * far_m);
        Some(at.height_m - ground_m(at.latitude_rad, at.longitude_rad)?)
    };
    let mut before_m = 0.0;
    let mut ground = None;
    while before_m < REACH_M {
        let next_m = before_m + (before_m * STEP_SHARE).max(STEP_LEAST_M);
        if over_m(next_m).is_some_and(|over_m| over_m <= 0.0) {
            let (mut above, mut below) = (before_m, next_m);
            for _ in 0..HALVINGS {
                let middle = (above + below) * 0.5;
                if over_m(middle).is_some_and(|over_m| over_m <= 0.0) {
                    below = middle;
                } else {
                    above = middle;
                }
            }
            ground = Some(below);
            break;
        }
        before_m = next_m;
    }
    let ground = ground.map(|far_m| Met {
        at: eye + along * far_m,
        far_m,
        item: None,
        is_map: false,
        out: DVec3::Y,
    });
    let far_m = ground.map_or(REACH_M, |met| met.far_m);
    let end = Geodetic::from_ecef(eye + along * far_m);
    let wall = (site.wall_m)(Geodetic::from_ecef(eye), end).filter(|wall_m| *wall_m < far_m);
    let wall = wall.map(|far_m| {
        let at = eye + along * far_m;
        let place = Geodetic::from_ecef(at);
        let is_top = (site.top_m)(place)
            .is_some_and(|top_m| (top_m - place.height_m).abs() < ON_TOP_WITHIN_M);
        // Off a wall it is the ground before it that something stands on.
        let back = LocalFrame::at(place).direction_to_local(along * -1.0);
        let back = DVec3::new(back.x, 0.0, back.z).try_normalize();
        Met {
            at,
            far_m,
            item: None,
            is_map: true,
            out: if is_top {
                DVec3::Y
            } else {
                back.unwrap_or(DVec3::Y)
            },
        }
    });
    let far_m = wall.map_or(far_m, |met| met.far_m);
    let exactly = blocks.met(eye, along, far_m, false);
    let roughly = || {
        let looks_for = !is_holding && exactly.is_none();
        looks_for
            .then(|| blocks.met(eye, along, far_m, true))
            .flatten()
    };
    exactly.or_else(roughly).or(wall).or(ground)
}

/// Moves a place on to the lines that the first thing of a layout begins, so many metres
/// apart.
fn in_line(at: DVec3, layout: &Layout, but: Option<usize>, grid_m: f64) -> DVec3 {
    let first = (layout.puts().iter().enumerate())
        .find(|(number, put)| Some(*number) != but && !put.content.is_of_map())
        .map(|(_, put)| put);
    let Some(first) = first else {
        return at;
    };
    let height_m = Geodetic::from_ecef(at).height_m;
    let frame = LocalFrame::at(Geodetic::from_degrees(
        first.at_deg.0,
        first.at_deg.1,
        height_m,
    ));
    let turn = turned(first.facing_deg);
    let own = turn.inverse().rotate(frame.to_local(at));
    let step = |value: f64| (value / grid_m).round() * grid_m;
    let own = DVec3::new(step(own.x), own.y, step(own.z));
    frame.to_world(turn.rotate(own))
}

/// Where a thing goes that is held at what a look met: on the ground, on top of what is there,
/// or beside it. Gives the place in degrees and how far over the ground its foot is, in metres.
pub(super) fn goes(
    met: &Met,
    held: &Put,
    layout: &Layout,
    but: Option<usize>,
    lines_up: bool,
    ground_m: GroundM<'_>,
) -> Option<((f64, f64), f64)> {
    let mut at = met.at;
    let beside = met.item.and_then(|item| layout.puts().get(item));
    let is_top = met.out.y >= LEVEL_FROM;
    if (beside.is_some() || met.is_map) && !is_top {
        // As far away from that side as it reaches itself.
        let level = DVec3::new(met.out.x, 0.0, met.out.z);
        let level = level.try_normalize().unwrap_or(DVec3::ZERO);
        let own = turned(held.facing_deg).inverse().rotate(level);
        let (low, high) = reaches_m(layout, held);
        let across =
            |way: f64, low: f32, high: f32| way * f64::from(if way > 0.0 { low } else { high });
        let back_m = across(own.x, low.x, high.x) + across(own.z, low.z, high.z);
        let frame = LocalFrame::at(Geodetic::from_ecef(at));
        at = frame.to_world(level * -back_m);
    }
    if lines_up {
        let (low, high) = reaches_m(layout, held);
        let is_small = (high.x - low.x).max(high.z - low.z) < SMALL_M;
        let grid_m = if is_small { SMALL_GRID_M } else { GRID_M };
        at = in_line(at, layout, but, grid_m);
    }
    let place = Geodetic::from_ecef(at);
    let ground_m = ground_m(place.latitude_rad, place.longitude_rad)?;
    let raised_m = match beside {
        _ if is_top && (beside.is_some() || met.is_map) => {
            let sits = matches!(
                held.content,
                Content::Person {
                    does: Does::Sits,
                    ..
                }
            );
            let over_m = Geodetic::from_ecef(met.at).height_m - ground_m;
            // Whoever sits has their seat there and not their feet.
            if sits { over_m - SEAT_M } else { over_m }.max(0.0)
        }
        Some(beside) => beside.raised_m,
        None => 0.0,
    };
    let at_deg = (
        place.latitude_rad.to_degrees(),
        place.longitude_rad.to_degrees(),
    );
    Some((at_deg, raised_m))
}
