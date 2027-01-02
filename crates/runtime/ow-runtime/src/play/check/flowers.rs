//! The headless check of picking flowers.
//!
//! In June a player goes to a plant in flower before a house and picks as many as it has for a
//! day, by the bed somebody is cutting some in; and gives one to somebody they meet.

use super::company::talk_to_someone;
use super::playground::goes_to;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::FlowerWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sky::WorldTime;

/// How many flowers a plant has in a day here, how far before it the player stands, in metres.
const A_DAY: u32 = 2;
const BEFORE_M: f64 = 0.7;
/// What is offered beside every plant.
const OFFERED: &str = "Press E to pick a ";

/// What the check of picking flowers measured.
#[derive(Debug, Clone, PartialEq)]
pub struct FlowerReport {
    /// How many plants in flower were near.
    pub in_beds: usize,
    /// How many flowers were picked.
    pub picked: u32,
    /// How many were given to somebody.
    pub given: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Has a player pick flowers on `physics` and reports how it went, or says what went wrong.
pub fn check_flowers(physics: Box<dyn PhysicsPort>) -> Result<FlowerReport, String> {
    let mut coast = Coast::new()?;
    coast.homes = true;
    coast.has_gardens = true;
    let mut session = Session::start(physics, coast, |config| {
        config.start_time = WorldTime::from_utc(2024, 6, 10, 19, 0, 0.0);
        for (rule, value) in [
            ("refresh.flowers", f64::from(A_DAY)),
            ("refresh.gardeners", 1.0),
            ("ecology.plants", 0.0),
            ("traffic.density", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let stood = session.run("the houses being there", 2.0)?;
    let watch: FlowerWatch = resource(&session);
    let frame = ow_geo::LocalFrame::at(Coast::new()?.start);
    let before = |(at, out_rad): &(ow_geo::Geodetic, f64), out_m: f64| {
        let foot = frame.to_local(at.to_ecef());
        let (sin, cos) = out_rad.sin_cos();
        (foot.x + out_m * sin, -foot.z + out_m * cos)
    };
    let away_m = |at: (f64, f64)| (at.0 - stood.east_m).hypot(at.1 - stood.north_m);
    let bed = (watch.in_beds.iter())
        .min_by(|a, b| away_m(before(a, 0.0)).total_cmp(&away_m(before(b, 0.0))))
        .ok_or("nothing flowers before the houses")?;
    expect(watch.gardeners > 0, || "nobody cuts flowers".to_owned())?;
    // From the street, as the house may be in the way.
    goes_to(&mut session, "walking to the house", before(bed, 5.0))?;
    goes_to(&mut session, "walking to the bed", before(bed, BEFORE_M))?;
    let offered = session.status().prompt;
    let mut picked = 0;
    // Whoever kneels there has a word for them, after which the next is offered.
    for _ in 0..30 {
        if session.status().prompt.starts_with(OFFERED) && picked < A_DAY {
            session.set(|input| input.use_presses += 1);
        }
        session.run("picking some", 0.5)?;
        picked = resource::<FlowerWatch>(&session).picked;
    }
    expect(picked == A_DAY, || {
        format!("{picked} flowers picked where {offered:?} was offered")
    })?;
    let snips = super::sound::said(&session, ow_sound::NoiseKind::Snip);
    expect(snips > picked, || {
        format!("{snips} snips were heard of {picked} flowers picked and those who cut some")
    })?;
    // And one is given away.
    talk_to_someone(&mut session)?;
    session.set(|input| {
        input.choice = 7;
        input.choice_presses += 1;
    });
    session.run("giving it", 0.5)?;
    let given = resource::<FlowerWatch>(&session).given;
    expect(given == 1, || {
        format!("no flower was given: {:?}", session.status().panel)
    })?;
    Ok(FlowerReport {
        in_beds: watch.in_beds.len(),
        picked,
        given,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn flowers_are_picked_before_a_house() {
        let report = check_flowers(Box::new(NullPhysics::new())).unwrap();
        assert!(report.in_beds >= 3, "{report:?}");
    }
}
