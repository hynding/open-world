//! Animals whose bodies move: those that go on four legs step with them, look about and
//! feed, birds beat their wings, glide and lean into their turns, and those of the sea beat
//! their tails.
//!
//! All of it is worked out where it is drawn. What is sent of an animal is only where it is,
//! which way it faces and what it is, and how it moves follows from that and from who looks
//! at it.

mod birds;
mod builds;
mod four_legged;
mod motion;
mod paces;
mod stride;
mod swimmers;

pub(crate) use motion::Motion;
#[cfg(test)]
pub(crate) use paces::tests::steps_along;
pub(crate) use paces::{hangs, leaps};
pub(crate) use stride::{Stride, Way, set_down};

use birds::WingPart;
use four_legged::LimbPart;
use ow_math::{Transform, Vec3};
use ow_port_render::MeshData;
use ow_session::StandIn;
use swimmers::{SwimPart, Swimmer};

/// A part of an animal that moves by itself, hanging from its joint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum BeastPart {
    /// Of one on four legs.
    Limb(builds::Make, LimbPart),
    /// Of a bird.
    Wing(birds::Sort, WingPart),
    /// A leg of a bird that goes on foot, and whether it is the right one.
    Shank(birds::Sort, bool),
    /// Of one that swims.
    Swims(Swimmer, SwimPart),
}

impl BeastPart {
    /// The part, with its joint at the origin, of an animal whose colour is this.
    pub(crate) fn mesh(self, color: [f32; 4]) -> MeshData {
        match self {
            Self::Limb(make, part) => make.build().part(part, color),
            Self::Wing(sort, part) => sort.build().wing(part, color),
            Self::Shank(sort, _) => sort.build().shank(),
            Self::Swims(swimmer, part) => swimmer.body().part(part, color),
        }
    }
}

/// Whether figures of a kind are drawn from parts that move.
pub(crate) fn is_beast(kind: StandIn) -> bool {
    kind == StandIn::Bird || Swimmer::of(kind).is_some() || builds::of(kind, Vec3::ONE).is_some()
}

/// Whether a figure of a kind and a size is an animal on four legs of this sort.
pub(crate) fn is_four_legged(kind: StandIn, size: Vec3) -> bool {
    builds::of(kind, size).is_some()
}

/// Adds what of an animal of `size` metres does not move by itself, over the ground at
/// `floor`. Returns whether it is an animal of this sort.
pub(crate) fn push_beast(
    mesh: &mut MeshData,
    kind: StandIn,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
) -> bool {
    if kind == StandIn::Bird {
        let sort = birds::Sort::of(size, color);
        sort.build().push_body(mesh, size, floor, color);
        return true;
    }
    if let Some(swimmer) = Swimmer::of(kind) {
        swimmer.body().push_trunk(mesh, size, floor, color);
        return true;
    }
    let Some(build) = builds::of(kind, size) else {
        return false;
    };
    build.push_trunk(mesh, size, floor, color);
    true
}

/// The parts of an animal that move by themselves and where each is on it by now.
pub(crate) fn beast_parts(
    kind: StandIn,
    size: Vec3,
    color: [f32; 4],
    motion: &Motion,
) -> Vec<(BeastPart, Transform)> {
    if kind == StandIn::Bird {
        let sort = birds::Sort::of(size, color);
        if sort.build().is_on_foot() {
            let legs = sort.build().shanks(size, motion);
            return legs
                .map(|(is_right, at)| (BeastPart::Shank(sort, is_right), at))
                .into();
        }
        let wings = sort.build().wings(size, motion);
        let mut parts: Vec<(BeastPart, Transform)> = wings
            .map(|(part, at)| (BeastPart::Wing(sort, part), at))
            .into();
        if sort.build().is_standing(motion) {
            let legs = sort.build().shanks(size, motion);
            parts.extend(legs.map(|(is_right, at)| (BeastPart::Shank(sort, is_right), at)));
        }
        return parts;
    }
    if let Some(swimmer) = Swimmer::of(kind) {
        let parts = swimmer.body().parts(size, motion);
        return parts
            .map(|(part, at)| (BeastPart::Swims(swimmer, part), at))
            .into();
    }
    builds::Make::of(kind, size).map_or_else(Vec::new, |make| {
        let limbs = make.build().limbs(size, motion).into_iter();
        limbs
            .map(|(part, at)| (BeastPart::Limb(make, part), at))
            .collect()
    })
}

/// Where the whole of an animal is, from where it is said to be: off the ground in a bound,
/// leaning into a turn, or tipping as its tail beats.
pub(crate) fn posed(kind: StandIn, size: Vec3, color: [f32; 4], motion: &Motion) -> Transform {
    if kind == StandIn::Bird {
        return birds::Sort::of(size, color).build().posed(size, motion);
    }
    if let Some(swimmer) = Swimmer::of(kind) {
        return swimmer.body().posed(motion);
    }
    builds::of(kind, size).map_or(Transform::IDENTITY, |build| build.posed(size, motion))
}
