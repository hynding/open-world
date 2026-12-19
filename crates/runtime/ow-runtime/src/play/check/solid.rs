//! The headless check that people stand in a walker's way.
//!
//! The player walks straight at whoever on the made-up street is
//! nearest, again and again. With the rules as shipped they must come
//! up against people and never pass through one; with people not solid
//! they must be able to stand where someone stands.

use super::{Coast, Session, expect};
use ow_character::CharacterRules;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long the player walks at people, in seconds.
const WALK_SECONDS: f64 = 60.0;
/// How much nearer than touching two people may be found, in metres:
/// someone may take a last step before they notice the player.
const SLACK_M: f64 = 0.08;

/// What the check of solid people measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolidReport {
    /// The nearest the player's middle came to anyone's with people
    /// solid, in metres.
    pub nearest_m: f64,
    /// The nearest it came with people not solid, in metres.
    pub nearest_through_m: f64,
    /// How many frames the first session took.
    pub frames: u32,
}

/// Walks at the nearest person for a while and returns the nearest the
/// player came to anyone, in metres.
fn walk_at_people(session: &mut Session) -> Result<f64, String> {
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town settling", 1.0)?;
    let mut nearest_m = f64::INFINITY;
    session.set(|input| {
        input.forward = 1.0;
        input.sprint = true;
    });
    for _ in 0..(WALK_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        // Everyone the client is shown, where it is shown them.
        let nearest = session
            .people()
            .into_iter()
            .map(|(east, north)| (east - moment.east_m, north - moment.north_m))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        let Some((east, north)) = nearest else {
            continue;
        };
        nearest_m = nearest_m.min(east.hypot(north));
        session.set(|input| input.heading_rad = east.atan2(north) as f32);
    }
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    Ok(nearest_m)
}

/// Walks at people on the adapters `physics` makes, with people solid
/// and not, and reports how near the player came, or says what went
/// wrong.
pub fn check_solid(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<SolidReport, String> {
    let touching_m = CharacterRules::default().radius_m * 2.0;
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        config.set_local_hour(12.0);
    })?;
    let nearest_m = walk_at_people(&mut session)?;
    expect(nearest_m < touching_m + 0.3, || {
        format!("the player never came up against anyone: nearest {nearest_m:.2} m")
    })?;
    expect(nearest_m >= touching_m - SLACK_M, || {
        format!(
            "the player came within {nearest_m:.2} m of someone's middle; touching is \
             {touching_m:.2} m"
        )
    })?;
    let frames = session.frames;

    let mut through = Session::start(physics(), Coast::with_town()?, |config| {
        config.set_local_hour(12.0);
        let _ = config.rules.set("conflict.solid", 0.0);
    })?;
    let nearest_through_m = walk_at_people(&mut through)?;
    expect(nearest_through_m < touching_m * 0.5, || {
        format!(
            "with people not solid the player still could not come nearer than \
             {nearest_through_m:.2} m"
        )
    })?;
    Ok(SolidReport {
        nearest_m,
        nearest_through_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_walker_comes_up_against_people_and_does_not_pass_through() {
        let report = check_solid(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.nearest_m > report.nearest_through_m, "{report:?}");
    }
}
