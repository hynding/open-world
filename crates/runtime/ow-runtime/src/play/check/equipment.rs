//! The headless check of tools, throwing and firing, nets and holds.
//!
//! A player who carries one of everything mends and paints a car by
//! hand, puts a thing down and picks it up again, lights a torch, puts on a helmet, and
//! throws a ball that must come down where a ball would. Then they go after
//! people on the street: a slingshot must smart, paint must mark, a net must
//! hold someone and fall off them, and someone taken hold of must go where
//! the player goes until they are thrown down. In a second session they sell
//! back at a counter what they bought there. In a third throwing is switched
//! off, and nothing leaves the hand.

use super::strike::{nearest, resource};
use super::town::{choice_for, choose};
use super::{Coast, HOUSE_HALF_DEPTH_M, Moment, SHOP_EAST_M, SHOP_NORTH_M, Session, expect};
use crate::play::{ConflictWatch, EquipmentWatch, LawWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, PlayerStatus, SaveGame};

/// What the player carries, and how many of each.
const CARRIED: [(&str, u32); 12] = [
    ("tennis-ball", 3),
    ("torch", 1),
    ("cycle-helmet", 1),
    ("repair-kit", 1),
    ("car-paint-blue", 1),
    ("slingshot", 1),
    ("rubber-balls", 60),
    ("paint-marker", 1),
    ("paint-balls", 60),
    ("net-launcher", 1),
    ("folded-net", 6),
    ("bat", 1),
];
/// The share of its strength the car starts with.
const CAR_HEALTH: f32 = 0.4;
/// How far up the ball is thrown, in radians.
const THROWN_UP_RAD: f32 = 0.5;
/// How long the player may go after people with one thing, in seconds.
const CHASE_SECONDS: f64 = 90.0;
/// How near the player must be to someone to fire at them, in metres.
const FIRE_FROM_M: f64 = 5.0;
/// How long to wait between presses of the strike control, in seconds.
const PRESS_EVERY_S: f64 = 0.4;
/// The longest a net may hold anyone, in seconds.
const NET_HOLDS_AT_MOST_S: f64 = 16.0;
/// How near someone the player takes hold of them, in metres.
const GRIP_FROM_M: f64 = 1.0;
/// How many people are taken hold of at most until one stays held.
const GRIPS_AT_MOST: usize = 4;
/// How far the player takes someone they have hold of, in metres.
const TAKES_THEM_M: f64 = 2.0;

/// What the check of equipment measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EquipmentReport {
    /// How far a tennis ball thrown by hand came to rest, in metres.
    pub threw_m: f64,
    /// How many people a slingshot smarted.
    pub hits: u32,
    /// How many shots that took.
    pub shots: u32,
    /// How many people were painted.
    pub painted: u32,
    /// How many marks paint left on the ground.
    pub marks: usize,
    /// How long a net held someone, in seconds.
    pub net_held_s: f64,
    /// How far someone taken hold of was taken, in metres.
    pub taken_m: f64,
    /// What a shop paid for what it had just sold, as a share of its price.
    pub bought_back: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Opens the bag, chooses the line that names `thing` on whichever page it
/// is, and closes the bag again. With `down` it is put down rather than used.
pub(super) fn from_bag(
    session: &mut Session,
    thing: &str,
    down: bool,
) -> Result<PlayerStatus, String> {
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.2)?;
    if down {
        choose(session, 9)?;
    }
    let mut line = choice_for(&session.status(), thing);
    for _ in 0..4 {
        if line.is_ok() {
            break;
        }
        line = choice_for(&choose(session, 8)?, thing);
    }
    let told = choose(session, line?)?;
    session.set(|input| input.bag_presses += 1);
    session.run("closing the bag", 0.2)?;
    expect(session.status().panel.is_empty(), || {
        format!("the bag did not close: {:?}", session.status().panel)
    })?;
    Ok(told)
}

/// Goes after whoever is nearest and presses the strike control at them,
/// until `done` or for as long as the check allows.
fn fire_until(
    session: &mut Session,
    done: impl Fn(&EquipmentWatch) -> bool,
) -> Result<bool, String> {
    let every = (PRESS_EVERY_S * super::RATE_HZ) as u32;
    let mut reached = false;
    for frame in 0..(CHASE_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if done(&resource(session)) {
            reached = true;
            break;
        }
        let standing = resource::<ConflictWatch>(session).standing;
        let Some((east, north)) = nearest(session, &moment, &standing) else {
            continue;
        };
        let left = east.hypot(north);
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.pitch_rad = 0.0;
            input.forward = if left > FIRE_FROM_M * 0.5 { 1.0 } else { 0.0 };
            input.sprint = left > FIRE_FROM_M;
            input.strike_presses += u32::from(left < FIRE_FROM_M && frame % every == 0);
        });
    }
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    Ok(reached)
}

