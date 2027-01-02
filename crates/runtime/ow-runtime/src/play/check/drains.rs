//! The headless check of the storm drains under the streets.
//!
//! A player stands on an iron cover in the street of the town, lifts it and climbs down, picks
//! up what has washed up in the next chamber, and comes up under the cover there. In a
//! downpour nobody climbs down.

use super::playground::goes_to;
use super::sound::heard_in;
use super::strike::resource;
use super::treetops::with_helicopter;
use super::{Coast, LEVEL, Session, coast_height_m, expect};
use crate::play::{BlockSewer, DrainWatch};
use ow_built::{BuiltTile, Manhole, Pipe, RoadKind};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_sound::NoiseKind;

/// A place, in metres east and north of the start.
pub(super) type Spot = (f64, f64);

/// How far from the cover a helicopter stands, in metres.
const HELICOPTER_OFF_M: f64 = 5.5;

/// What the check of the storm drains measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrainReport {
    /// How deep under the street the player walked, in metres.
    pub deep_m: f64,
    /// How far from where they went down they came up, in metres.
    pub walked_m: f64,
    /// What they found on the way, in cents.
    pub found_cents: i64,
    /// How many frames the session took.
    pub frames: u32,
}

/// The covers in the street of the made-up town, each with its place in metres east and north
/// of the start, and the drains between them.
pub(super) type Drained = (Vec<(Manhole, Spot)>, Vec<(usize, usize)>);

pub(super) fn covers(coast: &Coast) -> Result<Drained, String> {
    let start = coast.start;
    let id = TileId::containing(LEVEL, start.latitude_rad, start.longitude_rad);
    let mut tile = BuiltTile::empty(id);
    tile.roads.push(coast.rough_street(id));
    let sent = BuiltTile::decode(&tile.encode()).map_err(|error| error.to_string())?;
    let covers = ow_built::manholes(&sent);
    let links = ow_built::drains_between(&sent, &covers);
    let frame = LocalFrame::at(Geodetic {
        height_m: 0.0,
        ..start
    });
    let placed = covers.into_iter().map(|cover| {
        let (latitude, longitude) = (cover.point.latitude_deg, cover.point.longitude_deg);
        let at = frame.to_local(Geodetic::from_degrees(latitude, longitude, 0.0).to_ecef());
        (cover, (at.x, -at.z))
    });
    Ok((placed.collect(), links))
}

/// The player in the town with an open street, by a cover with a drain to another.
fn on_a_cover(
    physics: Box<dyn PhysicsPort>,
    pipe: Pipe,
    rules: &[(&str, f64)],
) -> Result<(Session, Spot, Spot), String> {
    let mut coast = Coast::with_town()?;
    coast.is_rough = true;
    if pipe == Pipe::Sewer {
        coast.rough_kind = RoadKind::Minor;
    }
    let (covers, links) = covers(&coast)?;
    let (from, to) = (links.iter())
        .filter_map(|(a, b)| Some((covers.get(*a)?.1, covers.get(*b)?.1)))
        .min_by(|a, b| a.0.0.abs().total_cmp(&b.0.0.abs()))
        .ok_or_else(|| format!("no drain between {} covers", covers.len()))?;
    // Near enough to be got into from the cover, which comes first all the same.
    let save = with_helicopter(&coast, (from.0, from.1 + HELICOPTER_OFF_M));
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("conflict.enabled", 0.0),
            ("ecology.plants", 0.0),
            ("drains.finds_share", 1.0),
        ]
        .into_iter()
        .chain(rules.iter().copied())
        {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    goes_to(&mut session, "walking to the cover", from)?;
    session.run("standing on it", 0.5)?;
    Ok((session, from, to))
}

