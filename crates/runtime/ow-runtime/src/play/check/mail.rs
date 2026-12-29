//! The headless check of a mail carrier.
//!
//! In the morning somebody comes along the street with a satchel and a hat, goes up to a house,
//! stands there, and goes on to the next. In the evening nobody does.

use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::server::StreetWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity};
use ow_weather::WeatherKind;

/// The longest it may take until somebody is out with the mail, and until so many houses have
/// theirs, in seconds.
const OUT_WITHIN_S: u32 = 15;
const HOUSES: u32 = 2;
const BROUGHT_WITHIN_S: u32 = 150;

/// What the check of a mail carrier measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MailReport {
    /// How many houses had their mail while the player was there.
    pub houses: u32,
    /// How long that took, in seconds.
    pub took_s: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// How many things people carry.
fn carried(session: &Session) -> usize {
    let is_carried = |look: &Appearance| matches!(look, Appearance::Carried { .. });
    session.simulation.server().map_or(0, |server| {
        let looks = server.world().iter::<Appearance>();
        looks.filter(|(_, look)| is_carried(look)).count()
    })
}

/// Watches a mail carrier with the adapter `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_mail(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<MailReport, String> {
    let begin = |hour: f64| {
        let mut coast = Coast::new()?;
        coast.homes = true;
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("economy.starter_gear", 0.0),
                ("street.mail_days_a_week", 7.0),
                ("weather.fixed", f64::from(WeatherKind::Clear.number())),
                ("time.fixed_hour", hour),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        Ok::<_, String>(session)
    };
    let mut evening = begin(18.0)?;
    evening.run("an evening without mail", 6.0)?;
    let without = carried(&evening);
    expect(resource::<StreetWatch>(&evening).carriers == 0, || {
        "the mail comes in the evening".to_owned()
    })?;

    let mut session = begin(10.0)?;
    let watch = |session: &Session| resource::<StreetWatch>(session);
    for _ in 0..OUT_WITHIN_S {
        session.run("somebody coming out with the mail", 1.0)?;
        if watch(&session).carriers > 0 {
            break;
        }
    }
    expect(watch(&session).carriers > 0, || {
        "nobody brings the mail".to_owned()
    })?;
    let things = carried(&session);
    expect(things >= without + 2, || {
        format!("whoever brings it carries nothing: {things} things and {without} without them")
    })?;
    let mut took_s = 0;
    while watch(&session).mail_brought < HOUSES {
        expect(took_s < BROUGHT_WITHIN_S, || {
            format!("the mail does not get on: {:?}", watch(&session))
        })?;
        session.run("the mail being brought", 1.0)?;
        took_s += 1;
    }
    Ok(MailReport {
        houses: watch(&session).mail_brought,
        took_s,
        frames: session.frames + evening.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn mail_is_brought_from_house_to_house_in_the_morning() {
        let report = check_mail(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.houses >= HOUSES, "{report:?}");
    }
}
