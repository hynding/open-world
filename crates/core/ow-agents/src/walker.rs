//! Walking along a path.
use ow_math::hypot;

/// The distance ahead within which something in the way stops a walker,
/// in metres.
const STOP_WITHIN_M: f64 = 1.4;
/// How far to the side of the walker's line something still counts as in
/// the way, in metres.
const BODY_WIDTH_M: f64 = 0.7;

/// Someone walking along a line, a fixed distance to one side of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walker {
    /// How far along the line they are, in metres from its start.
    pub along_m: f64,
    /// True when they walk from the start of the line toward its end.
    pub forward: bool,
    /// How far to the right of the line, in their direction of travel,
    /// they walk, in metres. People keep to the right.
    pub side_m: f64,
    /// How far short of the line's start and end they stop, in metres.
    pub short_m: (f64, f64),
    /// The speed they walk at when nothing is in the way, in metres per
    /// second.
    pub speed_m_s: f64,
}

/// Where a step left a walker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkerStep {
    /// Where they are, in metres east and north.
    pub position: (f64, f64),
    /// The compass direction they face, in radians clockwise from north.
    pub heading_rad: f64,
    /// True when they reached the end of the line they were walking toward.
    pub at_end: bool,
    /// True when something in the way made them wait.
    pub waiting: bool,
}

fn length_of(line: &[(f64, f64)]) -> f64 {
    line.windows(2)
        .map(|pair| hypot(pair[1].0 - pair[0].0, pair[1].1 - pair[0].1))
        .sum()
}

/// The point `along_m` metres along a line and the unit direction of the
/// line there, toward its end.
fn point_on(line: &[(f64, f64)], along_m: f64) -> Option<((f64, f64), (f64, f64))> {
    let mut left = along_m.max(0.0);
    let mut last = None;
    for pair in line.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let length = hypot(b.0 - a.0, b.1 - a.1);
        if length < 1e-9 {
            continue;
        }
        let direction = ((b.0 - a.0) / length, (b.1 - a.1) / length);
        if left <= length {
            return Some((
                (a.0 + direction.0 * left, a.1 + direction.1 * left),
                direction,
            ));
        }
        left -= length;
        last = Some((b, direction));
    }
    last
}

/// How far before and behind a place someone who goes round it leaves their way, in
/// metres.
const LEAVES_WITHIN_M: f64 = 3.5;

/// How far to their right someone at `position` who faces `heading_rad` has to be of their
/// way to go round places nobody walks over, in metres, keeping `clear_m` metres from
/// them. Negative is to the left. Places are in metres east and north.
pub fn going_round(
    position: (f64, f64),
    heading_rad: f64,
    places: &[(f64, f64)],
    clear_m: f64,
) -> f64 {
    let ahead = (heading_rad.sin(), heading_rad.cos());
    let right = (ahead.1, -ahead.0);
    let mut aside_m = 0.0_f64;
    for place in places {
        let (dx, dy) = (place.0 - position.0, place.1 - position.1);
        let along_m = dx * ahead.0 + dy * ahead.1;
        let across_m = dx * right.0 + dy * right.1;
        let lacks_m = clear_m - across_m.abs();
        if along_m.abs() >= LEAVES_WITHIN_M || lacks_m <= 0.0 {
            continue;
        }
        // Little by little, and all of it where they pass.
        let share = (along_m / LEAVES_WITHIN_M * std::f64::consts::FRAC_PI_2).cos();
        let away = lacks_m * (1.0 - (1.0 - share).powi(2)) * -(1.0_f64.copysign(across_m));
        if away.abs() > aside_m.abs() {
            aside_m = away;
        }
    }
    aside_m
}

