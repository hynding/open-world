//! The headless check of rescues on cliffs and at sea.
//!
//! Somebody is stuck on a cliff. A helicopter comes from its base, lets one of its crew
//! down on a line and brings them to level ground; a player who climbs to them first leads
//! them down instead. Somebody is adrift far out, and a boat brings them to the beach. Then
//! players need help themselves: one on the cliff and one far out who call for a crew on
//! the phone, one near the beach whom a lifeguard swims out to, and one who is badly hurt
//! where no road leads. Last, an ambulance sets out from its station.

use super::medics::{call, count, wait_for_help};
use super::sound::said;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Moment, RINGS, Session, coast_height_m, expect};
use crate::play::{
    FarRescueWatch, GetStuck, HurtWatch, PlayConfig, Refuge, RescueStations, TrafficWatch,
};
use ow_math::{hypot, wrap_angle};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_sound::NoiseKind;

/// The longest a crew may take to bring somebody to safety, in seconds.
const CREW_WITHIN_S: f64 = 200.0;
/// The longest a player may take to get to somebody and to lead them down, in seconds.
const PLAYER_WITHIN_S: f64 = 120.0;
/// How often it is looked how things stand, in seconds.
const LOOKS_EVERY_S: f64 = 0.25;
/// Where the foot of the cliff is, in metres east of the start, how wide it is, in metres,
/// and how much it rises for each: too steep to stand on.
const CLIFF_EAST_M: f64 = 40.0;
const CLIFF_WIDE_M: f64 = 28.0;
const CLIFF_STEEP: f64 = 1.1;
/// Where the crews have their stations, in metres east and north of the start.
const AIR_BASE_AT_M: (f64, f64) = (-200.0, 700.0);
const BOATS_AT_M: (f64, f64) = (500.0, -500.0);
/// Where the hospital and the post of the lifeguard are, in the same way.
const HOSPITAL_AT_M: (f64, f64) = (-60.0, 40.0);
const POST_AT_M: (f64, f64) = (60.0, -45.0);
/// How far south of the start the water begins to be deeper than a person is tall and
/// where it is dry, in metres, and how far out players are who need help.
const DRY_NORTH_M: f64 = -72.0;
const NEAR_BEACH_NORTH_M: f64 = -110.0;
const FAR_OUT_NORTH_M: f64 = -330.0;
/// From how high the player falls who is badly hurt, in metres.
const DROP_FROM_M: f64 = 40.0;
/// Where the station of the ambulances is, in metres east and north of the start, and how
/// far from it one may be when the player hears of it, in metres.
const STATION_AT_M: (f64, f64) = (-60.0, 154.0);
const FROM_STATION_WITHIN_M: f64 = 45.0;
/// Where the boat is, and where a helicopter lands, in the same way, how high over the sea
/// it flies, in metres, and how often a player steers, in seconds.
const BOAT_AT_M: (f64, f64) = (0.0, -78.0);
const LANDS_AT_M: (f64, f64) = (30.0, 20.0);
const HOVERS_AT_M: f64 = 32.0;
const STEERS_EVERY_S: f64 = 0.1;

/// What the check of rescues on cliffs and at sea measured. Times are in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FarRescueReport {
    /// How long the helicopter took to have somebody off the cliff.
    pub helicopter_s: f64,
    /// How long the player took to lead somebody down.
    pub player_s: f64,
    /// How long the boat took to have somebody on the beach.
    pub boat_s: f64,
    /// How long players waited who called from the cliff and from far out, who were near a
    /// lifeguard, and who were badly hurt.
    pub players_s: [f64; 4],
    /// How many frames the sessions took.
    pub frames: u32,
}

fn cliff() -> Result<Coast, String> {
    Coast::shaped(RINGS, |east_m, north_m| {
        coast_height_m(north_m) + (east_m - CLIFF_EAST_M).clamp(0.0, CLIFF_WIDE_M) * CLIFF_STEEP
    })
}

