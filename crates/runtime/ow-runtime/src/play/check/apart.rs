//! The headless check of taking things apart by hand.
//!
//! With a wrench the player takes a bench apart: it must stand no more, its pieces must lie
//! there, and the player must be told. A second go with the wrench must put it together again
//! and leave none of its pieces about. With a sledgehammer they then knock one hole beside
//! another in the wall of a timber cabin until it falls, and must not be left under it.

use super::equipment::from_bag;
use super::strike::resource;
use super::traversal::walk_to;
use super::{
    Coast, HOUSE_HALF_DEPTH_M, HOUSE_HALF_WIDTH_M, SAPLINGS_EAST_M, Session, expect, lock,
};
use crate::play::{BenchWatch, CollapseWatch, DamageWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sound::NoiseKind;

/// Where the bench stands, in metres east and north of the start.
const BENCH_AT_M: (f64, f64) = (-14.0, 8.0);
/// How far north of the start the cabin's middle stands, in metres.
const CABIN_NORTH_M: f64 = 45.0;
/// How far before the wall the player stands, and how far apart the holes are, in metres.
const BEFORE_WALL_M: f64 = 1.1;
const HOLES_APART_M: f64 = 1.4;
/// How near a place they stand to be there, in metres.
const STANDS_WITHIN_M: f64 = 0.25;
/// How far from the wall the player keeps on the way to the next hole, beyond where they
/// stand, in metres.
const ROUND_RUBBLE_M: f64 = 2.0;
/// How many holes the cabin may stand at most.
const MOST_HOLES: u32 = 10;
/// How long the player gets their breath back between two holes, in seconds.
const BREATH_S: f64 = 4.0;

/// What the check of taking things apart by hand measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ApartReport {
    /// How many pieces the bench came apart into.
    pub pieces: usize,
    /// How many holes brought the cabin down.
    pub holes: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Has the player go and stand at a place, in metres east and north of the start: nearly there
/// at a run and the rest at a slow walk.
pub(super) fn stand_at(session: &mut Session, what: &str, to: (f64, f64)) -> Result<(), String> {
    walk_to(session, what, to, 2.0, 60.0)?;
    let mut at = session.run("slowing down", 0.4)?;
    for _ in 0..80 {
        let (mut east, mut north) = (to.0 - at.east_m, to.1 - at.north_m);
        if east.hypot(north) < STANDS_WITHIN_M {
            // They take another step before they stand, which may lead past it.
            session.set(|input| input.forward = 0.0);
            at = session.run("standing still", 0.3)?;
            (east, north) = (to.0 - at.east_m, to.1 - at.north_m);
            if east.hypot(north) < STANDS_WITHIN_M {
                return Ok(());
            }
        }
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = 0.25;
        });
        at = session.run(what, 0.1)?;
    }
    session.set(|input| input.forward = 0.0);
    let away_m = (to.0 - at.east_m).hypot(to.1 - at.north_m);
    Err(format!("{what}: they came no nearer than {away_m:.2} m"))
}

