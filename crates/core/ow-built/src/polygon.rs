//! Flat polygons: area and triangulation.

/// The area of a polygon in square metres, from corners given in metres
/// east and north. Positive when the corners run counter-clockwise seen
/// from above, negative when clockwise.
pub fn signed_area_m2(corners: &[(f64, f64)]) -> f64 {
    let mut twice = 0.0;
    for (index, a) in corners.iter().enumerate() {
        let b = corners.get((index + 1) % corners.len()).unwrap_or(a);
        twice += a.0 * b.1 - b.0 * a.1;
    }
    twice / 2.0
}

/// Whether a polygon has the origin inside it, from corners given in
/// metres east and north, either way round.
pub fn holds_origin(corners: &[(f64, f64)]) -> bool {
    holds_point(corners, (0.0, 0.0))
}

/// Whether a polygon has a point inside it, all in metres east and north,
/// either way round.
pub(crate) fn holds_point(corners: &[(f64, f64)], at: (f64, f64)) -> bool {
    let from = |corner: &(f64, f64)| (corner.0 - at.0, corner.1 - at.1);
    let Some(last) = corners.last() else {
        return false;
    };
    let mut holds = false;
    let mut a = from(last);
    for corner in corners {
        let b = from(corner);
        if (a.1 > 0.0) != (b.1 > 0.0) && a.0 - a.1 * (b.0 - a.0) / (b.1 - a.1) > 0.0 {
            holds = !holds;
        }
        a = b;
    }
    holds
}

fn cross(o: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

fn inside(p: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> bool {
    cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0
}

/// Cuts a simple polygon into triangles by clipping ears.
///
/// `corners` are in metres east and north and must run counter-clockwise.
/// Each triangle is three indices into `corners`, counter-clockwise. A
/// polygon that crosses itself still gets triangles that cover roughly its
/// area, so a bad footprint draws as something and not as a hole.
pub fn triangulate(corners: &[(f64, f64)]) -> Vec<[usize; 3]> {
    let mut remaining: Vec<usize> = (0..corners.len()).collect();
    let mut triangles = Vec::with_capacity(corners.len().saturating_sub(2));
    let at = |index: usize| corners.get(index).copied().unwrap_or((0.0, 0.0));
    while remaining.len() > 3 {
        let count = remaining.len();
        let mut clipped = false;
        for position in 0..count {
            let pick = |offset: usize| {
                remaining
                    .get((position + offset) % count)
                    .copied()
                    .unwrap_or(0)
            };
            let (before, here, after) = (pick(count - 1), pick(0), pick(1));
            let (a, b, c) = (at(before), at(here), at(after));
            let turn = cross(a, b, c);
            if turn < 0.0 {
                // A corner that turns inwards cannot be an ear.
                continue;
            }
            let blocked = turn > 0.0
                && remaining.iter().any(|other| {
                    ![before, here, after].contains(other) && inside(at(*other), a, b, c)
                });
            if blocked {
                continue;
            }
            if turn > 0.0 {
                triangles.push([before, here, after]);
            }
            remaining.remove(position);
            clipped = true;
            break;
        }
        if !clipped {
            // No ear was found: the outline crosses itself. Fan what is left.
            break;
        }
    }
    if let Some((first, rest)) = remaining.split_first() {
        for pair in rest.windows(2) {
            if let [second, third] = pair {
                triangles.push([*first, *second, *third]);
            }
        }
    }
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area_of(corners: &[(f64, f64)], triangles: &[[usize; 3]]) -> f64 {
        triangles
            .iter()
            .map(|t| signed_area_m2(&[corners[t[0]], corners[t[1]], corners[t[2]]]))
            .sum()
    }

    #[test]
    fn area_is_signed_by_direction() {
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
        assert_eq!(signed_area_m2(&square), 12.0);
        let mut clockwise = square;
        clockwise.reverse();
        assert_eq!(signed_area_m2(&clockwise), -12.0);
    }

    #[test]
    fn convex_and_concave_outlines_are_covered_exactly() {
        let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
        let triangles = triangulate(&square);
        assert_eq!(triangles.len(), 2);
        assert!((area_of(&square, &triangles) - 12.0).abs() < 1e-9);

        // An L-shaped house.
        let l = [
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 4.0),
            (4.0, 4.0),
            (4.0, 9.0),
            (0.0, 9.0),
        ];
        let triangles = triangulate(&l);
        assert_eq!(triangles.len(), 4);
        assert!((area_of(&l, &triangles) - signed_area_m2(&l)).abs() < 1e-9);
        for t in &triangles {
            assert!(signed_area_m2(&[l[t[0]], l[t[1]], l[t[2]]]) > 0.0);
        }
    }

    #[test]
    fn corners_in_a_straight_line_and_tiny_inputs_do_not_break_it() {
        let with_midpoint = [(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)];
        let triangles = triangulate(&with_midpoint);
        assert!((area_of(&with_midpoint, &triangles) - 12.0).abs() < 1e-9);
        assert!(triangulate(&[]).is_empty());
        assert!(triangulate(&[(0.0, 0.0), (1.0, 0.0)]).is_empty());
        // A bow-tie crosses itself; it must still return without hanging.
        let bow_tie = [(0.0, 0.0), (4.0, 4.0), (4.0, 0.0), (0.0, 4.0)];
        assert!(triangulate(&bow_tie).len() <= 2);
    }
}
