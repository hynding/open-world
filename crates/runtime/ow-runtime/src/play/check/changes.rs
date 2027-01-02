//! The headless check of the school run and of people who move house.
//!
//! On a weekday in term cars stop before a school in the morning, people wait at its gate, and
//! there are more cars than on a Saturday, when nothing of it is to be seen. On a Saturday
//! two people carry boxes between a truck at the kerb and a house, and on a Sunday nobody does.

use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::GroupWatch;
use crate::play::server::TrafficWatch;
use ow_destruction::Material;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sky::WorldTime;
use ow_sound::NoiseKind;
use ow_weather::WeatherKind;

/// The longest until a car stands before the school, and until boxes are carried, in seconds.
const STOPS_WITHIN_S: u32 = 120;
const CARRIES_WITHIN_S: u32 = 120;
/// How many boxes are to be carried.
const BOXES: u32 = 3;
/// What is heard when one is put down.
const BOX_ON_THE_GROUND: NoiseKind = NoiseKind::Struck(Material::Wood, Material::Concrete);
/// How long nothing happens for on the days it is not for, in seconds.
const QUIET_S: f64 = 30.0;
/// In UTC, when it is eight and ten in the morning at the coast by the sun.
const SCHOOL_H: u32 = 16;
const MOVING_H: u32 = 18;
/// A Friday, a Saturday and a Sunday of September 2024.
const FRIDAY: u32 = 20;
const SATURDAY: u32 = 21;
const SUNDAY: u32 = 22;

/// What the check of the school run and of moving house measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChangeReport {
    /// The most cars that stood before the school at once.
    pub stood: usize,
    /// The most cars that were out on the school's street, on a Friday and on a Saturday.
    pub cars: (usize, usize),
    /// How many people waited at the gate.
    pub waited: usize,
    /// What came of those who moved house.
    pub moving: GroupWatch,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn begin(
    physics: Box<dyn PhysicsPort>,
    is_school: bool,
    (day, hour): (u32, u32),
    rules: &[(&str, f64)],
) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.homes = true;
    coast.school = is_school;
    let mut session = Session::start(physics, coast, |config| {
        config.start_time = WorldTime::from_utc(2024, 9, day, hour, 0, 0.0);
        let quiet = [
            ("street.buskers", 0.0),
            ("street.mail", 0.0),
            ("street.yard_sales", 0.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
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

/// Watches a school's street for a while on `day`. Returns the most cars that stood before the
/// school and that were out, how many people waited, and how many frames it took.
fn before_the_school(
    physics: Box<dyn PhysicsPort>,
    day: u32,
    for_s: u32,
) -> Result<(usize, usize, usize, u32), String> {
    let rules = [("traffic.parked_share", 0.0), ("school.stops_share", 1.0)];
    let mut session = begin(physics, true, (day, SCHOOL_H), &rules)?;
    let (mut stood, mut cars, mut waited) = (0, 0, 0);
    for _ in 0..for_s {
        session.run("the street before the school", 1.0)?;
        let traffic: TrafficWatch = resource(&session);
        let groups: GroupWatch = resource(&session);
        stood = stood.max(traffic.at_schools);
        cars = cars.max(traffic.cars);
        waited = waited.max(groups.at_gates);
        if stood > 0 && waited > 0 {
            break;
        }
    }
    if stood > 0 {
        session.run("somebody let out", 0.2)?;
        let doors = super::sound::said(&session, NoiseKind::Door);
        expect(doors > 0, || {
            "no door is heard of a car before the school".to_owned()
        })?;
    }
    Ok((stood, cars, waited, session.frames))
}

/// Watches the school run and somebody moving house with the adapter `physics` makes, and
/// reports what there was to be seen, or says what went wrong.
pub fn check_changes(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ChangeReport, String> {
    let (stood, busy, waited, school_frames) =
        before_the_school(physics(), FRIDAY, STOPS_WITHIN_S)?;
    expect(stood > 0 && waited > 1, || {
        format!("no school run: {stood} cars stood, {waited} people waited, {busy} cars out")
    })?;
    let (never, still, nobody, quiet_frames) =
        before_the_school(physics(), SATURDAY, QUIET_S as u32)?;
    expect(never == 0 && nobody == 0 && still < busy, || {
        format!(
            "school on a Saturday: {never} cars stood, {nobody} waited, {still} out, not {busy}"
        )
    })?;

    let everywhere = [("traffic.density", 0.0), ("life.moves_everywhere", 1.0)];
    let mut session = begin(physics(), false, (SATURDAY, MOVING_H), &everywhere)?;
    let mut moving = GroupWatch::default();
    for _ in 0..CARRIES_WITHIN_S {
        session.run("somebody moving house", 1.0)?;
        moving = resource(&session);
        if moving.boxes >= BOXES {
            break;
        }
    }
    expect(
        moving.boxes >= BOXES && moving.movers >= 2 && moving.trucks > 0,
        || format!("nobody moves house: {moving:?}"),
    )?;
    let put_down = super::sound::said(&session, BOX_ON_THE_GROUND);
    expect(put_down > 0, || "no box is heard put down".to_owned())?;
    let mut frames = school_frames + quiet_frames + session.frames;
    drop(session);

    let mut session = begin(physics(), false, (SUNDAY, MOVING_H), &everywhere)?;
    session.run("a street on a Sunday", QUIET_S)?;
    let quiet: GroupWatch = resource(&session);
    expect(quiet.movers == 0 && quiet.trucks == 0, || {
        format!("somebody moves house on a Sunday: {quiet:?}")
    })?;
    frames += session.frames;
    Ok(ChangeReport {
        stood,
        cars: (busy, still),
        waited,
        moving,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn cars_stop_before_a_school_and_people_move_house_on_the_null_engine() {
        let report = check_changes(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.cars.0 > report.cars.1, "{report:?}");
    }
}
