//! What the map has of its own where somebody builds, to be taken in hand like anything else.

use super::aim::enters;
use ow_assembly::Solid;
use ow_built::{Added, FittingKind, GeoPoint, MapThing, Shell, TakenKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Quat, Vec3};
use ow_mods::{Content, Put};

/// How thick the walls and the roof of a building are taken to be, from their middle, in metres.
const HALF_WALL_M: f32 = 0.12;
/// A wall shorter than this is not looked at by itself, in metres.
const SHORT_WALL_M: f64 = 0.25;
/// How far a thin post reaches to each side at the least, in metres, so that it can be aimed at.
const POST_M: f32 = 0.2;
/// How much of the width of a crown its box has, and from what share of the height it goes up.
const CROWN_SHARE: f32 = 0.65;
const CROWN_FROM: f32 = 0.35;

/// Something the map has, as a look meets it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Own {
    /// What says that it is taken away.
    pub(crate) without: Put,
    /// It as it would be put down again where it is. `None` for what cannot be: a fence.
    pub(crate) put: Option<Put>,
    /// What people call it.
    pub(crate) name: &'static str,
    /// Where its foot is, and which way it faces, in degrees.
    pub(crate) foot: Geodetic,
    pub(crate) facing_deg: f64,
    /// The boxes it fills, by its own axes.
    pub(crate) boxes: Vec<Solid>,
    /// How far away it is met, in metres.
    pub(crate) far_m: f64,
}

/// What says that something of the map at a place is taken away.
pub(crate) fn without(kind: TakenKind, at: GeoPoint) -> Put {
    Put {
        content: Content::Without(kind),
        at_deg: (at.latitude_deg, at.longitude_deg),
        facing_deg: 0.0,
        raised_m: 0.0,
        sized: 1.0,
        color: None,
    }
}

/// Something of the map where it is put down.
pub(crate) fn put_of(added: &Added) -> Put {
    Put {
        content: Content::Map {
            thing: added.thing.clone(),
            base_m: added.base_m,
        },
        at_deg: (added.at.latitude_deg, added.at.longitude_deg),
        facing_deg: added.facing_rad.to_degrees().rem_euclid(360.0),
        raised_m: 0.0,
        sized: 1.0,
        color: None,
    }
}

/// What a put of the map is among the changes. `None` for what is none of it.
pub(crate) fn added_of(put: &Put) -> Option<Added> {
    let Content::Map { thing, base_m } = &put.content else {
        return None;
    };
    Some(Added {
        thing: thing.clone(),
        at: GeoPoint::new(put.at_deg.1, put.at_deg.0),
        base_m: *base_m,
        facing_rad: put.facing_deg.to_radians(),
    })
}

fn upright(half_x: f32, half_z: f32, from_m: f32, to_m: f32) -> Solid {
    Solid {
        middle: Vec3::Y * ((from_m + to_m) * 0.5),
        rotation: Quat::IDENTITY,
        half: Vec3::new(
            half_x.max(POST_M),
            (to_m - from_m).abs() * 0.5,
            half_z.max(POST_M),
        ),
    }
}

/// The box round the wall or the length of a fence between two places that stands upright: they
/// are its corners at the ground, by the axes of its foot.
pub(crate) fn wall_box(from: DVec3, to: DVec3, height_m: f64) -> Option<Solid> {
    let way = DVec3::new(to.x - from.x, 0.0, to.z - from.z);
    let long_m = way.length();
    if long_m < SHORT_WALL_M {
        return None;
    }
    let middle = (from + to) * 0.5 + DVec3::Y * (height_m * 0.5);
    Some(Solid {
        middle: middle.as_vec3(),
        rotation: Quat::from_rotation_y((-way.z).atan2(way.x) as f32),
        half: Vec3::new(
            (long_m * 0.5) as f32,
            ((height_m + (to.y - from.y).abs()) * 0.5) as f32,
            HALF_WALL_M,
        ),
    })
}

