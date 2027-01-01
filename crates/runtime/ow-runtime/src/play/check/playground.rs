//! The headless check of a playground.
//!
//! A player sits down on a swing, swings up, and leaps off it; takes an end of a seesaw whose
//! other end somebody of the town takes; and, where there is something solid to walk on, goes
//! up the steps of a slide and down its chute. People of the town swing and slide as well.

use super::strike::resource;
use super::{Coast, Moment, RATE_HZ, Session, expect};
use crate::play::PlaygroundWatch;
use ow_built::{
    BARS_HALF_M, PavedKind, PlaythingKind, SEESAW_SEAT_M, SLIDE_END_M, SLIDE_FOOT_M, SWING_ASIDE_M,
};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use std::f64::consts::FRAC_PI_2;

/// Where the middle of the playground is, east and north of the start, and how large it is,
/// in metres.
const GROUND_M: ((f64, f64), (f64, f64)) = ((0.0, 30.0), (30.0, 24.0));
/// The seconds a player swings before they leap.
const SWINGS_FOR_S: f64 = 14.0;

/// What the check of a playground measured.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaygroundReport {
    /// The farthest off straight down the player swung, in radians.
    pub swung_rad: f64,
    /// How far they flew who leapt off, in metres.
    pub flew_m: f64,
    /// How often their end of a seesaw came down in fifteen seconds.
    pub ups_and_downs: u32,
    /// How long they took from the top of a slide to the ground, in seconds; 0 where nothing is
    /// solid.
    pub slid_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The player at a playground on which people of the town play on so many of the days.
pub(super) fn at_playground(
    physics: Box<dyn PhysicsPort>,
    (used, waits): (f64, f64),
) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast
        .grounds
        .push((PavedKind::Playground, GROUND_M.0, GROUND_M.1));
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("playground.used_share", used),
            ("playground.waits_share", waits),
            ("playground.rests_least_s", 1.0),
            ("playground.rests_most_s", 2.0),
            ("time.fixed_hour", 13.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the playground being set up", 1.5)?;
    Ok(session)
}

/// A place by a thing of a kind, so far along its way and to its left, in metres east and
/// north of the start.
fn by(session: &Session, kind: PlaythingKind, along: (f64, f64)) -> Result<(f64, f64), String> {
    let watch: PlaygroundWatch = resource(session);
    let (_, at, heading_rad, _) = (watch.things.iter())
        .find(|(its, ..)| *its == kind)
        .copied()
        .ok_or_else(|| format!("no {kind:?} is set up: {watch:?}"))?;
    let frame = ow_geo::LocalFrame::at(Coast::new()?.start);
    let foot = frame.to_local(at.to_ecef());
    let (sin, cos) = heading_rad.sin_cos();
    Ok((
        foot.x + along.0 * sin - along.1 * cos,
        -foot.z + along.0 * cos + along.1 * sin,
    ))
}

fn leans(session: &Session, kind: PlaythingKind) -> [f64; 2] {
    let watch: PlaygroundWatch = resource(session);
    let found = watch.things.iter().find(|(its, ..)| *its == kind);
    found.map_or([0.0; 2], |(.., leans)| *leans)
}

