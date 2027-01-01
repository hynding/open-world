//! What the runs of a setting come to together, and how far that can be relied on.

use super::{Comes, Experiment, Row};

/// How far the mean of a few runs may be off at the 95 % level, in standard errors, for 2, 3, 4
/// and more runs: Student's t. Past the end it is that of very many.
const T_95: [f64; 29] = [
    12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201, 2.179, 2.160,
    2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086, 2.080, 2.074, 2.069, 2.064, 2.060, 2.056,
    2.052, 2.048, 2.045,
];
const T_95_MANY: f64 = 1.96;

/// How much more or less a setting has than the first one, run by run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Change {
    /// The mean of the differences between runs of the same seed.
    pub mean: f64,
    /// Where the true one lies between with 95 % confidence, if there is more than one run.
    pub between: Option<(f64, f64)>,
}

/// What one column comes to in one setting.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    /// Which setting, counted from 0.
    pub setting: usize,
    /// Which column, counted from 0.
    pub column: usize,
    /// How many runs had something to measure.
    pub runs: usize,
    /// The mean of the runs.
    pub mean: f64,
    /// How far the runs lie apart: their standard deviation, if there is more than one.
    pub deviation: Option<f64>,
    /// Where the true mean lies between with 95 % confidence, if there is more than one run.
    pub between: Option<(f64, f64)>,
    /// The least and the most of the runs.
    pub range: (f64, f64),
    /// What is different from the first setting; nothing for that one itself.
    pub change: Option<Change>,
    /// How much more there was in the second half of the time than in the first, as a share of
    /// the mean. Far from 0 the town had not settled, or something grew the whole time.
    pub drift: Option<f64>,
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn deviation(values: &[f64]) -> Option<f64> {
    let middle = mean(values)?;
    let squares: f64 = values.iter().map(|value| (value - middle).powi(2)).sum();
    (values.len() > 1).then(|| (squares / (values.len() - 1) as f64).sqrt())
}

/// How far the mean of some runs may be from the true one, with 95 % confidence, to each side.
/// Nothing for fewer than two.
pub fn margin_95(values: &[f64]) -> Option<f64> {
    let apart = deviation(values)?;
    let t = T_95.get(values.len().checked_sub(2)?);
    Some(t.copied().unwrap_or(T_95_MANY) * apart / (values.len() as f64).sqrt())
}

fn around(middle: f64, values: &[f64]) -> Option<(f64, f64)> {
    margin_95(values).map(|margin| (middle - margin, middle + margin))
}

/// What a column of some rows comes to, each row being `every_s` seconds long.
fn comes_to(rows: &[Row], column: usize, comes: Comes, every_s: f64) -> Option<f64> {
    let cell = |row: &Row, column: usize| row.cells.get(column).copied().flatten();
    let values: Vec<f64> = rows.iter().filter_map(|row| cell(row, column)).collect();
    let all: f64 = values.iter().sum();
    match comes {
        Comes::PerHour => (!rows.is_empty()).then(|| all * 3_600.0 / (every_s * rows.len() as f64)),
        Comes::InAll => Some(all),
        Comes::Mean => mean(&values),
        Comes::MeanBy(weight) => {
            let (mut sum, mut weights) = (0.0, 0.0);
            for row in rows {
                if let (Some(value), Some(by)) = (cell(row, column), cell(row, weight)) {
                    sum += value * by;
                    weights += by;
                }
            }
            (weights > 0.0).then(|| sum / weights)
        }
    }
}

/// Sums up the runs of an experiment: `runs` holds the rows of each of its trials, in their
/// order. What no run of a setting could measure is left out.
pub(super) fn sum_up(experiment: &Experiment, runs: &[Vec<Row>]) -> Vec<Summary> {
    let every_s = experiment.every_s;
    let each = (experiment.runs as usize).max(1);
    let columns = experiment.columns();
    let of_runs = |setting: usize, column: usize, comes: Comes| -> Vec<Option<f64>> {
        let own = runs.iter().skip(setting * each).take(each);
        own.map(|rows| comes_to(rows, column, comes, every_s))
            .collect()
    };
    let mut all = Vec::new();
    for setting in 0..experiment.settings() {
        for (number, column) in columns.iter().enumerate() {
            let own = of_runs(setting, number, column.comes);
            let values: Vec<f64> = own.iter().copied().flatten().collect();
            let Some(middle) = mean(&values) else {
                continue;
            };
            let first = of_runs(0, number, column.comes);
            let apart: Vec<f64> = own
                .iter()
                .zip(&first)
                .filter_map(|(own, first)| Some((*own)? - (*first)?))
                .collect();
            let change = mean(&apart).filter(|_| setting > 0).map(|middle| Change {
                mean: middle,
                between: around(middle, &apart),
            });
            let halves: Vec<f64> = runs
                .iter()
                .skip(setting * each)
                .take(each)
                .filter_map(|rows| {
                    let (early, late) = rows.split_at(rows.len() / 2);
                    let of = |rows| comes_to(rows, number, column.comes, every_s);
                    Some(of(late)? - of(early)?)
                })
                .collect();
            let drift = mean(&halves).filter(|_| middle != 0.0);
            all.push(Summary {
                setting,
                column: number,
                runs: values.len(),
                mean: middle,
                deviation: deviation(&values),
                between: around(middle, &values),
                range: values.iter().fold(
                    (f64::INFINITY, f64::NEG_INFINITY),
                    |(least, most), value| (least.min(*value), most.max(*value)),
                ),
                change,
                drift: drift.map(|apart| apart / middle),
            });
        }
    }
    all
}
