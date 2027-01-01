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
pub fn holds_point(corners: &[(f64, f64)], at: (f64, f64)) -> bool {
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
                    let other = at(*other);
                    // Where a cut runs to a hole, two corners are in one place. Neither is in
                    // the way of the other.
                    ![a, b, c].contains(&other) && inside(other, a, b, c)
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

/// The most corners [`triangulate_around`] takes: the work grows with the square of how many
/// there are, and faster where a polygon is crooked.
pub const MOST_RING_CORNERS: usize = 1_000;

/// Cuts a polygon with holes into triangles.
///
/// The first ring is its edge and the others are holes in it, each in metres east and north and
/// running either way. Each triangle is three numbers of corners, counted on from ring to ring,
/// counter-clockwise. Nothing comes of fewer than three corners or more than
/// [`MOST_RING_CORNERS`].
pub fn triangulate_around(rings: &[&[(f64, f64)]]) -> Vec<[usize; 3]> {
    let all: Vec<(f64, f64)> = rings.iter().flat_map(|ring| ring.iter().copied()).collect();
    let is_number = |corner: &(f64, f64)| corner.0.is_finite() && corner.1.is_finite();
    if all.len() > MOST_RING_CORNERS || !all.iter().all(is_number) {
        return Vec::new();
    }
    let mut first = 0;
    let mut numbered: Vec<Vec<usize>> = Vec::new();
    for (number, ring) in rings.iter().enumerate() {
        let mut own: Vec<usize> = (first..first + ring.len()).collect();
        first += ring.len();
        // The edge runs counter-clockwise and the holes the other way.
        if (signed_area_m2(ring) > 0.0) != (number == 0) {
            own.reverse();
        }
        if own.len() >= 3 {
            numbered.push(own);
        } else if number == 0 {
            return Vec::new();
        }
    }
    let at = |index: usize| all.get(index).copied().unwrap_or((0.0, 0.0));
    let mut numbered = numbered.into_iter();
    let Some(mut edge) = numbered.next() else {
        return Vec::new();
    };
    // The hole that reaches farthest east is joined to the edge first, or a cut to one could go
    // through another.
    let farthest = |hole: &[usize]| {
        let corners = hole.iter().enumerate();
        corners
            .max_by(|(_, a), (_, b)| at(**a).0.total_cmp(&at(**b).0))
            .map_or(0, |(place, _)| place)
    };
    let mut holes: Vec<(f64, Vec<usize>)> = numbered
        .map(|mut hole| {
            let begins = farthest(&hole);
            hole.rotate_left(begins);
            (hole.first().map_or(0.0, |first| at(*first).0), hole)
        })
        .collect();
    holes.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    for (_, hole) in holes {
        let Some(from) = hole.first().copied() else {
            continue;
        };
        let to = sees(&edge, from, &at);
        // Along the cut, round the hole, and back along the cut.
        let there = edge.get(to).copied().unwrap_or(0);
        let round = hole.iter().copied().chain([from, there]);
        let after = (to + 1).min(edge.len());
        edge.splice(after..after, round.collect::<Vec<_>>());
    }
    let corners: Vec<(f64, f64)> = edge.iter().map(|index| at(*index)).collect();
    let back = |index: usize| edge.get(index).copied().unwrap_or(0);
    let triangles = triangulate(&corners).into_iter();
    triangles.map(|triangle| triangle.map(back)).collect()
}

/// The place in `edge` of the nearest corner that a straight line from the corner `from` reaches
/// without crossing the edge.
fn sees(edge: &[usize], from: usize, at: &impl Fn(usize) -> (f64, f64)) -> usize {
    let eye = at(from);
    let far = |corner: (f64, f64)| (corner.0 - eye.0).hypot(corner.1 - eye.1);
    let mut nearest: Vec<(f64, usize)> = (edge.iter().enumerate())
        .map(|(place, index)| (far(at(*index)), place))
        .collect();
    nearest.sort_by(|a, b| a.0.total_cmp(&b.0));
    let crosses = |to: (f64, f64)| {
        (0..edge.len()).any(|place| {
            let end = |place: usize| at(edge.get(place % edge.len()).copied().unwrap_or(0));
            let (a, b) = (end(place), end(place + 1));
            let apart = |p: f64, q: f64| (p > 0.0 && q < 0.0) || (p < 0.0 && q > 0.0);
            apart(cross(eye, to, a), cross(eye, to, b)) && apart(cross(a, b, eye), cross(a, b, to))
        })
    };
    let seen = nearest.iter().find(|(_, place)| {
        let to = at(edge.get(*place).copied().unwrap_or(0));
        !crosses(to)
    });
    seen.or(nearest.first()).map_or(0, |(_, place)| *place)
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

    #[test]
    fn holes_stay_open() {
        let square = |x: f64, y: f64, side: f64| {
            vec![(x, y), (x + side, y), (x + side, y + side), (x, y + side)]
        };
        let edge = square(0.0, 0.0, 10.0);
        // Two of them, one running each way.
        let mut second = square(5.0, 6.0, 3.0);
        second.reverse();
        let holes = [square(1.0, 1.0, 2.0), second];
        let rings = [edge.as_slice(), &holes[0], &holes[1]];
        let all: Vec<(f64, f64)> = rings.concat();
        let triangles = triangulate_around(&rings);
        let area: f64 = (triangles.iter())
            .map(|triangle| {
                let corners = triangle.map(|index| all[index]);
                let area = signed_area_m2(&corners);
                assert!(area >= -1e-9, "{corners:?}");
                let middle = corners.iter().fold((0.0, 0.0), |sum, corner| {
                    (sum.0 + corner.0 / 3.0, sum.1 + corner.1 / 3.0)
                });
                assert!(area < 1e-9 || !holes.iter().any(|hole| holds_point(hole, middle)));
                area
            })
            .sum();
        assert!((area - (100.0 - 4.0 - 9.0)).abs() < 1e-9, "{area}");
    }

    #[test]
    fn rings_that_are_none_give_nothing() {
        let line = [(0.0, 0.0), (1.0, 0.0)];
        assert!(triangulate_around(&[]).is_empty());
        assert!(triangulate_around(&[&line]).is_empty());
        assert!(triangulate_around(&[&[(0.0, 0.0), (1.0, 0.0), (f64::NAN, 1.0)]]).is_empty());
        let long = vec![(0.0, 0.0); MOST_RING_CORNERS + 1];
        assert!(triangulate_around(&[&long]).is_empty());
        // All in one place, or back and forth: whatever it gives, it ends.
        let _ = triangulate_around(&[&[(0.0, 0.0); 40], &[(0.0, 0.0); 40]]);
    }
}
