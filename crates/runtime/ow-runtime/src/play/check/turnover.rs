//! The headless check of how a town changes: shops that close down, stand empty and open, what
//! runs short in them, and festivals.
//!
//! The made-up shop is looked in on while it closes down, while nobody has it and when somebody
//! has just begun there, with every shop kept at that stage. Then the years go by, and another
//! business has it than on the map, unless the player owns it. What is short costs more. At a
//! festival the footpath is hung with garlands between two gates.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::{
    BACK_PATH_NORTH_M, Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session, expect, lock,
};
use crate::play::{PierWatch, StreetWatch, TurnoverWatch};
use ow_built::Stage;
use ow_economy::ShopKind;
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, PlayerStatus, StandIn};

/// How long the shop has until it is another, in seconds, with a day each second.
const CHANGES_WITHIN_S: u32 = 60;
/// How far inside its door the player stands, in metres.
const STANDS_IN_M: f64 = 1.3;
/// What is bought in every cafe.
const COFFEE: &str = "Cup of coffee";

/// What the check of a town that changes measured.
#[derive(Debug, Clone, PartialEq)]
pub struct TurnoverReport {
    /// What a cup of coffee costs in the shop as it is, while it closes down, when it has only
    /// just opened and while coffee is short, in cents.
    pub coffee_cents: [i64; 4],
    /// After how many days another business had the shop.
    pub changed_after_days: u32,
    /// How many garlands hung over the footpath at the festival.
    pub garlands: usize,
    /// How many booths with games stood there.
    pub booths: usize,
    /// How many stalls stood there.
    pub stalls: usize,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session at noon in the town whose shop is a cafe, with these rules besides.
fn start(physics: Box<dyn PhysicsPort>, rules: &[(&'static str, f64)]) -> Result<Session, String> {
    let mut coast = Coast::with_town()?;
    coast.shop_kind = ShopKind::Cafe;
    coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
    // Where a customer stands in the shop.
    let counter = coast.place(SHOP_EAST_M, SHOP_NORTH_M - HOUSE_HALF_DEPTH_M + STANDS_IN_M);
    let mut session = Session::start(physics, coast, |config| {
        config.start = counter;
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("economy.offer_share", 0.0),
            ("supply.held_up_a_year", 0.0),
            ("supply.sales_days", 0.0),
            ("street.markets", 0.0),
            ("street.concerts", 0.0),
            ("street.films", 0.0),
            ("street.market_shops_least", 0.0),
            ("time.fixed_hour", 12.0),
            ("daily.shopping", 0.0),
            ("handling.enabled", 0.0),
            ("dog.present", 0.0),
        ]
        .iter()
        .chain(rules)
        {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town settling", 1.0)?;
    Ok(session)
}

/// Has the keeper greet the player.
fn greeted(session: &mut Session) -> Result<PlayerStatus, String> {
    let before = session.status();
    expect(before.prompt.starts_with("Press E to shop at"), || {
        format!("nobody sells anything there: {before:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("being greeted", 0.3)?;
    Ok(session.status())
}

/// Buys a coffee from the list that is open. Returns what it cost, in cents.
fn buys_coffee(session: &mut Session, list: &PlayerStatus) -> Result<i64, String> {
    let after = choose(session, choice_for(list, COFFEE)?)?;
    Ok(list.money_cents - after.money_cents)
}

/// Where the figures of a kind are, in metres east and north of the start.
fn figures(session: &Session, wanted: StandIn) -> Vec<(f64, f64)> {
    let Some(server) = session.simulation.server() else {
        return Vec::new();
    };
    let world = server.world();
    let places: Vec<Geodetic> = world
        .iter::<Appearance>()
        .filter(|(_, look)| matches!(look, Appearance::Figure { kind, .. } if *kind == wanted))
        .filter_map(|(entity, _)| world.get::<ow_math::Transform>(entity))
        .map(|transform| Geodetic::from_ecef(transform.translation))
        .collect();
    session.around(&places)
}

/// Who has the shop, by their kind and number, and how it goes with them as the player's own
/// machine reads the tiles.
fn drawn(session: &Session) -> Option<((u8, u32), Stage)> {
    let lets = lock(&session.shared).mods.lets.clone();
    lets.map(|lets| lets.now((ShopKind::Cafe.index(), 41)))
}

/// Goes through what changes in a town with the adapter `physics` makes and reports what came
/// of it, or says what went wrong.
pub fn check_turnover(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<TurnoverReport, String> {
    let mut frames = 0;
    let mut coffee_cents = [0; 4];
    for (cents, (rules, words, stage)) in coffee_cents.iter_mut().zip([
        (
            &[("tenancy.enabled", 0.0), ("rebuild.enabled", 0.0)][..],
            "",
            None,
        ),
        (
            &[("tenancy.everywhere", 1.0)],
            "closing down",
            Some(Stage::ClosingDown),
        ),
        (
            &[("tenancy.everywhere", 4.0)],
            "just opened",
            Some(Stage::JustOpened),
        ),
        (
            &[("supply.always", 1.0), ("supply.sold_out_share", 0.0)],
            "Coffee is short",
            Some(Stage::Trading),
        ),
    ]) {
        let mut session = start(physics(), rules)?;
        let list = greeted(&mut session)?;
        expect(
            list.panel.get(1).is_some_and(|said| said.contains(words)),
            || format!("the keeper does not say {words:?}: {list:?}"),
        )?;
        let drawn = drawn(&session).map(|(_, stage)| stage);
        expect(drawn == stage, || {
            format!("the player's machine has the shop as {drawn:?}, not {stage:?}")
        })?;
        *cents = buys_coffee(&mut session, &list)?;
        frames += session.frames;
    }
    let [usual, closing, opened, short] = coffee_cents.map(|cents| cents as f64);
    let is_as_said = usual > 0.0
        && (closing / usual - 0.5).abs() < 0.02
        && (opened / usual - 0.8).abs() < 0.02
        && (short / usual - 1.6).abs() < 0.03;
    expect(is_as_said, || {
        format!("coffee does not cost what it should: {coffee_cents:?}")
    })?;

    // An empty shop has nobody in it, and whoever looks for one is not sent there.
    let empty = start(physics(), &[("tenancy.everywhere", 2.0)])?;
    let status = empty.status();
    let watch: TurnoverWatch = resource(&empty);
    expect(
        !status.prompt.contains("shop at") && watch.empty > 0,
        || format!("somebody keeps an empty shop: {status:?}, {watch:?}"),
    )?;
    frames += empty.frames;

    // The years go by, a day each second. A shop that the player owns stays.
    let years = [
        ("tenancy.trades_years", 0.05),
        ("tenancy.empty_weeks", 0.3),
        ("tenancy.closing_days", 2.0),
        ("tenancy.fitting_days", 1.0),
        ("tenancy.opening_days", 2.0),
        ("time.fixed_hour", -1.0),
        ("time.speed", 86_400.0),
        ("economy.keep_hours", 0.0),
        ("economy.starting_money", 1_000_000.0),
    ];
    let mut later = start(physics(), &years)?;
    let was = drawn(&later).map(|(who, _)| who);
    let mut changed_after_days = None;
    let mut stages = Vec::new();
    for day in 0..CHANGES_WITHIN_S {
        later.run("a day going by", 1.0)?;
        let Some((who, stage)) = drawn(&later) else {
            continue;
        };
        if stages.last() != Some(&stage) {
            stages.push(stage);
        }
        if was != Some(who) && stage == Stage::Trading {
            changed_after_days = Some(day);
            break;
        }
    }
    let changed_after_days = changed_after_days
        .ok_or_else(|| format!("nobody else came in {CHANGES_WITHIN_S} days: {stages:?}"))?;
    let watch: TurnoverWatch = resource(&later);
    expect(watch.others > 0, || {
        format!("the server has the shop of the map: {watch:?}")
    })?;
    expect(
        [Stage::ClosingDown, Stage::Vacant]
            .iter()
            .all(|it| stages.contains(it)),
        || format!("it did not close as shops do: {stages:?}"),
    )?;
    frames += later.frames;

    let mut owner = start(physics(), &years)?;
    greeted(&mut owner)?;
    choose(&mut owner, 9)?;
    let asking = choose(&mut owner, 9)?;
    let bought = choose(&mut owner, choice_for(&asking, "Buy the shop")?)?;
    expect(
        bought.panel.iter().any(|line| line.contains("your shop")),
        || format!("the shop was not to be had: {bought:?}"),
    )?;
    owner.run("the deed being signed", 1.0)?;
    let of = drawn(&owner).map(|(who, _)| who);
    let mut held = 0;
    for _ in 0..CHANGES_WITHIN_S {
        owner.run("a day going by", 1.0)?;
        held = held.max(resource::<TurnoverWatch>(&owner).held);
        let now = drawn(&owner);
        let is_kept = now.is_some_and(|(who, stage)| Some(who) == of && stage.trades());
        expect(is_kept, || {
            format!("a shop with an owner turned into {now:?} from {of:?}")
        })?;
    }
    expect(held == 1, || format!("{held} shops are kept for owners"))?;
    frames += owner.frames;

    // A festival on a weekday in the evening, and the same evening without one.
    let evening = [("time.fixed_hour", 19.5), ("festival.weather", 0.0)];
    let mut fair = start(
        physics(),
        &[evening[0], evening[1], ("festival.every_day", 1.0)],
    )?;
    fair.run("the stalls being set out", 6.0)?;
    let watch: StreetWatch = resource(&fair);
    let gates = figures(&fair, StandIn::FestivalGate);
    let garlands = figures(&fair, StandIn::Garland);
    expect(
        watch.garlands >= 2 && garlands.len() == watch.garlands && gates.len() == 2,
        || format!("{garlands:?} hang between {gates:?}: {watch:?}"),
    )?;
    expect(
        garlands
            .iter()
            .chain(&gates)
            .all(|(_, north_m)| (north_m - BACK_PATH_NORTH_M).abs() < 0.3),
        || format!("they do not hang over the path: {garlands:?}, {gates:?}"),
    )?;
    expect(watch.stalls >= 5 && watch.concerts == 1, || {
        format!("there are no stalls or there is no band: {watch:?}")
    })?;
    // Games are played among the stalls, and something is guessed.
    let games: PierWatch = resource(&fair);
    expect(
        games.games.len() >= 2 && games.guesses.len() == 1 && games.games.len() <= 3,
        || format!("there are no games: {games:?}"),
    )?;
    let clear = (games.places.iter().chain(&games.guesses)).all(|booth| {
        let (east_m, north_m) = fair.around(&[*booth])[0];
        let mut stalls = fair.stalls().into_iter();
        stalls.all(|stall| (stall.0 - east_m).hypot(stall.1 - north_m) > 2.5)
    });
    expect(clear, || {
        format!("a booth stands in a stall: {games:?}, {:?}", fair.stalls())
    })?;
    // No stall stands where the band plays and people listen.
    let stages = fair.stages();
    let is_free = fair.stalls().iter().all(|stall| {
        let off_m = stages
            .iter()
            .map(|stage| (stage.0 - stall.0).hypot(stage.1 - stall.1));
        off_m.fold(f64::MAX, f64::min) > 6.0
    });
    expect(is_free, || {
        format!("stalls stand by the stage: {:?}, {stages:?}", fair.stalls())
    })?;
    frames += fair.frames;
    // It ends with fireworks in its colours.
    let closing = start(
        physics(),
        &[
            ("time.fixed_hour", 21.05),
            ("festival.every_day", 3.0),
            ("show.rain_most_mm_h", 1_000.0),
            ("show.wind_most_m_s", 1_000.0),
        ],
    )?;
    let status = closing.status();
    expect(status.has_fireworks && status.fireworks_of == 3, || {
        format!("the festival does not end with its fireworks: {status:?}")
    })?;
    frames += closing.frames;
    let mut quiet = start(physics(), &[evening[0], ("festival.enabled", 0.0)])?;
    quiet.run("an evening without one", 6.0)?;
    let none: StreetWatch = resource(&quiet);
    let none_to_play: PierWatch = resource(&quiet);
    expect(none_to_play.games.is_empty(), || {
        format!("booths stand there for nothing: {none_to_play:?}")
    })?;
    expect(
        none.garlands == 0 && none.stalls == 0 && figures(&quiet, StandIn::Garland).is_empty(),
        || format!("the streets are decked for nothing: {none:?}"),
    )?;
    frames += quiet.frames;
    Ok(TurnoverReport {
        coffee_cents,
        changed_after_days,
        garlands: watch.garlands,
        booths: games.games.len() + games.guesses.len(),
        stalls: watch.stalls,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_town_changes_from_day_to_day() {
        let report = check_turnover(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.garlands >= 2, "{report:?}");
    }
}
