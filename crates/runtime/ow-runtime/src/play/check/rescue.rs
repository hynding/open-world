//! The headless check of swimmers in trouble.
//!
//! A swimmer off the beach calls for help. A lifeguard runs along the sand, swims
//! out, tows them in and kneels beside them until they are up. Then a player swims
//! out to another, takes hold and brings them in alone. A third is carried out by a rip
//! current, and the lifeguard tows them aside before coming in. With the rule off nobody
//! gets into trouble by themselves.

use super::medics::count;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{GetIntoTrouble, Refuge, RescueWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// The longest a lifeguard may take to bring someone in, in seconds.
const BROUGHT_IN_WITHIN_S: f64 = 200.0;
/// The longest a player may take to swim out, and to bring someone in, in seconds.
const SWIMS_WITHIN_S: f64 = 150.0;
/// Where the post of the lifeguard is, in metres east and north of the start.
const POST_AT_M: (f64, f64) = (60.0, -45.0);
/// How often it is looked how things stand, in seconds.
const LOOKS_EVERY_S: f64 = 0.25;

/// How much beach has one rip current, and how high the waves are that make them, in metres.
const RIPS_APART_M: f64 = 120.0;
const RIP_WAVES_M: f64 = 1.2;
/// How deep the sea is where the rip currents end, in metres.
const RIP_TO_DEPTH_M: f64 = 12.0;

/// What the check of swimmers in trouble measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RescueReport {
    /// How long the lifeguard took to have a swimmer on the beach, in seconds.
    pub lifeguard_s: f64,
    /// How long the player took to do the same, in seconds.
    pub player_s: f64,
    /// How long the lifeguard took to have one on the beach whom a rip current had, in
    /// seconds.
    pub from_rip_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Starts by the sea with somebody in trouble. No lifeguard sets out before
/// `sets_out_after_s` seconds, nor from a post unless there is one. The sea has rip currents
/// near by for them to be in, or those it usually has.
fn by_the_sea(
    physics: Box<dyn PhysicsPort>,
    sets_out_after_s: f64,
    has_post: bool,
    has_rips: bool,
) -> Result<Session, String> {
    let coast = Coast::new()?;
    let beach = coast.place(0.0, -45.0);
    let post = Refuge {
        name: "a made-up tower".to_owned(),
        place: coast.place(POST_AT_M.0, POST_AT_M.1),
        heading_rad: std::f64::consts::PI,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.start = beach;
        config.lifeguard_posts = has_post.then_some(post).into_iter().collect();
        for (rule, value) in [
            ("rescue.calls_an_hour", 0.0),
            ("rescue.sets_out_after_s", sets_out_after_s),
            ("time.fixed_hour", 12.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
        if has_rips {
            for (rule, value) in [
                ("rescue.in_rip_share", 1.0),
                ("rip.share", 1.0),
                ("rip.stretch_m", RIPS_APART_M),
                // The made-up beach is steep.
                ("rip.to_depth_m", RIP_TO_DEPTH_M),
                ("sea.waves", 1.0),
                ("sea.swell_m", RIP_WAVES_M),
                ("weather.wind_scale", 0.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        }
    })?;
    session.until("standing on the beach", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("a lifeguard coming on watch", 1.5)?;
    let none: RescueWatch = resource(&session);
    expect(none.at_posts == u32::from(has_post), || {
        format!("lifeguards at their posts by day: {none:?}")
    })?;
    expect(none.in_trouble == 0, || {
        format!("somebody is in trouble with no calls to come: {none:?}")
    })?;
    for _ in 0..40 {
        let server = session.simulation.server_mut().ok_or("no server half")?;
        server.world_mut().insert_resource(GetIntoTrouble);
        session.run("someone getting into trouble", 0.1)?;
        if resource::<RescueWatch>(&session).in_trouble > 0 {
            return Ok(session);
        }
    }
    Err("nobody can get into trouble off the made-up beach".to_owned())
}

/// Swims or walks toward a swimmer until the player is told they can take hold.
fn swims_to_them(session: &mut Session) -> Result<(), String> {
    let mut here = session.run("looking for them", 0.1)?;
    for _ in 0..(SWIMS_WITHIN_S / LOOKS_EVERY_S) as u32 {
        let watch: RescueWatch = resource(session);
        let swimmer = watch.swimmer.ok_or("the swimmer is gone")?;
        let at = session.frame.to_local(swimmer.to_ecef());
        if session.status().prompt.contains("take hold") {
            session.set(|input| input.forward = 0.0);
            return Ok(());
        }
        session.set(|input| {
            input.heading_rad = (at.x - here.east_m).atan2(-at.z - here.north_m) as f32;
            input.forward = 1.0;
            input.sprint = true;
        });
        here = session.run("swimming out", LOOKS_EVERY_S)?;
    }
    Err(format!(
        "the player did not get to the swimmer: {:?}",
        resource::<RescueWatch>(session)
    ))
}

/// Waits until the lifeguard has somebody on their feet again. Gives how long it took to have
/// them on the beach, in seconds, how often somebody was seen waving and in tow, and how many
/// knelt at once.
fn brought_in(session: &mut Session) -> Result<(f64, [usize; 3]), String> {
    let (mut waved, mut towed, mut knelt, mut waited_s) = (0, 0, 0, 0.0);
    let mut lifeguard_s = 0.0;
    loop {
        session.run("waiting for the lifeguard", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        let watch: RescueWatch = resource(session);
        waved += count(session, StandIn::Struggling);
        towed += count(session, StandIn::Floating);
        if watch.is_ashore {
            knelt = knelt.max(count(session, StandIn::Kneeling));
            if lifeguard_s <= 0.0 {
                lifeguard_s = waited_s;
            }
        }
        if watch.helped > 0 {
            break;
        }
        expect(waited_s < BROUGHT_IN_WITHIN_S, || {
            format!("nobody was brought in after {waited_s} s: {watch:?}")
        })?;
    }
    Ok((lifeguard_s, [waved, towed, knelt]))
}

/// Has three swimmers brought in on `physics` and reports how that went, or says
/// what went wrong.
pub fn check_rescue(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RescueReport, String> {
    // The lifeguard by themselves.
    let mut session = by_the_sea(physics(), 1.0, true, false)?;
    let (lifeguard_s, [waved, towed, knelt]) = brought_in(&mut session)?;
    let watch: RescueWatch = resource(&session);
    expect(
        waved > 0
            && towed > 0
            && knelt == 2
            && watch.by_lifeguard == 1
            && watch.by_player == 0
            && watch.from_posts == 1
            && watch.at_posts == 0,
        || format!("waved {waved}, towed {towed}, knelt {knelt}: {watch:?}"),
    )?;
    session.run("both walking off", 125.0)?;
    let after: RescueWatch = resource(&session);
    let is_back = after.swimmer.is_none() && after.lifeguard.is_none() && after.at_posts == 1;
    expect(is_back, || {
        format!("the lifeguard is not back at the post: {after:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    // Another, whom the player gets to first.
    let mut session = by_the_sea(physics(), 1_000.0, false, false)?;
    let before = session.frames;
    swims_to_them(&mut session)?;
    session.set(|input| input.use_presses += 1);
    session.run("taking hold", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("let go"), || {
        format!("has no hold of the swimmer: {prompt:?}")
    })?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
        input.sprint = false;
    });
    let mut waited_s = 0.0;
    while resource::<RescueWatch>(&session).by_player == 0 {
        session.run("bringing them in", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        expect(waited_s < SWIMS_WITHIN_S, || {
            format!(
                "the player did not bring them in: {:?}",
                resource::<RescueWatch>(&session)
            )
        })?;
    }
    let player_s = f64::from(session.frames - before) / super::RATE_HZ;
    frames += session.frames;
    drop(session);

    // And one whom a rip current carries out.
    let mut session = by_the_sea(physics(), 1.0, true, true)?;
    let (from_rip_s, _) = brought_in(&mut session)?;
    let watch: RescueWatch = resource(&session);
    expect(watch.in_rips == 1 && watch.by_lifeguard == 1, || {
        format!("nobody was fetched out of a rip current: {watch:?}")
    })?;
    frames += session.frames;
    Ok(RescueReport {
        lifeguard_s,
        player_s,
        from_rip_s,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn swimmers_in_trouble_are_brought_in_on_the_null_engine() {
        let report = check_rescue(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.lifeguard_s > 20.0, "{report:?}");
    }
}
