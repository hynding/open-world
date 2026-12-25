//! The headless check of wild plants as something to come up against.
//!
//! On the hills behind the made-up coast grow trees and scrub that no map
//! has. Someone who walks at a tree must be stopped by its trunk, scrub must
//! slow them, and with wild plants switched off neither may happen.

use super::{Coast, Session, expect};
use crate::play::ThicketWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the session starts: metres east and north of the coast's start.
const HILLS_AT_M: (f64, f64) = (150.0, 165.0);
/// Trees this near the start are walked at, in metres.
const TREE_WITHIN_M: f64 = 60.0;
/// How long walking up to a tree may take, in seconds.
const WALK_SECONDS: f64 = 60.0;
/// Scrub at least this wide and high is walked through, in metres.
const WIDE_SCRUB_M: f64 = 0.8;
const HIGH_SCRUB_M: f64 = 1.0;

/// What the check of wild plants measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThicketReport {
    /// How many wild trees were solid at once, and how many plants of scrub
    /// stood about.
    pub trees_and_scrub: (usize, usize),
    /// The nearest someone came to the middle of a trunk they walked at,
    /// and the trunk's radius, in metres.
    pub from_trunk_m: (f64, f64),
    /// The share of their pace that the thickest scrub took from someone.
    pub slowed: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> ThicketWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<ThicketWatch>())
        .cloned()
        .unwrap_or_default()
}

fn hills(physics: Box<dyn PhysicsPort>, plants: f64) -> Result<Session, String> {
    let coast = Coast::new()?;
    let start = coast.place(HILLS_AT_M.0, HILLS_AT_M.1);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        let _ = config.rules.set("ecology.plants", plants);
        // Nobody else gets in the way.
        let _ = config.rules.set("wildlife.density", 0.0);
    })?;
    session.until("standing on the hill", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the plants being worked out", 6.0)?;
    Ok(session)
}

/// Where a place is, in metres east and north of the coast's start.
fn local(session: &Session, place: ow_geo::Geodetic) -> (f64, f64) {
    let at = session.frame.to_local(place.to_ecef());
    (at.x, -at.z)
}

/// Walks straight at a spot and on past it. Returns the nearest the walker
/// came to it, in metres, and the most they were told they were slowed.
fn walk_through(session: &mut Session, spot: (f64, f64)) -> Result<(f64, f64), String> {
    let (mut nearest_m, mut slowed) = (f64::INFINITY, 0.0_f64);
    let mut nearest_for = 0;
    session.set(|input| input.forward = 1.0);
    for _ in 0..(WALK_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        slowed = slowed.max(f64::from(session.status().slowed));
        let (east, north) = (spot.0 - moment.east_m, spot.1 - moment.north_m);
        let away_m = east.hypot(north);
        if away_m < nearest_m - 0.01 {
            nearest_m = away_m;
            nearest_for = 0;
        } else {
            // Stopped by it, or gone through it.
            nearest_for += 1;
            if nearest_for > (3.0 * super::RATE_HZ) as u32 {
                break;
            }
        }
        if away_m > 0.3 {
            session.set(|input| input.heading_rad = east.atan2(north) as f32);
        }
    }
    session.set(|input| input.forward = 0.0);
    Ok((nearest_m, slowed))
}

/// Walks at the wild plants on `physics` and reports how it went, or says
/// what went wrong. `physics` is asked for an adapter three times.
pub fn check_thicket(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ThicketReport, String> {
    let solid = physics().capabilities().collisions;
    let nearest_to_start = |a: (f64, f64)| (a.0 - HILLS_AT_M.0).hypot(a.1 - HILLS_AT_M.1);

    let mut session = hills(physics(), 1.0)?;
    let seen = watch(&session);
    expect(!seen.scrub.is_empty(), || {
        "nothing grows on the hills".to_owned()
    })?;
    let tree = seen
        .trees
        .iter()
        .map(|(place, radius_m)| (local(&session, *place), *radius_m))
        .filter(|(at, _)| nearest_to_start(*at) < TREE_WITHIN_M)
        .min_by(|a, b| nearest_to_start(a.0).total_cmp(&nearest_to_start(b.0)));
    expect(!solid || tree.is_some(), || {
        "no tree on the hills is solid".to_owned()
    })?;
    let mut from_trunk_m = (0.0, 0.0);
    if let Some((at, radius_m)) = tree {
        let (nearest_m, _) = walk_through(&mut session, at)?;
        from_trunk_m = (nearest_m, radius_m);
        expect(nearest_m >= radius_m && nearest_m < radius_m + 2.0, || {
            format!("came {nearest_m:.2} m from the middle of a trunk {radius_m:.2} m thick")
        })?;
    }
    let mut frames = session.frames;
    drop(session);

    let mut session = hills(physics(), 1.0)?;
    let scrub = watch(&session)
        .scrub
        .iter()
        .filter(|(_, radius_m, height_m)| *radius_m > WIDE_SCRUB_M && *height_m > HIGH_SCRUB_M)
        .map(|(place, _, _)| local(&session, *place))
        .min_by(|a, b| nearest_to_start(*a).total_cmp(&nearest_to_start(*b)))
        .ok_or("there is no high scrub on the hills")?;
    let (_, slowed) = walk_through(&mut session, scrub)?;
    expect(slowed > 0.1, || {
        format!("scrub took only {slowed:.2} of someone's pace")
    })?;
    frames += session.frames;
    drop(session);

    // With wild plants off the same walk meets nothing.
    let mut bare = hills(physics(), 0.0)?;
    let (_, unhindered) = walk_through(&mut bare, scrub)?;
    let left = watch(&bare);
    expect(
        unhindered == 0.0 && left.trees.is_empty() && left.scrub.is_empty(),
        || format!("with wild plants off someone was slowed by {unhindered:.2}: {left:?}"),
    )?;
    frames += bare.frames;
    Ok(ThicketReport {
        trees_and_scrub: (seen.trees.len(), seen.scrub.len()),
        from_trunk_m,
        slowed,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn scrub_on_the_hills_slows_people_unless_it_is_switched_off() {
        let report = check_thicket(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.slowed > 0.1, "{report:?}");
    }
    #[test]
    fn rabbits_come_out_at_the_ends_of_the_day_and_leave_room_for_the_rest() {
        let coast = Coast::new().unwrap();
        let start = coast.place(HILLS_AT_M.0, HILLS_AT_M.1);
        let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
            config.start = start;
            config.rules.set("time.fixed_hour", 7.0).unwrap();
            config.rules.set("wildlife.density", 50.0).unwrap();
        })
        .unwrap();
        session.run("the animals being put out", 4.0).unwrap();
        let animals = session
            .simulation
            .server()
            .and_then(|server| server.world().resource::<crate::play::WildlifeWatch>())
            .cloned()
            .unwrap()
            .animals;
        let rabbits = animals
            .iter()
            .filter(|(species, _, _, _)| species.is_underfoot())
            .count();
        assert!((2..=16).contains(&rabbits), "{animals:?}");
        assert!(animals.len() > rabbits, "{animals:?}");
    }
}
