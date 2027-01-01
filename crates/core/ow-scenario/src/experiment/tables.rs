//! What came of an experiment, as tables of text that other programs read: the first line names
//! the columns, commas stand between them and nothing stands where nothing was measured.

use super::sums::sum_up;
use super::{Comes, Experiment, Row, Summary};

/// How many digits after the point are kept: more than anything here is known to.
const DIGITS: i32 = 6;

/// What came of an experiment.
#[derive(Debug, Clone, PartialEq)]
pub struct Results {
    /// The experiment.
    pub experiment: Experiment,
    /// The rows of each of its trials, in the order of [`Experiment::trials`].
    pub runs: Vec<Vec<Row>>,
}

/// A word as a cell.
fn quoted(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

fn written(value: f64) -> String {
    let scale = 10_f64.powi(DIGITS);
    let rounded = (value * scale).round() / scale;
    // There is no nought below nought.
    format!("{}", if rounded == 0.0 { 0.0 } else { rounded })
}

fn cell(value: Option<f64>) -> String {
    value.map(written).unwrap_or_default()
}

fn line(cells: impl IntoIterator<Item = String>) -> String {
    let cells: Vec<String> = cells.into_iter().collect();
    format!("{}\n", cells.join(","))
}

impl Results {
    /// What each thing that was varied is in a setting, as cells.
    fn setting_cells(&self, setting: usize) -> Vec<String> {
        let values = self.experiment.values_in(setting);
        values.iter().map(|(word, _)| quoted(word)).collect()
    }

    fn varied_names(&self) -> Vec<String> {
        let varied = self.experiment.varied.iter();
        varied.map(|varied| quoted(&varied.name)).collect()
    }

    /// One line for each stretch of time of each run.
    pub fn rows_csv(&self) -> String {
        let columns = self.experiment.columns();
        let mut names = vec!["setting".to_owned()];
        names.extend(self.varied_names());
        names.extend(["run", "seed", "from_s", "to_s"].map(str::to_owned));
        names.extend(columns.iter().map(|column| column.name.clone()));
        let mut text = line(names);
        for (trial, rows) in self.experiment.trials().iter().zip(&self.runs) {
            for row in rows {
                let mut cells = vec![(trial.setting + 1).to_string()];
                cells.extend(self.setting_cells(trial.setting));
                cells.extend([
                    (trial.run + 1).to_string(),
                    trial.seed.to_string(),
                    written(row.from_s),
                    written(row.from_s + self.experiment.every_s),
                ]);
                cells.extend(row.cells.iter().map(|value| cell(*value)));
                text.push_str(&line(cells));
            }
        }
        text
    }

    /// What each column comes to in each setting.
    pub fn summaries(&self) -> Vec<Summary> {
        sum_up(&self.experiment, &self.runs)
    }

    /// One line for each column in each setting: [`Summary`].
    pub fn summary_csv(&self) -> String {
        let columns = self.experiment.columns();
        let mut names = vec!["setting".to_owned()];
        names.extend(self.varied_names());
        names.extend(
            [
                "measured",
                "unit",
                "runs",
                "mean",
                "low_95",
                "high_95",
                "deviation",
                "least",
                "most",
                "change",
                "change_low_95",
                "change_high_95",
                "drift",
            ]
            .map(str::to_owned),
        );
        let mut text = line(names);
        for it in self.summaries() {
            let Some(column) = columns.get(it.column) else {
                continue;
            };
            let mut cells = vec![(it.setting + 1).to_string()];
            cells.extend(self.setting_cells(it.setting));
            let unit = match column.comes {
                Comes::PerHour => "per hour",
                _ => column.unit,
            };
            cells.extend([column.name.clone(), unit.to_owned(), it.runs.to_string()]);
            let changed = it.change.and_then(|change| change.between);
            cells.extend(
                [
                    Some(it.mean),
                    it.between.map(|(low, _)| low),
                    it.between.map(|(_, high)| high),
                    it.deviation,
                    Some(it.range.0),
                    Some(it.range.1),
                    it.change.map(|change| change.mean),
                    changed.map(|(low, _)| low),
                    changed.map(|(_, high)| high),
                    it.drift,
                ]
                .map(cell),
            );
            text.push_str(&line(cells));
        }
        text
    }

    /// One line for each column of the rows: its name, its unit, how it comes to one number for
    /// a run and what it is.
    pub fn columns_csv(&self) -> String {
        let mut text = line(["name", "unit", "a_run_comes_to", "about"].map(str::to_owned));
        for column in self.experiment.columns() {
            let comes = match column.comes {
                Comes::PerHour => "sum per hour",
                Comes::InAll => "sum",
                Comes::Mean => "mean of the rows",
                Comes::MeanBy(_) => "mean of all who were measured",
            };
            text.push_str(&line([
                column.name.clone(),
                column.unit.to_owned(),
                comes.to_owned(),
                quoted(&column.about),
            ]));
        }
        text
    }
}