/// Takes a bench and a cabin apart with the adapter `physics` makes and reports what came of it,
/// or says what went wrong.
pub fn check_apart(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ApartReport, String> {
    let mut coast = Coast::with_town()?;
    coast.bench_at_m = Some(BENCH_AT_M);
    coast.cabin_north_m = Some(CABIN_NORTH_M);
    let mut session = Session::start(physics(), coast, |config| {
        config.carries = vec![("wrench".to_owned(), 1), ("sledgehammer".to_owned(), 1)];
        for (rule, value) in [
            ("economy.starter_gear", 0.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            // Nobody about, and the police asleep.
            ("time.fixed_hour", 3.5),
            ("law.enabled", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the street being set out", 1.0)?;
    let benches = |session: &Session| resource::<BenchWatch>(session).benches;
    let there = benches(&session)
        .iter()
        .map(|(place, heading_rad)| (session.frame.to_local(place.to_ecef()), *heading_rad))
        .min_by(|a, b| {
            let far = |at: &ow_math::DVec3| (at.x - BENCH_AT_M.0).hypot(-at.z - BENCH_AT_M.1);
            far(&a.0).total_cmp(&far(&b.0))
        });
    let (bench, heading_rad) = there.ok_or("there is no bench along the street")?;
    let before = (
        bench.x + heading_rad.sin() * 1.3,
        -bench.z + heading_rad.cos() * 1.3,
    );
    stand_at(&mut session, "walking to the bench", before)?;
    let stood = benches(&session).len();
    let told = from_bag(&mut session, "Wrench", false)?;
    let pieces = resource::<DamageWatch>(&session).pieces;
    expect(told.panel[1].contains("took the bench apart"), || {
        format!("the bench was not taken apart: {:?}", told.panel)
    })?;
    session.run("its pieces falling", 1.5)?;
    let seen: DamageWatch = resource(&session);
    let pieces = pieces.max(seen.pieces);
    expect(
        seen.fittings_down == 1 && pieces == 4 && benches(&session).len() + 1 == stood,
        || format!("{pieces} pieces lie there: {seen:?}"),
    )?;
    let turned = lock(&session.shared)
        .noises
        .iter()
        .any(|noise| noise.kind == NoiseKind::Ratchet);
    expect(turned, || "the wrench was not heard".to_owned())?;
    let is_down = |session: &Session| !lock(&session.shared).damage.is_empty();
    expect(is_down(&session), || {
        "the player was not told that the bench is down".to_owned()
    })?;
    let told = from_bag(&mut session, "Wrench", false)?;
    session.run("the bench standing", 1.5)?;
    let seen: DamageWatch = resource(&session);
    expect(
        told.panel[1].contains("together again")
            && seen.pieces == 0
            && !is_down(&session)
            && benches(&session).len() == stood,
        || format!("the bench was not put back: {:?}, {seen:?}", told.panel),
    )?;

    let wall_north_m = CABIN_NORTH_M - HOUSE_HALF_DEPTH_M;
    let mut holes = 0;
    while resource::<CollapseWatch>(&session).fallen == 0 {
        expect(holes < MOST_HOLES, || {
            format!("the cabin still stands without {holes} pieces of wall")
        })?;
        // From one end of the wall to the other, with a second blow from each place: there the
        // wall in front is gone, and what stands beside the hole goes.
        let along_m = HOLES_APART_M * (f64::from(holes & !1) + 0.5);
        let east_m = SAPLINGS_EAST_M - HOUSE_HALF_WIDTH_M + along_m;
        let at = (east_m, wall_north_m - BEFORE_WALL_M);
        // Round what lies before the last hole.
        let round = (at.0 - HOLES_APART_M, at.1 - ROUND_RUBBLE_M);
        walk_to(
            &mut session,
            "stepping back from the wall",
            round,
            0.6,
            20.0,
        )?;
        let round = (at.0, at.1 - ROUND_RUBBLE_M);
        walk_to(&mut session, "going round the rubble", round, 0.6, 20.0)?;
        stand_at(&mut session, "walking along the wall", at)?;
        let told = from_bag(&mut session, "Sledgehammer", false)?;
        expect(told.panel[1].contains("knocked through"), || {
            format!("the wall held: {:?}", told.panel)
        })?;
        holes += 1;
        session.run("getting their breath back", BREATH_S)?;
    }
    expect(holes >= 3, || {
        format!("{holes} holes were enough to bring the cabin down")
    })?;
    let up = session.until("on their feet again", 25.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    expect(up.north_m < wall_north_m - 0.5, || {
        format!("the player is under the cabin: {up:?}")
    })?;
    Ok(ApartReport {
        pieces,
        holes,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_bench_and_a_cabin_are_taken_apart_by_hand() {
        let report = check_apart(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.pieces, 4, "{report:?}");
    }
}
