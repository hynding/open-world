//! People who sit down on the benches they walk past.
//!
//! Some of the people on the streets take a free end of a bench near their
//! way, sit for a minute or two, get up and walk on. Whatever startles them
//! gets them up at once.

use super::super::bench::{Bench, seat_at};
use super::super::damage::StandingKey;
use super::visits::is_clear_way;
use super::{Person, Town, apart, apart_within};
use crate::play::GroundTiles;
use ow_agents::Composure;
use ow_entity::World;
use ow_geo::Geodetic;
use ow_session::{Appearance, StandIn};

/// One in this many of the people on the streets sits down on benches.
const SITTERS_ONE_IN: u64 = 3;
/// How near their way a bench is for them to go to it, in metres.
const BENCH_WITHIN_M: f64 = 4.0;
/// The same for a table before a cafe, which stands at the wall while they walk in the middle
/// of a wide street, and how far above or below it they may be.
const TABLE_WITHIN_M: f64 = 14.0;
const TABLE_LEVEL_M: f64 = 1.0;
/// How far from the bench they sat on they are before they sit again, in
/// metres.
const RESTED_WITHIN_M: f64 = 40.0;
/// The least someone sits, in seconds, and how much longer each of a few
/// others does.
const SITS_LEAST_S: f64 = 40.0;
const SITS_LONGER_S: f64 = 25.0;
const SITS_LENGTHS: u64 = 5;

/// How far someone has got with sitting down.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// On the way to stand before the bench.
    Going,
    /// Sitting, for so many seconds more.
    Sitting(f64),
    /// Going back to the path they walk along.
    Leaving,
}

/// Someone's place on a bench.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rest {
    bench: Bench,
    /// Which end of it: 0 or 1.
    end: usize,
    stage: Stage,
}

impl Rest {
    /// What they do about the bench, and why, for whoever looks at them closely.
    pub(super) fn told(&self) -> (&'static str, String) {
        match self.stage {
            Stage::Going => (
                "walks over to a seat",
                "they want to sit for a while".to_owned(),
            ),
            Stage::Sitting(left_s) => ("sits", format!("they rest for {left_s:.0} s more")),
            Stage::Leaving => ("gets up from a seat", "they have rested enough".to_owned()),
        }
    }
}

impl Person {
    /// Whether they are somebody who sits down on benches.
    fn takes_a_seat(&self) -> bool {
        (self.id >> 24).is_multiple_of(SITTERS_ONE_IN)
    }

    /// Whether they sit now.
    pub(super) fn sits(&self) -> bool {
        self.sits_at_home()
            || self
                .rest
                .is_some_and(|rest| matches!(rest.stage, Stage::Sitting(_)))
    }

    /// Draws them sitting, or on their feet again.
    pub(super) fn pose(&self, pose: StandIn, world: &mut World) {
        if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(self.entity)
            && matches!(
                kind,
                StandIn::Person
                    | StandIn::Sitting
                    | StandIn::Strumming
                    | StandIn::Dancing
                    | StandIn::Filming
                    | StandIn::Directing
                    | StandIn::Startled
                    | StandIn::Covering
                    | StandIn::Cheering
                    | StandIn::Clapping
                    | StandIn::Pointing
                    | StandIn::Gasping
                    | StandIn::Waving
            )
        {
            *kind = pose;
        }
    }

    /// Stands before the bench they sit on.
    fn gets_up(&mut self, rest: &Rest, ground: &GroundTiles, world: &mut World) {
        self.place = seat_at(&rest.bench, rest.end).before;
        self.stand_on(ground);
        self.pose(StandIn::Person, world);
        self.show(world);
    }
}

impl Town {
    /// How many of the people on the streets sit now.
    pub(in crate::play::server) fn sitting(&self) -> usize {
        self.people.iter().filter(|person| person.sits()).count()
    }

    /// Whether someone from the streets has an end of a bench, or is on the
    /// way to it.
    pub(in crate::play::server) fn has_seat(&self, bench: StandingKey, end: usize) -> bool {
        self.people
            .iter()
            .filter_map(|person| person.rest)
            .any(|rest| rest.bench.key == bench && rest.end == end && rest.stage != Stage::Leaving)
    }

