//! Experiments on the running town: each trial is a session of its own with nobody at the
//! controls and nothing drawn, as fast as the machine goes.
//!
//! A trial depends on the experiment, the adapters and its own number and on nothing else, so
//! many can go on at once and in any order, and each comes out as it always does. That is what
//! [`run_all`] does, on as many processor cores as it is given.

use super::server::TrialRows;
use super::{PlayConfig, PlayServer};
use crate::{ClientContext, ClientModule, ClientPorts, ServerPorts, Simulation};
use ow_geo::Geodetic;
use ow_scenario::experiment::{Experiment, Results, Row, Trial};
use ow_session::PlayerInput;
use ow_sky::WorldTime;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

/// How many ticks there are in a second, if nobody says otherwise. A town that nobody plays in
/// comes to the same with 60, within what chance makes of it, and takes three times as long.
pub const TICKS_A_SECOND: f64 = 20.0;
/// The town is there within this many seconds of play, or it never will be.
const COMES_WITHIN_S: f64 = 120.0;

/// Somebody who stands and looks on.
struct Onlooker(PlayerInput);

impl ClientModule for Onlooker {
    fn name(&self) -> &str {
        "onlooker"
    }

    fn frame(&mut self, context: &mut ClientContext<'_>) {
        self.0.sequence = self.0.sequence.wrapping_add(1);
        context.send_input(&self.0);
    }
}

/// Sets a session up for one trial of an experiment: `config` says where the world's places
/// are and what it is like, and the experiment where and when it begins and by what rules.
fn set_up(
    mut config: PlayConfig,
    experiment: &Experiment,
    trial: &Trial,
) -> Result<PlayConfig, String> {
    let start = experiment.start;
    config.start = Geodetic::from_degrees(start.latitude_deg, start.longitude_deg, 0.0);
    config.heading_rad = start.heading_deg.to_radians();
    (config.aloft_m, config.deck_m) = (start.aloft_m, start.deck_m);
    config.weather_seed = u64::from(trial.seed);
    if let Some((year, month, day)) = experiment.date {
        config.start_time = WorldTime::from_utc(year, month, day, 20, 0, 0.0);
    }
    if let Some(hour) = trial.hour {
        config.set_local_hour(hour);
    }
    // Whoever looks on is not to be robbed, run over or offered work, and the seed comes last.
    config.missions.clear();
    for (rule, value) in [
        ("session.safe_everywhere", 1.0),
        ("chance.draw", f64::from(trial.seed)),
    ] {
        let set = config.rules.set(rule, value);
        set.map_err(|error| format!("{rule} is not a rule: {error}"))?;
    }
    config.rules.overlay(&trial.rules);
    (config.lockstep, config.record, config.load) = (true, false, None);
    Ok(config)
}

/// Lives through one trial of an experiment on a set of server adapters, at so many ticks a
/// second, and gives what was counted, row by row.
///
/// # Errors
///
/// Says so where a rule does not exist or has a value it cannot have, and where there is no
/// ground to stand on at the start.
pub fn run_trial(
    server_ports: ServerPorts,
    config: PlayConfig,
    experiment: &Experiment,
    trial: &Trial,
    ticks_a_second: f64,
) -> Result<Vec<Row>, String> {
    let config = set_up(config, experiment, trial)?;
    let server = PlayServer::new(config);
    if let Some(problem) = server.rule_problem() {
        return Err(problem.to_owned());
    }
    let known = server.rules_in_force();
    if let Some((name, _)) = trial
        .rules
        .iter()
        .find(|(name, _)| known.get(name).is_none())
    {
        return Err(format!("there is no rule {name}"));
    }
    let mut simulation =
        Simulation::single_player(server_ports, ClientPorts::null(), ticks_a_second);
    simulation
        .server_mut()
        .ok_or("no server half")?
        .add_module(Box::new(server.with_trial(experiment, trial)));
    simulation
        .client_mut()
        .ok_or("no client half")?
        .add_module(Box::new(Onlooker(PlayerInput::default())));
    let most_s = COMES_WITHIN_S + experiment.settles_s + experiment.lasts_s;
    for _ in 0..(most_s * ticks_a_second) as u64 {
        simulation.advance(1.0 / ticks_a_second);
        let server = simulation.server_mut().ok_or("no server half")?;
        if let Some(TrialRows(rows)) = server.world_mut().remove_resource::<TrialRows>() {
            return Ok(rows);
        }
    }
    Err(format!(
        "{} did not begin: there is no ground at its start",
        experiment.id
    ))
}

