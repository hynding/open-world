//! The headless check of people who are out together.
//!
//! On a wide path a guide shows visitors round, stops, and tells them something, which a
//! player who comes up hears. On a street of houses families come out of their doors one after
//! the other, keep together, stop for a picture, and go home together. With the rules off
//! nobody has anybody with them.

use super::strike::resource;
use super::traversal::walk_to;
use super::{BACK_PATH_NORTH_M, Coast, Session, expect};
use crate::play::GroupWatch;
use ow_geo::Geodetic;
use ow_math::Transform;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_weather::WeatherKind;

/// How wide the path is that visitors are shown along, in metres.
const PATH_WIDTH_M: f32 = 6.0;
/// How far east of the start there is nothing in the way to the path, in metres.
const CLEAR_OF_SHOP_EAST_M: f64 = 25.0;
/// The longest a guide may take to be there, and until a player who has come up has heard
/// one, in seconds.
const THERE_WITHIN_S: u32 = 20;
const HEARD_WITHIN_S: u32 = 90;
/// The longest until everything families do has happened, in seconds.
const FAMILIES_WITHIN_S: u32 = 300;
/// The farthest those who follow somebody may be from their places in the middle, in metres,
/// and how long they may take to find them again after they stood round a guide, in seconds.
const OFF_AT_MOST_M: f64 = 1.5;
const BACK_WITHIN_S: u32 = 3;
/// How long nothing happens for with the rules off, in seconds.
const QUIET_S: f64 = 20.0;

/// What the check of groups measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupReport {
    /// How many visitors followed the guide.
    pub visitors: usize,
    /// The farthest they were from their places in the middle, in metres.
    pub off_m: f64,
    /// How many things the guide told until a player heard one.
    pub told: u32,
    /// What came of the families.
    pub families: GroupWatch,
    /// How many frames the sessions took.
    pub frames: u32,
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
            ("street.markets", 0.0),
            ("street.concerts", 0.0),
            ("street.films", 0.0),
            ("street.yard_sales", 0.0),
            ("daily.shopping", 0.0),
            ("daily.chats", 0.0),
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

/// Where the guides are who are drawn with their flag.
fn guides(session: &Session) -> Vec<Geodetic> {
    let Some(server) = session.simulation.server() else {
        return Vec::new();
    };
    let world = server.world();
    let is_guide = |look: &Appearance| {
        matches!(
            look,
            Appearance::Figure {
                kind: StandIn::BearingFlag,
                ..
            }
        )
    };
    world
        .iter::<Appearance>()
        .filter(|(_, look)| is_guide(look))
        .filter_map(|(entity, _)| world.get::<Transform>(entity))
        .map(|at| Geodetic::from_ecef(at.translation))
        .collect()
}

/// Has a player walk up to a guide and listen. Returns how many visitors there were, how far
/// from their places, and how many things were told.
fn hear_a_guide(session: &mut Session) -> Result<(usize, f64, u32), String> {
    let mut watch = GroupWatch::default();
    for _ in 0..THERE_WITHIN_S {
        session.run("a guide coming", 1.0)?;
        watch = resource(session);
        if watch.now[3] > 0 {
            break;
        }
    }
    let visitors = watch.others;
    expect(
        watch.now[3] == 1 && visitors >= 5 && guides(session).len() == 1,
        || format!("no guide shows visitors round: {watch:?}"),
    )?;
    let to = (CLEAR_OF_SHOP_EAST_M, BACK_PATH_NORTH_M);
    walk_to(session, "round the shop", to, 0.8, 90.0)?;
    let (mut off_m, mut off_s, mut longest_s) = (0.0_f64, 0, 0);
    for _ in 0..HEARD_WITHIN_S {
        let Some(moment) = session.step()? else {
            break;
        };
        let guide = session.around(&guides(session)).first().copied();
        let guide = guide.map(|(east, north)| (east - moment.east_m, north - moment.north_m));
        session.set(|input| {
            input.forward = 0.0;
            if let Some((east, north)) = guide {
                input.heading_rad = east.atan2(north) as f32;
                let is_far = east.hypot(north) > 6.0;
                input.forward = if is_far { 1.0 } else { 0.0 };
            }
        });
        session.run("walking up to the guide", 1.0)?;
        watch = resource(session);
        off_m = off_m.max(watch.off_m);
        off_s = if watch.off_m > OFF_AT_MOST_M {
            off_s + 1
        } else {
            0
        };
        eprintln!(
            "DBG {:.2} stops {} told {}",
            watch.off_m, watch.stops, watch.told
        );
        longest_s = longest_s.max(off_s);
        if watch.heard > 0 {
            break;
        }
    }
    let said = session.status().prompt;
    expect(
        watch.heard > 0 && watch.stops > 0 && said.contains(": "),
        || format!("the player heard nothing: {watch:?}, {said:?}"),
    )?;
    expect(longest_s <= BACK_WITHIN_S, || {
        format!(
            "the visitors were up to {off_m:.2} m from their places for {longest_s} s: {watch:?}"
        )
    })?;
    Ok((visitors, off_m, watch.told))
}

/// Watches people who are out together with the adapter `physics` makes, and reports what
/// they did, or says what went wrong.
pub fn check_groups(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<GroupReport, String> {
    let by_the_path = || {
        let mut coast = Coast::with_town()?;
        coast.footpath_north_m = Some(BACK_PATH_NORTH_M);
        coast.footpath_width_m = PATH_WIDTH_M;
        Ok::<Coast, String>(coast)
    };
    let tour = [
        ("daily.together_share", 0.0),
        ("groups.tour_share", 1.0),
        ("groups.tour_walks_s", 10.0),
    ];
    let mut session = begin(physics(), by_the_path()?, 11.0, &tour)?;
    let (visitors, off_m, told) = hear_a_guide(&mut session)?;
    let mut frames = session.frames;
    drop(session);

    let mut coast = Coast::new()?;
    coast.homes = true;
    let families = [
        ("daily.sets_out_every_s", 6.0),
        ("daily.comes_home_share", 0.5),
        ("daily.together_share", 1.0),
        ("groups.family_share", 1.0),
        ("groups.picture_every_s", 12.0),
    ];
    let mut session = begin(physics(), coast, 8.0, &families)?;
    let mut watch = GroupWatch::default();
    let mut most = 0;
    for _ in 0..FAMILIES_WITHIN_S {
        session.run("families being out", 1.0)?;
        watch = resource(&session);
        most = most.max(watch.now[1]);
        if most > 0 && watch.pictures > 0 && watch.came_out > 0 && watch.came_home > 0 {
            break;
        }
    }
    expect(
        most > 0 && watch.pictures > 0 && watch.came_out > 0 && watch.came_home > 0,
        || format!("not everything came about: {watch:?}"),
    )?;
    expect(watch.off_m < OFF_AT_MOST_M, || {
        format!("they do not keep together: {watch:?}")
    })?;
    frames += session.frames;
    drop(session);

    let off = [("daily.together_share", 0.0), ("groups.tours", 0.0)];
    let mut session = begin(physics(), by_the_path()?, 11.0, &off)?;
    session.run("everybody by themselves", QUIET_S)?;
    let quiet: GroupWatch = resource(&session);
    expect(quiet == GroupWatch::default(), || {
        format!("people have company that the rules rule out: {quiet:?}")
    })?;
    Ok(GroupReport {
        visitors,
        off_m,
        told,
        families: watch,
        frames: frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn families_and_visitors_keep_together_on_the_null_engine() {
        let report = check_groups(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.visitors >= 5 && report.told >= 1, "{report:?}");
    }
}
