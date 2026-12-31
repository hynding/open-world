//! The awnings and balconies of a tile, so sorted that a look past them asks few of them.
//!
//! A tile in the middle of a town has thousands, and the camera looks for what is in its way
//! many times a frame.

use crate::shopfront::Awning;
use ow_math::DVec3;

/// How many of them make up a bunch, at the most.
const IN_A_BUNCH: usize = 12;
/// How much further than they reach a look is still taken to pass them, in metres, so that
/// rounding leaves none out.
const SPARE_M: f64 = 0.01;

/// A ball with some of them in it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ball {
    middle: DVec3,
    reach_m: f64,
}

impl Ball {
    fn round(awnings: &[Awning]) -> Self {
        let (low, high) = awnings.iter().fold(
            (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY)),
            |(low, high), it| (low.min(it.middle), high.max(it.middle)),
        );
        let middle = (low + high) * 0.5;
        let reach_m = awnings
            .iter()
            .map(|it| {
                let corner_m: f64 = it.half.iter().map(|half| half.length()).sum();
                it.middle.distance(middle) + corner_m
            })
            .fold(0.0, f64::max);
        Self {
            middle,
            reach_m: reach_m + SPARE_M,
        }
    }

    /// Whether the way from a place, `way` long, comes into it.
    fn is_on(&self, from: DVec3, way: DVec3) -> bool {
        let at = self.middle - from;
        let long = way.length_squared();
        let share = if long > 0.0 {
            (at.dot(way) / long).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (at - way * share).length_squared() <= self.reach_m * self.reach_m
    }
}

/// The awnings and balconies of a tile.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Awnings {
    /// Those of a bunch one after another.
    sorted: Vec<Awning>,
    /// A ball round each bunch, and one round all of them.
    bunches: Vec<Ball>,
    all: Option<Ball>,
}

impl Awnings {
    /// Sorts them.
    pub fn new(mut awnings: Vec<Awning>) -> Self {
        sort(&mut awnings);
        Self {
            bunches: awnings.chunks(IN_A_BUNCH).map(Ball::round).collect(),
            all: (!awnings.is_empty()).then(|| Ball::round(&awnings)),
            sorted: awnings,
        }
    }

    /// Those met on the way from one place to another, in no order, each with how far along it
    /// is met, 0 to 1. Places are in Earth-centred metres.
    pub fn met(&self, from: DVec3, to: DVec3) -> impl Iterator<Item = (f64, &Awning)> {
        let way = to - from;
        let near = self.all.is_some_and(|all| all.is_on(from, way));
        let bunches = if near { self.bunches.as_slice() } else { &[] };
        bunches
            .iter()
            .zip(self.sorted.chunks(IN_A_BUNCH))
            .filter(move |(ball, _)| ball.is_on(from, way))
            .flat_map(|(_, bunch)| bunch)
            .filter_map(move |it| Some((it.met(from, to)?, it)))
    }
}

/// Puts those that are near each other one after another, in whole bunches.
fn sort(awnings: &mut [Awning]) {
    if awnings.len() <= IN_A_BUNCH {
        return;
    }
    let (low, high) = awnings.iter().fold(
        (DVec3::splat(f64::INFINITY), DVec3::splat(f64::NEG_INFINITY)),
        |(low, high), it| (low.min(it.middle), high.max(it.middle)),
    );
    let wide = high - low;
    let along = if wide.x >= wide.y && wide.x >= wide.z {
        DVec3::X
    } else if wide.y >= wide.z {
        DVec3::Y
    } else {
        DVec3::Z
    };
    let half = (awnings.len() / 2).next_multiple_of(IN_A_BUNCH);
    if half < awnings.len() {
        awnings.select_nth_unstable_by(half, |a, b| {
            (a.middle.dot(along)).total_cmp(&b.middle.dot(along))
        });
    }
    let (one, other) = awnings.split_at_mut(half);
    // A half that took all there is, is a bunch and a bit, which are as well as they are.
    if !other.is_empty() {
        sort(one);
        sort(other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::SeededRng;

    fn some(count: usize, rng: &mut SeededRng) -> Vec<Awning> {
        let mut within = |most: f64| (rng.next_f64() - 0.5) * 2.0 * most;
        (0..count)
            .map(|_| Awning {
                middle: DVec3::new(
                    -2.5e6 + within(400.0),
                    -4.6e6 + within(300.0),
                    3.5e6 + within(300.0),
                ),
                half: [
                    DVec3::new(within(0.5) + 2.0, 0.3, 0.0),
                    DVec3::new(-0.3, 0.8, 0.1),
                    DVec3::new(0.0, 0.1, 0.6),
                ],
            })
            .collect()
    }

    #[test]
    fn a_look_meets_the_same_ones_as_if_each_were_asked() {
        let mut rng = SeededRng::new(7);
        let mut hits = 0;
        for count in [0, 1, 12, 13, 24, 25, 700, 5000] {
            let all = some(count, &mut rng);
            let sorted = Awnings::new(all.clone());
            assert_eq!(sorted.sorted.len(), count);
            for number in 0..200 {
                let mut place = || some(1, &mut rng)[0].middle;
                let (from, mut to) = (place(), place());
                // Some looks are short, and some go to one of them.
                match (number % 4, all.get(number)) {
                    (0, _) => to = from + (to - from) * 0.01,
                    (1, Some(one)) => to = one.middle,
                    (2, _) => to = from,
                    _ => {}
                }
                let shares = |met: &mut dyn Iterator<Item = f64>| {
                    let mut met: Vec<f64> = met.collect();
                    met.sort_by(f64::total_cmp);
                    met
                };
                let each = shares(&mut all.iter().filter_map(|it| it.met(from, to)));
                let quick = shares(&mut sorted.met(from, to).map(|(share, _)| share));
                assert_eq!(each, quick);
                hits += each.len();
            }
        }
        assert!(hits > 100, "{hits}");
    }

    #[test]
    fn a_short_look_asks_few_of_them() {
        let mut rng = SeededRng::new(3);
        let sorted = Awnings::new(some(6000, &mut rng));
        let from = sorted.sorted[100].middle;
        let way = DVec3::new(5.0, 2.0, 0.0);
        let near = sorted.bunches.iter().filter(|ball| ball.is_on(from, way));
        assert!(near.count() * 12 < sorted.bunches.len());
    }
}