/// How far to their right someone at `position` who faces `heading_rad` has to be of their
/// way to go round large things, in metres, keeping `clear_m` metres from each. Of every thing
/// `corners` has the boxes it is made of, each by the four corners it has on the ground, in
/// metres east and north. They pass on the nearer side, through a gap that is wide enough, and
/// keep to their way where that would take them more than `most_m` metres off it.
pub fn going_round_large(
    position: (f64, f64),
    heading_rad: f64,
    corners: &[[(f64, f64); 4]],
    (clear_m, most_m): (f64, f64),
) -> f64 {
    let ahead = (heading_rad.sin(), heading_rad.cos());
    let right = (ahead.1, -ahead.0);
    let range = |corners: &[(f64, f64); 4], way: (f64, f64)| {
        let off = corners.map(|(x, y)| (x - position.0) * way.0 + (y - position.1) * way.1);
        off.iter().fold((f64::MAX, f64::MIN), |(low, high), off| {
            (low.min(*off), high.max(*off))
        })
    };
    // Where they cannot be: from so far to the right to so far, and how far ahead or behind.
    let mut shut: Vec<(f64, f64, f64)> = corners
        .iter()
        .filter_map(|corners| {
            let (behind_m, ahead_m) = range(corners, ahead);
            let along_m = behind_m.max(-ahead_m).max(0.0);
            let (left_m, right_m) = range(corners, right);
            (along_m < LEAVES_WITHIN_M).then_some((left_m - clear_m, right_m + clear_m, along_m))
        })
        .collect();
    shut.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut before: Option<(f64, f64, f64)> = None;
    for next in shut {
        before = match before {
            Some((low, high, along_m)) if next.0 <= high => {
                Some((low, high.max(next.1), along_m.min(next.2)))
            }
            // What is to the left of them altogether is not in their way.
            Some((low, high, _)) if low < 0.0 && high > 0.0 => break,
            _ => Some(next),
        };
    }
    let Some((low, high, along_m)) = before.filter(|(low, high, _)| *low < 0.0 && *high > 0.0)
    else {
        return 0.0;
    };
    let away_m = if high <= -low { high } else { low };
    if away_m.abs() > most_m {
        return 0.0;
    }
    let share = (along_m / LEAVES_WITHIN_M * std::f64::consts::FRAC_PI_2).cos();
    away_m * (1.0 - (1.0 - share).powi(2))
}

impl Walker {
    /// Where the walker is on a line now, without moving, as metres east
    /// and north and the compass direction faced. `None` for a line with
    /// no length.
    pub fn place(&self, line: &[(f64, f64)]) -> Option<((f64, f64), f64)> {
        let (on_line, toward_end) = point_on(line, self.along_m)?;
        let facing = if self.forward {
            toward_end
        } else {
            (-toward_end.0, -toward_end.1)
        };
        // Right of the direction of travel, seen from above.
        let right = (facing.1, -facing.0);
        Some((
            (
                on_line.0 + right.0 * self.side_m,
                on_line.1 + right.1 * self.side_m,
            ),
            facing.0.atan2(facing.1),
        ))
    }

    /// Turns to go the other way along the same side of the line.
    pub fn turn_back(&mut self) {
        self.forward = !self.forward;
        self.side_m = -self.side_m;
    }

    /// Goes the other way along the other side of the line, as after
    /// crossing it.
    pub fn cross_over(&mut self) {
        self.forward = !self.forward;
    }

