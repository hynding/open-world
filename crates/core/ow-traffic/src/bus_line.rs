//! Bus lines: where the buses of a number go, between which ends.

use ow_math::DVec3;

/// How far from the line a stretch of road may be to be part of it, in metres. Roads are
/// wide, and a line is drawn with few points.
const BESIDE_M: f64 = 25.0;
/// The least share of a stretch of road that it takes one on along the line, for the
/// stretch to be part of it and not to cross it.
const ALONG_SHARE: f64 = 0.7;

/// A bus line: buses with one number that go to and fro between two ends.
#[derive(Debug, Clone, PartialEq)]
pub struct BusLine {
    /// The number on its buses, 1 to 99.
    pub number: u8,
    /// What its first and its last end are called, as the front of a bus says.
    pub ends: [String; 2],
    /// The way, in Earth-centred metres at height 0.
    way: Vec<DVec3>,
    /// How far from the first end each point of the way is, in metres.
    gone_m: Vec<f64>,
}

/// How a stretch of road is part of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Along {
    /// Whether it leads from the first end to the last.
    pub onward: bool,
    /// How far from the first end it begins and stops, in metres.
    pub from_m: f64,
    /// See `from_m`.
    pub to_m: f64,
}

impl BusLine {
    /// A line along `way`, in Earth-centred metres at height 0. Nothing for a way without
    /// length or a number that does not fit on a bus.
    pub fn new(number: u8, ends: [String; 2], way: Vec<DVec3>) -> Option<Self> {
        let mut gone_m = vec![0.0];
        let mut sum_m = 0.0;
        for pair in way.windows(2) {
            let [a, b] = pair else { continue };
            sum_m += a.distance(*b);
            gone_m.push(sum_m);
        }
        ((1..=99).contains(&number) && sum_m > 0.0).then_some(Self {
            number,
            ends,
            way,
            gone_m,
        })
    }

    /// The way it takes, from its first end to its last, in Earth-centred metres.
    pub fn way(&self) -> &[DVec3] {
        &self.way
    }

    /// How long the line is, in metres.
    pub fn length_m(&self) -> f64 {
        self.gone_m.last().copied().unwrap_or(0.0)
    }

    /// The end its buses go to: the last if they go `onward`.
    pub fn towards(&self, onward: bool) -> &str {
        &self.ends[usize::from(onward)]
    }

