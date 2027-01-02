//! The headless check of an ice cream truck.
//!
//! On a warm afternoon one comes slowly along a street of houses, stops with its window by
//! whoever stands at the kerb, sells them an ice cream and goes on. People from the
//! street buy one too, and whoever eats one holds it. In the morning there is none.

use super::equipment::from_bag;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, STREET_NORTH_M, STREET_WIDTH_M, Session, expect};
use crate::play::server::{StreetWatch, TrafficWatch};
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, PrimitiveShape, StandIn};
use ow_weather::WeatherKind;

/// How far north of the start the player waits, in metres: 1.6 m south of the street, where
/// cars go by with their right side to it.
const KERB_NORTH_M: f64 = STREET_NORTH_M - STREET_WIDTH_M as f64 * 0.5 - 1.6;
/// How near to that they come, in metres.
const STOPS_WITHIN_M: f64 = 0.6;
/// How near a truck is that comes along the street and is not turning at its end, in metres.
const ON_STREET_M: f64 = 60.0;
/// The longest the truck may take to come, in seconds.
const COMES_WITHIN_S: f64 = 240.0;
/// The longest it may take to go on once it has sold, in seconds.
const GOES_WITHIN_S: f64 = 150.0;

/// What the check of an ice cream truck measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IceCreamReport {
    /// How long it took to come, in seconds.
    pub came_s: f64,
    /// The fastest it went, in metres per second.
    pub fastest_m_s: f64,
    /// How far the middle of the truck was from whoever waited, in metres.
    pub off_m: f64,
    /// How many ice creams it sold.
    pub sold: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the ice cream truck is, in Earth-centred metres, and whether it sells.
fn truck(session: &Session) -> Option<(DVec3, bool)> {
    let world = session.simulation.server()?.world();
    world.iter::<Appearance>().find_map(|(entity, look)| {
        let sells = match look {
            Appearance::Figure {
                kind: StandIn::IceCreamTruck,
                ..
            } => false,
            Appearance::Figure {
                kind: StandIn::IceCreamTruckSelling,
                ..
            } => true,
            _ => return None,
        };
        let at = world.get::<ow_math::Transform>(entity)?;
        Some((at.translation, sells))
    })
}

/// How many people hold an ice cream.
fn cones(session: &Session) -> usize {
    let is_cone = |look: &Appearance| matches!(look, Appearance::Carried { shape, .. } if *shape == PrimitiveShape::IceCream);
    let looks = session.simulation.server().map(|server| {
        let looks = server.world().iter::<Appearance>();
        looks.filter(|(_, look)| is_cone(look)).count()
    });
    looks.unwrap_or(0)
}

/// Waits for an ice cream truck with the adapter `physics` makes, buys from it, and reports
/// how it went, or says what went wrong.
pub fn check_ice_cream(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<IceCreamReport, String> {
    let begin = |hour: f64| {
        let mut coast = Coast::new()?;
        coast.homes = true;
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("breakdown.every_s", 0.0),
                ("ice_cream.warm_from_c", -40.0),
                ("ice_cream.rain_most_mm_h", 1000.0),
                ("weather.fixed", f64::from(WeatherKind::Clear.number())),
                ("street.ice_cream_share", 1.0),
                ("street.ice_cream_homes_share", 1.0),
                // Few live on the made-up street: they come from all along it.
                ("street.ice_cream_within_m", 90.0),
                ("time.fixed_hour", hour),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        walk_to(
            &mut session,
            "the kerb",
            (0.0, KERB_NORTH_M),
            STOPS_WITHIN_M,
            60.0,
        )?;
        session.set(|input| input.forward = 0.0);
        Ok::<_, String>(session)
    };
    let mut session = begin(15.0)?;
    let frame = session.frame;
    // How far off somewhere is over the ground, in metres.
    let away_m = |at: DVec3| {
        let at = frame.to_local(at);
        at.x.hypot(-at.z - KERB_NORTH_M)
    };
    let money = session.status().money_cents;
    // Most people from the houses buy at its stop before the one at the player's kerb.
    let mut in_hand = 0;
    let (mut came_s, mut fastest_m_s, mut last) = (0.0, 0.0_f64, None);
    let off_m = loop {
        expect(came_s < COMES_WITHIN_S, || {
            let watch = resource::<TrafficWatch>(&session);
            format!("no truck stops here: {last:?} {watch:?}")
        })?;
        session.run("waiting for the truck", 0.25)?;
        came_s += 0.25;
        in_hand = in_hand.max(cones(&session));
        let Some((at, sells)) = truck(&session) else {
            continue;
        };
        if let Some(last) = last.filter(|_| away_m(at) < ON_STREET_M) {
            fastest_m_s = fastest_m_s.max(at.distance(last) / 0.25);
        }
        last = Some(at);
        let off_m = away_m(at);
        if sells && off_m < 5.0 {
            break off_m;
        }
    };
    expect(fastest_m_s < 6.0, || format!("it races: {fastest_m_s} m/s"))?;
    let prompt = session.status().prompt.clone();
    expect(prompt.contains("ice cream"), || {
        format!("nothing is offered: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("buying", 0.5)?;
    let watch = resource::<TrafficWatch>(&session);
    let paid = money - session.status().money_cents;
    expect(watch.ice_creams == 1 && paid == 400, || {
        format!("sold {} for {paid} cents", watch.ice_creams)
    })?;
    // The player eats theirs, and holds it meanwhile.
    let before = cones(&session);
    from_bag(&mut session, "Ice cream", false)?;
    let after = cones(&session);
    expect(after > before, || {
        format!("the player holds none: {before} ice creams and then {after}")
    })?;
    let mut left_s = 0.0;
    let mut in_line = 0;
    while truck(&session).is_some_and(|(at, _)| away_m(at) < 12.0) {
        expect(left_s < GOES_WITHIN_S, || "it does not go on".to_owned())?;
        session.run("the truck going on", 0.5)?;
        left_s += 0.5;
        in_line = in_line.max(resource::<StreetWatch>(&session).buying);
    }
    let street = resource::<StreetWatch>(&session);
    expect(
        street.ice_creams > 0 && street.came_out > 0 && in_line > 0,
        || format!("{in_line} from the street in line: {street:?}"),
    )?;
    expect(in_hand > 0, || "nobody holds an ice cream".to_owned())?;
    let mut frames = session.frames;

    let mut session = begin(9.0)?;
    session.run("the morning", 5.0)?;
    let watch = resource::<TrafficWatch>(&session);
    expect(watch.ice_cream_trucks == 0, || {
        format!("one is out in the morning: {watch:?}")
    })?;
    frames += session.frames;
    Ok(IceCreamReport {
        came_s,
        fastest_m_s,
        off_m,
        sold: 1,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn an_ice_cream_truck_stops_for_who_waits() {
        let report = check_ice_cream(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.sold == 1, "{report:?}");
    }
}