/// Has a player play at a playground on `physics` and reports how it went, or says what went
/// wrong.
pub fn check_playground(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<PlaygroundReport, String> {
    let mut report = PlaygroundReport::default();
    let mut session = at_playground(physics(), (0.0, 1.0))?;
    swings(&mut session, &mut report)?;
    rides_a_seesaw(&mut session, &mut report)?;
    goes_along_the_bars(&mut session)?;
    climbs_the_dome(&mut session)?;
    if physics().capabilities().collisions {
        slides(&mut session, &mut report)?;
    }
    report.frames = session.frames;
    Ok(report)
}

/// Walks a player to a place at an easy pace and has them stop there, in metres east and north
/// of the start. Whoever is held up by something steps aside, to their left and to their right
/// in turn, and farther each time.
pub(super) fn goes_to(session: &mut Session, what: &str, to: (f64, f64)) -> Result<Moment, String> {
    const WITHIN_S: f64 = 60.0;
    const HELD_UP_S: f64 = 1.0;
    let (mut nearest_m, mut held_up_s) = (f64::MAX, 0.0);
    let mut aside_rad = FRAC_PI_2;
    let mut steps_aside_s: f64 = 0.8;
    let until = session.frames + (WITHIN_S * RATE_HZ) as u32;
    while session.frames < until {
        let Some(moment) = session.step()? else {
            continue;
        };
        let (east, north) = (to.0 - moment.east_m, to.1 - moment.north_m);
        let far_m = east.hypot(north);
        if far_m < 0.25 {
            session.set(|input| input.forward = 0.0);
            return session.run(what, 0.4);
        }
        let toward_rad = east.atan2(north);
        if far_m < nearest_m - 0.05 {
            (nearest_m, held_up_s) = (far_m, 0.0);
        } else {
            held_up_s += 1.0 / RATE_HZ;
        }
        if held_up_s > HELD_UP_S {
            session.set(|input| {
                (input.heading_rad, input.forward) = ((toward_rad + aside_rad) as f32, 0.7);
            });
            session.run("stepping aside", steps_aside_s)?;
            (nearest_m, held_up_s) = (f64::MAX, 0.0);
            aside_rad = -aside_rad;
            steps_aside_s = (steps_aside_s * 1.8).min(6.0);
            continue;
        }
        session.set(|input| {
            input.heading_rad = toward_rad as f32;
            input.forward = if far_m > 3.0 { 1.0 } else { 0.35 };
        });
    }
    let last = session.run(what, 0.1)?;
    Err(format!(
        "{what} did not come to an end within {WITHIN_S} s, at {last:?} on the way to {to:?}"
    ))
}

fn presses_use(session: &mut Session) {
    session.set(|input| input.use_presses += 1);
}

fn swings(session: &mut Session, report: &mut PlaygroundReport) -> Result<(), String> {
    let kind = PlaythingKind::Swings;
    let seat = by(session, kind, (0.9, SWING_ASIDE_M))?;
    goes_to(session, "walking to the swing", seat)?;
    session.run("standing there", 0.5)?;
    let offered = session.status().prompt;
    expect(offered == "Press E to sit down on the swing", || {
        format!("before a swing: {offered:?}")
    })?;
    presses_use(session);
    let sits = session.run("sitting down", 0.5)?;
    expect(
        sits.activity == PlayerActivity::OnSwing && sits.figure == Some(StandIn::Sitting),
        || format!("not on the swing: {sits:?}"),
    )?;
    session.set(|input| input.forward = 1.0);
    let mut figures = std::collections::BTreeSet::new();
    for _ in 0..(SWINGS_FOR_S * RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            figures.insert(format!("{:?}", moment.figure));
        }
        report.swung_rad = report.swung_rad.max(leans(session, kind)[1].abs());
    }
    expect((0.5..1.1).contains(&report.swung_rad), || {
        format!("swung {:.2} rad to a side", report.swung_rad)
    })?;
    expect(figures.len() >= 3, || format!("on a swing: {figures:?}"))?;
    // They leap on the way forward and up.
    let mut before = leans(session, kind)[1];
    for _ in 0..600 {
        session.step()?;
        let now = leans(session, kind)[1];
        if now > 0.3 && now > before {
            break;
        }
        before = now;
    }
    session.set(|input| (input.jump, input.forward) = (true, 0.0));
    let leapt = session.run("leaping", 0.1)?;
    session.set(|input| input.jump = false);
    let lands = session.until("landing", 4.0, |m| m.activity == PlayerActivity::OnFoot)?;
    report.flew_m = lands.distance_m(&leapt);
    expect(
        report.flew_m > 0.8 && resource::<PlaygroundWatch>(session).leaps == 1,
        || format!("flew {:.2} m off a swing", report.flew_m),
    )?;
    expect(lands.health > 0.9, || format!("hurt by a leap: {lands:?}"))?;
    session.run("the seat coming to rest", 0.5)?;
    Ok(())
}

