//! What stands outdoors as solid as it looks: the boxes of its model in the world of physics,
//! and who comes up against them.

use super::{CAR_REACH_UP_DOWN_M, Damage, Post, StandingKey, Top, Trunk};
use ow_built::FittingKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Vec3};
use ow_port_physics::{BodyId, ColliderDesc, Shape};
use ow_props::Bulk;
use std::collections::BTreeSet;

/// Nothing along a street or in a yard reaches farther from its middle than this, in metres.
pub(in crate::play::server) const LARGEST_REACH_M: f64 = 8.0;
/// How near somebody's feet may be to something large for it not to be put up round them, in
/// metres, and how tall they are for that.
const ROUND_THEM_M: f32 = 0.35;
const THEIR_HEIGHT_M: f32 = 1.7;
/// What is no higher than this they step over, in metres.
const STEPPED_OVER_M: f32 = 0.2;
/// How much higher or lower than its foot they may stand to come up against it, in metres.
const LEVEL_M: f64 = 1.0;
/// How close a car touches what it runs into, in metres: what stops it keeps it a little off.
const TOUCHES_M: f32 = 0.08;
/// At how many places on the way a car goes in a tick it is looked at.
const LOOKS: u32 = 4;

/// Something that is as solid as it looks.
#[derive(Debug, Clone, Copy)]
pub(super) struct Bulky {
    /// Its boxes, from the middle of its foot with its front towards -Z.
    pub(super) bulks: &'static [Bulk],
    /// Its own axes in the world: how it is turned.
    turned: Quat,
}

/// Which large things have had their shape worked out since the server started. That takes some
/// milliseconds for each kind, so it is done one a tick, and nothing is put up before it has its
/// shape. It is kept here, though the shapes themselves are kept for good, so that a replay puts
/// everything up at the same tick.
#[derive(Debug, Default)]
pub(super) struct Shapes {
    known: BTreeSet<u16>,
    wanted: Vec<FittingKind>,
}

impl Shapes {
    /// Whether the shape of a thing is known. If not it will be.
    pub(super) fn has(&mut self, kind: FittingKind) -> bool {
        let Some(model) = kind.model().filter(|_| kind.is_large()) else {
            return true;
        };
        let is_known = self.known.contains(&model.number());
        if !is_known && !self.wanted.contains(&kind) {
            self.wanted.push(kind);
        }
        is_known
    }

    /// Works out the shape of one more thing, if any is wanted.
    pub(super) fn work_out_one(&mut self) {
        if let Some(kind) = self.wanted.pop() {
            let _ = kind.bulks();
            self.known.extend(kind.model().map(|model| model.number()));
        }
    }
}

/// Something large that people on foot go round.
#[derive(Debug, Clone)]
pub(in crate::play::server) struct Large {
    /// Its foot, in Earth-centred metres, and how far it reaches from there, in metres.
    pub(in crate::play::server) foot: DVec3,
    pub(in crate::play::server) reach_m: f64,
    /// The corners on the ground of each of its boxes that they would walk into, in
    /// Earth-centred metres.
    pub(in crate::play::server) boxes: Vec<[DVec3; 4]>,
}

impl Large {
    /// What people on foot go round of a thing with its foot at `foot` that faces a compass
    /// direction, in radians, if it is large.
    fn of(kind: FittingKind, foot: Geodetic, heading_rad: f64) -> Option<Self> {
        let foot_ecef = foot.to_ecef();
        let bulky = Bulky::of(kind, foot, heading_rad)?;
        let is_met = |bulk: &&Bulk| {
            let (low_m, high_m) = (bulk.middle.y - bulk.half.y, bulk.middle.y + bulk.half.y);
            low_m < THEIR_HEIGHT_M && high_m > STEPPED_OVER_M
        };
        let corners = |bulk: &Bulk| {
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| {
                let on = Vec3::new(bulk.half.x * x, 0.0, bulk.half.z * z);
                let on = Vec3::new(bulk.middle.x, 0.0, bulk.middle.z) + on;
                foot_ecef + (bulky.turned * on).as_dvec3()
            })
        };
        let boxes: Vec<[DVec3; 4]> = bulky.bulks.iter().filter(is_met).map(corners).collect();
        let far = boxes.iter().flatten();
        let reach_m = far.map(|at| at.distance(foot_ecef)).fold(0.0, f64::max);
        (!boxes.is_empty()).then_some(Large {
            foot: foot_ecef,
            reach_m,
            boxes,
        })
    }

    /// Whether somebody with their feet at `at`, in Earth-centred metres, would be in it or
    /// within `margin_m` of a side of it, in metres.
    pub(in crate::play::server) fn is_met(&self, at: DVec3, margin_m: f64) -> bool {
        self.foot.distance(at) < self.reach_m + margin_m + LEVEL_M
            && self.boxes.iter().any(|[corner, right, _, left]| {
                let off = at - *corner;
                [*right - *corner, *left - *corner].iter().all(|side| {
                    let long_m = side.length().max(1e-6);
                    (-margin_m..long_m + margin_m).contains(&(off.dot(*side) / long_m))
                })
            })
    }
}