/// The boxes round the walls of a building and one over them round its roof.
fn boxes_of_shell(shell: &Shell) -> Vec<Solid> {
    let corners: Vec<DVec3> = (shell.outline_m.iter())
        .map(|(east, north)| DVec3::new(*east, 0.0, -*north))
        .collect();
    let next = corners.iter().cycle().skip(1);
    let walls = || corners.iter().zip(next.clone());
    let mut boxes: Vec<Solid> = walls()
        .filter_map(|(a, b)| wall_box(*a, *b, shell.height_m.into()))
        .collect();
    let longest = walls().max_by(|a, b| a.0.distance(*a.1).total_cmp(&b.0.distance(*b.1)));
    let Some(ahead) = longest.and_then(|(a, b)| (*b - *a).try_normalize()) else {
        return boxes;
    };
    let aside = DVec3::new(-ahead.z, 0.0, ahead.x);
    let reaches = |axis: DVec3| {
        corners
            .iter()
            .fold((f64::MAX, f64::MIN), |(low, high), at| {
                (low.min(at.dot(axis)), high.max(at.dot(axis)))
            })
    };
    let (long, wide) = (reaches(ahead), reaches(aside));
    let half_up = (shell.roof_height_m * 0.5).max(HALF_WALL_M);
    let middle = ahead * ((long.0 + long.1) * 0.5) + aside * ((wide.0 + wide.1) * 0.5);
    boxes.push(Solid {
        middle: middle.as_vec3() + Vec3::Y * (shell.height_m + half_up),
        rotation: Quat::from_rotation_y((-ahead.z).atan2(ahead.x) as f32),
        half: Vec3::new(
            ((long.1 - long.0) * 0.5) as f32,
            half_up,
            ((wide.1 - wide.0) * 0.5) as f32,
        ),
    });
    boxes
}

/// The boxes that something of the map fills: X to the right of the way it faces, and Z back.
pub(crate) fn boxes_of(thing: &MapThing) -> Vec<Solid> {
    match thing {
        MapThing::Building(shell) => boxes_of_shell(shell),
        MapThing::Tree {
            height_m, crown_m, ..
        } => {
            let half_m = crown_m * CROWN_SHARE;
            vec![
                upright(POST_M, POST_M, 0.0, *height_m * CROWN_FROM),
                upright(half_m, half_m, *height_m * CROWN_FROM, *height_m),
            ]
        }
        MapThing::Light { height_m, .. } => vec![upright(POST_M, POST_M, 0.0, *height_m)],
        MapThing::Fitting { kind, .. } => {
            let (long, wide, high) = FittingKind::size_m(*kind);
            vec![upright(
                long as f32 * 0.5,
                wide as f32 * 0.5,
                0.0,
                high as f32,
            )]
        }
    }
}

/// How far some boxes reach from their foot along each axis, in metres: the lowest corner and
/// the highest.
pub(crate) fn reaches_of(boxes: &[Solid]) -> (Vec3, Vec3) {
    let mut reach = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
    for solid in boxes {
        for corner in 0..8_u8 {
            let side = |bit: u8, half: f32| if corner & bit == 0 { -half } else { half };
            let half = solid.half;
            let at = Vec3::new(side(1, half.x), side(2, half.y), side(4, half.z));
            let at = solid.middle + solid.rotation.rotate(at);
            reach = (reach.0.min(at), reach.1.max(at));
        }
    }
    if boxes.is_empty() {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    reach
}

/// How far along a look, in metres, one of some boxes is met that stand on a foot and face some
/// way, in degrees, if any is within `far_m`.
pub(crate) fn meets(
    boxes: &[Solid],
    (foot, facing_deg): (Geodetic, f64),
    (eye, along): (DVec3, DVec3),
    far_m: f64,
) -> Option<f64> {
    let frame = LocalFrame::at(foot);
    let own = DQuat::from_rotation_y(facing_deg.to_radians());
    let (from, to) = (
        own.rotate(frame.to_local(eye)),
        own.rotate(frame.to_local(eye + along * far_m)),
    );
    (boxes.iter())
        .filter_map(|solid| enters(solid, from, to))
        .map(|(share, _)| share * far_m)
        .min_by(f64::total_cmp)
}
