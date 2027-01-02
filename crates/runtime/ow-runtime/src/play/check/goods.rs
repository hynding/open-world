//! The headless check of what stands on the shelves of shops and in halls.
//!
//! A player walks into a shop, takes something off a shelf and pays for it at the counter; takes
//! another thing and is gone with it, which the keeper minds; and strikes out at a shelf, so
//! that things fall off it. In an office they knock the furniture over. With the rules off
//! nothing can be taken. Out of doors they ring a bell and knock a garden chair over, which is
//! down in the world that the server keeps.

use super::halls::{at_the_desk, spot};
use super::sharing::{ADA, Two};
use super::sound::{heard_in, one_heard_in, were_heard};
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session, expect};
use crate::play::{
    DamageWatch, EquipmentWatch, GoodsWatch, Lasting, LawWatch, PlayConfig, UseWatch,
};
use ow_built::{Hall, OutdoorKind, Use};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;
use ow_session::SaveGame;
use ow_sound::NoiseKind;

/// How near a shelf and a counter a player goes, in metres, and for how long they try, in
/// seconds.
const SHELF_WITHIN_M: f64 = 1.05;
const COUNTER_WITHIN_M: f64 = 1.6;
const TRIES_S: f64 = 6.0;
/// How many goods of a shop they try to get at before they give up.
const TRIES: usize = 24;
/// How high the eyes of somebody are who looks at a shelf, in metres.
const LOOKS_FROM_M: f64 = 1.25;
/// How far before the door they go who make off with something, in metres.
const AWAY_M: f64 = 9.0;
/// How many times two seconds the staff get to tidy up: something may be long in the air.
const MOST_WAITS: u32 = 10;
/// How many things in an office they try to use.
const MOST_TRIED: usize = 10;
/// Where a bell and a garden chair stand out of doors, in metres east and north of the start.
const BELL_AT_M: (f64, f64) = (12.0, 12.0);
const CHAIR_AT_M: (f64, f64) = (18.0, 12.0);
/// How soon a server keeps its world at the latest, in seconds.
const KEPT_WITHIN_S: f64 = 60.0;
/// How often somebody strikes out at a shelf, and at furniture at most.
const BLOWS: u32 = 3;
const MOST_BLOWS: u32 = 16;

