//! Checks of experiments on a made-up place by the equator.

use super::*;
use ow_geo::Geodetic;

const TEXT: &str = "\
# A street with somebody going along it.
experiment shut-street
title A street is shut
about What becomes of it.
about And of who is there.
start 0.0 0.0 90
watch 0.001 0.001
date 2024 5 15
hour 17.5
rule traffic.density 2
settles 10
lasts 40
every 20
runs 3
seed 5
do closing shut 0.0 0.002 12 from -10 until 30
do shake quake 6.5 from 5
vary do closing off on
vary rule weather.fixed clear=0 rain=4
line first vehicles 0.0001 0.0001 -0.0001 0.0001
line second vehicles 0.0001 0.0004 -0.0001 0.0004 on 3
area corner vehicles 0.0 0.0 20
trip along first second
tally trees_down
";

/// How many metres a degree is here.
const DEGREE_M: f64 = 111_319.49;

fn seen(id: u64, east_m: f64, height_m: f64) -> Seen {
    Seen {
        counted: Counted::Vehicles,
        id,
        at: Geodetic::from_degrees(0.0, east_m / DEGREE_M, height_m),
    }
}

#[test]
fn an_experiment_is_read_in_full() {
    let read = Experiment::parse(TEXT).unwrap();
    assert_eq!((read.id.as_str(), read.about.len()), ("shut-street", 2));
    assert_eq!((read.date, read.hour), (Some((2024, 5, 15)), Some(17.5)));
    assert_eq!((read.settings(), read.rows(), read.runs), (4, 2, 3));
    assert_eq!(read.doings[0].until_s, Some(30.0));
    assert_eq!(read.doings[1].what, What::Happen(Happening::Quake(6.5)));
    let names: Vec<String> = read.columns().into_iter().map(|it| it.name).collect();
    assert_eq!(
        names.join(" "),
        "first_right first_left second_right second_left corner_there corner_m_s \
         corner_standing along_done along_s trees_down"
    );
}

#[test]
fn every_setting_is_lived_through_with_the_same_seeds() {
    let trials = Experiment::parse(TEXT).unwrap().trials();
    assert_eq!(trials.len(), 12);
    let seeds: Vec<u32> = trials.iter().map(|trial| trial.seed).collect();
    assert_eq!(seeds, [5, 6, 7, 5, 6, 7, 5, 6, 7, 5, 6, 7]);
    // The last thing that is varied changes first.
    assert_eq!(trials[3].rules.get("weather.fixed"), Some(4.0));
    let doings: Vec<usize> = trials.iter().map(|trial| trial.doings.len()).collect();
    assert_eq!(doings[0..6], [1; 6]);
    assert_eq!(doings[6..12], [2; 6]);
}

#[test]
fn what_is_wrong_is_told_with_its_line() {
    let wrong = |from: &str, to: &str| {
        let text = TEXT.replace(from, to);
        assert_ne!(text, TEXT, "{from}");
        Experiment::parse(&text).unwrap_err()
    };
    assert_eq!(wrong("lasts 40", "lasts soon").line, 12);
    for (from, to) in [
        ("lasts 40", "lasts 50"),
        ("lasts 40\n", ""),
        ("start 0.0 0.0 90\n", ""),
        ("experiment shut-street\n", ""),
        ("hour 17.5", "hour 24"),
        ("runs 3", "runs 0"),
        ("runs 3", "runs 9999"),
        ("from -10", "from -11"),
        ("from 5", "from 40"),
        ("from 5", "from 5 until 9"),
        ("until 30", "until -20"),
        ("vary do closing off on", "vary do opening off on"),
        ("vary do closing off on", "vary do closing off off"),
        ("clear=0 rain=4", "clear=0 clear=4"),
        ("trip along first second", "trip along first corner"),
        ("trip along first second", "trip along first first"),
        ("area corner", "area first"),
        ("tally trees_down", "tally trees"),
        ("quake 6.5", "quake 99"),
        ("area corner vehicles", "area corner dogs"),
        ("area corner", "area first_right\narea x"),
        ("tally trees_down", "tally trees_down\ntally trees_down"),
        ("tally trees_down", "measure trees_down"),
    ] {
        if from == "area corner" && to == "area first" {
            // Its columns have names of their own.
            assert!(Experiment::parse(&TEXT.replace(from, to)).is_ok());
            continue;
        }
        wrong(from, to);
    }
}

