//! Scalar helpers shared by the vector types.

/// Linear interpolation from `a` to `b` by the fraction `t` (unitless, not clamped).
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// The fraction of the way `value` lies from `a` to `b`. Returns 0 when `a == b`.
pub fn inverse_lerp(a: f64, b: f64, value: f64) -> f64 {
    if a == b { 0.0 } else { (value - a) / (b - a) }
}

/// Clamps a fraction to the range 0 to 1.
pub fn clamp01(t: f64) -> f64 {
    t.clamp(0.0, 1.0)
}

/// Hermite smoothing of `x` between the edges `edge0` and `edge1`, returning 0 to 1.
pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = clamp01(inverse_lerp(edge0, edge1, x));
    t * t * (3.0 - 2.0 * t)
}

/// The length of the flat vector `(x, y)`, in the unit of its parts. It is
/// exact to the last digit or two for anything measured on the Earth, and many
/// times quicker in a browser than `f64::hypot`, which guards against numbers
/// too large to square and has no instruction of its own there.
pub fn length_2d(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// How near its limit a length is measured again by `f64::hypot`, in the unit
/// of the length. It is far more than [`length_2d`] is ever out by, for limits
/// of up to a few kilometres.
const TOO_CLOSE_TO_CALL: f64 = 1e-9;

/// Whether the flat vector `(x, y)` is shorter than `limit`, all in one unit:
/// the same answer as `x.hypot(y) < limit`, and quicker in a browser.
pub fn shorter_2d(x: f64, y: f64, limit: f64) -> bool {
    let length = length_2d(x, y);
    if (length - limit).abs() < TOO_CLOSE_TO_CALL {
        x.hypot(y) < limit
    } else {
        length < limit
    }
}

/// Wraps an angle in radians into the range `-PI..=PI`.
pub fn wrap_angle(radians: f64) -> f64 {
    let two_pi = std::f64::consts::TAU;
    let wrapped = (radians + std::f64::consts::PI).rem_euclid(two_pi) - std::f64::consts::PI;
    if wrapped == -std::f64::consts::PI && radians > 0.0 {
        std::f64::consts::PI
    } else {
        wrapped
    }
}

/// True when `a` and `b` differ by no more than `tolerance` (same unit as the inputs).
pub fn approx_eq(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

/// 32-bit form of [`approx_eq`].
pub fn approx_eq_f32(a: f32, b: f32, tolerance: f32) -> bool {
    (a - b).abs() <= tolerance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_and_inverse_round_trip() {
        let v = lerp(10.0, 20.0, 0.25);
        assert!(approx_eq(v, 12.5, 1e-12));
        assert!(approx_eq(inverse_lerp(10.0, 20.0, v), 0.25, 1e-12));
        assert_eq!(inverse_lerp(3.0, 3.0, 9.0), 0.0);
    }

    #[test]
    fn a_flat_length_is_what_hypot_says() {
        let mut random = crate::SeededRng::new(7);
        for _ in 0..1_000 {
            let (x, y) = (random.range(-1.0e7, 1.0e7), random.range(-1.0, 1.0));
            assert!(approx_eq(length_2d(x, y), x.hypot(y), 1e-8));
            assert!(approx_eq(length_2d(y, y), y.hypot(y), 1e-15));
        }
        for step in 0..1_000 {
            let (x, y) = (f64::from(step) * 0.1, 0.3);
            assert!(!shorter_2d(x, y, x.hypot(y)));
            assert!(shorter_2d(x, y, x.hypot(y).next_up()));
            assert!(!shorter_2d(x, y, x) && shorter_2d(x, y, x + 1.0));
        }
        assert_eq!(length_2d(3.0, -4.0), 5.0);
        assert_eq!(length_2d(0.0, 0.0), 0.0);
    }

    #[test]
    fn wrap_angle_stays_in_range() {
        for i in -100..100 {
            let a = f64::from(i) * 0.37;
            let w = wrap_angle(a);
            assert!((-std::f64::consts::PI..=std::f64::consts::PI).contains(&w));
            assert!(approx_eq(w.sin(), a.sin(), 1e-9));
            assert!(approx_eq(w.cos(), a.cos(), 1e-9));
        }
    }

    #[test]
    fn smoothstep_is_clamped_and_monotonic() {
        assert_eq!(smoothstep(0.0, 1.0, -1.0), 0.0);
        assert_eq!(smoothstep(0.0, 1.0, 2.0), 1.0);
        assert!(smoothstep(0.0, 1.0, 0.3) < smoothstep(0.0, 1.0, 0.6));
    }
}