/// Something upright on the level: how far its middle is off and the ways of its two sides, each
/// as long as half of it, in metres.
struct Outline {
    middle: (f32, f32),
    sides: [(f32, f32); 2],
}

fn dot(a: (f32, f32), b: (f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1
}

impl Outline {
    /// How far apart it and a car are that is `half` so wide and so long, and the way from the
    /// car to it along which they are. Less than nothing where they overlap.
    fn gap_m(&self, half: (f32, f32)) -> (f32, (f32, f32)) {
        let own = self.sides.map(|(x, z)| {
            let long = x.hypot(z).max(1e-6);
            (x / long, z / long)
        });
        let apart = |way: (f32, f32)| {
            let off = dot(self.middle, way);
            let reach = half.0 * way.0.abs() + half.1 * way.1.abs();
            let sides: f32 = self.sides.iter().map(|side| dot(*side, way).abs()).sum();
            let way = if off < 0.0 { (-way.0, -way.1) } else { way };
            (off.abs() - reach - sides, way)
        };
        [(1.0, 0.0), (0.0, 1.0), own[0], own[1]]
            .map(apart)
            .into_iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f32::MAX, (0.0, 1.0)))
    }
}

impl Bulky {
    /// A thing with its foot at `foot` that faces a compass direction, in radians, if it is
    /// large.
    pub(super) fn of(kind: FittingKind, foot: Geodetic, heading_rad: f64) -> Option<Self> {
        let bulks = kind.bulks();
        (!bulks.is_empty()).then(|| Self {
            bulks,
            turned: LocalFrame::at(foot).orientation().as_quat()
                * Quat::from_rotation_y(-heading_rad as f32),
        })
    }

    /// The outlines of those of its boxes that a car comes up against, as the car sees them when
    /// its foot is `way` from the middle of the car.
    fn outlines(&self, way: DVec3, to_car: Quat) -> impl Iterator<Item = Outline> + '_ {
        let foot = to_car * way.as_vec3();
        let turned = to_car * self.turned;
        self.bulks.iter().filter_map(move |bulk| {
            let middle = foot + turned * bulk.middle;
            let is_level = middle.y - bulk.half.y < CAR_REACH_UP_DOWN_M.0
                && middle.y + bulk.half.y > -CAR_REACH_UP_DOWN_M.1;
            let side = |along: Vec3| {
                let side = turned * along;
                (side.x, side.z)
            };
            is_level.then(|| Outline {
                middle: (middle.x, middle.z),
                sides: [side(Vec3::X * bulk.half.x), side(Vec3::Z * bulk.half.z)],
            })
        })
    }

    /// Whether a car that is `half_m` so wide and so long and goes `ahead` in a tick, in metres
    /// in the world, comes up against it. `way` leads from the middle of the car to its foot.
    pub(super) fn is_reached(
        &self,
        way: DVec3,
        to_car: Quat,
        half_m: (f64, f64),
        ahead: Vec3,
    ) -> bool {
        let most_m = LARGEST_REACH_M + half_m.0 + half_m.1;
        if way.length_squared() > most_m * most_m {
            return false;
        }
        let half = (half_m.0 as f32 + TOUCHES_M, half_m.1 as f32 + TOUCHES_M);
        let ahead = to_car * ahead;
        self.outlines(way, to_car).any(|mut outline| {
            let (x, z) = outline.middle;
            (0..=LOOKS).any(|look| {
                let gone = look as f32 / LOOKS as f32;
                outline.middle = (x - ahead.x * gone, z - ahead.z * gone);
                outline.gap_m(half).0 < 0.0
            })
        })
    }

    /// The way from a car to the nearest side of it, in the world.
    pub(super) fn side_from(&self, way: DVec3, to_car: Quat, half_m: (f64, f64)) -> Vec3 {
        let half = (half_m.0 as f32, half_m.1 as f32);
        let nearest = self
            .outlines(way, to_car)
            .map(|outline| outline.gap_m(half))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (x, z) = nearest.map_or((0.0, -1.0), |(_, way)| way);
        to_car.inverse() * Vec3::new(x, 0.0, z)
    }

    /// How far a place is from the nearest of its boxes, in metres, when its foot is `way` from
    /// there.
    pub(super) fn away_m(&self, way: DVec3) -> f32 {
        let at = self.turned.inverse() * (-way).as_vec3();
        let apart = |bulk: &Bulk| {
            let off = (at - bulk.middle).to_array();
            let over = off.iter().zip(bulk.half.to_array());
            let over = over.map(|(off, half)| (off.abs() - half).max(0.0).powi(2));
            over.sum::<f32>().sqrt()
        };
        self.bulks.iter().map(apart).fold(f32::MAX, f32::min)
    }
}