/// Goes after whoever is nearest with a guard up at the last, and takes hold
/// of them.
pub(super) fn grip_someone(session: &mut Session) -> Result<bool, String> {
    let before = resource::<EquipmentWatch>(session).taken_hold;
    for frame in 0..(CHASE_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if resource::<EquipmentWatch>(session).taken_hold > before {
            return Ok(true);
        }
        let standing = resource::<ConflictWatch>(session).standing;
        let Some((east, north)) = nearest(session, &moment, &standing) else {
            continue;
        };
        let left = east.hypot(north);
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = if left > GRIP_FROM_M * 0.8 { 1.0 } else { 0.05 };
            input.sprint = left > GRIP_FROM_M * 1.5;
            input.guard = left < GRIP_FROM_M * 1.2;
            input.push_presses += u32::from(left < GRIP_FROM_M && frame % 6 == 0);
        });
    }
    Ok(false)
}

/// How far whoever is nearest the player is, in metres.
fn beside_m(session: &Session, at: &Moment) -> f64 {
    session
        .people()
        .into_iter()
        .map(|(east, north)| (east - at.east_m).hypot(north - at.north_m))
        .fold(f64::INFINITY, f64::min)
}

/// A session to begin from that carries one of everything, with a damaged
/// car, and the frames making it took.
pub(super) fn packed(physics: Box<dyn PhysicsPort>) -> Result<(SaveGame, u32), String> {
    let mut before = Session::start(physics, Coast::with_town()?, |_| {})?;
    before.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    before.run("the game being kept", 3.0)?;
    let mut save = before
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SaveGame>())
        .cloned()
        .ok_or("the session keeps no save")?;
    save.belongings = CARRIED
        .iter()
        .map(|(item, count)| ((*item).to_owned(), *count))
        .collect();
    save.in_use = vec!["bat".to_owned()];
    if let Some(car) = &mut save.car {
        car.health = CAR_HEALTH;
    }
    Ok((save, before.frames))
}

