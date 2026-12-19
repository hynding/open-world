//! Axis-aligned bounding boxes.

use crate::{DVec3, Vec3};

macro_rules! aabb_type {
    ($(#[$doc:meta])* $name:ident, $scalar:ty, $vec3:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            /// The corner with the smallest coordinates, in metres.
            pub min: $vec3,
            /// The corner with the largest coordinates, in metres.
            pub max: $vec3,
        }

        impl $name {
            /// Builds a box from two opposite corners given in any order.
            pub fn from_corners(a: $vec3, b: $vec3) -> Self {
                Self { min: a.min(b), max: a.max(b) }
            }

            /// Builds a box from its centre and half its size along each axis.
            pub fn from_center_half_extents(center: $vec3, half_extents: $vec3) -> Self {
                Self { min: center - half_extents.abs(), max: center + half_extents.abs() }
            }

            /// The smallest box holding every point, or `None` for no points.
            pub fn from_points(points: impl IntoIterator<Item = $vec3>) -> Option<Self> {
                let mut iter = points.into_iter();
                let first = iter.next()?;
                Some(iter.fold(Self { min: first, max: first }, |b, p| b.expanded_to(p)))
            }

            /// The centre of the box.
            pub fn center(&self) -> $vec3 {
                (self.min + self.max) * 0.5
            }

            /// Half the size of the box along each axis.
            pub fn half_extents(&self) -> $vec3 {
                (self.max - self.min) * 0.5
            }

            /// The radius of the sphere around the centre that holds the box.
            pub fn bounding_radius(&self) -> $scalar {
                self.half_extents().length()
            }

            /// True when `p` is inside or on the surface.
            pub fn contains(&self, p: $vec3) -> bool {
                p.x >= self.min.x && p.x <= self.max.x
                    && p.y >= self.min.y && p.y <= self.max.y
                    && p.z >= self.min.z && p.z <= self.max.z
            }

            /// True when the two boxes overlap or touch.
            pub fn intersects(&self, o: &Self) -> bool {
                self.min.x <= o.max.x && self.max.x >= o.min.x
                    && self.min.y <= o.max.y && self.max.y >= o.min.y
                    && self.min.z <= o.max.z && self.max.z >= o.min.z
            }

            /// This box grown to include `p`.
            pub fn expanded_to(&self, p: $vec3) -> Self {
                Self { min: self.min.min(p), max: self.max.max(p) }
            }

            /// The smallest box holding both boxes.
            pub fn union(&self, o: &Self) -> Self {
                Self { min: self.min.min(o.min), max: self.max.max(o.max) }
            }

            /// The distance from `p` to the nearest point of the box, zero when inside.
            pub fn distance_to_point(&self, p: $vec3) -> $scalar {
                let clamped = p.max(self.min).min(self.max);
                clamped.distance(p)
            }
        }
    };
}

aabb_type!(
    /// A 32-bit axis-aligned box, for object-local bounds.
    Aabb,
    f32,
    Vec3
);
aabb_type!(
    /// A 64-bit axis-aligned box, for bounds in world coordinates.
    DAabb,
    f64,
    DVec3
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_are_sorted_and_points_are_contained() {
        let b = DAabb::from_corners(DVec3::new(2.0, -1.0, 5.0), DVec3::new(-2.0, 1.0, 3.0));
        assert_eq!(b.min, DVec3::new(-2.0, -1.0, 3.0));
        assert!(b.contains(DVec3::new(0.0, 0.0, 4.0)));
        assert!(!b.contains(DVec3::new(0.0, 0.0, 6.0)));
        assert_eq!(b.center(), DVec3::new(0.0, 0.0, 4.0));
    }

    #[test]
    fn distance_is_zero_inside_and_positive_outside() {
        let b = Aabb::from_center_half_extents(Vec3::ZERO, Vec3::ONE);
        assert_eq!(b.distance_to_point(Vec3::splat(0.5)), 0.0);
        assert_eq!(b.distance_to_point(Vec3::new(3.0, 0.0, 0.0)), 2.0);
    }

    #[test]
    fn union_and_intersection() {
        let a = Aabb::from_corners(Vec3::ZERO, Vec3::ONE);
        let b = Aabb::from_corners(Vec3::splat(0.5), Vec3::splat(2.0));
        let c = Aabb::from_corners(Vec3::splat(3.0), Vec3::splat(4.0));
        assert!(a.intersects(&b));
        assert!(!a.intersects(&c));
        assert_eq!(a.union(&c).max, Vec3::splat(4.0));
        assert_eq!(Aabb::from_points(Vec::new()), None);
        assert_eq!(Aabb::from_points([Vec3::ONE, Vec3::ZERO]).unwrap(), a);
    }
}