/// The boxes of a model as what is solid of a body whose middle is `up_m` over its foot, in
/// metres.
pub(super) fn colliders(bulks: &[Bulk], up_m: f32) -> Vec<ColliderDesc> {
    let solid = |bulk: &Bulk| {
        let mut part = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: bulk.half,
        });
        part.offset_m = bulk.middle - Vec3::Y * up_m;
        part
    };
    bulks.iter().map(solid).collect()
}

/// How much room some boxes take up together, in cubic metres: where they go into each other
/// that is counted once for each.
pub(super) fn volume_m3(bulks: &[Bulk]) -> f32 {
    let of = |bulk: &Bulk| 8.0 * bulk.half.x * bulk.half.y * bulk.half.z;
    bulks.iter().map(of).sum::<f32>().max(1e-3)
}

/// Whether somebody with their feet at `at` would be in something large of these, or within
/// `margin_m` of it, in metres.
pub(in crate::play::server) fn is_by_large(posts: &[Post], at: Geodetic, margin_m: f64) -> bool {
    let feet = at.to_ecef();
    posts.iter().any(|(_, (point, base_m), _, top)| {
        let Top::Fitting(kind, heading_rad) = *top else {
            return false;
        };
        let (north_deg, east_deg) = (point.latitude_deg, point.longitude_deg);
        let foot = Geodetic::from_degrees(north_deg, east_deg, f64::from(*base_m));
        foot.to_ecef().distance(feet) < LARGEST_REACH_M
            && Large::of(kind, foot, heading_rad).is_some_and(|large| large.is_met(feet, margin_m))
    })
}

impl Trunk {
    /// Whether feet and wheels go over it.
    pub(super) fn lies_flat(&self) -> bool {
        matches!(self.top, Top::Fitting(kind, _) if kind.lies_flat())
    }

    /// What people on foot go round of it, if it is large.
    fn in_the_way(&self) -> Option<Large> {
        match self.top {
            Top::Fitting(kind, heading_rad) => Large::of(kind, self.foot, heading_rad),
            _ => None,
        }
    }

    /// It as something as solid as it looks, unless it is a post, a tree or a panel.
    pub(super) fn bulky(&self) -> Option<Bulky> {
        match self.top {
            Top::Fitting(kind, heading_rad) => Bulky::of(kind, self.foot, heading_rad),
            _ => None,
        }
    }

    /// What is solid of it on a body at its middle, and how that is turned on its foot.
    pub(super) fn solid_parts(&self) -> (Quat, Vec<ColliderDesc>) {
        if let Some(bulky) = self.bulky()
            && let Top::Fitting(_, heading_rad) = self.top
        {
            let turned = Quat::from_rotation_y(-heading_rad as f32);
            return (turned, colliders(bulky.bulks, self.bare_m as f32 * 0.5));
        }
        let (shape, turned) = self.shape();
        let at = |right_m: &f32| {
            let mut part = ColliderDesc::new(shape.clone());
            part.offset_m = Vec3::new(*right_m, 0.0, 0.0);
            part
        };
        (turned, self.parts_at_m().iter().map(at).collect())
    }

    /// How far a place is from the nearest side of it, in metres, and nothing inside it.
    pub(super) fn away_m(&self, at: DVec3) -> f64 {
        let way = self.foot_ecef - at;
        if let Some(bulky) = self.bulky() {
            return bulky.away_m(way).into();
        }
        let size = match self.top {
            Top::Fitting(kind, _) => kind.model().map(|model| model.size_m()),
            _ => None,
        };
        let up_m = -way.dot(LocalFrame::at(self.foot).up);
        let level_m = (way.length_squared() - up_m * up_m).max(0.0).sqrt();
        let (round_m, high_m) = size.map_or((self.radius_m, self.height_m), |size| {
            (f64::from(size.x.max(size.z)) * 0.5, size.y.into())
        });
        let over_m = (up_m - high_m).max(-up_m).max(0.0);
        (level_m - round_m).max(0.0).hypot(over_m)
    }

