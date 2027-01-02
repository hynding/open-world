//! The headless check of those who meet on a lawn.
//!
//! In the morning people do yoga on the grass. A player walks up to a free mat, joins in, does
//! as the one who leads does until it has done them good, and gets up. At noon nobody is there,
//! and in the afternoon people exercise.

use super::playground::goes_to;
use super::sound::heard_in;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::ExerciseWatch;
use ow_built::PavedKind;
use ow_games::Meeting;
use ow_geo::LocalFrame;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_sound::NoiseKind;
use std::collections::BTreeSet;

/// Where the middle of the lawn is, east and north of the start, and how large it is, in
/// metres.
pub(super) const LAWN_M: ((f64, f64), (f64, f64)) = ((0.0, 34.0), (44.0, 30.0));

/// What the check of those who meet on a lawn measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExerciseReport {
    /// How many people took part.
    pub people: usize,
    /// How many different things the player did with them.
    pub moves: usize,
    /// How many frames the session took.
    pub frames: u32,
}

/// A session by a lawn `north_m` to the north of the start, in metres, at so many o'clock.
fn by_a_lawn(physics: Box<dyn PhysicsPort>, hour: f64, north_m: f64) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    let lawn = (PavedKind::Mown, (LAWN_M.0.0, north_m), LAWN_M.1);
    coast.grounds.push(lawn);
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("exercise.meets_share", 1.0),
            ("exercise.holds_s", 3.0),
            ("exercise.set_s", 3.0),
            ("exercise.breather_s", 1.0),
            ("exercise.good_after_s", 24.0),
            ("time.fixed_hour", hour),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("people coming together", 1.5)?;
    Ok(session)
}

/// Has a player join people who do yoga on `physics` and reports how it went, or says what went
/// wrong.
pub fn check_exercise(physics: Box<dyn PhysicsPort>) -> Result<ExerciseReport, String> {
    let mut session = by_a_lawn(physics, 8.0, LAWN_M.0.1)?;
    let watch: ExerciseWatch = resource(&session);
    let group = watch.groups.first().copied();
    let (_, meeting, people, free) = group.ok_or("nobody meets on the lawn")?;
    let mat = free.ok_or("no mat is free")?;
    expect(
        meeting == Meeting::Yoga && (4..=8).contains(&people),
        || format!("{people} people for {meeting:?}"),
    )?;
    let at = LocalFrame::at(session.coast.start).to_local(mat.to_ecef());
    goes_to(&mut session, "walking to a free mat", (at.x, -at.z))?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to join in the yoga", || {
        format!("on a free mat: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("joining in", 1.0, |m| {
        m.activity == PlayerActivity::Exercising
    })?;
    let mut moves = BTreeSet::new();
    for _ in 0..50 {
        let moment = session.run("doing as they see", 0.5)?;
        moves.extend(moment.figure.map(|figure| format!("{figure:?}")));
    }
    expect(moves.len() >= 5, || format!("only {moves:?} were done"))?;
    let watch: ExerciseWatch = resource(&session);
    expect(watch.joined == (1, 1), || {
        format!("it did the player no good: {watch:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let up = session.until("getting up", 2.0, |m| m.activity == PlayerActivity::OnFoot)?;
    expect(up.figure == Some(StandIn::Person), || {
        format!("not on their feet: {up:?}")
    })?;
    heard_in(&session, &[NoiseKind::Guides, NoiseKind::SingingBowl])?;
    Ok(ExerciseReport {
        people,
        moves: moves.len(),
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::MEETS_IN_M;
    use ow_math::{DVec3, Transform};
    use ow_null::NullPhysics;
    use ow_session::Appearance;

    #[test]
    fn a_player_joins_in_the_yoga_in_the_park() {
        let report = check_exercise(Box::new(NullPhysics::new())).unwrap();
        assert!(report.people >= 4, "{report:?}");
    }

    /// How far the nearest car, which is the one of the start, is from the middle of the class on a lawn
    /// so far to the north of the start, both in metres.
    fn nearest_to_the_class_m(hour: f64, north_m: f64) -> (usize, f64) {
        let session = by_a_lawn(Box::new(NullPhysics::new()), hour, north_m).unwrap();
        let watch: ExerciseWatch = resource(&session);
        let lawn = LocalFrame::at(session.coast.start).to_world(DVec3::new(0.0, 0.0, -north_m));
        let middle = (watch.groups.first()).map_or(lawn, |(at, ..)| at.to_ecef());
        let world = session.simulation.server().unwrap().world();
        let things = world.iter::<Appearance>().filter(|(_, look)| {
            matches!(
                look,
                Appearance::Figure {
                    kind: StandIn::Car,
                    ..
                }
            )
        });
        let away_m = things
            .filter_map(|(thing, _)| world.get::<Transform>(thing))
            .map(|stands| stands.translation.distance(middle));
        (watch.groups.len(), away_m.fold(f64::MAX, f64::min))
    }

    #[test]
    fn what_a_player_starts_with_does_not_stand_in_the_class() {
        for north_m in [6.0, 9.0, 12.0] {
            let (groups, nearest_m) = nearest_to_the_class_m(8.0, north_m);
            assert!(
                groups == 1 && nearest_m > MEETS_IN_M,
                "{groups}, {nearest_m} m"
            );
            assert!(nearest_m < 60.0, "{nearest_m} m: it is not there at all");
        }
    }

    #[test]
    fn nobody_is_there_at_noon_and_others_exercise_in_the_afternoon() {
        let at = |hour| {
            let session = by_a_lawn(Box::new(NullPhysics::new()), hour, LAWN_M.0.1).unwrap();
            resource::<ExerciseWatch>(&session).groups
        };
        assert!(at(12.5).is_empty());
        let groups = at(17.0);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].1, Meeting::Fitness);
    }

    #[test]
    fn somebody_counts_for_those_who_exercise() {
        let mut session = by_a_lawn(Box::new(NullPhysics::new()), 17.0, LAWN_M.0.1).unwrap();
        session.run("listening to them", 20.0).unwrap();
        heard_in(&session, &[NoiseKind::Coaches]).unwrap();
    }
}