/// What was counted in one trial, or why it could not be run.
type Counted = Result<Vec<Row>, String>;

/// Lives through every trial of an experiment, so many at once as `cores` says, at so many
/// ticks a second each, and gives what was counted in the order of the trials: the same
/// however many go on at once. `world` makes the adapters and the world of one trial, on the
/// thread that runs it, and `done` hears after each how many there have been.
///
/// # Errors
///
/// Gives the first thing that kept a trial from being run; no other is begun after it.
pub fn run_all(
    experiment: &Experiment,
    (cores, ticks_a_second): (NonZeroUsize, f64),
    world: &(dyn Fn() -> (ServerPorts, PlayConfig) + Sync),
    done: &(dyn Fn(usize) + Sync),
) -> Result<Results, String> {
    let trials = experiment.trials();
    let (next, finished) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let counted: Mutex<Vec<Option<Counted>>> = Mutex::new(vec![None; trials.len()]);
    let work = || {
        loop {
            let number = next.fetch_add(1, Ordering::Relaxed);
            let Some(trial) = trials.get(number) else {
                return;
            };
            let (ports, config) = world();
            let rows = run_trial(ports, config, experiment, trial, ticks_a_second);
            if rows.is_err() {
                next.store(trials.len(), Ordering::Relaxed);
            }
            let mut counted = counted.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(slot) = counted.get_mut(number) {
                *slot = Some(rows);
            }
            drop(counted);
            done(finished.fetch_add(1, Ordering::Relaxed) + 1);
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..cores.get().min(trials.len()) {
            scope.spawn(work);
        }
    });
    let counted = counted.into_inner().unwrap_or_else(PoisonError::into_inner);
    let runs: Vec<Vec<Row>> = counted.into_iter().flatten().collect::<Result<_, _>>()?;
    if runs.len() != trials.len() {
        return Err("a run stopped before it was over".to_owned());
    }
    Ok(Results {
        experiment: experiment.clone(),
        runs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::check::Coast;
    use ow_scenario::experiment::Results;

    /// A street of the made-up town that somebody stands beside.
    fn busy_street(more: &str) -> Experiment {
        let coast = Coast::with_town().unwrap();
        let start = coast.start;
        let (latitude, longitude) = (start.latitude_deg(), start.longitude_deg());
        let text = format!(
            "experiment street\ntitle A street\nstart {latitude} {longitude} 0\nhour 17.5\n\
             rule traffic.density 4\nrule street.people 4\nsettles 20\nlasts 60\nevery 30\n\
             area cars vehicles {latitude} {longitude} 200\n\
             area walkers people {latitude} {longitude} 200\n\
             tally junctions_crossed\n{more}"
        );
        Experiment::parse(&text).unwrap()
    }

    fn live_through(experiment: &Experiment, cores: usize) -> Results {
        let coast = Coast::with_town().unwrap();
        let world = || {
            let mut ports = ServerPorts::null();
            ports.geodata = Box::new(coast.geodata());
            (ports, PlayConfig::free_play(coast.start, 0.0))
        };
        let how = (NonZeroUsize::new(cores).unwrap(), TICKS_A_SECOND);
        run_all(experiment, how, &world, &|_| {}).unwrap()
    }

    #[test]
    fn a_trial_comes_out_the_same_each_time_and_another_seed_otherwise() {
        let experiment = busy_street("runs 2\n");
        let once = live_through(&experiment, 1);
        // Nor does it matter how many go on at once.
        assert_eq!(once.rows_csv(), live_through(&experiment, 3).rows_csv());
        assert_ne!(once.runs[0], once.runs[1]);
        let there = |column: usize| once.summaries()[column].mean;
        assert!(there(0) > 1.0 && there(3) > 1.0);
    }

    #[test]
    fn nobody_sets_out_in_a_street_that_is_shut_and_more_people_are_more() {
        let start = Coast::with_town().unwrap().start;
        let (latitude, longitude) = (start.latitude_deg(), start.longitude_deg());
        let shut = format!("do works shut {latitude} {longitude} 400 from -20\nruns 1\n");
        let open = busy_street("runs 1\n");
        let (open, shut) = (live_through(&open, 1), live_through(&busy_street(&shut), 1));
        let cars = |results: &Results| results.summaries()[0].mean;
        assert!(
            cars(&shut) < 0.1 * cars(&open),
            "{} {}",
            cars(&shut),
            cars(&open)
        );
        let few = busy_street("vary rule street.people 0 1 6\nruns 1\n");
        let people: Vec<f64> = live_through(&few, 3)
            .summaries()
            .iter()
            .filter(|sum| sum.column == 3)
            .map(|sum| sum.mean)
            .collect();
        assert!(
            people[0] < people[1] && people[1] * 2.0 < people[2],
            "{people:?}"
        );
    }

    /// A main road and streets round a block, with lines over its middle and over the street
    /// behind it, both metres north of the start.
    fn round_a_block(more: &str) -> Results {
        let coast = Coast::with_crossroads().unwrap();
        let at = |east_m: f64, north_m: f64| {
            let place = coast.place(east_m, north_m);
            format!("{} {}", place.latitude_deg(), place.longitude_deg())
        };
        let (main, behind) = (at(-20.0, 60.0), at(-20.0, 140.0));
        let over = |north_m: f64| {
            let (from, to) = (at(-20.0, north_m - 12.0), at(-20.0, north_m + 12.0));
            format!("{from} {to}")
        };
        let text = format!(
            "experiment block\ntitle A block\nstart {} 0\nwatch {main}\nwatch {behind}\n\
             hour 12\nrule traffic.density 3\nrule street.people 0\nsettles 20\nlasts 180\n\
             every 180\nline main vehicles {}\nline behind vehicles {}\ntally arrived\n\
             tally turned_back\ntally junctions_crossed\nruns 2\n{}",
            at(0.0, 0.0),
            over(60.0),
            over(140.0),
            more.replace("MAIN", &main),
        );
        let world = || {
            let mut ports = ServerPorts::null();
            ports.geodata = Box::new(coast.geodata());
            (ports, PlayConfig::free_play(coast.start, 0.0))
        };
        let how = (NonZeroUsize::new(2).unwrap(), TICKS_A_SECOND);
        run_all(&Experiment::parse(&text).unwrap(), how, &world, &|_| {}).unwrap()
    }

    #[test]
    fn drivers_get_to_where_they_go_and_go_round_a_street_that_is_shut() {
        // Both ways over the main road and over the street behind it, and who arrived.
        let means = |results: &Results| -> (f64, f64, f64) {
            let means: Vec<f64> = results.summaries().iter().map(|sum| sum.mean).collect();
            (means[0] + means[1], means[2] + means[3], means[4])
        };
        let (main, behind, arrived) = means(&round_a_block(""));
        assert!(
            main > behind * 2.0 && arrived > 10.0,
            "{main} {behind} {arrived}"
        );
        // With the main road shut they take the street behind, and still get there.
        let shut = means(&round_a_block("do works shut MAIN 8 from -20\n"));
        assert!(shut.0 < main * 0.05, "{shut:?} {main}");
        assert!(shut.1 > behind * 2.0, "{shut:?} {behind}");
        assert!(shut.2 > arrived * 0.5, "{shut:?} {arrived}");
    }

    #[test]
    fn whoever_stands_in_a_street_as_it_is_shut_turns_round() {
        let shut = round_a_block("do works shut MAIN 130 from 30\n");
        let turned_back = shut.summaries()[5].mean;
        assert!(turned_back >= 1.0, "{turned_back}");
    }

    #[test]
    fn a_junction_without_lights_goes_on_being_crossed() {
        let dark = busy_street("do outage power-cut 600 from -20\nruns 3\n");
        let results = live_through(&dark, 3);
        for (number, run) in results.runs.iter().enumerate() {
            assert!(
                run.iter()
                    .all(|row| row.cells[3].is_some_and(|crossed| crossed > 0.0)),
                "{number}: {run:?}"
            );
        }
    }

    #[test]
    fn what_cannot_be_run_says_why() {
        let wrong = |more: &str| {
            let experiment = busy_street(more);
            let trial = experiment.trials().remove(0);
            let config = PlayConfig::free_play(experiment_start(&experiment), 0.0);
            run_trial(
                ServerPorts::null(),
                config,
                &experiment,
                &trial,
                TICKS_A_SECOND,
            )
        };
        assert!(wrong("rule traffic.densty 2\n").is_err());
        assert_eq!(
            wrong("rule nobody.knows 2\n"),
            Err("there is no rule nobody.knows".to_owned())
        );
    }

    fn experiment_start(experiment: &Experiment) -> Geodetic {
        Geodetic::from_degrees(
            experiment.start.latitude_deg,
            experiment.start.longitude_deg,
            0.0,
        )
    }
}