    /// Whether anybody with their feet at one of these places, in Earth-centred metres, would be
    /// inside it.
    pub(super) fn holds_any(&self, feet: &[DVec3]) -> bool {
        let Some(bulky) = self.bulky() else {
            return false;
        };
        let up = LocalFrame::at(self.foot).up;
        let is_in = |feet: &DVec3| {
            let way = self.foot_ecef - *feet;
            way.length() < LARGEST_REACH_M
                && [0.5, 1.0].iter().any(|share| {
                    let at = way - up * f64::from(THEIR_HEIGHT_M * share);
                    bulky.away_m(at) < ROUND_THEM_M
                })
        };
        feet.iter().any(is_in)
    }
}

impl Damage {
    /// Finds out anew what large things people near the players go round.
    pub(super) fn find_large(&mut self) {
        let standing = self.trunks.values().filter(|trunk| trunk.body.is_some());
        self.large = standing.filter_map(Trunk::in_the_way).collect();
    }

    /// The large things near the players, which people on foot go round.
    pub(in crate::play::server) fn large(&self) -> &[Large] {
        &self.large
    }

    /// The thing along a street, in a yard or on a dock that a body is, if it is one.
    pub(in crate::play::server) fn thing_of(
        &self,
        body: BodyId,
    ) -> Option<(StandingKey, FittingKind)> {
        let key = self.by_body.get(&body)?;
        match self.trunks.get(key)?.top {
            Top::Fitting(kind, _) => Some((*key, kind)),
            _ => None,
        }
    }

    /// Whether a body is something large that stands outdoors and hides what is behind it.
    pub(in crate::play::server) fn hides(&self, body: BodyId) -> bool {
        let thing = self.thing_of(body);
        thing.is_some_and(|(_, kind)| !kind.bulks().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: [Bulk; 1] = [Bulk {
        middle: Vec3::new(0.0, 1.0, 0.0),
        half: Vec3::new(2.0, 1.0, 1.0),
    }];

    fn bulky(turned_rad: f32) -> Bulky {
        Bulky {
            bulks: &BOX,
            turned: Quat::from_rotation_y(turned_rad),
        }
    }

    #[test]
    fn a_car_meets_what_is_in_its_way_and_not_what_it_passes() {
        let half = (0.9, 2.2);
        let ahead = (Vec3::ZERO - Vec3::Z) * 0.45;
        // The middle of the car is over the ground, and the thing stands before it.
        let before = |right_m: f64, ahead_m: f64| DVec3::new(right_m, -0.6, -ahead_m);
        let meets = |way, turned| bulky(turned).is_reached(way, Quat::IDENTITY, half, ahead);
        assert!(meets(before(0.0, 3.5), 0.0));
        assert!(!meets(before(0.0, 3.8), 0.0));
        // Turned a quarter it is longer that way.
        assert!(meets(before(0.0, 4.5), std::f32::consts::FRAC_PI_2));
        // By its side with a hand's breadth between them.
        assert!(!meets(before(3.05, 1.0), 0.0));
        assert!(meets(before(2.8, 1.0), 0.0));
    }

    #[test]
    fn what_a_car_slides_along_is_at_its_side() {
        let half = (0.9, 2.2);
        let side = |way| bulky(0.0).side_from(way, Quat::IDENTITY, half);
        assert!((side(DVec3::new(2.95, -0.6, 0.0)) - Vec3::X).length() < 1e-5);
        assert!((side(DVec3::new(0.0, -0.6, -3.3)) - (Vec3::ZERO - Vec3::Z)).length() < 1e-5);
    }

    #[test]
    fn whoever_walks_by_meets_what_reaches_into_their_way() {
        let corners = [(-2.0, -1.0), (2.0, -1.0), (2.0, 1.0), (-2.0, 1.0)];
        let large = Large {
            foot: DVec3::ZERO,
            reach_m: 2.3,
            boxes: vec![corners.map(|(x, z)| DVec3::new(x, 0.0, z))],
        };
        assert!(large.is_met(DVec3::new(1.9, 0.2, -0.9), 0.0));
        assert!(!large.is_met(DVec3::new(0.0, 0.0, 1.3), 0.25));
        assert!(large.is_met(DVec3::new(0.0, 0.0, 1.3), 0.35));
        assert!(!large.is_met(DVec3::new(0.0, 9.0, 0.0), 0.35));
    }

    #[test]
    fn how_far_a_place_is_from_it() {
        let away = bulky(0.0).away_m(DVec3::new(0.0, -1.0, -4.0));
        assert!((away - 3.0).abs() < 1e-5);
        assert!(bulky(0.0).away_m(DVec3::new(0.5, -0.5, 0.0)) <= 0.0);
    }
}