/// Has a player walk through the drains on `physics` and reports how it went, or says what went
/// wrong.
pub fn check_drains(physics: Box<dyn PhysicsPort>) -> Result<DrainReport, String> {
    let (mut session, from, to) = on_a_cover(physics, Pipe::Drain, &[])?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to lift the cover and climb down", || {
        format!("on a cover: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("climbing down", 1.0, |m| {
        m.activity == PlayerActivity::InDrain && m.figure == Some(StandIn::OnLadder)
    })?;
    let down = session.until("coming to the floor", 10.0, |m| {
        m.figure == Some(StandIn::Person)
    })?;
    let street_m = coast_height_m(from.1);
    let deep_m = street_m - down.height_m;
    expect((3.5..10.0).contains(&deep_m), || {
        format!("{deep_m:.2} m under the street: {down:?}")
    })?;
    let watch: DrainWatch = resource(&session);
    expect(watch.below == 1 && watch.pieces > 2, || {
        format!("the drains below: {watch:?}")
    })?;
    // To the next chamber, where something lies.
    session.set(|input| input.sprint = true);
    let there = goes_to(&mut session, "walking through the drain", to)?;
    expect(there.activity == PlayerActivity::InDrain, || {
        format!("not in the drain: {there:?}")
    })?;
    let lies = |session: &Session| -> i64 {
        let watch: DrainWatch = resource(session);
        watch.chambers.iter().map(|(_, cents)| *cents).sum()
    };
    let before = lies(&session);
    let prompt = session.status().prompt;
    expect(prompt == "Press E to pick up the purse", || {
        format!("by a purse: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("picking it up", 0.5)?;
    let found_cents = before - lies(&session);
    expect(found_cents >= 100, || format!("{found_cents} cents found"))?;
    session.run("reading it", 7.0)?;
    // No phone gets through down here.
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    let panel = session.status().panel;
    let says = panel.iter().any(|line| line.contains("no signal"));
    expect(says, || format!("the phone in a drain: {panel:?}"))?;
    session.set(|input| input.phone_presses += 1);
    session.run("putting it away", 0.3)?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to climb up to the street", || {
        format!("by the rungs: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let up = session.until("climbing up", 12.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let off_m = (up.east_m - to.0).hypot(up.north_m - to.1);
    let street_m = coast_height_m(to.1);
    expect(off_m < 0.5 && (up.height_m - street_m).abs() < 0.5, || {
        format!("came up {off_m:.2} m from the cover: {up:?}")
    })?;
    session.run("standing there", 0.5)?;
    let watch: DrainWatch = resource(&session);
    expect(watch.went == (1, 1) && watch.pieces == 0, || {
        format!("after coming up: {watch:?}")
    })?;
    Ok(DrainReport {
        deep_m,
        walked_m: (to.0 - from.0).hypot(to.1 - from.1),
        found_cents,
        frames: session.frames,
    })
}

/// What the check of the sewers measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SewerReport {
    /// How deep under the street the player walked, in metres.
    pub deep_m: f64,
    /// How many rats there were.
    pub rats: usize,
    /// What the city paid for clearing the main, in cents.
    pub paid_cents: i64,
    /// How many frames the session took.
    pub frames: u32,
}

/// How far from the chamber somebody stands who clears the main, in metres: what blocks it lies
/// seven from there.
pub(super) const CLEARS_FROM_M: f64 = 5.2;

/// Has a sewer be blocked on `physics`, so that it runs over in the street, and a player climb
/// down under the next cover, walk to what blocks it and clear it. Reports how it went, or says
/// what went wrong.
pub fn check_sewers(physics: Box<dyn PhysicsPort>) -> Result<SewerReport, String> {
    let rules = [
        ("sewers.foul_share", 0.0),
        ("sewers.rats_share", 1.0),
        ("sewers.finds_share", 0.0),
    ];
    let (mut session, ..) = on_a_cover(physics, Pipe::Sewer, &rules)?;
    let prompt = session.status().prompt;
    expect(
        prompt == "Press E to lift the cover and climb down into the sewer",
        || format!("on a cover: {prompt:?}"),
    )?;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(BlockSewer);
    session.run("the sewer running over", 1.0)?;
    let watch: DrainWatch = resource(&session);
    let (over, down) = (watch.runs_over).ok_or_else(|| format!("nothing blocked: {watch:?}"))?;
    let frame = LocalFrame::at(session.coast.start);
    let spot = |at: Geodetic| -> Spot {
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    let (over, down) = (spot(over), spot(down));
    goes_to(&mut session, "walking to the cover that runs over", over)?;
    session.run("standing on it", 0.3)?;
    let prompt = session.status().prompt;
    expect(prompt.starts_with("Foul water comes up here"), || {
        format!("on the cover that runs over: {prompt:?}")
    })?;
    goes_to(&mut session, "walking to the next one", down)?;
    session.run("standing on it", 0.5)?;
    session.set(|input| input.use_presses += 1);
    let there = session.until("climbing down", 12.0, |m| {
        m.activity == PlayerActivity::InSewer && m.figure == Some(StandIn::Person)
    })?;
    let deep_m = coast_height_m(down.1) - there.height_m;
    expect((6.0..12.0).contains(&deep_m), || {
        format!("{deep_m:.2} m under the street: {there:?}")
    })?;
    let watch: DrainWatch = resource(&session);
    expect(watch.rats > 0, || format!("no rats: {watch:?}"))?;
    let long_m = (over.0 - down.0).hypot(over.1 - down.1);
    let share = CLEARS_FROM_M / long_m;
    let by = (
        down.0 + (over.0 - down.0) * share,
        down.1 + (over.1 - down.1) * share,
    );
    goes_to(&mut session, "walking to what blocks it", by)?;
    // It cannot be walked through.
    let way_rad = (over.0 - down.0).atan2(over.1 - down.1);
    session.set(|input| (input.heading_rad, input.forward) = (way_rad as f32, 1.0));
    let against = session.run("walking against it", 2.0)?;
    let gone_m = (against.east_m - down.0).hypot(against.north_m - down.1);
    expect((5.0..6.5).contains(&gone_m), || {
        format!("{gone_m:.2} m from the rungs: {against:?}")
    })?;
    session.set(|input| input.forward = 0.0);
    let prompt = session.status().prompt;
    expect(
        prompt == "Press E to break up what blocks the sewer",
        || format!("by what blocks it: {prompt:?}"),
    )?;
    let had_cents = session.status().money_cents;
    for _ in 0..4 {
        session.set(|input| input.use_presses += 1);
        session.run("breaking it up", 0.5)?;
    }
    let paid_cents = session.status().money_cents - had_cents;
    let cleared: DrainWatch = resource(&session);
    expect(
        cleared.blocked == (1, 1) && cleared.runs_over.is_none() && paid_cents == 12_000,
        || format!("{paid_cents} cents paid: {cleared:?}"),
    )?;
    session.set(|input| (input.heading_rad, input.forward) = (way_rad as f32, 1.0));
    let past = session.run("walking on", 3.0)?;
    let on_m = (past.east_m - down.0).hypot(past.north_m - down.1);
    expect(on_m > gone_m + 2.0, || {
        format!("still in the way: {past:?}")
    })?;
    heard_in(&session, &[NoiseKind::ClogGives, NoiseKind::MainRuns])?;
    Ok(SewerReport {
        deep_m,
        rats: watch.rats,
        paid_cents,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_clears_a_blocked_sewer() {
        let report = check_sewers(Box::new(NullPhysics::new())).unwrap();
        assert!(report.rats > 0, "{report:?}");
    }

    #[test]
    fn whoever_stays_in_foul_air_comes_to_harm() {
        let rules = [("sewers.foul_share", 1.0), ("sewers.breath_s", 2.0)];
        let physics = Box::new(NullPhysics::new());
        let (mut session, _, to) = on_a_cover(physics, Pipe::Sewer, &rules).unwrap();
        session.set(|input| input.use_presses += 1);
        session.run("climbing down", 8.0).unwrap();
        let health = session.status().health;
        goes_to(&mut session, "walking to the next chamber", to).unwrap();
        session.run("staying there", 4.0).unwrap();
        let status = session.status();
        assert!(status.health < health - 0.1, "{} {health}", status.health);
        assert!(status.prompt.contains("breathe") || !status.prompt.is_empty());
    }

    #[test]
    fn a_player_goes_down_one_cover_and_comes_up_another() {
        let report = check_drains(Box::new(NullPhysics::new())).unwrap();
        assert!(report.walked_m > 20.0, "{report:?}");
    }

    #[test]
    fn nobody_climbs_down_in_a_downpour() {
        let rain = f64::from(ow_weather::WeatherKind::Rain.number());
        let rules = [("drains.flood_mm_h", 0.0), ("weather.fixed", rain)];
        let (mut session, ..) =
            on_a_cover(Box::new(NullPhysics::new()), Pipe::Drain, &rules).unwrap();
        let prompt = session.status().prompt;
        assert_eq!(prompt, "The storm drain is full of rushing water");
        session.set(|input| input.use_presses += 1);
        let still = session.run("waiting", 1.0).unwrap();
        assert_eq!(still.activity, PlayerActivity::OnFoot);
    }
}
