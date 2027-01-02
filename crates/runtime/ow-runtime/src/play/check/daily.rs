//! The headless check of what people do on the street besides walking along it.
//!
//! By day some of them go into the made-up shop and come out with what they bought. When the
//! player pushes somebody over, those who see it remember it, and the timid run into the shop.
//! On a street of houses in the morning people come out of their houses and go in, stop to
//! talk to people they know, and walk in pairs. With the rules off they do none of it.

use super::law::push_someone;
use super::strike::resource;
use super::{Coast, FOOTPATH_NORTH_M, Session, expect};
use crate::play::DailyWatch;
use ow_port_physics::PhysicsPort;
use ow_props::Prop;
use ow_session::{Appearance, CarriedAt, PlayerActivity, PrimitiveShape};
use ow_weather::WeatherKind;

/// The longest it may take until somebody has come out of the shop with something, and until
/// each thing on the street of houses has happened, in seconds.
const BUYS_WITHIN_S: u32 = 240;
const MEETS_WITHIN_S: u32 = 240;
/// How long after a push the timid have made for the shop, in seconds.
const HIDES_WITHIN_S: f64 = 4.0;
/// How long nothing happens for with the rules off, in seconds.
const QUIET_S: f64 = 40.0;

/// What the check of people's days measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DailyReport {
    /// The most who stood inside the shop at once.
    pub inside: usize,
    /// How long it took until one of them came out with something, in seconds.
    pub first_bought_s: f64,
    /// How many saw a player push somebody over.
    pub saw: u32,
    /// How many ran into the shop from it.
    pub hid: u32,
    /// How many came out of their houses, and how many came home.
    pub homes: (u32, u32),
    /// How many times two stopped to talk.
    pub chats: u32,
    /// The most who walked with somebody at once.
    pub together: usize,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// How many people carry something from a shop that is drawn.
fn carried(session: &Session) -> usize {
    let is_bought = |look: &Appearance| {
        matches!(
            look,
            Appearance::Carried {
                shape: PrimitiveShape::Prop(Prop::Cup | Prop::ShoppingBag),
                at: CarriedAt::Hand | CarriedAt::Raised,
                ..
            }
        )
    };
    session.simulation.server().map_or(0, |server| {
        let looks = server.world().iter::<Appearance>();
        looks.filter(|(_, look)| is_bought(look)).count()
    })
}

fn begin(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    hour: f64,
    rules: &[(&str, f64)],
) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        let quiet = [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("street.buskers", 0.0),
            ("street.mail", 0.0),
            ("street.yard_sales", 0.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("time.fixed_hour", hour),
        ];
        for (rule, value) in quiet.iter().chain(rules) {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// A street with a shop beside a footpath.
fn by_the_shop() -> Result<Coast, String> {
    let mut coast = Coast::with_town()?;
    coast.footpath_north_m = Some(FOOTPATH_NORTH_M);
    Ok(coast)
}

/// A street of houses.
fn by_the_houses() -> Result<Coast, String> {
    let mut coast = Coast::new()?;
    coast.homes = true;
    Ok(coast)
}

/// Watches people's days with the adapter `physics` makes, and reports what they did, or says
/// what went wrong.
pub fn check_daily(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DailyReport, String> {
    let shopping = [
        ("daily.shopper_share", 1.0),
        ("daily.buyer_share", 1.0),
        ("daily.chats", 0.0),
        ("daily.together_share", 0.0),
        ("daily.hides_below", 1.1),
        ("daily.hides_within_m", 60.0),
        ("daily.sees_within_m", 60.0),
        ("conflict.push_seen_within_m", 60.0),
    ];
    let mut session = begin(physics(), by_the_shop()?, 12.5, &shopping)?;
    let (mut inside, mut first_bought_s) = (0, None);
    for second in 0..BUYS_WITHIN_S {
        session.run("people going shopping", 1.0)?;
        let watch: DailyWatch = resource(&session);
        inside = inside.max(watch.inside);
        if watch.bought > 0 {
            first_bought_s = Some(f64::from(second + 1));
            break;
        }
    }
    let first_bought_s = first_bought_s.ok_or_else(|| {
        let watch = resource::<DailyWatch>(&session);
        format!("nobody bought anything: {watch:?}, {inside} inside at most")
    })?;
    expect(inside >= 1 && carried(&session) >= 1, || {
        format!("{inside} went in and nobody carries what they bought")
    })?;

    push_someone(&mut session)?;
    session.run("the push being seen", HIDES_WITHIN_S)?;
    let seen: DailyWatch = resource(&session);
    expect(seen.saw >= 1 && seen.hid >= 1, || {
        format!("nobody saw it, or nobody hid: {seen:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let meeting = [
        ("daily.shopping", 0.0),
        ("daily.sets_out_every_s", 4.0),
        ("daily.comes_home_share", 1.0),
        ("daily.knows_share", 1.0),
        ("daily.together_share", 0.5),
    ];
    let mut session = begin(physics(), by_the_houses()?, 8.0, &meeting)?;
    let mut together = 0;
    let mut watch = DailyWatch::default();
    for _ in 0..MEETS_WITHIN_S {
        session.run("people meeting", 1.0)?;
        watch = resource(&session);
        together = together.max(watch.together);
        if watch.set_out > 0 && watch.came_home > 0 && watch.chats > 0 && together > 0 {
            break;
        }
    }
    expect(
        watch.set_out > 0 && watch.came_home > 0 && watch.chats > 0 && together > 0,
        || format!("not everything came about: {watch:?}, {together} together at most"),
    )?;
    frames += session.frames;
    drop(session);

    let off = [
        ("daily.shopping", 0.0),
        ("daily.homes", 0.0),
        ("daily.chats", 0.0),
        ("daily.together_share", 0.0),
    ];
    let mut session = begin(physics(), by_the_shop()?, 12.5, &off)?;
    session.run("nothing of it", QUIET_S)?;
    let quiet: DailyWatch = resource(&session);
    expect(quiet == DailyWatch::default(), || {
        format!("people do what the rules rule out: {quiet:?}")
    })?;
    Ok(DailyReport {
        inside,
        first_bought_s,
        saw: seen.saw,
        hid: seen.hid,
        homes: (watch.set_out, watch.came_home),
        chats: watch.chats,
        together,
        frames: frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn people_shop_come_home_and_meet_on_the_null_engine() {
        let report = check_daily(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.inside >= 1 && report.hid >= 1, "{report:?}");
    }
}