    /// Has people sit down on `benches`, and get up again, for `dt` seconds.
    /// The ends in `taken` are players'. Nobody moves who is `talking`.
    pub(super) fn step_sitters(
        &mut self,
        dt: f64,
        benches: &[Bench],
        taken: &[(StandingKey, usize)],
        talking: &[u64],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let mut seats: Vec<(StandingKey, usize)> = taken.to_vec();
        seats.extend(
            self.people
                .iter()
                .filter_map(|person| person.rest)
                .filter(|rest| rest.stage != Stage::Leaving)
                .map(|rest| (rest.bench.key, rest.end)),
        );
        for person in &mut self.people {
            let calm = person.composure == Composure::Calm
                && person.hired.is_none()
                && !person.runs
                && !person.leads_tour()
                && person.music.is_none();
            let Some(mut rest) = person.rest else {
                let free = calm && person.crossing.is_none() && person.at_stop.is_none();
                // Whoever comes out of a cafe with a cup sits down with it, if they can.
                let takes_a_seat = person.takes_a_seat();
                if !free || !(takes_a_seat || person.has_bought()) {
                    continue;
                }
                let here = person.place;
                if person
                    .rested_at
                    .is_some_and(|bench| apart(here, bench).0 > RESTED_WITHIN_M)
                {
                    person.rested_at = None;
                }
                if person.rested_at.is_some() {
                    continue;
                }
                let seat = benches
                    .iter()
                    .filter(|bench| takes_a_seat || bench.is_a_table())
                    .filter(|bench| {
                        let farthest_m = TABLE_WITHIN_M.max(BENCH_WITHIN_M);
                        let Some((away_m, up_m)) = apart_within(here, bench.foot, farthest_m)
                        else {
                            return false;
                        };
                        if bench.is_a_table() {
                            return away_m <= TABLE_WITHIN_M && up_m.abs() <= TABLE_LEVEL_M;
                        }
                        away_m <= BENCH_WITHIN_M && up_m.abs() <= BENCH_WITHIN_M
                    })
                    .flat_map(|bench| [(bench, 0), (bench, 1)])
                    .find(|(bench, end)| !seats.contains(&(bench.key, *end)));
                if let Some((bench, end)) = seat {
                    // Whoever cannot get there looks no more until they are farther on.
                    person.rested_at = Some(bench.foot);
                    let before = seat_at(bench, end).before;
                    if bench.is_a_table() && !is_clear_way(&self.stretches, ground, here, before) {
                        continue;
                    }
                    seats.push((bench.key, end));
                    person.rest = Some(Rest {
                        bench: *bench,
                        end,
                        stage: Stage::Going,
                    });
                }
                continue;
            };
            let there = benches.iter().any(|bench| bench.key == rest.bench.key);
            if !calm {
                // Up at once, from wherever a blow or a fright finds them.
                if person.sits() {
                    person.pose(StandIn::Person, world);
                }
                person.rest = None;
                continue;
            }
            if talking.contains(&person.id) {
                continue;
            }
            match rest.stage {
                Stage::Going => {
                    let seat = seat_at(&rest.bench, rest.end);
                    if !there {
                        rest.stage = Stage::Leaving;
                    } else if person.go_toward(seat.before, dt, ground, world) {
                        let longer = (person.id >> 40) % SITS_LENGTHS;
                        rest.stage = Stage::Sitting(SITS_LEAST_S + SITS_LONGER_S * longer as f64);
                        person.place = seat.place;
                        person.heading_rad = seat.heading_rad;
                        person.pose(StandIn::Sitting, world);
                        person.show(world);
                    }
                }
                Stage::Sitting(left_s) if left_s > dt && there => {
                    rest.stage = Stage::Sitting(left_s - dt);
                }
                Stage::Sitting(_) => {
                    person.gets_up(&rest, ground, world);
                    rest.stage = Stage::Leaving;
                }
                Stage::Leaving => {
                    let path: Option<Geodetic> = person.on_path();
                    if path.is_none_or(|path| person.go_toward(path, dt, ground, world)) {
                        person.rest = None;
                        continue;
                    }
                }
            }
            person.rest = Some(rest);
        }
    }
}
