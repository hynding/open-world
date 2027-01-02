//! The headless check of bars at night, of goods brought to shops, and of people who quarrel.
//!
//! Late in the evening people stand before the made-up bar and dance in it, and at noon nobody
//! does. In the morning a truck stands before a shop, its driver takes boxes in, and a player
//! who takes one in as well is paid for it. Two people fall out on the footpath, and a player
//! who steps in between them has them make up; with nobody there one pushes the other. With the
//! rules off there is nothing of it.

use super::medics::count;
use super::sound::heard_in;
use super::strike::resource;
use super::traversal::walk_to;
use super::{
    BACK_PATH_NORTH_M, Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session, expect,
};
use crate::play::{DeliveryWatch, EquipmentWatch, NightWatch, QuarrelWatch};
use ow_economy::ShopKind;
use ow_port_physics::PhysicsPort;
use ow_props::Prop;
use ow_session::{Appearance, PlayerActivity, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use ow_weather::WeatherKind;

/// The hours of the sessions: when bars are full, when goods come, and noon.
const NIGHT_H: f64 = 22.0;
const MORNING_H: f64 = 9.0;
const NOON_H: f64 = 12.0;
/// How long people may take to come to the bar, the truck to the shop, a driver to take two
/// boxes in, and two people to fall out and to be done with it, in seconds.
const OUT_WITHIN_S: u32 = 90;
const COMES_WITHIN_S: u32 = 30;
const BRINGS_WITHIN_S: u32 = 120;
const FALLS_OUT_WITHIN_S: u32 = 120;
const OVER_WITHIN_S: u32 = 90;
/// How long nothing happens for with the rules off, in seconds.
const QUIET_S: f64 = 15.0;
/// How near the boxes, a counter and two people a player goes, in metres.
const TAKES_WITHIN_M: f64 = 1.3;
const COUNTER_WITHIN_M: f64 = 1.5;
const BETWEEN_WITHIN_M: f64 = 1.8;
/// Where the player looks on from, in metres east of the door and north of the front.
const LOOKS_FROM_M: (f64, f64) = (-9.0, -3.5);
/// How often a player asks two people to make up at the most.
const ASKS: u32 = 6;

/// What the check of bars, goods and quarrels measured.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetLifeReport {
    /// What there was of the night.
    pub night: NightWatch,
    /// What came of the goods.
    pub goods: DeliveryWatch,
    /// What the player was paid for one box, in cents.
    pub paid_cents: i64,
    /// What came of the quarrel somebody stepped in on, and of the one nobody did.
    pub quarrels: [QuarrelWatch; 2],
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session before a shop of a kind at an hour, with these rules besides.
fn begin(
    physics: Box<dyn PhysicsPort>,
    (kind, hour): (ShopKind, f64),
    rules: &[(&'static str, f64)],
) -> Result<Session, String> {
    let mut coast = Coast::with_town()?;
    coast.shop_kind = kind;
    let front_m = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
    let looks_from = coast.place(SHOP_EAST_M + LOOKS_FROM_M.0, front_m + LOOKS_FROM_M.1);
    if kind == ShopKind::General {
        coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
    }
    let mut session = Session::start(physics, coast, |config| {
        config.start = looks_from;
        let quiet = [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("economy.offer_share", 0.0),
            ("street.buskers", 0.0),
            ("street.markets", 0.0),
            ("street.concerts", 0.0),
            ("street.films", 0.0),
            ("tenancy.enabled", 0.0),
            ("handling.enabled", 0.0),
            ("dog.present", 0.0),
            ("quarrel.enabled", 0.0),
            ("snakes.enabled", 0.0),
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

/// Runs until `is_so` of what is kept of something, for `within_s` seconds at the longest.
/// Returns what was kept last.
fn until<T: Clone + Default + Send + Sync + 'static>(
    session: &mut Session,
    (what, within_s): (&str, u32),
    is_so: impl Fn(&T) -> bool,
) -> Result<T, String> {
    let mut watch = T::default();
    for _ in 0..within_s * 2 {
        session.run(what, 0.5)?;
        watch = resource(session);
        if is_so(&watch) {
            break;
        }
    }
    Ok(watch)
}

/// How many things of a kind stand about.
fn props(session: &Session, wanted: Prop) -> usize {
    session.simulation.server().map_or(0, |server| {
        let looks = server.world().iter::<Appearance>();
        let is_one = |look: &Appearance| {
            matches!(look, Appearance::Primitive { shape: PrimitiveShape::Prop(prop), .. }
                if *prop == wanted)
        };
        looks.filter(|(_, look)| is_one(look)).count()
    })
}

/// A night before the bar, and a noon. Returns what there was of the night, and how many frames
/// it took.
fn goes_out(physics: &impl Fn() -> Box<dyn PhysicsPort>) -> Result<(NightWatch, u32), String> {
    // Two nights of a week are fuller than the others: here every one is.
    let full = [("night.weekday_share", 1.0), ("night.joins_share", 1.0)];
    let mut session = begin(physics(), (ShopKind::Bar, NIGHT_H), &full)?;
    let is_full = |watch: &NightWatch| watch.outside >= 2 && watch.dancing > 0;
    let night: NightWatch = until(&mut session, ("a night out", OUT_WITHIN_S), is_full)?;
    let plays = props(&session, Prop::Jukebox);
    expect(
        is_full(&night) && night.open.len() == 1 && plays == 1,
        || format!("the bar is not full: {night:?}, {plays} jukeboxes"),
    )?;
    let dances = count(&session, StandIn::Dancing);
    expect(dances >= night.dancing, || {
        format!("{dances} are seen to dance, not {}", night.dancing)
    })?;
    let frames = session.frames;
    drop(session);

    let mut session = begin(physics(), (ShopKind::Bar, NOON_H), &full)?;
    session.run("a bar at noon", QUIET_S)?;
    let noon: NightWatch = resource(&session);
    expect(noon.open.is_empty() && noon.outside == 0, || {
        format!("a bar is open at noon: {noon:?}")
    })?;
    Ok((night, frames + session.frames))
}

/// A morning before a shop goods come to. Returns what came of them, what the player was paid
/// in cents, and how many frames it took.
fn brings_goods(
    physics: &impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<(DeliveryWatch, i64, u32), String> {
    let all = [
        ("delivery.share", 1.0),
        ("delivery.from_hour", MORNING_H - 0.5),
        ("delivery.until_hour", MORNING_H),
    ];
    let mut session = begin(physics(), (ShopKind::Grocery, MORNING_H), &all)?;
    let came: DeliveryWatch = until(
        &mut session,
        ("a truck coming", COMES_WITHIN_S),
        |it: &DeliveryWatch| it.came > 0,
    )?;
    let boxes = props(&session, Prop::Carton);
    expect(came.boxes.len() == 1 && boxes > 1, || {
        format!("no goods come: {came:?}, {boxes} boxes stand there")
    })?;
    let has_two = |it: &DeliveryWatch| it.brought >= 2;
    let brought = until(&mut session, ("taking goods in", BRINGS_WITHIN_S), has_two)?;
    expect(has_two(&brought), || {
        format!("the driver takes nothing in: {brought:?}")
    })?;

    let places = [
        came.boxes.first().map(|it| it.0),
        came.counters.first().copied(),
    ];
    let [Some(pile), Some(counter)] = places else {
        return Err(format!("there is nowhere to take goods to: {came:?}"));
    };
    let [pile, counter] = [pile, counter].map(|at| session.around(&[at])[0]);
    walk_to(
        &mut session,
        "going up to the boxes",
        pile,
        TAKES_WITHIN_M,
        30.0,
    )?;
    session.run("standing by them", 0.3)?;
    let offered = session.status().prompt;
    expect(offered.contains("take a box in to"), || {
        format!("no box can be taken: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("taking one", 0.3)?;
    let before = session.status().money_cents;
    let front_m = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
    let aside = (SHOP_EAST_M + LOOKS_FROM_M.0, front_m + LOOKS_FROM_M.1);
    walk_to(&mut session, "going aside with it", aside, 1.0, 30.0)?;
    let (told, carried) = (
        session.status().prompt,
        resource::<EquipmentWatch>(&session).shown,
    );
    expect(told.contains("Box for") && carried == 1, || {
        format!("whoever has a box is not told where to, or it is not seen: {told:?}, {carried}")
    })?;
    let door = (SHOP_EAST_M, front_m - 1.0);
    walk_to(&mut session, "going to the door", door, 0.6, 30.0)?;
    walk_to(&mut session, "going in", counter, COUNTER_WITHIN_M, 20.0)?;
    session.run("standing at the counter", 0.3)?;
    let offered = session.status().prompt;
    expect(offered.contains("hand over the box"), || {
        format!("the box cannot be handed over: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    // What came of it is looked at once a second.
    session.run("handing it over", 1.3)?;
    let paid_cents = session.status().money_cents - before;
    let goods: DeliveryWatch = resource(&session);
    expect(goods.helped == 1 && paid_cents > 0, || {
        format!("nothing is paid for the box: {paid_cents}, {goods:?}")
    })?;
    heard_in(&session, &[NoiseKind::BoxUp])?;
    Ok((goods, paid_cents, session.frames))
}

/// Two people who fall out near the player, who steps in between them or does not. Returns
/// what came of it, and how many frames it took.
fn falls_out(physics: Box<dyn PhysicsPort>, steps_in: bool) -> Result<(QuarrelWatch, u32), String> {
    let rules = [
        ("quarrel.enabled", 1.0),
        ("quarrel.every_minutes", 0.001),
        ("quarrel.within_m", 25.0),
        ("quarrel.near_player_m", 100.0),
        ("quarrel.push_share", 1.0),
        ("quarrel.least_s", if steps_in { 80.0 } else { 15.0 }),
        ("quarrel.most_s", if steps_in { 90.0 } else { 16.0 }),
        ("daily.chats", 0.0),
        ("delivery.enabled", 0.0),
    ];
    let mut session = begin(physics, (ShopKind::General, NOON_H), &rules)?;
    let within = ("two people falling out", FALLS_OUT_WITHIN_S);
    let begun: QuarrelWatch = until(&mut session, within, |it: &QuarrelWatch| !it.now.is_empty())?;
    let Some((one, other)) = begun.now.first().copied() else {
        return Err(format!("nobody falls out: {begun:?}"));
    };
    if !steps_in {
        let over = until(
            &mut session,
            ("a quarrel", OVER_WITHIN_S),
            |it: &QuarrelWatch| it.pushed > 0,
        )?;
        expect(over.pushed > 0, || format!("nobody is pushed: {over:?}"))?;
        heard_in(
            &session,
            &[NoiseKind::Argues, NoiseKind::Oof, NoiseKind::Shout],
        )?;
        return Ok((over, session.frames));
    }
    let places = session.around(&[one, other]);
    let between = (
        (places[0].0 + places[1].0) / 2.0,
        (places[0].1 + places[1].1) / 2.0,
    );
    walk_to(
        &mut session,
        "going up to them",
        between,
        BETWEEN_WITHIN_M,
        60.0,
    )?;
    session.run("standing by them", 2.5)?;
    let offered = session.status().prompt;
    expect(offered.contains("step in between"), || {
        format!("one cannot step in: {offered:?}")
    })?;
    let mut watch = QuarrelWatch::default();
    for _ in 0..ASKS {
        session.set(|input| input.use_presses += 1);
        session.run("stepping in", 0.3)?;
        watch = resource(&session);
        if watch.calmed > 0 {
            break;
        }
        session.run("asking again", 5.0)?;
    }
    expect(watch.calmed == 1 && watch.pushed == 0, || {
        format!("they do not make up: {watch:?}")
    })?;
    Ok((watch, session.frames))
}

/// Watches a bar at night, goods that come to a shop and people who quarrel with the adapter
/// `physics` makes, and reports what came of it, or says what went wrong.
pub fn check_street_life(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<StreetLifeReport, String> {
    let (night, night_frames) = goes_out(&physics)?;
    let (goods, paid_cents, goods_frames) = brings_goods(&physics)?;
    let (calmed, calm_frames) = falls_out(physics(), true)?;
    let (pushed, push_frames) = falls_out(physics(), false)?;

    let off = [("night.bars", 0.0), ("delivery.enabled", 0.0)];
    let mut session = begin(physics(), (ShopKind::Grocery, MORNING_H), &off)?;
    session.run("a street without", QUIET_S)?;
    let goods_off: DeliveryWatch = resource(&session);
    expect(goods_off.came == 0, || {
        format!("goods come though the rules rule it out: {goods_off:?}")
    })?;
    Ok(StreetLifeReport {
        night,
        goods,
        paid_cents,
        quarrels: [calmed, pushed],
        frames: night_frames + goods_frames + calm_frames + push_frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    fn null() -> Box<dyn PhysicsPort> {
        Box::new(NullPhysics::new())
    }

    #[test]
    fn a_bar_is_full_at_night_on_the_null_engine() {
        goes_out(&null).unwrap();
    }

    #[test]
    fn goods_are_brought_and_paid_for_on_the_null_engine() {
        brings_goods(&null).unwrap();
    }

    #[test]
    fn a_quarrel_is_calmed_on_the_null_engine() {
        falls_out(null(), true).unwrap();
    }

    #[test]
    fn a_quarrel_ends_in_a_push_on_the_null_engine() {
        falls_out(null(), false).unwrap();
    }
}