/// Starts on a coast at a place, in metres east and north of the start, with every
/// station there is.
fn begins(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    at: (f64, f64),
    adjust: impl FnOnce(&mut PlayConfig, &Coast),
) -> Result<Session, String> {
    let named = |name: &str, (east_m, north_m): (f64, f64)| Refuge {
        name: name.to_owned(),
        place: coast.place(east_m, north_m),
        heading_rad: 0.0,
    };
    let start = coast.place(at.0, at.1);
    let stations = RescueStations {
        fire: Vec::new(),
        air: vec![named("the made-up airfield", AIR_BASE_AT_M)],
        boats: vec![named("the made-up harbour", BOATS_AT_M)],
    };
    let hospital = named("the made-up hospital", HOSPITAL_AT_M);
    let mut config = PlayConfig::free_play(start, 0.0);
    let _ = config.rules.set("far_rescue.ropes_share", 0.0);
    adjust(&mut config, &coast);
    let (posts, aloft_m, rules) = (config.lifeguard_posts, config.aloft_m, config.rules);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        config.stations = stations;
        config.hospitals = vec![hospital];
        config.lifeguard_posts = posts;
        config.aloft_m = aloft_m;
        config.rules = rules;
        for (rule, value) in [
            ("sea.waves", 0.0),
            ("tide.enabled", 0.0),
            ("far_rescue.cliff_calls_an_hour", 0.0),
            ("far_rescue.adrift_calls_an_hour", 0.0),
            ("rescue.calls_an_hour", 0.0),
            ("time.fixed_hour", 12.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("being there", 20.0, |m| {
        m.activity != PlayerActivity::Waiting
    })?;
    Ok(session)
}

/// Has somebody get stuck, and sees that the player is told.
fn gets_stuck(session: &mut Session, how: GetStuck, told: &str) -> Result<(), String> {
    let none: FarRescueWatch = resource(session);
    expect(none.stuck == 0, || {
        format!("somebody got stuck with no calls to come: {none:?}")
    })?;
    for _ in 0..40 {
        let server = session.simulation.server_mut().ok_or("no server half")?;
        server.world_mut().insert_resource(how);
        session.run("somebody getting stuck", 0.2)?;
        if resource::<FarRescueWatch>(session).someone.is_some() {
            let prompt = session.status().prompt;
            return expect(prompt.contains(told), || {
                format!("of somebody who is stuck the player is told {prompt:?}")
            });
        }
    }
    Err(format!("nobody can be {how:?} on the made-up coast"))
}

/// Waits until a crew has brought somebody to safety, townsperson or player. Returns how
/// long that took, in seconds, what the player was told meanwhile, and where they are then.
fn wait_for_crew(session: &mut Session, kind: u32) -> Result<(f64, String, Moment), String> {
    let (mut waited_s, mut told) = (0.0, String::new());
    loop {
        let at = session.run("waiting for a crew", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        let prompt = session.status().prompt;
        if !told.contains(&prompt) {
            told.push_str(&prompt);
            told.push('\n');
        }
        let watch: FarRescueWatch = resource(session);
        if watch.by_crew + watch.players_fetched > 0 {
            expect(
                watch.last_kind == kind && watch.sent == 1 && watch.by_player == 0,
                || format!("another crew came: {watch:?}, told {told:?}"),
            )?;
            let (winds, whistles) = (
                said(session, NoiseKind::Winch),
                said(session, NoiseKind::Whistle),
            );
            expect(
                (winds > 2) == (kind == 1) && (whistles > 0) == (kind == 3),
                || {
                    format!(
                        "crew {kind} was heard by {winds} turns of a winch, {whistles} whistles"
                    )
                },
            )?;
            return Ok((waited_s, told, at));
        }
        expect(waited_s < CREW_WITHIN_S, || {
            format!("nobody was brought to safety after {waited_s} s: {watch:?}, told {told:?}")
        })?;
    }
}

/// Goes to whoever is stuck until the player can take hold of them, and does.
fn takes_hold(session: &mut Session) -> Result<(), String> {
    let mut here = session.run("looking for them", 0.1)?;
    for _ in 0..(PLAYER_WITHIN_S / LOOKS_EVERY_S) as u32 {
        let watch: FarRescueWatch = resource(session);
        let someone = watch.someone.ok_or("whoever was stuck is gone")?;
        let at = session.frame.to_local(someone.to_ecef());
        if session.status().prompt.contains("take hold") {
            session.set(|input| {
                input.forward = 0.0;
                input.use_presses += 1;
            });
            session.run("taking hold", 0.5)?;
            let held: FarRescueWatch = resource(session);
            return expect(held.is_held, || {
                format!("has no hold of them: {held:?}, {:?}", session.status())
            });
        }
        session.set(|input| {
            input.heading_rad = (at.x - here.east_m).atan2(-at.z - here.north_m) as f32;
            input.forward = 1.0;
        });
        here = session.run("going to them", LOOKS_EVERY_S)?;
    }
    Err(format!(
        "the player did not get to them, at {here:?}: {:?}",
        resource::<FarRescueWatch>(session)
    ))
}

/// Calls for a crew on the phone, and lets the player be carried off.
fn calls_for_crew(
    mut session: Session,
    kind: u32,
    frames: &mut u32,
) -> Result<(f64, String, Moment), String> {
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    let line = choice_for(&session.status(), "Call for a rescue crew")?;
    choose(&mut session, line)?;
    let fetched = wait_for_crew(&mut session, kind)?;
    let after = session.run("being let go", 1.0)?;
    *frames += session.frames;
    expect(after.activity == PlayerActivity::OnFoot, || {
        format!("whoever was fetched is not on their feet: {after:?}")
    })?;
    Ok((fetched.0, fetched.1, after))
}

fn is_told(told: &str, words: &str) -> Result<(), String> {
    expect(told.contains(words), || {
        format!("nobody was told {words:?}, but {told:?}")
    })
}

/// Has people and players fetched from a cliff and from the sea on `physics`, and reports
/// how that went, or says what went wrong.
pub fn check_far_rescue(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<FarRescueReport, String> {
    let mut frames = 0;
    // A helicopter for whoever is stuck on the cliff.
    let mut session = begins(physics(), cliff()?, (20.0, 40.0), |config, _| {
        let _ = config.rules.set("far_rescue.sets_out_after_s", 1.0);
    })?;
    gets_stuck(&mut session, GetStuck::OnACliff, "stuck on the cliff")?;
    let before = count(&session, StandIn::Person);
    let stuck: FarRescueWatch = resource(&session);
    let (helicopter_s, told, _) = wait_for_crew(&mut session, 1)?;
    is_told(&told, "helicopter is on its way from the made-up airfield")?;
    session.run("the helicopter flying off", 1.0)?;
    expect(count(&session, StandIn::Person) == before + 1, || {
        format!("somebody is not back on their feet, {stuck:?}")
    })?;
    session.run("the helicopter flying off", 60.0)?;
    let flying = session.simulation.server().map_or(0, |server| {
        let looks = server.world().iter::<Appearance>();
        looks
            .filter(|(_, look)| matches!(look, Appearance::Hidden))
            .count()
    });
    expect(flying == 0, || format!("{flying} stay hidden"))?;
    frames += session.frames;
    drop(session);

    // A player who gets there first.
    let mut session = begins(physics(), cliff()?, (20.0, 40.0), |config, _| {
        let _ = config.rules.set("far_rescue.sets_out_after_s", 1_000.0);
        let _ = config.rules.set("far_rescue.within_m", 45.0);
    })?;
    gets_stuck(&mut session, GetStuck::OnACliff, "stuck on the cliff")?;
    let before = session.frames;
    takes_hold(&mut session)?;
    session.set(|input| {
        input.heading_rad = -std::f32::consts::FRAC_PI_2;
        input.forward = 1.0;
    });
    while resource::<FarRescueWatch>(&session).by_player == 0 {
        session.run("leading them down", LOOKS_EVERY_S)?;
        let led_s = f64::from(session.frames - before) / super::RATE_HZ;
        expect(led_s < PLAYER_WITHIN_S, || {
            format!(
                "the player did not lead them down: {:?}",
                resource::<FarRescueWatch>(&session)
            )
        })?;
    }
    let player_s = f64::from(session.frames - before) / super::RATE_HZ;
    frames += session.frames;
    drop(session);

    // A boat for whoever is adrift.
    let mut session = begins(physics(), Coast::new()?, (0.0, -45.0), |config, _| {
        let _ = config.rules.set("far_rescue.sets_out_after_s", 1.0);
    })?;
    gets_stuck(&mut session, GetStuck::AtSea, "carried out to sea")?;
    let (boat_s, told, _) = wait_for_crew(&mut session, 2)?;
    is_told(&told, "boat is on its way from the made-up harbour")?;
    frames += session.frames;
    drop(session);

    // Players who call: from the cliff, and from far out.
    let on_cliff_m = CLIFF_EAST_M + CLIFF_WIDE_M * 0.6;
    let session = begins(physics(), cliff()?, (on_cliff_m, 40.0), |_, _| {})?;
    let (cliff_s, told, at) = calls_for_crew(session, 1, &mut frames)?;
    is_told(&told, "\"There you go. Look after yourself.\"")?;
    let is_off = at.east_m < CLIFF_EAST_M || at.east_m > CLIFF_EAST_M + CLIFF_WIDE_M;
    expect(is_off, || {
        format!("they were put down on the cliff: {at:?}")
    })?;
    let session = begins(physics(), Coast::new()?, (0.0, FAR_OUT_NORTH_M), |_, _| {})?;
    let (far_out_s, _, at) = calls_for_crew(session, 2, &mut frames)?;
    expect(at.north_m > NEAR_BEACH_NORTH_M, || {
        format!("the boat left them far out: {at:?}")
    })?;

    // One near the beach, whom a lifeguard gets to.
    let near_beach = (30.0, NEAR_BEACH_NORTH_M);
    let session = begins(physics(), Coast::new()?, near_beach, |config, coast| {
        config.lifeguard_posts = vec![Refuge {
            name: "a made-up tower".to_owned(),
            place: coast.place(POST_AT_M.0, POST_AT_M.1),
            heading_rad: std::f64::consts::PI,
        }];
    })?;
    let (lifeguard_s, _, at) = calls_for_crew(session, 3, &mut frames)?;
    expect(at.north_m > DRY_NORTH_M - 4.0, || {
        format!("the lifeguard left them in the water: {at:?}")
    })?;

    // One who lies badly hurt where no road leads.
    let mut session = begins(physics(), cliff()?, (0.0, 100.0), |config, _| {
        config.aloft_m = Some(DROP_FROM_M);
    })?;
    session.until("being badly hurt", 30.0, |m| {
        m.activity == PlayerActivity::Down && m.health <= 0.0
    })?;
    let (hurt_s, _, _) = wait_for_crew(&mut session, 1)?;
    let at = session.until("being on their feet", 5.0, |m| {
        m.activity == PlayerActivity::OnFoot && m.health > 0.99
    })?;
    let off_m = (at.east_m - HOSPITAL_AT_M.0).hypot(at.north_m - HOSPITAL_AT_M.1);
    let watch: HurtWatch = resource(&session);
    expect(off_m < 8.0 && watch.to_hospital == 1, || {
        format!("{off_m:.0} m from the hospital: {watch:?}")
    })?;
    frames += session.frames;
    Ok(FarRescueReport {
        helicopter_s,
        player_s,
        boat_s,
        players_s: [cliff_s, far_out_s, lifeguard_s, hurt_s],
        frames,
    })
}

/// Has a townsperson and then a player fetched from a cliff by a crew with ropes from its top,
/// on `physics`. Returns how long each took, in seconds, or says what went wrong.
pub fn check_rope_crew(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<[f64; 2], String> {
    let top_east_m = CLIFF_EAST_M + CLIFF_WIDE_M;
    let on_cliff_m = CLIFF_EAST_M + CLIFF_WIDE_M * 0.6;
    let mut session = begins(physics(), cliff()?, (20.0, 40.0), |config, _| {
        let _ = config.rules.set("far_rescue.sets_out_after_s", 1.0);
        let _ = config.rules.set("far_rescue.ropes_share", 1.0);
    })?;
    gets_stuck(&mut session, GetStuck::OnACliff, "stuck on the cliff")?;
    let before = count(&session, StandIn::Person);
    let (person_s, told, _) = wait_for_crew(&mut session, 4)?;
    is_told(&told, "A rope crew is on its way")?;
    // The two of the crew are still there.
    expect(count(&session, StandIn::Person) == before + 3, || {
        format!("{} people after {before}", count(&session, StandIn::Person))
    })?;
    session.run("the crew going home", 60.0)?;
    expect(count(&session, StandIn::Person) <= before + 1, || {
        "the crew does not go home".to_owned()
    })?;
    drop(session);

    let session = begins(physics(), cliff()?, (on_cliff_m, 40.0), |config, _| {
        let _ = config.rules.set("far_rescue.ropes_share", 1.0);
    })?;
    let mut frames = 0;
    let (player_s, _, at) = calls_for_crew(session, 4, &mut frames)?;
    expect(at.east_m > top_east_m - 4.0, || {
        format!("they are not on the top of the cliff, {top_east_m} m east: {at:?}")
    })?;
    Ok([person_s, player_s])
}

/// Steers what the player is aboard to a place, turning by hand and slowing down before it,
/// until `is_there`.
fn steers(
    session: &mut Session,
    what: &str,
    to: impl Fn(&Session) -> Result<(f64, f64), String>,
    most_m_s: f64,
    is_there: impl Fn(&Session, &Moment) -> bool,
) -> Result<(), String> {
    let mut here = session.run(what, 0.1)?;
    for _ in 0..(PLAYER_WITHIN_S / STEERS_EVERY_S) as u32 {
        if is_there(session, &here) {
            session.set(|input| (input.forward, input.right) = (0.0, 0.0));
            return Ok(());
        }
        let (east_m, north_m) = to(session)?;
        let (east, north) = (east_m - here.east_m, north_m - here.north_m);
        let off_rad = wrap_angle(east.atan2(north) - session.facing_rad());
        let wants_m_s = (hypot(east, north) * 0.2).clamp(1.5, most_m_s);
        session.set(|input| {
            input.right = (off_rad * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if off_rad.abs() > 0.6 {
                // With no way on and no power a boat does not come round.
                if here.speed_m_s < 2.0 { 0.35 } else { 0.0 }
            } else {
                ((wants_m_s - here.speed_m_s) * 0.4).clamp(-1.0, 1.0) as f32
            };
        });
        here = session.run(what, STEERS_EVERY_S)?;
    }
    let watch: FarRescueWatch = resource(session);
    Err(format!(
        "{what} did not come to an end, at {here:?}: {:?}, {watch:?}",
        session.status().prompt
    ))
}

/// Where whoever is stuck is, in metres east and north of the start.
fn where_they_are(session: &Session) -> Result<(f64, f64), String> {
    let watch: FarRescueWatch = resource(session);
    let someone = watch.someone.ok_or("whoever was stuck is gone")?;
    let at = session.frame.to_local(someone.to_ecef());
    Ok((at.x, -at.z))
}

/// Has a player take somebody who is adrift aboard a boat, and lift another out of the sea
/// with a helicopter, on `physics`. Returns how many frames that took, or says what went
/// wrong.
pub fn check_rescuers(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    let nobody_sets_out = |config: &mut PlayConfig| {
        let _ = config.rules.set("far_rescue.sets_out_after_s", 1_000.0);
    };
    let by_player = |session: &Session| resource::<FarRescueWatch>(session).by_player;
    // With a boat.
    let mut session = begins(physics(), Coast::new()?, (0.0, 0.0), |config, _| {
        nobody_sets_out(config);
    })?;
    walk_to(
        &mut session,
        "going down to the boat",
        BOAT_AT_M,
        2.5,
        120.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the boat", 3.0, |m| {
        m.activity == PlayerActivity::Boating
    })?;
    gets_stuck(&mut session, GetStuck::AtSea, "carried out to sea")?;
    steers(
        &mut session,
        "sailing to them",
        where_they_are,
        12.0,
        |it, _| it.status().prompt.contains("take them aboard"),
    )?;
    session.set(|input| input.use_presses += 1);
    session.run("taking them aboard", 0.5)?;
    expect(resource::<FarRescueWatch>(&session).is_held, || {
        format!("they are not aboard: {:?}", session.status().prompt)
    })?;
    let beach = |_: &Session| Ok(BOAT_AT_M);
    steers(&mut session, "sailing back", beach, 10.0, |it, _| {
        by_player(it) == 1
    })?;
    let mut frames = session.frames;
    drop(session);

    // With a helicopter and a line.
    let mut session = super::helicopter::aboard(physics(), Coast::new()?, |config| {
        for (rule, value) in [
            ("far_rescue.sets_out_after_s", 1_000.0),
            ("far_rescue.cliff_calls_an_hour", 0.0),
            ("far_rescue.adrift_calls_an_hour", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("climbing", 30.0, |m| m.height_m > HOVERS_AT_M)?;
    session.set(|input| input.jump = false);
    gets_stuck(&mut session, GetStuck::AtSea, "carried out to sea")?;
    steers(
        &mut session,
        "flying to them",
        where_they_are,
        18.0,
        |it, _| it.status().prompt.contains("let a line down"),
    )?;
    session.set(|input| input.use_presses += 1);
    session.run("letting the line down", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("coming up on the line"), || {
        format!("nobody is on the line: {prompt:?}")
    })?;
    session.run("hauling them up", 20.0)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("Set down on level ground"), || {
        format!("they are not aboard the helicopter: {prompt:?}")
    })?;
    let inland = |_: &Session| Ok(LANDS_AT_M);
    steers(&mut session, "flying inland", inland, 18.0, |_, here| {
        here.north_m > 0.0 && here.speed_m_s < 3.0
    })?;
    session.set(|input| input.crouch = true);
    let mut waited_s = 0.0;
    while by_player(&session) == 0 {
        session.run("setting down", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        expect(waited_s < 60.0, || {
            format!("they were not let out: {:?}", session.status())
        })?;
    }
    frames += session.frames;
    Ok(frames)
}

/// Has an ambulance come from its station on `physics`, and returns how many frames that
/// took, or says what went wrong.
pub fn check_stations(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut session = super::medics::town_with(physics, |config, coast| {
        config.stations.fire = vec![Refuge {
            name: "Made-up Station 1".to_owned(),
            place: coast.place(STATION_AT_M.0, STATION_AT_M.1),
            heading_rad: 0.0,
        }];
    })?;
    session.run("the crews standing before their station", 2.0)?;
    let roads: TrafficWatch = resource(&session);
    expect(roads.standing == 2, || {
        format!("{} stand before the station", roads.standing)
    })?;
    call(&mut session)?;
    let mut waited_s = 0.0;
    while !session
        .status()
        .prompt
        .contains("set out from Made-up Station 1")
    {
        session.run("an ambulance setting out", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        expect(waited_s < PLAYER_WITHIN_S, || {
            format!("no ambulance set out: {:?}", session.status().prompt)
        })?;
    }
    let ambulance = resource::<crate::play::MedicsWatch>(&session)
        .ambulance
        .ok_or("there is no ambulance")?;
    let at = session.frame.to_local(ambulance.to_ecef());
    let off_m = (at.x - STATION_AT_M.0).hypot(-at.z - STATION_AT_M.1);
    expect(off_m < FROM_STATION_WITHIN_M, || {
        format!("the ambulance set out {off_m:.0} m from its station")
    })?;
    let roads: TrafficWatch = resource(&session);
    expect(roads.drove_out == 1 && roads.standing == 1, || {
        format!("the ambulance did not drive out from where it stood: {roads:?}")
    })?;
    wait_for_help(&mut session)?;
    Ok(session.frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_crew_with_ropes_brings_people_up_a_cliff() {
        let took_s = check_rope_crew(|| Box::new(NullPhysics::new())).unwrap();
        assert!(
            took_s.iter().all(|s| (15.0..140.0).contains(s)),
            "{took_s:?}"
        );
    }

    #[test]
    fn whoever_is_stuck_is_fetched_on_the_null_engine() {
        let report = check_far_rescue(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
        assert!(report.helicopter_s > 20.0, "{report:?}");
    }

    #[test]
    fn players_bring_others_in_with_a_boat_and_a_helicopter_on_the_null_engine() {
        check_rescuers(|| Box::new(NullPhysics::new())).unwrap();
    }

    #[test]
    fn an_ambulance_sets_out_from_its_station_on_the_null_engine() {
        check_stations(Box::new(NullPhysics::new())).unwrap();
    }
}