fn rides_a_seesaw(session: &mut Session, report: &mut PlaygroundReport) -> Result<(), String> {
    let kind = PlaythingKind::Seesaw;
    let end = by(session, kind, (-SEESAW_SEAT_M, 0.7))?;
    goes_to(session, "walking to the seesaw", end)?;
    session.run("standing there", 0.5)?;
    let offered = session.status().prompt;
    presses_use(session);
    let sits = session.run("sitting down", 0.5)?;
    expect(sits.activity == PlayerActivity::OnSeesaw, || {
        format!("not on the seesaw but offered {offered:?}: {sits:?}")
    })?;
    session.set(|input| input.forward = 1.0);
    let (mut least_m, mut most_m) = (f64::MAX, f64::MIN);
    for _ in 0..(15.0 * RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            least_m = least_m.min(moment.height_m);
            most_m = most_m.max(moment.height_m);
        }
    }
    session.set(|input| input.forward = 0.0);
    report.ups_and_downs = resource::<PlaygroundWatch>(session).ups_and_downs;
    expect(
        report.ups_and_downs >= 3 && (0.4..0.9).contains(&(most_m - least_m)),
        || {
            format!(
                "{} times down on a seesaw, from {least_m:.2} to {most_m:.2} m",
                report.ups_and_downs
            )
        },
    )?;
    presses_use(session);
    session.until("getting off", 3.0, |m| m.activity == PlayerActivity::OnFoot)?;
    Ok(())
}

fn goes_along_the_bars(session: &mut Session) -> Result<(), String> {
    let kind = PlaythingKind::Bars;
    // To one end from aside, looking along them.
    let aside = by(session, kind, (-BARS_HALF_M - 0.5, 1.6))?;
    goes_to(session, "walking to the bars", aside)?;
    let end = by(session, kind, (-BARS_HALF_M - 0.5, 0.0))?;
    goes_to(session, "walking to their end", end)?;
    let (from, to) = (end, by(session, kind, (BARS_HALF_M, 0.0))?);
    let heading_rad = (to.0 - from.0).atan2(to.1 - from.1) as f32;
    session.set(|input| input.heading_rad = heading_rad);
    session.run("standing there", 0.5)?;
    let offered = session.status().prompt;
    expect(offered == "Press E to take hold of the bars", || {
        format!("before the bars: {offered:?}")
    })?;
    presses_use(session);
    session.set(|input| input.forward = 1.0);
    let hangs = session.run("taking hold", 0.5)?;
    expect(
        hangs.activity == PlayerActivity::OnBars && hangs.figure == Some(StandIn::OnRings),
        || format!("not on the bars: {hangs:?}"),
    )?;
    let over = session.run("going along them", 7.0)?;
    let gone_m = over.distance_m(&hangs);
    expect(
        gone_m > 1.7 && resource::<PlaygroundWatch>(session).bars == 1,
        || format!("went {gone_m:.1} m along the bars"),
    )?;
    session.set(|input| input.forward = 0.0);
    presses_use(session);
    session.until("letting go", 3.0, |m| m.activity == PlayerActivity::OnFoot)?;
    Ok(())
}

