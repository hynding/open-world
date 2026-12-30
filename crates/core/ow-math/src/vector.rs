//! Two, three and four component vectors in 32-bit and 64-bit forms.

use std::ops::{Add, AddAssign, Div, Index, Mul, MulAssign, Neg, Sub, SubAssign};

macro_rules! vector_type {
    ($(#[$doc:meta])* $name:ident, $scalar:ty, $count:expr, [$($field:ident),+]) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Default)]
        pub struct $name {
            $(
                #[doc = concat!("The `", stringify!($field), "` component.")]
                pub $field: $scalar,
            )+
        }

        impl $name {
            /// The vector with every component zero.
            pub const ZERO: Self = Self { $($field: 0.0),+ };
            /// The vector with every component one.
            pub const ONE: Self = Self { $($field: 1.0),+ };

            /// Builds a vector from its components.
            #[inline]
            pub const fn new($($field: $scalar),+) -> Self {
                Self { $($field),+ }
            }

            /// Builds a vector with every component set to `value`.
            #[inline]
            pub const fn splat(value: $scalar) -> Self {
                Self { $($field: value),+ }
            }

            /// Builds a vector from an array of components.
            pub const fn from_array(a: [$scalar; $count]) -> Self {
                let [$($field),+] = a;
                Self { $($field),+ }
            }

            /// The components as an array.
            pub const fn to_array(self) -> [$scalar; $count] {
                [$(self.$field),+]
            }

            /// The dot product with `other`.
            #[inline]
            pub fn dot(self, other: Self) -> $scalar {
                0.0 $(+ self.$field * other.$field)+
            }

            /// The squared length, which avoids a square root when comparing.
            #[inline]
            pub fn length_squared(self) -> $scalar {
                self.dot(self)
            }

            /// The length.
            #[inline]
            pub fn length(self) -> $scalar {
                self.length_squared().sqrt()
            }

            /// The distance to `other`.
            #[inline]
            pub fn distance(self, other: Self) -> $scalar {
                (self - other).length()
            }

            /// This vector scaled to length one, or `None` when it is too short
            /// to have a direction.
            #[inline]
            pub fn try_normalize(self) -> Option<Self> {
                let len = self.length();
                if len > <$scalar>::EPSILON && len.is_finite() { Some(self / len) } else { None }
            }

            /// This vector scaled to length one, or `fallback` when it has no direction.
            #[inline]
            pub fn normalize_or(self, fallback: Self) -> Self {
                self.try_normalize().unwrap_or(fallback)
            }

            /// Linear interpolation towards `other` by the fraction `t`.
            #[inline]
            pub fn lerp(self, other: Self, t: $scalar) -> Self {
                self + (other - self) * t
            }

            /// The smaller of each pair of components.
            #[inline]
            pub fn min(self, other: Self) -> Self {
                Self { $($field: self.$field.min(other.$field)),+ }
            }

            /// The larger of each pair of components.
            #[inline]
            pub fn max(self, other: Self) -> Self {
                Self { $($field: self.$field.max(other.$field)),+ }
            }

            /// The absolute value of each component.
            #[inline]
            pub fn abs(self) -> Self {
                Self { $($field: self.$field.abs()),+ }
            }

            /// Multiplies component by component.
            pub fn mul_elements(self, other: Self) -> Self {
                Self { $($field: self.$field * other.$field),+ }
            }

            /// True when every component is neither infinite nor NaN.
            pub fn is_finite(self) -> bool {
                true $(&& self.$field.is_finite())+
            }

            /// True when every component is within `tolerance` of `other`.
            pub fn approx_eq(self, other: Self, tolerance: $scalar) -> bool {
                true $(&& (self.$field - other.$field).abs() <= tolerance)+
            }
        }

        impl Add for $name {
            type Output = Self;
            #[inline]
            fn add(self, o: Self) -> Self { Self { $($field: self.$field + o.$field),+ } }
        }
        impl Sub for $name {
            type Output = Self;
            #[inline]
            fn sub(self, o: Self) -> Self { Self { $($field: self.$field - o.$field),+ } }
        }
        impl Mul<$scalar> for $name {
            type Output = Self;
            #[inline]
            fn mul(self, s: $scalar) -> Self { Self { $($field: self.$field * s),+ } }
        }
        impl Mul<$name> for $scalar {
            type Output = $name;
            #[inline]
            fn mul(self, v: $name) -> $name { v * self }
        }
        impl Div<$scalar> for $name {
            type Output = Self;
            #[inline]
            fn div(self, s: $scalar) -> Self { Self { $($field: self.$field / s),+ } }
        }
        impl Neg for $name {
            type Output = Self;
            #[inline]
            fn neg(self) -> Self { Self { $($field: -self.$field),+ } }
        }
        impl AddAssign for $name {
            #[inline]
            fn add_assign(&mut self, o: Self) { *self = *self + o; }
        }
        impl SubAssign for $name {
            #[inline]
            fn sub_assign(&mut self, o: Self) { *self = *self - o; }
        }
        impl MulAssign<$scalar> for $name {
            #[inline]
            fn mul_assign(&mut self, s: $scalar) { *self = *self * s; }
        }
        impl From<[$scalar; $count]> for $name {
            fn from(a: [$scalar; $count]) -> Self { Self::from_array(a) }
        }
        impl From<$name> for [$scalar; $count] {
            fn from(v: $name) -> Self { v.to_array() }
        }
        impl Index<usize> for $name {
            type Output = $scalar;
            /// Components by position; an index past the end returns the last component.
            fn index(&self, i: usize) -> &$scalar {
                let fields = [$(&self.$field),+];
                fields[i.min($count - 1)]
            }
        }
    };
}

vector_type!(
    /// A 32-bit two component vector.
    Vec2,
    f32,
    2,
    [x, y]
);
vector_type!(
    /// A 32-bit three component vector.
    Vec3,
    f32,
    3,
    [x, y, z]
);
vector_type!(
    /// A 32-bit four component vector.
    Vec4,
    f32,
    4,
    [x, y, z, w]
);
vector_type!(
    /// A 64-bit two component vector.
    DVec2,
    f64,
    2,
    [x, y]
);
vector_type!(
    /// A 64-bit three component vector, used for world positions in metres.
    DVec3,
    f64,
    3,
    [x, y, z]
);
vector_type!(
    /// A 64-bit four component vector.
    DVec4,
    f64,
    4,
    [x, y, z, w]
);

macro_rules! vector3_extras {
    ($name:ident, $scalar:ty) => {
        impl $name {
            /// The unit vector along X.
            pub const X: Self = Self::new(1.0, 0.0, 0.0);
            /// The unit vector along Y.
            pub const Y: Self = Self::new(0.0, 1.0, 0.0);
            /// The unit vector along Z.
            pub const Z: Self = Self::new(0.0, 0.0, 1.0);

            /// The cross product with `other`, following the right-hand rule.
            #[inline]
            pub fn cross(self, other: Self) -> Self {
                Self::new(
                    self.y * other.z - self.z * other.y,
                    self.z * other.x - self.x * other.z,
                    self.x * other.y - self.y * other.x,
                )
            }

            /// A unit vector at right angles to this one. The choice is arbitrary but stable.
            pub fn any_orthonormal(self) -> Self {
                let axis = if self.x.abs() < self.y.abs() && self.x.abs() < self.z.abs() {
                    Self::X
                } else if self.y.abs() < self.z.abs() {
                    Self::Y
                } else {
                    Self::Z
                };
                self.cross(axis).normalize_or(Self::X)
            }
        }
    };
}

vector3_extras!(Vec3, f32);
vector3_extras!(DVec3, f64);

impl DVec3 {
    /// Narrows to 32 bits. Only do this for positions already made relative to a nearby origin.
    #[inline]
    pub fn as_vec3(self) -> Vec3 {
        Vec3::new(self.x as f32, self.y as f32, self.z as f32)
    }
}

impl Vec3 {
    /// Widens to 64 bits.
    #[inline]
    pub fn as_dvec3(self) -> DVec3 {
        DVec3::new(f64::from(self.x), f64::from(self.y), f64::from(self.z))
    }

    /// Extends with a fourth component.
    pub fn extend(self, w: f32) -> Vec4 {
        Vec4::new(self.x, self.y, self.z, w)
    }
}

impl DVec2 {
    /// Narrows to 32 bits.
    pub fn as_vec2(self) -> Vec2 {
        Vec2::new(self.x as f32, self.y as f32)
    }
}

impl Vec2 {
    /// Widens to 64 bits.
    pub fn as_dvec2(self) -> DVec2 {
        DVec2::new(f64::from(self.x), f64::from(self.y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SeededRng;

    fn random_dvec3(rng: &mut SeededRng) -> DVec3 {
        DVec3::new(
            rng.range(-1e3, 1e3),
            rng.range(-1e3, 1e3),
            rng.range(-1e3, 1e3),
        )
    }

    #[test]
    fn cross_is_orthogonal_to_both_inputs() {
        let mut rng = SeededRng::new(1);
        for _ in 0..500 {
            let (a, b) = (random_dvec3(&mut rng), random_dvec3(&mut rng));
            let c = a.cross(b);
            let scale = a.length() * b.length();
            assert!(c.dot(a).abs() <= 1e-9 * scale * a.length());
            assert!(c.dot(b).abs() <= 1e-9 * scale * b.length());
        }
    }

    #[test]
    fn normalize_gives_unit_length_or_none() {
        assert_eq!(DVec3::ZERO.try_normalize(), None);
        let n = DVec3::new(3.0, 4.0, 0.0).try_normalize().unwrap();
        assert!((n.length() - 1.0).abs() < 1e-12);
        assert_eq!(Vec3::ZERO.normalize_or(Vec3::Y), Vec3::Y);
    }

    #[test]
    fn arithmetic_matches_components() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, 5.0, 6.0);
        assert_eq!(a + b, Vec3::new(5.0, 7.0, 9.0));
        assert_eq!(b - a, Vec3::splat(3.0));
        assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
        assert_eq!(2.0 * a, a * 2.0);
        assert_eq!(a.dot(b), 32.0);
        assert_eq!(a[0], 1.0);
        assert_eq!(a[9], 3.0);
        assert_eq!(Vec3::X.cross(Vec3::Y), Vec3::Z);
    }

    #[test]
    fn any_orthonormal_is_perpendicular_and_unit() {
        let mut rng = SeededRng::new(7);
        for _ in 0..200 {
            let v = random_dvec3(&mut rng);
            let o = v.any_orthonormal();
            assert!((o.length() - 1.0).abs() < 1e-9);
            assert!(o.dot(v).abs() < 1e-6 * v.length());
        }
    }
}
