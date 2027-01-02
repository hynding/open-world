//! Places along a road's centre line.
use ow_math::hypot;

/// The length of a line of points given in metres, in metres.
pub fn length_of(line: &[(f64, f64)]) -> f64 {
    line.windows(2)
        .map(|pair| hypot(pair[1].0 - pair[0].0, pair[1].1 - pair[0].1))
        .sum()
}

/// How high a line is `along_m` metres along it, given the height at each of
/// its points in metres. Distances beyond either end are held at that end.
/// `None` for a line with no points.
pub fn height_on(line: &[(f64, f64)], heights: &[f64], along_m: f64) -> Option<f64> {
    let mut left = along_m.max(0.0);
    for (pair, ends) in line.windows(2).zip(heights.windows(2)) {
        let length = hypot(pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
        if left <= length && length > 0.0 {
            return Some(ends[0] + (ends[1] - ends[0]) * left / length);
        }
        left -= length;
    }
    heights.last().copied()
}

/// The place `along_m` metres along a line given in metres east and
/// north, moved `side_m` metres to the right of the direction of travel,
/// with the compass direction faced in radians. `forward` is false for
/// travel from the line's end to its start. `None` for a line with no
/// length. Distances beyond either end are held at that end.
pub fn place_on(
    line: &[(f64, f64)],
    along_m: f64,
    forward: bool,
    side_m: f64,
) -> Option<((f64, f64), f64)> {
    let mut left = along_m.max(0.0);
    let mut found = None;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = hypot(dx, dy);
        if length < 1e-9 {
            continue;
        }
        let direction = (dx / length, dy / length);
        if left <= length {
            found = Some((
                (a.0 + direction.0 * left, a.1 + direction.1 * left),
                direction,
            ));
            break;
        }
        left -= length;
        found = Some((b, direction));
    }
    let (on_line, toward_end) = found?;
    let facing = if forward {
        toward_end
    } else {
        (-toward_end.0, -toward_end.1)
    };
    // Right of the direction of travel, seen from above.
    let right = (facing.1, -facing.0);
    Some((
        (on_line.0 + right.0 * side_m, on_line.1 + right.1 * side_m),
        facing.0.atan2(facing.1),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_along_a_line_runs_from_point_to_point() {
        let line = [(0.0, 0.0), (10.0, 0.0), (10.0, 20.0)];
        let heights = [5.0, 6.0, 6.0];
        assert_eq!(height_on(&line, &heights, -3.0), Some(5.0));
        assert_eq!(height_on(&line, &heights, 5.0), Some(5.5));
        assert_eq!(height_on(&line, &heights, 25.0), Some(6.0));
        assert_eq!(height_on(&line, &heights, 99.0), Some(6.0));
        assert_eq!(height_on(&[], &[], 1.0), None);
    }

    #[test]
    fn a_car_keeps_to_the_right_of_its_direction() {
        // A road running north.
        let line = [(0.0, 0.0), (0.0, 100.0)];
        let (north_bound, heading) = place_on(&line, 40.0, true, 2.0).expect("on the line");
        assert!((north_bound.0 - 2.0).abs() < 1e-9 && (north_bound.1 - 40.0).abs() < 1e-9);
        assert!(heading.abs() < 1e-9);
        let (south_bound, heading) = place_on(&line, 40.0, false, 2.0).expect("on the line");
        assert!((south_bound.0 + 2.0).abs() < 1e-9);
        assert!((heading.abs() - std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn a_line_with_no_length_has_no_places() {
        assert!(place_on(&[(1.0, 1.0), (1.0, 1.0)], 0.0, true, 0.0).is_none());
        assert_eq!(length_of(&[(0.0, 0.0), (3.0, 4.0), (3.0, 10.0)]), 11.0);
    }
}