    /// Walks for `dt` seconds along `line`, given in metres east and
    /// north. Anything in `others`, also in metres east and north, that is
    /// close ahead makes the walker wait. `None` for a line with no length.
    pub fn step(
        &mut self,
        dt: f64,
        line: &[(f64, f64)],
        others: &[(f64, f64)],
    ) -> Option<WalkerStep> {
        let (position, heading_rad) = self.place(line)?;
        let facing = (heading_rad.sin(), heading_rad.cos());
        let waiting = others.iter().any(|other| {
            let (dx, dy) = (other.0 - position.0, other.1 - position.1);
            let ahead = dx * facing.0 + dy * facing.1;
            let aside = (dx * facing.1 - dy * facing.0).abs();
            ahead > 0.05 && ahead < STOP_WITHIN_M && aside < BODY_WIDTH_M
        });
        let total = length_of(line);
        let first_m = self.short_m.0.clamp(0.0, total * 0.5);
        let last_m = total - self.short_m.1.clamp(0.0, total * 0.5);
        if !waiting {
            let step = self.speed_m_s.max(0.0) * dt.max(0.0);
            // Whoever is already past where they stop stays there.
            self.along_m = if self.forward {
                (self.along_m + step).min(last_m.max(self.along_m))
            } else {
                (self.along_m - step).max(first_m.min(self.along_m))
            };
        }
        let at_end = if self.forward {
            self.along_m >= last_m - 1e-9
        } else {
            self.along_m <= first_m + 1e-9
        };
        let (position, heading_rad) = self.place(line)?;
        Some(WalkerStep {
            position,
            heading_rad,
            at_end,
            waiting,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    /// 100 m east, then 50 m north.
    const LINE: [(f64, f64); 3] = [(0.0, 0.0), (100.0, 0.0), (100.0, 50.0)];

    #[test]
    fn a_walker_keeps_right_follows_the_bend_and_stops_at_the_end() {
        let mut walker = Walker {
            along_m: 0.0,
            forward: true,
            side_m: 3.0,
            short_m: (0.0, 0.0),
            speed_m_s: 1.4,
        };
        let first = walker.step(10.0, &LINE, &[]).unwrap();
        // Heading east, the right-hand side is the south.
        assert!((first.position.0 - 14.0).abs() < 1e-9);
        assert!((first.position.1 + 3.0).abs() < 1e-9);
        assert!((first.heading_rad - FRAC_PI_2).abs() < 1e-9);
        assert!(!first.at_end && !first.waiting);
        // Round the bend, heading north, the right-hand side is the east.
        let later = walker.step(70.0, &LINE, &[]).unwrap();
        assert!((later.position.0 - 103.0).abs() < 1e-9, "{later:?}");
        assert!((later.position.1 - 12.0).abs() < 1e-9, "{later:?}");
        assert!(later.heading_rad.abs() < 1e-9);
        let end = walker.step(1_000.0, &LINE, &[]).unwrap();
        assert!(end.at_end);
        assert!((walker.along_m - 150.0).abs() < 1e-9);
    }

    #[test]
    fn large_things_are_gone_round_on_the_nearer_side() {
        let thing = |left: f64, right: f64, ahead: f64| {
            let (near, far) = (ahead, ahead + 1.0);
            [(left, near), (right, near), (right, far), (left, far)]
        };
        let aside = |things: &[_]| going_round_large((0.0, 0.0), 0.0, things, (0.4, 2.0));
        // Walking north: to the right of one that is mostly to the left.
        assert!((aside(&[thing(-1.0, 0.2, -0.5)]) - 0.6).abs() < 1e-9);
        assert!((aside(&[thing(-0.3, 1.0, -0.5)]) + 0.7).abs() < 1e-9);
        // Little by little on the way there, and not for what is far or beside them.
        let coming = aside(&[thing(-1.0, 0.2, 2.0)]);
        assert!(coming > 0.05 && coming < 0.6, "{coming}");
        assert_eq!(aside(&[thing(-1.0, 0.2, 4.0)]), 0.0);
        assert_eq!(aside(&[thing(0.5, 1.0, 0.0)]), 0.0);
        // Between the legs of an arch, and not into what stands next to the nearer side.
        assert_eq!(aside(&[thing(-2.0, -1.0, 0.0), thing(1.0, 2.0, 0.0)]), 0.0);
        let beside = aside(&[thing(-0.3, 0.2, -0.5), thing(0.5, 1.0, -0.5)]);
        assert!((beside + 0.7).abs() < 1e-9, "{beside}");
        // Nobody walks into the road for a wall across their way.
        assert_eq!(aside(&[thing(-3.0, 3.0, 0.0)]), 0.0);
    }

    #[test]
    fn walking_back_uses_the_other_side() {
        let mut walker = Walker {
            along_m: 150.0,
            forward: false,
            side_m: 3.0,
            short_m: (0.0, 0.0),
            speed_m_s: 1.0,
        };
        let step = walker.step(60.0, &LINE, &[]).unwrap();
        // Back down the north leg and 10 m west: facing west, right is north.
        assert!((step.position.0 - 90.0).abs() < 1e-9, "{step:?}");
        assert!((step.position.1 - 3.0).abs() < 1e-9, "{step:?}");
        let end = walker.step(1_000.0, &LINE, &[]).unwrap();
        assert!(end.at_end);
        assert_eq!(walker.along_m, 0.0);
    }

    #[test]
    fn someone_close_ahead_makes_a_walker_wait_and_someone_behind_does_not() {
        let mut walker = Walker {
            along_m: 10.0,
            forward: true,
            side_m: 0.0,
            short_m: (0.0, 0.0),
            speed_m_s: 1.4,
        };
        let blocked = walker.step(1.0, &LINE, &[(11.0, 0.2)]).unwrap();
        assert!(blocked.waiting);
        assert_eq!(walker.along_m, 10.0);
        for other in [(9.0, 0.0), (11.0, 2.0), (14.0, 0.0)] {
            let step = walker.step(0.1, &LINE, &[other]).unwrap();
            assert!(!step.waiting, "{other:?}");
        }
        assert_eq!(walker.step(1.0, &[(5.0, 5.0)], &[]), None);
    }

    #[test]
    fn whoever_goes_round_a_place_keeps_clear_of_it_and_comes_back() {
        for (spot, goes_left) in [((0.0, 0.2), true), ((0.0, -0.2), false)] {
            let mut before = None;
            for step in 0..200 {
                let east = f64::from(step) * 0.05 - 5.0;
                // Heading east, the right-hand side is the south.
                let at = (east, -going_round((east, 0.0), FRAC_PI_2, &[spot], 1.2));
                let off_m = (at.0 - spot.0).hypot(at.1 - spot.1);
                assert!(off_m > 1.0, "{off_m} m from it at {east}");
                assert!(at.1.abs() < 1e-9 || (at.1 < 0.0) == goes_left);
                if let Some(before) = before.replace(at.1) {
                    let jump: f64 = at.1 - before;
                    assert!(jump.abs() < 0.06, "a jump of {jump} at {east}");
                }
                assert!(east.abs() < LEAVES_WITHIN_M || at.1.abs() < 1e-9);
            }
        }
        assert_eq!(going_round((0.0, 0.0), 0.0, &[(3.0, 0.0)], 1.2), 0.0);
    }

    #[test]
    fn a_walker_stops_short_and_turns_without_changing_sides() {
        let mut walker = Walker {
            along_m: 90.0,
            forward: true,
            side_m: 3.0,
            short_m: (4.0, 6.0),
            speed_m_s: 1.0,
        };
        let end = walker.step(100.0, &LINE, &[]).unwrap();
        assert!(end.at_end);
        assert!((walker.along_m - 144.0).abs() < 1e-9);
        let before = walker.place(&LINE).unwrap().0;
        walker.turn_back();
        let after = walker.place(&LINE).unwrap().0;
        assert!((before.0 - after.0).hypot(before.1 - after.1) < 1e-9);
        assert!(walker.step(1_000.0, &LINE, &[]).unwrap().at_end);
        assert!((walker.along_m - 4.0).abs() < 1e-9);
        let near = walker.place(&LINE).unwrap().0;
        walker.cross_over();
        let far = walker.place(&LINE).unwrap().0;
        assert!(((near.1 - far.1).abs() - 6.0).abs() < 1e-9);
    }
}