/// What the check of goods measured.
#[derive(Debug, Clone, PartialEq)]
pub struct GoodsReport {
    /// What came of the goods of the shop.
    pub shop: GoodsWatch,
    /// What was paid for one of them, in cents.
    pub paid_cents: i64,
    /// What was used in the office.
    pub used: UseWatch,
    /// What was knocked over in the office.
    pub hall: GoodsWatch,
    /// How many blows by hand a garden chair stood.
    pub blows: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session with a player before the door of a shop at noon, with a rule besides.
fn before_a_shop(
    physics: Box<dyn PhysicsPort>,
    rule: (&'static str, f64),
) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        for (name, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("handling.enabled", 0.0),
            ("tenancy.enabled", 0.0),
            ("delivery.enabled", 0.0),
            ("quarrel.enabled", 0.0),
            ("dog.present", 0.0),
            ("time.fixed_hour", 12.0),
            rule,
        ] {
            let _ = config.rules.set(name, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (east_m, front_m) = door();
    let before = (east_m, front_m - 3.0);
    walk_to(&mut session, "walking to the shop", before, 0.4, 60.0)?;
    session.run("looking in", 2.0)?;
    Ok(session)
}

/// Where the door of the shop is, in metres east and north of the start.
fn door() -> (f64, f64) {
    (SHOP_EAST_M, SHOP_NORTH_M - HOUSE_HALF_DEPTH_M)
}

/// Turns a player to a place, up or down as well.
fn look_at(session: &mut Session, what: &str, at: Geodetic) -> Result<(), String> {
    let here = session.run(what, 0.1)?;
    let to = session.frame.to_local(at.to_ecef());
    let way = (to.x - here.east_m, -to.z - here.north_m);
    let up_m = at.height_m - (here.height_m + LOOKS_FROM_M);
    session.set(|input| {
        input.heading_rad = way.0.atan2(way.1) as f32;
        input.pitch_rad = up_m.atan2(way.0.hypot(way.1)) as f32;
    });
    session.run(what, 0.2)?;
    Ok(())
}

/// Goes up to something on a shelf that can be taken, and looks at it.
fn up_to_a_shelf(session: &mut Session) -> Result<Geodetic, String> {
    let watch: GoodsWatch = resource(session);
    let inside = (door().0, door().1 + 1.5);
    let mut all: Vec<(f64, Geodetic)> = (watch.near.iter())
        .map(|at| {
            let (east, north) = spot(session, *at);
            ((east - inside.0).hypot(north - inside.1), *at)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let count = all.len();
    let mut last = String::new();
    for (_, at) in all.into_iter().step_by(3).take(TRIES) {
        let to = spot(session, at);
        if walk_to(session, "walking to a shelf", to, SHELF_WITHIN_M, TRIES_S).is_err() {
            session.set(|input| {
                input.forward = 0.0;
                input.sprint = false;
            });
        }
        look_at(session, "looking at a shelf", at)?;
        last = session.status().prompt;
        if last.starts_with("Press E to take: ") {
            return Ok(at);
        }
    }
    Err(format!(
        "none of {count} things can be taken; the last time {last:?} was offered"
    ))
}

/// How long a player is told something, after which they are offered things again, in seconds.
const TOLD_FOR_S: f64 = 5.2;

/// Takes something off a shelf. Returns what is known of the goods then.
fn take(session: &mut Session) -> Result<GoodsWatch, String> {
    let before = resource::<GoodsWatch>(session).taken;
    session.set(|input| input.use_presses += 1);
    session.run("taking something", 0.5)?;
    let watch: GoodsWatch = resource(session);
    expect(watch.taken == before + 1, || {
        format!("nothing was taken: {:?}", session.status())
    })?;
    Ok(watch)
}

/// Takes something, pays for it, makes off with another, and strikes out at a shelf. Returns
/// what came of it, what was paid in cents, and how many frames it took.
fn shops(physics: Box<dyn PhysicsPort>) -> Result<(GoodsWatch, i64, u32), String> {
    let mut session = before_a_shop(physics, ("goods.tidied_after_s", 5.0))?;
    let inside = (door().0, door().1 + 1.5);
    walk_to(&mut session, "going in", inside, 0.5, 20.0)?;
    let seen: GoodsWatch = resource(&session);
    let &(_, counter) = (seen.shops.first()).ok_or("no shop has goods")?;
    expect(!seen.near.is_empty(), || {
        "nothing stands on the shelves".to_owned()
    })?;

    up_to_a_shelf(&mut session)?;
    let had_cents = session.status().money_cents;
    take(&mut session)?;
    expect(session.status().money_cents == had_cents, || {
        "something was paid for before the counter".to_owned()
    })?;
    expect(resource::<EquipmentWatch>(&session).shown == 1, || {
        "what was taken is not seen in the hand".to_owned()
    })?;
    let to = spot(&session, counter);
    walk_to(
        &mut session,
        "walking to the counter",
        to,
        COUNTER_WITHIN_M,
        20.0,
    )?;
    look_at(&mut session, "standing at the counter", counter)?;
    session.run("reading what it costs", TOLD_FOR_S)?;
    let offered = session.status().prompt;
    expect(offered.starts_with("Press E to pay $"), || {
        format!("nothing can be paid for: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("paying", 0.5)?;
    let paid_cents = had_cents - session.status().money_cents;
    let watch: GoodsWatch = resource(&session);
    expect(paid_cents > 0 && watch.paid == 1, || {
        format!("nothing was paid: {paid_cents} cents, {watch:?}")
    })?;
    session.run("being thanked", TOLD_FOR_S)?;
    let offered = session.status().prompt;
    expect(!offered.contains("pay $"), || {
        format!("it is to be paid for twice: {offered:?}")
    })?;

    let shelf = up_to_a_shelf(&mut session)?;
    let fallen = resource::<GoodsWatch>(&session).fallen;
    let before: EquipmentWatch = resource(&session);
    for _ in 0..BLOWS {
        look_at(&mut session, "facing a shelf", shelf)?;
        session.set(|input| input.strike_presses += 1);
        session.run("striking out at it", 1.0)?;
    }
    let struck: GoodsWatch = resource(&session);
    expect(struck.fallen > fallen, || {
        format!("nothing falls off a shelf that is struck: {struck:?}")
    })?;
    // What did not break is put back, or it is the player's to pay for.
    // The first blow throws what they bought, which is theirs and stays where it lies.
    let (mut lying, mut own) = (Vec::new(), 0);
    for _ in 0..MOST_WAITS {
        session.run("waiting for it to be tidied", 2.0)?;
        let things: EquipmentWatch = resource(&session);
        (lying, own) = (things.lying, (things.thrown - before.thrown) as usize);
        lying.retain(|at| !before.lying.contains(at));
        if lying.len() <= own {
            break;
        }
    }
    let tidied: GoodsWatch = resource(&session);
    expect(
        tidied.broken + tidied.put_back > 0 && lying.len() <= own,
        || {
            let (broken, back) = (tidied.broken, tidied.put_back);
            format!("nobody tidies up: {broken} broken, {back} back, {own} thrown, {lying:?} lie")
        },
    )?;

    up_to_a_shelf(&mut session)?;
    take(&mut session)?;
    walk_to(&mut session, "going to the door", inside, 0.5, 20.0)?;
    let away = (door().0, door().1 - AWAY_M);
    walk_to(&mut session, "making off", away, 0.6, 20.0)?;
    let told = session.status().prompt;
    session.run("being off with it", 8.0)?;
    let watch: GoodsWatch = resource(&session);
    let law: LawWatch = resource(&session);
    expect(watch.stolen >= 1 && law.warnings + law.searches > 0, || {
        format!("nobody minds a thief: told {told:?}, {watch:?}, {law:?}")
    })?;
    // By what it is made of, each thing is heard as it is taken.
    let taken = [NoiseKind::GlassUp, NoiseKind::PacketUp, NoiseKind::BoxUp];
    one_heard_in(&session, &taken)?;
    heard_in(&session, &[NoiseKind::TillRings, NoiseKind::HeyThere])?;
    Ok((watch, paid_cents, session.frames))
}

/// Uses something that stands about in an office. Returns what came of it.
fn uses_something(session: &mut Session) -> Result<UseWatch, String> {
    let watch: UseWatch = resource(session);
    let here = session.run("looking about", 0.1)?;
    let mut all: Vec<(f64, Geodetic, Use)> = (watch.near.iter())
        .filter(|(at, _)| (at.height_m - here.height_m).abs() < 0.8)
        .map(|(at, of)| {
            let (east, north) = spot(session, *at);
            ((east - here.east_m).hypot(north - here.north_m), *at, *of)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut last = Vec::new();
    for (_, at, of) in all.iter().take(MOST_TRIED) {
        let to = spot(session, *at);
        if walk_to(session, "walking up to it", to, SHELF_WITHIN_M, TRIES_S).is_err() {
            session.set(|input| input.forward = 0.0);
        }
        look_at(session, "facing it", *at)?;
        session.run("standing before it", 0.5)?;
        let told = session.status().prompt;
        // Somebody who is talked to goes before a thing, and a seat if one stands by it.
        if !told.contains("talk to") && !told.contains("sit down") {
            session.set(|input| input.use_presses += 1);
        }
        let now = session.run("using it", 1.0)?;
        let away = (now.east_m - to.0).hypot(now.north_m - to.1);
        last.push(format!("{of:?} {away:.1} m off: {told:?}"));
        let after: UseWatch = resource(session);
        if after.used > 0 {
            return Ok(after);
        }
    }
    Err(format!(
        "nothing of {} things can be used: {last:?}",
        watch.near.len()
    ))
}

/// Knocks the furniture of an office about until something goes over. Returns what came of it,
/// and how many frames it took.
fn wrecks_a_hall(physics: Box<dyn PhysicsPort>) -> Result<(GoodsWatch, UseWatch, u32), String> {
    let mut session = at_the_desk(physics, Hall::Office)?;
    session.run("looking about", 1.0)?;
    let before: GoodsWatch = resource(&session);
    expect(!before.furniture.is_empty(), || {
        "there is no furniture to knock over".to_owned()
    })?;
    let used = uses_something(&mut session)?;
    let here = session.run("looking about", 0.1)?;
    let feet = here.height_m;
    let mut all: Vec<(f64, Geodetic)> = (before.furniture.iter())
        .filter(|at| (at.height_m - feet).abs() < 0.8)
        .map(|at| {
            let (east, north) = spot(&session, *at);
            ((east - here.east_m).hypot(north - here.north_m), *at)
        })
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, at) in all.into_iter().take(4) {
        let to = spot(&session, at);
        if walk_to(
            &mut session,
            "walking up to it",
            to,
            SHELF_WITHIN_M,
            TRIES_S,
        )
        .is_err()
        {
            session.set(|input| input.forward = 0.0);
        }
        for _ in 0..MOST_BLOWS / 4 {
            look_at(&mut session, "facing it", at)?;
            session.set(|input| input.strike_presses += 1);
            session.run("knocking it about", 1.0)?;
            if resource::<GoodsWatch>(&session).toppled > 0 {
                let after: GoodsWatch = resource(&session);
                expect(after.furniture.len() < before.furniture.len(), || {
                    format!("what was knocked over still stands: {after:?}")
                })?;
                heard_in(&session, &[NoiseKind::GoesOver])?;
                return Ok((after, used, session.frames));
            }
        }
    }
    let after: GoodsWatch = resource(&session);
    Err(format!("nothing goes over in an office: {after:?}"))
}

/// Two players before things that stand out of doors: one rings a bell there and strikes a garden
/// chair until it goes over, and it is down in the world that the server keeps, and in the next
/// one that is made from that. Returns how many blows it took.
fn out_of_doors(physics: &impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    const OFFER: &str = "Press E to ring the bell";
    let mut coast = Coast::new()?;
    coast.outdoors = vec![
        (OutdoorKind::HarborBell, BELL_AT_M),
        (OutdoorKind::LawnChair, CHAIR_AT_M),
    ];
    let quiet = |config: &mut PlayConfig| {
        config.lasting = Lasting::ForAll;
        let _ = config.rules.set("traffic.density", 0.0);
    };
    let watch = |two: &Two| {
        let world = two.table.server.world();
        world.resource::<DamageWatch>().cloned().unwrap_or_default()
    };
    let down = |two: &Two| -> Result<(SaveGame, usize), String> {
        let kept = two.table.server.world().resource::<SaveGame>().cloned();
        let kept = kept.ok_or("the server keeps no world")?;
        let kept = SaveGame::decode(&kept.encode()).map_err(|error| error.to_string())?;
        let all = kept.damage.tiles().flat_map(|(_, damage)| damage.iter());
        let count = all.filter(|(_, it)| it.is_destroyed()).count();
        Ok((kept, count))
    };
    let mut two = Two::strangers(&coast, physics(), quiet)?;
    two.walk(ADA, (BELL_AT_M.0, BELL_AT_M.1 - 2.5), 0.4)?;
    two.walk(ADA, BELL_AT_M, 1.1)?;
    two.until(OFFER, ADA, 6.0, |told| told.prompt == OFFER)?;
    two.press(ADA);
    two.run(1.0);
    let world = two.table.server.world();
    let used = world.resource::<UseWatch>().cloned().unwrap_or_default();
    expect(used.last == Some(Use::Ring), || {
        format!("the bell is not rung: {used:?}")
    })?;
    were_heard(world, &[NoiseKind::RopeBell])?;

    two.walk(ADA, CHAIR_AT_M, 1.0)?;
    let mut blows = 0;
    while watch(&two).felled_by_hand == 0 && blows < MOST_BLOWS {
        two.set(ADA, |input| input.strike_presses += 1);
        two.run(1.0);
        blows += 1;
    }
    let (kept, count) = down(&two)?;
    expect(watch(&two).felled_by_hand == 1 && count == 1, || {
        format!("a garden chair stands after {blows} blows, {count} things are down")
    })?;
    let mut two = Two::strangers(&coast, physics(), |config| {
        quiet(config);
        config.load = Some(kept);
    })?;
    (two.table).until("the world being kept", KEPT_WITHIN_S, |table| {
        table.server.world().resource::<SaveGame>().is_some()
    })?;
    let (_, count) = down(&two)?;
    expect(count == 1, || {
        format!("{count} things are down in the world that was kept")
    })?;
    Ok(blows)
}

/// Has a player take, pay for, break and steal the goods of a shop, and knock over what stands
/// in an office, with the adapter `physics` makes, and reports what came of it, or says what
/// went wrong.
pub fn check_goods(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<GoodsReport, String> {
    let (shop, paid_cents, shop_frames) = shops(physics())?;
    let (hall, used, hall_frames) = wrecks_a_hall(physics())?;
    let session = before_a_shop(physics(), ("goods.enabled", 0.0))?;
    let none: GoodsWatch = resource(&session);
    expect(none.near.is_empty(), || {
        format!("goods can be taken though the rules rule it out: {none:?}")
    })?;
    let blows = out_of_doors(&physics)?;
    Ok(GoodsReport {
        blows,
        shop,
        paid_cents,
        used,
        hall,
        frames: shop_frames + hall_frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goods_are_taken_paid_for_stolen_and_broken() {
        let report = check_goods(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(
            report.paid_cents > 0 && report.hall.toppled > 0,
            "{report:?}"
        );
    }
}