    /// How far from the first end the place on the line nearest `at` is, and how far off the
    /// line `at` is, in metres.
    pub fn beside(&self, at: DVec3) -> (f64, f64) {
        let mut best = (0.0, f64::INFINITY);
        for (pair, gone_m) in self.way.windows(2).zip(&self.gone_m) {
            let [a, b] = pair else { continue };
            let way = *b - *a;
            let share = ((at - *a).dot(way) / way.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let off_m = at.distance(*a + way * share);
            if off_m < best.1 {
                best = (gone_m + way.length() * share, off_m);
            }
        }
        best
    }

    /// The place so many metres from the first end, in Earth-centred metres, and the way the
    /// line goes on there, one metre long.
    pub fn at(&self, along_m: f64) -> Option<(DVec3, DVec3)> {
        let last = self.way.len().checked_sub(2)?;
        let piece = self.gone_m.partition_point(|gone_m| *gone_m <= along_m);
        let piece = piece.saturating_sub(1).min(last);
        let (a, b) = (*self.way.get(piece)?, *self.way.get(piece + 1)?);
        let way = (b - a).normalize_or(DVec3::ZERO);
        let on_m = (along_m - self.gone_m.get(piece)?).clamp(0.0, a.distance(b));
        Some((a + way * on_m, way))
    }

    /// How a stretch of road from `start` to `end`, in Earth-centred metres at height 0, is
    /// part of the line, if it is.
    pub fn runs_along(&self, start: DVec3, end: DVec3) -> Option<Along> {
        let ((from_m, from_off_m), (to_m, to_off_m)) = (self.beside(start), self.beside(end));
        let is_beside = from_off_m <= BESIDE_M && to_off_m <= BESIDE_M;
        let takes_on = (to_m - from_m).abs() >= start.distance(end) * ALONG_SHARE;
        (is_beside && takes_on && to_m != from_m).then_some(Along {
            onward: to_m > from_m,
            from_m,
            to_m,
        })
    }

    /// How far somebody who goes `onward` or back still has to go along the line from
    /// `from_m` to `to_m` metres from the first end; negative if it is behind them.
    pub fn left_m(onward: bool, from_m: f64, to_m: f64) -> f64 {
        if onward { to_m - from_m } else { from_m - to_m }
    }
}

/// The last words of the names of streets that are left out where two of them name a corner.
const KINDS_OF_STREET: [&str; 14] = [
    "Avenue",
    "Boulevard",
    "Circle",
    "Court",
    "Drive",
    "Highway",
    "Lane",
    "Parkway",
    "Place",
    "Road",
    "Street",
    "Terrace",
    "Way",
    "Walk",
];

/// The first words that are left out in the same way.
const SIDES_OF_TOWN: [&str; 4] = ["North ", "South ", "East ", "West "];

/// What a stop by the corner of two streets is called, as in "Wilshire & 14th".
pub fn corner_name(along: &str, across: &str) -> String {
    let short = |name: &str| {
        let name = name.trim();
        let name = SIDES_OF_TOWN
            .iter()
            .find_map(|side| name.strip_prefix(side))
            .filter(|rest| rest.contains(' '))
            .unwrap_or(name);
        match name.rsplit_once(' ') {
            Some((first, last)) if KINDS_OF_STREET.contains(&last) => first.to_owned(),
            _ => name.to_owned(),
        }
    };
    format!("{} & {}", short(along), short(across))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line() -> BusLine {
        let way = [(0.0, 0.0), (1000.0, 0.0), (1000.0, 500.0)]
            .map(|(x, z)| DVec3::new(x, 0.0, z))
            .to_vec();
        BusLine::new(2, ["Beach".to_owned(), "Hills".to_owned()], way).unwrap()
    }

    #[test]
    fn a_place_along_the_line_is_found_with_the_way_it_goes_there() {
        let (at, way) = line().at(1_200.0).unwrap();
        assert_eq!((at.x, at.z, way.z), (1_000.0, 200.0, 1.0));
        assert_eq!(line().at(9_000.0).unwrap().0.z, 500.0);
        assert_eq!(line().at(-5.0).unwrap().0.x, 0.0);
    }

    #[test]
    fn roads_along_the_line_are_part_of_it_and_roads_across_it_are_not() {
        let line = line();
        assert_eq!(line.length_m(), 1500.0);
        let at = |x: f64, z: f64| DVec3::new(x, 0.0, z);
        let on = line.runs_along(at(200.0, 5.0), at(400.0, 5.0)).unwrap();
        assert!(on.onward && (on.from_m, on.to_m) == (200.0, 400.0));
        let back = line.runs_along(at(1003.0, 300.0), at(1003.0, 100.0));
        assert!(!back.unwrap().onward);
        assert_eq!(line.runs_along(at(500.0, -20.0), at(500.0, 20.0)), None);
        assert_eq!(line.runs_along(at(200.0, 80.0), at(400.0, 80.0)), None);
        assert_eq!(line.towards(true), "Hills");
        assert_eq!(BusLine::left_m(false, 400.0, 100.0), 300.0);
    }

    #[test]
    fn a_line_without_length_is_none() {
        let ends = ["A".to_owned(), "B".to_owned()];
        assert_eq!(BusLine::new(1, ends.clone(), vec![DVec3::ZERO]), None);
        assert_eq!(BusLine::new(0, ends, vec![DVec3::ZERO, DVec3::X]), None);
    }

    #[test]
    fn a_corner_is_named_in_short() {
        assert_eq!(
            corner_name("Wilshire Boulevard", "14th Street"),
            "Wilshire & 14th"
        );
        assert_eq!(
            corner_name("Broadway", "The Strand"),
            "Broadway & The Strand"
        );
    }
}