/// Uses one of everything on `physics` and reports what came of it, or says
/// what went wrong.
///
/// `physics` is asked for an adapter four times: for a session that is saved
/// with one of everything, for the one that uses it, for a shop, and for one
/// with throwing switched off.
pub fn check_equipment(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<EquipmentReport, String> {
    use PlayerActivity::OnFoot;
    let (save, mut frames) = packed(physics())?;
    let kept = save.clone();
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        config.load = Some(save);
        // Nobody comes to stop the player half way, and nobody strikes back.
        let _ = config.rules.set("law.enabled", 0.0);
        let _ = config.rules.set("strike.stands_ground_above", 2.0);
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town waking", 3.0)?;
    let seen: EquipmentWatch = resource(&session);
    expect(seen.shown == 1, || {
        format!("the bat that was in hand when the game was saved is not now: {seen:?}")
    })?;

    // Put the balls down, and pick them up again.
    from_bag(&mut session, "Tennis ball", true)?;
    let offered = session.status().prompt;
    expect(offered.contains("pick up"), || {
        format!("what was put down is not offered back: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("picking it up", 0.3)?;
    let seen: EquipmentWatch = resource(&session);
    expect(seen.picked_up == 1 && seen.lying.is_empty(), || {
        format!("what was put down was not picked up: {seen:?}")
    })?;

    // A helmet on and a torch in the hand: both are drawn.
    from_bag(&mut session, "helmet", false)?;
    from_bag(&mut session, "Torch", false)?;
    let seen: EquipmentWatch = resource(&session);
    expect(seen.shown == 2, || {
        format!("a torch and a helmet should be drawn: {seen:?}")
    })?;

    // Throw a ball up the street and see where it comes to rest.
    from_bag(&mut session, "Tennis ball", false)?;
    session.set(|input| {
        input.heading_rad = std::f32::consts::FRAC_PI_2;
        input.pitch_rad = THROWN_UP_RAD;
        input.strike_presses += 1;
    });
    session.run("the ball flying", 9.0)?;
    let seen: EquipmentWatch = resource(&session);
    let threw_m = seen.lying.first().map_or(0.0, |place| {
        let at = session.frame.to_local(place.to_ecef());
        (at.x - stood.east_m).hypot(-at.z - stood.north_m)
    });
    expect(seen.thrown == 1 && (12.0..60.0).contains(&threw_m), || {
        format!("a thrown ball came to rest {threw_m:.1} m away: {seen:?}")
    })?;

    // The car stands ahead, damaged: mend it by hand.
    session.set(|input| {
        input.heading_rad = 3.5_f32.atan2(7.0);
        input.forward = 1.0;
    });
    let car = session.until("walking to the car", 10.0, |m| {
        (m.east_m - 3.5).hypot(m.north_m - 7.0) < 3.0
    })?;
    session.set(|input| input.forward = 0.0);
    let told = from_bag(&mut session, "Repair kit", false)?;
    let seen: EquipmentWatch = resource(&session);
    expect(seen.mended == 1, || {
        format!("a car at {car:?} was not mended: {:?}", told.panel)
    })?;

    // And paint it. It stays that colour, and the kind it was made as.
    let told = from_bag(&mut session, "Car paint, blue", false)?;
    let seen: EquipmentWatch = resource(&session);
    session.run("the game being kept", 2.0)?;
    let look = resource::<SaveGame>(&session).car.and_then(|car| car.look);
    expect(
        seen.cars_painted == 1
            && look.is_some_and(|look| {
                look.now_rgb[2] > look.now_rgb[0] && look.made_rgb[0] > look.made_rgb[2]
            }),
        || format!("the car was not painted: {look:?}, {:?}", told.panel),
    )?;

    // A slingshot smarts.
    from_bag(&mut session, "Slingshot", false)?;
    let hit = fire_until(&mut session, |seen| seen.hits >= 1)?;
    let seen: EquipmentWatch = resource(&session);
    let shots = seen.fired;
    expect(hit, || format!("no shot of {shots} hit anyone: {seen:?}"))?;

    // Paint marks people, and the ground.
    from_bag(&mut session, "Paint marker", false)?;
    let painted = fire_until(&mut session, |seen| seen.painted >= 1)?;
    expect(painted, || "nobody could be painted".to_owned())?;
    session.run("the marker being ready again", 0.5)?;
    session.set(|input| {
        // Away from whoever was painted, who may stand right there.
        input.heading_rad += std::f32::consts::PI;
        input.pitch_rad = -0.8;
        input.strike_presses += 1;
    });
    session.run("paint on the ground", 0.6)?;
    let marks = resource::<EquipmentWatch>(&session).marks;
    expect(marks >= 1, || "paint left no mark on the ground".to_owned())?;

    // A net holds someone, and falls off them when they are free.
    from_bag(&mut session, "Net launcher", false)?;
    let netted = fire_until(&mut session, |seen| seen.netted >= 1)?;
    expect(netted, || {
        format!(
            "no net caught anyone: {:?}",
            resource::<EquipmentWatch>(&session)
        )
    })?;
    let lying = resource::<EquipmentWatch>(&session).lying.len();
    let caught_at = session.frames;
    let mut net_held_s = f64::INFINITY;
    for _ in 0..(NET_HOLDS_AT_MOST_S * super::RATE_HZ) as u32 {
        session.step()?;
        if resource::<EquipmentWatch>(&session).lying.len() > lying {
            net_held_s = f64::from(session.frames - caught_at) / super::RATE_HZ;
            break;
        }
    }
    expect((2.0..NET_HOLDS_AT_MOST_S).contains(&net_held_s), || {
        format!("a net held someone for {net_held_s:.1} s")
    })?;

    // Take hold of someone, take them along, and throw them down.
    // The bold are soon free, so more than one may have to be tried.
    let (mut apart_m, mut taken_m) = (f64::INFINITY, 0.0);
    for _ in 0..GRIPS_AT_MOST {
        let gripped = grip_someone(&mut session)?;
        expect(gripped, || "nobody could be taken hold of".to_owned())?;
        session.set(|input| {
            input.guard = true;
            input.forward = 1.0;
            input.sprint = false;
            input.heading_rad += std::f32::consts::PI;
        });
        let from = session.run("turning round", 0.3)?;
        let along = session.until("taking them along", 6.0, |m| {
            m.distance_m(&from) > TAKES_THEM_M
        })?;
        apart_m = beside_m(&session, &along);
        taken_m = along.distance_m(&from);
        if apart_m < 1.0 {
            break;
        }
        session.set(|input| {
            input.guard = false;
            input.forward = 0.0;
        });
        session.run("letting go", 0.5)?;
    }
    expect(apart_m < 1.0, || {
        format!("whoever was held is {apart_m:.1} m away after being taken along")
    })?;
    let pushes = resource::<LawWatch>(&session).pushes;
    session.set(|input| {
        input.forward = 0.0;
        input.push_presses += 1;
    });
    session.run("throwing them down", 1.0)?;
    session.set(|input| input.guard = false);
    let thrown_down = resource::<LawWatch>(&session).pushes - pushes;
    let down = resource::<ConflictWatch>(&session).down;
    expect(thrown_down == 1 && down >= 1, || {
        format!(
            "whoever was held was not thrown down: {thrown_down} pushed over, {down} down, {}",
            session.status().prompt
        )
    })?;
    let seen: EquipmentWatch = resource(&session);
    frames += session.frames;
    drop(session);

    // Buy at a counter and sell it back.
    let door_north_m = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
    let mut shop = Session::start(physics(), Coast::with_town()?, |config| {
        config.start = Coast::with_town()
            .map(|coast| coast.place(SHOP_EAST_M, door_north_m + 1.0))
            .unwrap_or(config.start);
    })?;
    shop.until("standing in the shop", 20.0, |m| m.activity == OnFoot)?;
    shop.run("the town settling", 1.0)?;
    shop.set(|input| input.use_presses += 1);
    shop.run("asking to be served", 0.3)?;
    let before = shop.status();
    let bought = choose(&mut shop, choice_for(&before, "Bottle of water")?)?;
    let offers = choose(&mut shop, 9)?;
    let sold = choose(&mut shop, choice_for(&offers, "Bottle of water:")?)?;
    let paid = before.money_cents - bought.money_cents;
    let back = sold.money_cents - bought.money_cents;
    expect(back > 0 && back < paid, || {
        format!("water bought for {paid} cents sold back for {back}: {sold:?}")
    })?;
    frames += shop.frames;
    drop(shop);

    // Switched off, nothing leaves the hand.
    let mut off = Session::start(physics(), Coast::with_town()?, |config| {
        config.load = Some(SaveGame {
            in_use: vec!["tennis-ball".to_owned()],
            ..kept
        });
        let _ = config.rules.set("shot.enabled", 0.0);
    })?;
    off.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    off.set(|input| input.strike_presses += 1);
    off.run("trying to throw", 1.0)?;
    let idle: EquipmentWatch = resource(&off);
    expect(
        idle.shown == 1 && idle.thrown == 0 && idle.flying == 0,
        || format!("with throwing off a ball still flew: {idle:?}"),
    )?;
    frames += off.frames;

    Ok(EquipmentReport {
        threw_m,
        hits: seen.hits,
        shots,
        painted: seen.painted,
        marks,
        net_held_s,
        taken_m,
        bought_back: back as f64 / paid.max(1) as f64,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    /// The wheel lets a player take up what they carry and put it away, in any order.
    #[test]
    fn what_is_carried_is_taken_up_from_the_wheel() {
        let mut session = Session::start(
            Box::new(NullPhysics::new()),
            Coast::with_town().unwrap(),
            |config| {
                config.load = Some(SaveGame {
                    latitude_rad: config.start.latitude_rad,
                    longitude_rad: config.start.longitude_rad,
                    health: 1.0,
                    state: config.state.clone(),
                    belongings: ["tennis-ball", "camera", "water", "axe"]
                        .map(|item| (item.to_owned(), 1))
                        .to_vec(),
                    ..SaveGame::default()
                });
            },
        )
        .unwrap();
        session
            .until("standing on the ground", 20.0, |m| {
                m.activity == PlayerActivity::OnFoot
            })
            .unwrap();
        let in_hand = |session: &Session| resource::<SaveGame>(session).in_use;
        let turn = |session: &mut Session| {
            session.set(|input| input.wheel_presses += 1);
            session.run("turning the wheel", 0.2).unwrap();
            session.status().panel
        };
        let wheel = turn(&mut session);
        assert!(
            wheel[0] == crate::play::WHEEL_HEADING && wheel.len() >= 5,
            "{wheel:?}"
        );
        assert!(
            wheel.iter().all(|line| !line.contains("water")),
            "{wheel:?}"
        );
        choose(&mut session, 1).unwrap();
        session.run("taking it up", 1.1).unwrap();
        let first = in_hand(&session);
        assert_eq!(first.len(), 1, "{first:?}");
        assert!(session.status().panel.is_empty());
        turn(&mut session);
        choose(&mut session, 2).unwrap();
        session.run("taking up another", 1.1).unwrap();
        let second = in_hand(&session);
        assert!(second.len() == 1 && second != first, "{second:?}");
        turn(&mut session);
        choose(&mut session, 9).unwrap();
        session.run("putting it away", 1.1).unwrap();
        assert!(in_hand(&session).is_empty());
        // The same press closes it again.
        turn(&mut session);
        assert!(turn(&mut session).is_empty());
    }

    #[test]
    fn tools_shots_nets_and_holds_do_what_they_should() {
        let report = check_equipment(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.shots < 40, "{report:?}");
        assert!(report.hits >= 1 && report.painted >= 1, "{report:?}");
        assert!(report.bought_back < 0.7, "{report:?}");
    }
}