#[test]
fn lines_areas_and_trips_are_counted_as_they_were_gone_along() {
    let read = Experiment::parse(TEXT).unwrap();
    let mut recorder = Recorder::new(&read);
    // One comes from the west at 2 m/s and goes past both lines; the lines are 11 and 45 m
    // east of the start, and who looks along them to the south has the west on the right.
    for step in -40..160 {
        let at_s = f64::from(step) * 0.25;
        let mut all = vec![seen(1, at_s * 2.0, 3.0), seen(2, -5.0, 0.0)];
        // Another comes back under the second line, which is not on it, and is gone for a
        // moment as it is taken from one place and put at another.
        let back_m = if step < 80 { 60.0 - at_s * 2.0 } else { 300.0 };
        all.push(seen(3, back_m, -4.0));
        recorder.look(
            at_s,
            &all,
            &[(Tally::TreesDown, f64::from(step.max(0) / 50))],
        );
    }
    let rows = recorder.rows();
    let cells = |row: usize| rows[row].cells.clone();
    assert_eq!(rows[1].from_s, 20.0);
    let first = cells(0);
    assert_eq!(first[0..4], [Some(0.0), Some(1.0), Some(0.0), Some(0.0)]);
    let second = cells(1);
    assert_eq!(second[0..4], [Some(0.0), Some(0.0), Some(0.0), Some(1.0)]);
    // One stood there for all of the 20 s and the other came by for the 10 s it took.
    let about = |value: Option<f64>, wanted: f64| {
        let value = value.unwrap();
        assert!((value - wanted).abs() < 0.06, "{value} and not {wanted}");
    };
    about(first[4], 1.5);
    about(first[5], 20.0 / 30.0);
    about(first[6], 1.0);
    assert_eq!((first[7], first[8]), (Some(0.0), None));
    assert_eq!(second[7], Some(1.0));
    assert!((second[8].unwrap() - 0.0003 * DEGREE_M / 2.0).abs() < 0.3);
    assert_eq!((first[9], second[9]), (Some(1.0), Some(2.0)));
}

fn rows_of(values: [f64; 2]) -> Vec<Row> {
    let of = |value: f64, from_s| Row {
        from_s,
        cells: vec![Some(value), None],
    };
    vec![of(values[0], 0.0), of(values[1], 60.0)]
}

fn two_settings() -> Results {
    let experiment = Experiment::parse(
        "experiment two\nstart 0 0 0\nlasts 120\nevery 60\nruns 3\n\
         vary rule a.b one=1 \"two\"=2\nline gate people 0 0 0 1\n",
    )
    .unwrap();
    let mut runs = Vec::new();
    for (run, more) in [
        (0.0, 0.0),
        (10.0, 0.0),
        (20.0, 0.0),
        (0.0, 3.0),
        (10.0, 4.0),
        (20.0, 5.0),
    ] {
        runs.push(rows_of([run + more, run + more + 2.0]));
    }
    Results { experiment, runs }
}

#[test]
fn runs_of_the_same_seed_are_compared_with_each_other() {
    let sums = two_settings().summaries();
    assert_eq!(sums.len(), 4);
    let later = &sums[2];
    // 30 minutes' worth: what two rows of a minute hold, for an hour.
    assert_eq!(later.mean, (2.0 * 14.0 + 2.0) * 30.0);
    let change = later.change.unwrap();
    assert_eq!(change.mean, 8.0 * 30.0);
    let (low, high) = change.between.unwrap();
    // Between runs there is far more, which comparing run by run leaves out.
    let (least, most) = later.between.unwrap();
    assert!(low > 0.0 && (high - low) < 0.2 * (most - least));
    assert!((high - low - 2.0 * 4.303 * 60.0 / 3.0_f64.sqrt()).abs() < 1e-9);
    assert!(later.drift.unwrap() > 0.0 && sums[0].change.is_none());
}

#[test]
fn tables_have_as_many_cells_in_every_line() {
    let results = two_settings();
    for (table, lines) in [
        (results.rows_csv(), 13),
        (results.summary_csv(), 5),
        (results.columns_csv(), 3),
    ] {
        assert_eq!(table.lines().count(), lines, "{table}");
        // A comma within quotes parts no cells.
        let outside = |line: &str| -> usize {
            let pieces = line.split('"').step_by(2);
            pieces.map(|piece| piece.matches(',').count()).sum()
        };
        let mut many = table.lines().map(outside);
        let first = many.next().unwrap();
        assert!(many.all(|cells| cells == first), "{table}");
    }
    let rows = results.rows_csv();
    assert!(rows.starts_with("setting,a.b,run,seed,from_s,to_s,gate_right,gate_left\n"));
    assert!(rows.contains("\n1,one,1,1,0,60,0,\n"), "{rows}");
    assert!(
        rows.contains("\n2,\"\"\"two\"\"\",3,3,60,120,27,\n"),
        "{rows}"
    );
}

#[test]
fn what_happens_can_be_varied_in_strength() {
    let of = |values: &str| {
        Experiment::parse(&format!(
            "experiment a\nstart 10 20 0\nlasts 60\nevery 60\ndo shock quake 5 from 0\n\
             vary do shock {values}\ntally trees_down\n"
        ))
    };
    let experiment = of("off on 6.5").unwrap();
    let doings: Vec<Vec<Doing>> = experiment
        .trials()
        .into_iter()
        .map(|it| it.doings)
        .collect();
    assert!(doings[0].is_empty());
    let what = |setting: usize| doings[setting * experiment.runs as usize][0].what;
    assert_eq!(what(1), What::Happen(crate::Happening::Quake(5.0)));
    assert_eq!(what(2), What::Happen(crate::Happening::Quake(6.5)));
    assert!(of("off 12").is_err() && of("off often").is_err());
}
