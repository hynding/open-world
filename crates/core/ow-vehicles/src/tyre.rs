//! How a tyre holds the road.

/// How far past the angle of its best hold a tyre has lost most of what it loses by
/// sliding, as a share of that angle.
const LETS_GO_OVER: f32 = 1.4;

/// The share of its best sideways hold a tyre gives while it goes over the road
/// `slip_rad` away from where it points.
///
/// It holds harder the more it is turned, up to `best_rad`, both in radians, and slides
/// from there on, until only `sliding` of its hold is left.
pub(crate) fn side_hold(slip_rad: f32, best_rad: f32, sliding: f32) -> f32 {
    let turned = slip_rad.abs() / best_rad.max(1e-3);
    if turned <= 1.0 {
        turned * (1.5 - 0.5 * turned * turned)
    } else {
        let past = 1.0 - turned;
        sliding + (1.0 - sliding) * (past / LETS_GO_OVER).exp()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tyre_holds_best_at_one_angle_and_less_when_it_slides() {
        let hold = |rad: f32| side_hold(rad, 0.14, 0.75);
        assert_eq!(hold(0.0), 0.0);
        assert!((hold(0.14) - 1.0).abs() < 1e-5);
        assert!(hold(0.05) > 0.4 && hold(0.05) < hold(0.1));
        assert!(hold(0.3) < 0.97 && hold(0.3) > hold(0.8));
        assert!((hold(1.5) - 0.75).abs() < 0.01);
        assert_eq!(hold(-0.1), hold(0.1));
    }
}
