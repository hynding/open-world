//! The headless check of houses that are taken down and built anew.
//!
//! With every house kept at one stage there is somebody at work by day, who is heard, and
//! nobody at night. Then the years go by: the house on the made-up street goes through all the
//! stages in their order and another stands there, unless the player owns it.

use super::home::at_the_door;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Session, expect};
use crate::play::{SiteWatch, TurnoverWatch};
use ow_built::HouseStage;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

/// How long the house has until it is another, in seconds, with a day each second.
const REBUILT_WITHIN_S: u32 = 150;
/// How long somebody is listened to who is at work, in seconds.
const LISTENS_S: f64 = 20.0;

/// What the check of houses that are rebuilt measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RebuildingReport {
    /// How many were at work at the one house.
    pub crew: usize,
    /// How many blows they struck in 20 seconds.
    pub blows: u64,
    /// After how many days another house stood there.
    pub rebuilt_after_days: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session down the street from the house with these rules.
fn start(
    physics: Box<dyn PhysicsPort>,
    load: Option<SaveGame>,
    rules: &[(&'static str, f64)],
) -> Result<Session, String> {
    let mut coast = Coast::with_town()?;
    coast.house_purpose = ow_built::Purpose::House;
    let mut session = Session::start(physics, coast, |config| {
        config.load = load;
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("tenancy.enabled", 0.0),
            ("weather.rain", 0.0),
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
    session.run("the houses being found", 2.0)?;
    Ok(session)
}

/// Sees houses be taken down and built with the adapter `physics` makes and reports what came
/// of it, or says what went wrong.
pub fn check_rebuilding(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<RebuildingReport, String> {
    let days_a_week = ("rebuild.days_a_week", 7.0);
    let framed = ("rebuild.everywhere", 4.0);
    let mut by_day = start(
        physics(),
        None,
        &[framed, days_a_week, ("time.fixed_hour", 11.0)],
    )?;
    let first: SiteWatch = resource(&by_day);
    expect(
        first.sites.iter().any(|(_, it)| *it == HouseStage::Framed) && first.crew > 0,
        || format!("nobody builds a house: {first:?}"),
    )?;
    by_day.run("listening to those at work", LISTENS_S)?;
    let blows = resource::<SiteWatch>(&by_day).blows - first.blows;
    expect(blows > 0, || "nobody strikes a blow".to_owned())?;
    let at_night = start(
        physics(),
        None,
        &[framed, days_a_week, ("time.fixed_hour", 2.0)],
    )?;
    let asleep: SiteWatch = resource(&at_night);
    expect(asleep.crew == 0 && !asleep.sites.is_empty(), || {
        format!("they build at night: {asleep:?}")
    })?;

    // The years go by, a day each second.
    let years = [
        ("rebuild.stands_years", 0.2),
        ("rebuild.takes_weeks", 5.0),
        ("time.fixed_hour", -1.0),
        ("time.speed", 86_400.0),
    ];
    let mut later = start(physics(), None, &years)?;
    let mut stages: Vec<HouseStage> = Vec::new();
    let mut rebuilt_after_days = None;
    for day in 0..REBUILT_WITHIN_S {
        later.run("a day going by", 1.0)?;
        let watch: SiteWatch = resource(&later);
        let stage = (watch.sites.first()).map_or(HouseStage::Standing, |(_, stage)| *stage);
        if stages.last() != Some(&stage) {
            stages.push(stage);
        }
        let has_seen_all = HouseStage::ALL.iter().all(|it| stages.contains(it));
        if has_seen_all && stage == HouseStage::Standing {
            rebuilt_after_days = Some(day);
            break;
        }
    }
    let rebuilt_after_days = rebuilt_after_days
        .ok_or_else(|| format!("no house was built in {REBUILT_WITHIN_S} days: {stages:?}"))?;
    let in_order = stages.windows(2).all(|pair| {
        let place = |stage| HouseStage::ALL.iter().position(|it| *it == stage);
        let [Some(from), Some(to)] = [place(pair[0]), place(pair[1])] else {
            return false;
        };
        to == (from + 1) % HouseStage::ALL.len()
    });
    expect(in_order, || format!("out of their order: {stages:?}"))?;
    let watch: TurnoverWatch = resource(&later);
    expect(watch.houses.1 > 0, || {
        format!("the house is that of the map: {watch:?}")
    })?;

    // The player buys the house, and the same years go by.
    let mut coast = Coast::with_town()?;
    coast.house_purpose = ow_built::Purpose::House;
    let (mut buyer, offered) = at_the_door(physics(), coast, None, 1.0)?;
    expect(offered.prompt.contains("look this house over"), || {
        format!("the house is not offered: {offered:?}")
    })?;
    buyer.set(|input| input.use_presses += 1);
    buyer.run("looking the house over", 0.2)?;
    let line = choice_for(&buyer.status(), "Buy it")?;
    choose(&mut buyer, line)?;
    buyer.run("the game being kept", 2.0)?;
    let save: SaveGame = resource(&buyer);
    expect(save.homes.len() == 1, || {
        format!("the house was not bought: {:?}", save.homes)
    })?;
    let mut owner = start(physics(), Some(save), &years)?;
    for _ in 0..rebuilt_after_days {
        owner.run("a day going by", 1.0)?;
        let watch: TurnoverWatch = resource(&owner);
        expect(watch.homes_held == 1 && watch.house_sites == 0, || {
            format!("the player's own house is taken down: {watch:?}")
        })?;
    }
    let sessions = [&by_day, &at_night, &later, &buyer, &owner];
    Ok(RebuildingReport {
        crew: first.crew,
        blows,
        rebuilt_after_days,
        frames: sessions.iter().map(|session| session.frames).sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn houses_are_taken_down_and_built_anew() {
        let report = check_rebuilding(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.crew > 0, "{report:?}");
    }
}
