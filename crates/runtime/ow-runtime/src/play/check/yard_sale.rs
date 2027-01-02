//! The headless check of a yard sale.
//!
//! In the morning a table stands on the grass before one of the houses. The player walks up,
//! buys one of the things on it for less than it costs new, and cannot walk through the table.
//! What was sold is gone. In the evening there is no sale.

use super::strike::resource;
use super::town::choose;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::server::StreetWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// The longest it may take until the table is out, in seconds.
const OUT_WITHIN_S: u32 = 15;
/// How far from the middle of the sale the player stands to buy, in metres.
const BUYS_AT_M: f64 = 2.0;
/// The most anything there may cost, in cents: the dearest costs 320 dollars new.
const DEAREST_CENTS: i64 = 16_000;

/// What the check of a yard sale measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YardSaleReport {
    /// What the player paid at it, in cents.
    pub paid_cents: i64,
    /// How far from the middle of the sale whoever walked into the table came, in metres.
    pub stopped_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the sale is, in metres east and north of the start, and which way those who sell
/// look, as a step of a metre.
fn sale(session: &Session) -> Option<((f64, f64), (f64, f64))> {
    let world = session.simulation.server()?.world();
    let (entity, _) = world.iter::<Appearance>().find(|(_, look)| {
        matches!(
            look,
            Appearance::Figure {
                kind: StandIn::YardSale,
                ..
            }
        )
    })?;
    let drawn = world.get::<ow_math::Transform>(entity)?;
    let at = session.frame.to_local(drawn.translation);
    let ahead = drawn.rotation.rotate(-ow_math::Vec3::Z).as_dvec3();
    let ahead = session.frame.direction_to_local(ahead);
    Some(((at.x, -at.z), (ahead.x, -ahead.z)))
}

/// Buys at a yard sale with the adapter `physics` makes and reports how it went, or says what
/// went wrong.
pub fn check_yard_sale(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<YardSaleReport, String> {
    let begin = |hour: f64| {
        let mut coast = Coast::new()?;
        coast.homes = true;
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("street.yard_sale_share", 1.0),
                ("street.yard_sale_days_a_week", 7.0),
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
    let mut session = begin(10.0)?;
    for _ in 0..OUT_WITHIN_S {
        session.run("the table being put out", 1.0)?;
        if resource::<StreetWatch>(&session).yard_sales > 0 {
            break;
        }
    }
    let (at, ahead) = sale(&session).ok_or("nobody has a yard sale".to_owned())?;
    let before = |out_m: f64| (at.0 + ahead.0 * out_m, at.1 + ahead.1 * out_m);
    walk_to(
        &mut session,
        "coming along the street",
        before(6.0),
        0.8,
        120.0,
    )?;
    walk_to(&mut session, "walking up", before(BUYS_AT_M), 0.4, 60.0)?;
    session.set(|input| input.forward = 0.0);
    session.run("standing before it", 0.3)?;
    let status = session.status();
    let money_cents = status.money_cents;
    expect(status.prompt.starts_with("Press E to shop at"), || {
        format!("nobody sells anything there: {status:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("being greeted", 0.3)?;
    let after = choose(&mut session, 1)?;
    let paid_cents = money_cents - after.money_cents;
    expect((1..=DEAREST_CENTS).contains(&paid_cents), || {
        format!("paid {paid_cents} cents: {after:?}")
    })?;
    expect(
        after.panel.iter().any(|line| line.contains("sold out")),
        || format!("there is another one: {:?}", after.panel),
    )?;

    session.set(|input| {
        input.heading_rad = (-ahead.0).atan2(-ahead.1) as f32;
        input.forward = 1.0;
    });
    let stopped = session.run("walking into it", 2.0)?;
    let stopped_m = (stopped.east_m - at.0) * ahead.0 + (stopped.north_m - at.1) * ahead.1;
    let is_solid = physics().capabilities().collisions;
    expect(!is_solid || stopped_m > 1.2, || {
        format!("the player walked into the table: {stopped:?}")
    })?;
    let mut frames = session.frames;

    let mut evening = begin(18.0)?;
    evening.run("an evening without one", 6.0)?;
    expect(sale(&evening).is_none(), || {
        "there is a yard sale in the evening".to_owned()
    })?;
    frames += evening.frames;
    Ok(YardSaleReport {
        paid_cents,
        stopped_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_yard_sale_is_held_in_the_morning_and_sells() {
        let report = check_yard_sale(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.paid_cents > 0, "{report:?}");
    }
}
