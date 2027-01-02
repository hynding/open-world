//! What an experiment does to the town while it is lived through, and the counting.
//!
//! Nothing here is there in play: a session has a trial only if it is run for one.

use super::{CrossingWatch, PlayServer, TrafficWatch};
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_scenario::experiment::{
    Counted, Doing, Experiment, Recorder, Row, Seen, Tally, Trial, What,
};

/// How often everybody is looked at, in ticks: whoever runs goes a metre between two looks,
/// and a fast car ten.
const LOOK_EVERY_TICKS: u64 = 15;

/// A trial that is going on.
pub(super) struct Underway {
    watched: Vec<Geodetic>,
    settles_s: f64,
    lasts_s: f64,
    /// What is still to be done, and whether it has begun.
    doings: Vec<(Doing, bool)>,
    recorder: Recorder,
    /// When the town was there to be let go, in seconds of play.
    began_s: Option<f64>,
    is_over: bool,
}

/// What a trial counted, in the server's world once it is over.
#[derive(Debug, Clone, PartialEq)]
pub struct TrialRows(pub Vec<Row>);

impl PlayServer {
    /// Has the session be lived through for an experiment.
    pub(in crate::play) fn with_trial(mut self, experiment: &Experiment, trial: &Trial) -> Self {
        let watched = experiment.watched.iter();
        self.trial = Some(Box::new(Underway {
            watched: watched
                .map(|(latitude, longitude)| Geodetic::from_degrees(*latitude, *longitude, 0.0))
                .collect(),
            settles_s: experiment.settles_s,
            lasts_s: experiment.lasts_s,
            doings: trial.doings.iter().map(|it| (it.clone(), false)).collect(),
            recorder: Recorder::new(experiment),
            began_s: None,
            is_over: false,
        }));
        self
    }

    /// Has the town go about its day round the places that are watched, and does what the
    /// experiment does to it.
    pub(super) fn step_trial(&mut self, context: &mut ServerContext<'_>) {
        let Some(mut trial) = self.trial.take() else {
            return;
        };
        self.viewers.extend(trial.watched.iter().copied());
        let now_s = context.clock.simulated_seconds();
        if trial.began_s.is_none() && self.players.values().any(|player| player.world_known) {
            trial.began_s = Some(now_s);
        }
        // What is shut from the beginning is so before anybody sets out.
        let is_there = trial.began_s.is_some();
        let at_s = trial.at_s(now_s).unwrap_or(-trial.settles_s);
        let mut is_new = false;
        for (doing, is_done) in &mut trial.doings {
            let may_begin = is_there || matches!(doing.what, What::Shut { .. });
            let begins = !*is_done && may_begin && at_s >= doing.from_s;
            *is_done |= begins;
            is_new |= begins;
            if let (true, What::Happen(happening)) = (begins, doing.what) {
                self.happens(happening);
            }
        }
        let before = trial.doings.len();
        trial
            .doings
            .retain(|(doing, _)| doing.until_s.is_none_or(|until_s| at_s < until_s));
        if is_new || trial.doings.len() != before {
            let shut = trial.doings.iter().filter(|(_, is_done)| *is_done);
            let shut = shut.filter_map(|(doing, _)| match doing.what {
                What::Shut { at, within_m } => Some((at, within_m)),
                What::Happen(_) => None,
            });
            self.traffic
                .shut_near(shut.map(|((latitude, longitude), within_m)| {
                    let at = Geodetic::from_degrees(latitude, longitude, 0.0);
                    (at.to_ecef(), within_m)
                }));
        }
        self.trial = Some(trial);
    }

    /// Looks where everybody is, for the experiment, and hands over what was counted once it
    /// is over.
    pub(super) fn take_census(&mut self, context: &mut ServerContext<'_>) {
        let Some(mut trial) = self.trial.take() else {
            return;
        };
        let at_s = trial.at_s(context.clock.simulated_seconds());
        let is_due = context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS);
        if let (true, false, Some(at_s)) = (is_due, trial.is_over, at_s) {
            let people = self.town.people_by_number().map(|(id, at)| Seen {
                counted: Counted::People,
                id,
                at,
            });
            let riders = self.traffic.by_number().map(|(id, is_bicycle, at)| Seen {
                counted: match is_bicycle {
                    true => Counted::Bicycles,
                    false => Counted::Vehicles,
                },
                id,
                at,
            });
            let seen: Vec<Seen> = people.chain(riders).collect();
            trial.recorder.look(at_s, &seen, &self.tallies(context));
            if at_s >= trial.lasts_s {
                trial.is_over = true;
                context
                    .world
                    .insert_resource(TrialRows(trial.recorder.rows()));
            }
        }
        self.trial = Some(trial);
    }

    fn tallies(&self, context: &ServerContext<'_>) -> Vec<(Tally, f64)> {
        let crossed = context.world.resource::<CrossingWatch>();
        let traffic = context.world.resource::<TrafficWatch>();
        let counts = Tally::ALL.map(|tally| {
            let count = match tally {
                Tally::QueuedThrough => traffic.map_or(0, |watch| watch.queued_through),
                Tally::Arrived => traffic.map_or(0, |watch| watch.arrived),
                Tally::TurnedBack => traffic.map_or(0, |watch| watch.turned_back),
                Tally::GreenToQueues => {
                    let green_s = traffic.map_or(0.0, |watch| watch.green_to_queues_s);
                    return (tally, green_s);
                }
                Tally::Junctions => traffic.map_or(0, |watch| watch.crossed),
                Tally::RoadsCrossed => crossed.map_or(0, |watch| watch.crossed),
                Tally::TreesDown => self.damage.felled,
                Tally::LightsDown => self.damage.lights_down,
                Tally::PolesDown => self.damage.poles_down,
                Tally::ThingsDown => self.damage.fittings_down,
                Tally::WindowsBroken => self.damage.windows_broken,
                Tally::BuildingsDown => self.collapses.fallen() + self.collapses.wings_fallen(),
            };
            (tally, f64::from(count))
        });
        counts.to_vec()
    }
}

impl Underway {
    /// How long it is since counting began, in seconds, once the town is there. Less than
    /// nothing while it is let go.
    fn at_s(&self, now_s: f64) -> Option<f64> {
        self.began_s.map(|began_s| now_s - began_s - self.settles_s)
    }
}
