//! What is near each car. Where players are far apart there are cars round every one of them, and
//! a driver minds those on their own streets only.

use ow_math::DVec3;
use std::collections::BTreeMap;

/// The edge of the cubes that places are sorted into, in metres: farther than any driver looks,
/// also one who wants to pass another and sees whether somebody comes.
const CUBE_M: f64 = 1_000.0;

/// A cube of space.
type Cube = [i32; 3];

fn cube_of(at: DVec3) -> Cube {
    [at.x, at.y, at.z].map(|along| (along / CUBE_M).floor() as i32)
}

/// The numbers of some things, by the cube each is in.
pub(super) struct Sorted(BTreeMap<Cube, Vec<usize>>);

impl Sorted {
    /// Sorts things by where they are, in Earth-centred metres, and numbers them from 0.
    pub(super) fn of(places: impl Iterator<Item = DVec3>) -> Self {
        let mut cubes: BTreeMap<Cube, Vec<usize>> = BTreeMap::new();
        for (number, at) in places.enumerate() {
            cubes.entry(cube_of(at)).or_default().push(number);
        }
        Self(cubes)
    }

    /// What is near whoever is in each of the cubes that `others` are in.
    pub(super) fn near_each(&self, others: &Self) -> Near {
        let around = |middle: &Cube| {
            let is_by = |cube: &Cube| {
                let mut ways = cube.iter().zip(middle);
                ways.all(|(one, other)| one.abs_diff(*other) <= 1)
            };
            let by = self.0.iter().filter(|(cube, _)| is_by(cube));
            let mut numbers: Vec<usize> = by.flat_map(|(_, list)| list).copied().collect();
            numbers.sort_unstable();
            (*middle, numbers)
        };
        Near(others.0.keys().map(around).collect())
    }
}

/// The numbers of what is near each of the cubes that somebody is in.
pub(super) struct Near(BTreeMap<Cube, Vec<usize>>);

impl Near {
    /// Everything within [`CUBE_M`] of a place and some things farther off, in the order of
    /// their numbers.
    pub(super) fn to(&self, at: DVec3) -> &[usize] {
        self.0.get(&cube_of(at)).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_near_is_found_in_order_and_nothing_far() {
        let mut rng = ow_math::SeededRng::new(7);
        let mut place = |spread_m: f64| {
            let mut along = || (rng.next_f64() - 0.5) * spread_m;
            DVec3::new(along(), along(), along())
        };
        let things: Vec<DVec3> = (0..400).map(|_| place(12_000.0)).collect();
        let cars: Vec<DVec3> = (0..60).map(|_| place(12_000.0)).collect();
        let sorted = Sorted::of(things.iter().copied());
        let near = sorted.near_each(&Sorted::of(cars.iter().copied()));
        for car in &cars {
            let found = near.to(*car);
            assert!(found.is_sorted());
            for (number, thing) in things.iter().enumerate() {
                let away_m = thing.distance(*car);
                let is_found = found.contains(&number);
                assert!(is_found || away_m > CUBE_M, "missed at {away_m} m");
                assert!(!is_found || away_m < CUBE_M * 4.0, "found at {away_m} m");
            }
        }
    }
}