fn climbs_the_dome(session: &mut Session) -> Result<(), String> {
    // To the side they come from.
    let here = session.run("looking for the dome", 0.1)?;
    let middle = by(session, PlaythingKind::Dome, (0.0, 0.0))?;
    let (east, north) = (here.east_m - middle.0, here.north_m - middle.1);
    let share = 2.4 / east.hypot(north).max(2.4);
    let side = (middle.0 + east * share, middle.1 + north * share);
    let ground = goes_to(session, "walking to the dome", side)?;
    session.run("standing there", 0.5)?;
    let offered = session.status().prompt;
    expect(offered == "Press E to climb the dome", || {
        format!("before the dome: {offered:?}")
    })?;
    presses_use(session);
    session.set(|input| input.forward = 1.0);
    let climbs = session.run("climbing", 1.5)?;
    expect(climbs.figure == Some(StandIn::Climbing), || {
        format!("not climbing: {climbs:?}")
    })?;
    let top = session.run("climbing to the top", 4.0)?;
    let up_m = top.height_m - ground.height_m;
    expect(
        top.activity == PlayerActivity::OnDome
            && top.figure == Some(StandIn::Sitting)
            && (0.9..1.4).contains(&up_m),
        || format!("not on top of the dome: {top:?}"),
    )?;
    session.set(|input| input.forward = 0.0);
    presses_use(session);
    session.run("turning back", 0.3)?;
    presses_use(session);
    session.until("jumping down", 3.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    expect(resource::<PlaygroundWatch>(session).domes == 1, || {
        "nobody came to the top of the dome".to_owned()
    })
}

fn slides(session: &mut Session, report: &mut PlaygroundReport) -> Result<(), String> {
    let kind = PlaythingKind::Slide;
    for at in [
        (SLIDE_END_M.0, 2.6),
        (-SLIDE_FOOT_M - 1.0, 2.6),
        (-SLIDE_FOOT_M - 0.6, 0.0),
    ] {
        let to = by(session, kind, at)?;
        goes_to(session, "walking round the slide", to)?;
    }
    session.run("standing there", 0.5)?;
    let offered = session.status().prompt;
    expect(offered == "Walk up the steps to go down the slide", || {
        format!("before the steps of a slide: {offered:?}")
    })?;
    let foot = session.run("standing at the steps", 0.1)?;
    let top = by(session, kind, (0.0, 0.0))?;
    let up = goes_to(session, "going up the steps", top)?;
    expect((1.2..1.9).contains(&(up.height_m - foot.height_m)), || {
        format!("not on the platform: {foot:?} to {up:?}")
    })?;
    session.run("standing on the platform", 0.3)?;
    presses_use(session);
    let sits = session.run("sitting down", 0.2)?;
    expect(sits.activity == PlayerActivity::OnSlide, || {
        format!("not on the slide: {sits:?}")
    })?;
    let before = session.frames;
    let down = session.until("coming down", 8.0, |m| m.activity == PlayerActivity::OnFoot)?;
    report.slid_s = f64::from(session.frames - before) / RATE_HZ;
    expect((down.height_m - foot.height_m).abs() < 0.4, || {
        format!("not on the ground before the slide: {down:?}")
    })?;
    expect(resource::<PlaygroundWatch>(session).slides == 1, || {
        "nobody came down the slide".to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::super::stands::{set, walk_to as walk_there};
    use super::super::together::{Table, table_on};
    use super::*;
    use ow_math::DVec3;
    use ow_null::NullPhysics;

    /// How far the feet of somebody on a swing are from the middle of its seat and chains, in
    /// metres.
    const FEET_OFF_M: f64 = 1.38;

    #[test]
    fn a_player_swings_leaps_and_rides_a_seesaw() {
        let report = check_playground(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.ups_and_downs >= 3, "{report:?}");
    }

    #[test]
    fn people_of_the_town_swing_and_slide() {
        let mut session = at_playground(Box::new(NullPhysics::new()), (1.0, 0.0)).unwrap();
        session.run("people playing", 50.0).unwrap();
        let watch: PlaygroundWatch = resource(&session);
        assert!(watch.swung_by_town_rad > 0.4, "{watch:?}");
        assert!(watch.slides_by_town >= 1, "{watch:?}");
        assert_eq!((watch.slides, watch.leaps), (0, 0));
    }

    #[test]
    fn nobody_of_the_town_plays_at_night_or_where_it_is_switched_off() {
        let count = |rule: &str, value: f64| {
            let mut coast = Coast::new().unwrap();
            let laid = (PavedKind::Playground, GROUND_M.0, GROUND_M.1);
            coast.grounds.push(laid);
            let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
                for share in ["playground.used_share", "playground.waits_share"] {
                    let _ = config.rules.set(share, 1.0);
                }
                let _ = config.rules.set("time.fixed_hour", 13.0);
                config.rules.set(rule, value).unwrap();
            })
            .unwrap();
            session.run("a while", 4.0).unwrap();
            let watch: PlaygroundWatch = resource(&session);
            let has_people = |kind| !matches!(kind, PlaythingKind::Dome | PlaythingKind::Bars);
            let for_people = watch.things.iter().filter(|(kind, ..)| has_people(*kind));
            (for_people.count(), watch.visitors)
        };
        let (things, visitors) = count("time.fixed_hour", 14.0);
        assert!(things >= 3 && visitors == things, "{things} {visitors}");
        assert_eq!(count("time.fixed_hour", 23.0), (things, 0));
        assert_eq!(count("playground.enabled", 0.0), (0, 0));
    }

    #[test]
    fn two_players_share_a_seesaw() {
        let mut coast = Coast::new().unwrap();
        // One small enough for a single thing would not have a seesaw.
        coast
            .grounds
            .push((PavedKind::Playground, GROUND_M.0, GROUND_M.1));
        let mut table = table_on(&coast, Box::new(NullPhysics::new()), |config| {
            let _ = config.rules.set("playground.waits_share", 0.0);
            let _ = config.rules.set("playground.used_share", 0.0);
            let _ = config.rules.set("ecology.plants", 0.0);
        })
        .unwrap();
        table.sit();
        table.sit();
        table
            .until("two players seeing each other", 30.0, |table| {
                table.everyone_sees(1)
            })
            .unwrap();
        table.run(1.0);
        let watch = |table: &Table| {
            let world = table.server.world();
            world.resource::<PlaygroundWatch>().cloned().unwrap()
        };
        let (_, at, heading_rad, _) = (watch(&table).things.into_iter())
            .find(|(kind, ..)| *kind == PlaythingKind::Seesaw)
            .unwrap();
        let foot = table.frame.to_local(at.to_ecef());
        for (seat, out_m) in [(0, -SEESAW_SEAT_M), (1, SEESAW_SEAT_M)] {
            let (sin, cos) = heading_rad.sin_cos();
            let to = (
                foot.x + out_m * sin - 0.6 * cos,
                -foot.z + out_m * cos + 0.6 * sin,
            );
            walk_there(&mut table, seat, to).unwrap();
            set(&table, seat, |input| input.use_presses += 1);
            table.run(0.6);
            let does = table.seats[seat].activity();
            assert_eq!(does, Some(PlayerActivity::OnSeesaw));
            set(&table, seat, |input| input.forward = 1.0);
        }
        let before = watch(&table).ups_and_downs;
        table.run(12.0);
        let times = watch(&table).ups_and_downs - before;
        assert!(times >= 4, "{times}");
        // One gets off, and the other stays down there.
        set(&table, 1, |input| {
            (input.forward, input.use_presses) = (0.0, input.use_presses + 1);
        });
        table.run(3.0);
        assert_eq!(table.seats[1].activity(), Some(PlayerActivity::OnFoot));
        assert_eq!(table.seats[0].activity(), Some(PlayerActivity::OnSeesaw));
    }

    #[test]
    fn whoever_swings_is_seen_on_the_seat_by_themselves_and_by_others() {
        let mut coast = Coast::new().unwrap();
        coast
            .grounds
            .push((PavedKind::Playground, GROUND_M.0, GROUND_M.1));
        let mut table = table_on(&coast, Box::new(NullPhysics::new()), |config| {
            let _ = config.rules.set("playground.waits_share", 0.0);
            let _ = config.rules.set("playground.used_share", 0.0);
            let _ = config.rules.set("ecology.plants", 0.0);
        })
        .unwrap();
        table.sit();
        table.sit();
        table
            .until("two players seeing each other", 30.0, |table| {
                table.everyone_sees(1)
            })
            .unwrap();
        table.run(1.0);
        let watch = |table: &Table| {
            let world = table.server.world();
            world.resource::<PlaygroundWatch>().cloned().unwrap()
        };
        let (_, at, heading_rad, _) = (watch(&table).things.into_iter())
            .find(|(kind, ..)| *kind == PlaythingKind::Swings)
            .unwrap();
        let foot = table.frame.to_local(at.to_ecef());
        let (sin, cos) = heading_rad.sin_cos();
        for (seat, aside_m) in [(0, SWING_ASIDE_M), (1, -SWING_ASIDE_M)] {
            let to = (foot.x - aside_m * cos, -foot.z + aside_m * sin);
            walk_there(&mut table, seat, to).unwrap();
            set(&table, seat, |input| input.use_presses += 1);
            table.run(0.6);
            let does = table.seats[seat].activity();
            assert_eq!(does, Some(PlayerActivity::OnSwing));
            set(&table, seat, |input| input.forward = 1.0);
        }
        table.run(10.0);
        // The feet are as far from the middle of the seat and its chains wherever it is.
        let mut worst_m: f64 = 0.0;
        for _ in 0..180 {
            table.run(1.0 / 60.0);
            for seat in &table.seats {
                let shared = super::super::lock(&seat.shared);
                let off_m = |feet: &DVec3| {
                    (shared.swing_seats.iter())
                        .map(|middle| middle.distance(*feet))
                        .fold(f64::MAX, f64::min)
                };
                let near: Vec<f64> = (shared.on_swings.iter().map(off_m))
                    .filter(|off_m| *off_m < 3.0)
                    .collect();
                assert_eq!(near.len(), 2);
                for off_m in near {
                    worst_m = worst_m.max((off_m - FEET_OFF_M).abs());
                }
            }
        }
        assert!(worst_m < 0.02, "{worst_m:.3} m off the seat");
    }
}
