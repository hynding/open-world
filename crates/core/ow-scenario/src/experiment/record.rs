//! What is counted while a run goes on.

use super::{Counted, Experiment, Look, Place, Tally};
use ow_geo::{Geodetic, LocalFrame};
use std::collections::BTreeMap;

/// Slower than this, somebody stands still, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.3;
/// Nobody goes faster than this, in metres per second, and a little more in metres: whoever seems
/// to has gone, and another of the same number has come.
const FASTEST_M_S: f64 = 70.0;
const FASTEST_AND_M: f64 = 3.0;
/// How far above or below the height of a line or an area still counts, in metres.
const SAME_HEIGHT_M: f64 = 3.0;

/// Somebody who was seen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    /// What they are counted as.
    pub counted: Counted,
    /// A number that stays theirs while they are there.
    pub id: u64,
    /// Where they are.
    pub at: Geodetic,
}

/// What was counted in one stretch of time of a run.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// When it began, in seconds from when counting began.
    pub from_s: f64,
    /// What is in each column. Nothing where there was nobody to measure.
    pub cells: Vec<Option<f64>>,
}

/// Metres east, metres north and metres above the ellipsoid.
type At = (f64, f64, f64);

/// What a gauge has come to in a row so far.
#[derive(Debug, Clone, Copy, Default)]
struct Count {
    /// Crossed to the right, or came to the end.
    one: f64,
    /// Crossed to the left.
    other: f64,
    /// Seconds spent, metres gone and seconds stood by all of them together.
    spent_s: f64,
    gone_m: f64,
    stood_s: f64,
}

/// Counts what there is to count in one run.
#[derive(Debug, Clone)]
pub struct Recorder {
    looks: Vec<Look>,
    frame: LocalFrame,
    every_s: f64,
    /// When it last looked.
    last_s: Option<f64>,
    /// Where everybody was then.
    last: BTreeMap<(Counted, u64), At>,
    /// When whoever is on a trip set out, for each gauge.
    set_out: Vec<BTreeMap<(Counted, u64), f64>>,
    /// The tallies as they stood then.
    tallies: BTreeMap<Tally, f64>,
    rows: Vec<Vec<Count>>,
}

/// Whether the way from one place to another crosses a line, and if so whether from its left to
/// its right.
fn crosses(from: At, to: At, (a, b): ((f64, f64), (f64, f64))) -> Option<bool> {
    let (along, up) = (b.0 - a.0, b.1 - a.1);
    let side = |at: At| along * (at.1 - a.1) - up * (at.0 - a.0);
    let (before, after) = (side(from), side(to));
    if (before >= 0.0) == (after >= 0.0) {
        return None;
    }
    let share = before / (before - after);
    let at = (
        from.0 + (to.0 - from.0) * share,
        from.1 + (to.1 - from.1) * share,
    );
    let on = (at.0 - a.0) * along + (at.1 - a.1) * up;
    (0.0..=along * along + up * up)
        .contains(&on)
        .then_some(before >= 0.0)
}

impl Recorder {
    /// Begins a run of an experiment.
    pub fn new(experiment: &Experiment) -> Self {
        let looks: Vec<Look> = experiment
            .gauges
            .iter()
            .map(|gauge| gauge.look.clone())
            .collect();
        let start = experiment.start;
        Self {
            frame: LocalFrame::at(Geodetic::from_degrees(
                start.latitude_deg,
                start.longitude_deg,
                0.0,
            )),
            every_s: experiment.every_s,
            last_s: None,
            last: BTreeMap::new(),
            set_out: vec![BTreeMap::new(); looks.len()],
            tallies: BTreeMap::new(),
            rows: vec![vec![Count::default(); looks.len()]; experiment.rows()],
            looks,
        }
    }

    /// Metres east and north of the start.
    fn flat(&self, (latitude_deg, longitude_deg): Place) -> (f64, f64) {
        let at = Geodetic::from_degrees(latitude_deg, longitude_deg, 0.0);
        let local = self.frame.to_local(at.to_ecef());
        (local.x, -local.z)
    }

    /// Looks at who is where at a moment, in seconds from when counting begins: below 0 while
    /// the town settles. Nothing of that is told, but who sets out on a trip then is remembered.
    pub fn look(&mut self, at_s: f64, seen: &[Seen], tallies: &[(Tally, f64)]) {
        let now: BTreeMap<(Counted, u64), At> = seen
            .iter()
            .map(|one| {
                let level = Geodetic::new(one.at.latitude_rad, one.at.longitude_rad, 0.0);
                let local = self.frame.to_local(level.to_ecef());
                ((one.counted, one.id), (local.x, -local.z, one.at.height_m))
            })
            .collect();
        if let Some(last_s) = self.last_s.filter(|last_s| *last_s < at_s) {
            self.count((last_s, at_s), &now, tallies);
        }
        self.last_s = Some(at_s);
        self.last = now;
        self.tallies.extend(tallies.iter().copied());
    }

