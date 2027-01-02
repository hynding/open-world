//! What stands in the streets, as it is looked at, told of and brought down one by one.

use super::{BarrierKind, Damage, Post, StandingKey, Top};
use crate::ServerContext;
use crate::play::server::inspect::aim::{Ray, Solid};
use ow_destruction::{Condition, FireRules};
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::Readout;
use ow_math::{DVec3, Vec3};
use ow_session::OfferedPlace;

/// How much thicker than it is a slim post is to whoever points at it, in metres.
const EASIER_M: f64 = 0.12;
/// How fast what is brought down by the console falls over, in metres per second.
const FALLS_AT_M_S: f64 = 2.0;

/// Where the foot of a post is.
pub(in crate::play::server) fn foot_of(post: &Post) -> Geodetic {
    let (point, base_m) = post.1;
    Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, base_m.into())
}

/// The room a post takes up, standing on its foot: how it is turned in radians clockwise from
/// north, and how wide, high and deep it is in metres.
fn room_of(post: &Post) -> (f64, [f64; 3]) {
    let (radius_m, _, height_m) = post.2;
    match post.3 {
        Top::Panel(side) => (
            // Its long side lies east when it is turned by nothing.
            -side.half_m.1.atan2(side.half_m.0),
            [side.half_long_m() * 2.0, height_m, radius_m * 2.0],
        ),
        Top::Fitting(kind, heading_rad) => {
            let (long_m, deep_m, high_m) = kind.size_m();
            (heading_rad, [long_m, high_m, deep_m])
        }
        _ => (0.0, [radius_m * 2.0, height_m, radius_m * 2.0]),
    }
}

/// How far along a ray a post is met, in metres.
pub(in crate::play::server) fn meets_post(ray: &Ray, post: &Post) -> Option<f64> {
    let (heading_rad, [wide_m, high_m, deep_m]) = room_of(post);
    let foot = ray.local(foot_of(post).to_ecef());
    ray.meets_box(&Solid {
        middle: foot + DVec3::Y * (high_m * 0.5),
        heading_rad,
        half_m: DVec3::new(
            wide_m * 0.5 + EASIER_M,
            high_m * 0.5,
            deep_m * 0.5 + EASIER_M,
        ),
    })
}

/// The room a post takes up, for it to be framed.
pub(in crate::play::server) fn frame_of(post: &Post) -> OfferedPlace {
    let (heading_rad, size_m) = room_of(post);
    OfferedPlace {
        foot: foot_of(post).to_ecef(),
        heading_rad: heading_rad as f32,
        size_m: size_m.map(|m| m.min(crate::play::server::inspect::LARGEST_FRAME_M) as f32),
    }
}

/// What is told of a post.
pub(in crate::play::server) fn tells_of_post(
    post: &Post,
    condition: Condition,
    has_power: bool,
) -> Readout {
    let words = post.3.words();
    let doing = if condition.is_destroyed() {
        "is down"
    } else {
        "stands"
    };
    let an = if words.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    let mut readout = Readout::of(format!("{an} {words}"), doing);
    readout.because(if condition.is_destroyed() {
        "something struck it harder than it could bear"
    } else if condition.integrity < 1.0 {
        "what has struck it so far was not enough to bring it down"
    } else {
        "nothing has struck it"
    });
    if matches!(post.3, Top::Lamp(_)) && !has_power {
        readout.because("it stays dark, as the power is cut");
    }
    readout.fact("strength", format!("{:.0}%", condition.integrity * 100.0));
    readout.fact("made of", post.3.material().words());
    let (_, [wide_m, high_m, _]) = room_of(post);
    readout.fact("height", format!("{high_m:.1} m"));
    if let Top::Panel(side) = post.3 {
        readout.fact("length", format!("{wide_m:.1} m"));
        if side.kind == BarrierKind::RetainingWall {
            readout.because("it holds the ground behind it");
        }
    }
    readout
}

impl Damage {
    /// Whether trees burn here at all.
    pub(in crate::play::server) fn burns(rules: &FireRules) -> bool {
        rules.enabled >= 0.5
    }

    /// Brings down a tree or something else that stands, away from a place. Returns whether it
    /// stood.
    pub(in crate::play::server) fn bring_down(
        &mut self,
        key: StandingKey,
        from: DVec3,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let mut condition = self.book.condition(key.0, key.1);
        if condition.is_destroyed() {
            return false;
        }
        condition.hit(1.0);
        self.book.set(key.0, key.1, condition);
        // What nobody is near falls unseen.
        if let Some(trunk) = self.drop_trunk(key, context.ports.physics.as_mut()) {
            let up = LocalFrame::at(trunk.foot).up;
            let way = trunk.foot_ecef - from;
            let away = (way - up * way.dot(up)).normalize_or(DVec3::ZERO);
            let away: Vec3 = (away * FALLS_AT_M_S).as_vec3();
            self.fell(key, &trunk, away, context);
        }
        true
    }
}