    fn count(
        &mut self,
        (from_s, to_s): (f64, f64),
        now: &BTreeMap<(Counted, u64), At>,
        tallies: &[(Tally, f64)],
    ) {
        let passed_s = to_s - from_s;
        // A look belongs to the row that most of the time since the last one is in.
        let middle_s = (from_s + to_s) * 0.5;
        let number = (middle_s >= 0.0).then_some((middle_s / self.every_s) as usize);
        let most_m = FASTEST_M_S * passed_s + FASTEST_AND_M;
        let moved: Vec<((Counted, u64), At, At)> = now
            .iter()
            .filter_map(|(who, at)| {
                let was = *self.last.get(who)?;
                let far_m = (at.0 - was.0).hypot(at.1 - was.1);
                (far_m <= most_m).then_some((*who, was, *at))
            })
            .collect();
        let crossed: Vec<Vec<((Counted, u64), bool)>> = self
            .looks
            .iter()
            .map(|look| match look {
                Look::Line {
                    counted,
                    between: (a, b),
                    height_m,
                } => {
                    let line = (self.flat(*a), self.flat(*b));
                    let over = moved
                        .iter()
                        .filter(|(who, _, to)| who.0 == *counted && is_at_height(to.2, *height_m));
                    over.filter_map(|(who, from, to)| Some((*who, crosses(*from, *to, line)?)))
                        .collect()
                }
                _ => Vec::new(),
            })
            .collect();
        for (number_of, look) in self.looks.iter().enumerate() {
            let mut count = Count::default();
            match look {
                Look::Line { .. } => {
                    for (_, to_right) in crossed.get(number_of).into_iter().flatten() {
                        if *to_right {
                            count.one += 1.0;
                        } else {
                            count.other += 1.0;
                        }
                    }
                }
                Look::Area {
                    counted,
                    at,
                    within_m,
                    height_m,
                } => {
                    let middle = self.flat(*at);
                    let there = moved.iter().filter(|(who, _, to)| {
                        who.0 == *counted
                            && is_at_height(to.2, *height_m)
                            && (to.0 - middle.0).hypot(to.1 - middle.1) <= *within_m
                    });
                    for (_, from, to) in there {
                        let gone_m = (to.0 - from.0).hypot(to.1 - from.1);
                        count.spent_s += passed_s;
                        count.gone_m += gone_m;
                        if gone_m < STANDS_BELOW_M_S * passed_s {
                            count.stood_s += passed_s;
                        }
                    }
                }
                Look::Trip(first, last) => {
                    let Some(out) = self.set_out.get_mut(number_of) else {
                        continue;
                    };
                    out.retain(|who, _| now.contains_key(who));
                    for (who, _) in crossed.get(*last).into_iter().flatten() {
                        if let Some(since_s) = out.remove(who) {
                            count.one += 1.0;
                            count.spent_s += middle_s - since_s;
                        }
                    }
                    for (who, _) in crossed.get(*first).into_iter().flatten() {
                        out.insert(*who, middle_s);
                    }
                }
                Look::Tally(tally) => {
                    let now = tallies.iter().find(|(kind, _)| kind == tally);
                    let was = self.tallies.get(tally).copied().unwrap_or(0.0);
                    count.one += now.map_or(0.0, |(_, now)| now - was);
                }
            }
            let row = number.and_then(|number| self.rows.get_mut(number));
            if let Some(held) = row.and_then(|row| row.get_mut(number_of)) {
                held.one += count.one;
                held.other += count.other;
                held.spent_s += count.spent_s;
                held.gone_m += count.gone_m;
                held.stood_s += count.stood_s;
            }
        }
    }

    /// What was counted, row by row.
    pub fn rows(&self) -> Vec<Row> {
        let every_s = self.every_s;
        self.rows
            .iter()
            .enumerate()
            .map(|(number, counts)| {
                let looks = self.looks.iter().zip(counts);
                Row {
                    from_s: number as f64 * every_s,
                    cells: looks
                        .flat_map(|(look, count)| count.cells(look, every_s))
                        .collect(),
                }
            })
            .collect()
    }
}

impl Count {
    /// What it comes to, in the order of the columns of its gauge.
    fn cells(&self, look: &Look, every_s: f64) -> Vec<Option<f64>> {
        let share = |of: f64, by: f64| (by > 0.0).then(|| of / by);
        match look {
            Look::Line { .. } => vec![Some(self.one), Some(self.other)],
            Look::Area { .. } => vec![
                Some(self.spent_s / every_s),
                share(self.gone_m, self.spent_s),
                Some(self.stood_s / every_s),
            ],
            Look::Trip(..) => vec![Some(self.one), share(self.spent_s, self.one)],
            Look::Tally(_) => vec![Some(self.one)],
        }
    }
}

fn is_at_height(at_m: f64, height_m: Option<f64>) -> bool {
    height_m.is_none_or(|height_m| (at_m - height_m).abs() <= SAME_HEIGHT_M)
}
