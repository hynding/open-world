//! The headless check for people, shops and what a player carries.

use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session, expect, lock};
use ow_port_physics::PhysicsPort;
use ow_session::SaveGame;
use ow_session::{PlayerActivity, PlayerStatus};
use ow_sound::NoiseKind;

/// What the session in the made-up town measured.
#[derive(Debug, Clone, PartialEq)]
pub struct TownReport {
    /// How many people were on the street when the player arrived.
    pub people_on_the_street: usize,
    /// The name of the person the player talked to.
    pub talked_to: String,
    /// What that person said when asked the way to a shop.
    pub directions: String,
    /// The name of the shop.
    pub shop: String,
    /// How far inside the shop's door the player stood to be served, in metres.
    pub inside_m: f64,
    /// What a bottle of water cost, in cents.
    pub paid_cents: i64,
    /// What bringing a parcel to the shop earned, in cents.
    pub earned_cents: i64,
    /// The money left afterwards, in cents.
    pub money_left_cents: i64,
    /// Stamina before and after drinking the water, each 0 to 1.
    pub stamina: (f64, f64),
    /// How many frames the session took.
    pub frames: u32,
}

/// The number at the start of the panel line that names `thing`.
pub(super) fn choice_for(status: &PlayerStatus, thing: &str) -> Result<u8, String> {
    status
        .panel
        .iter()
        .find(|line| line.contains(thing))
        .and_then(|line| line.split(' ').next())
        .and_then(|number| number.parse().ok())
        .ok_or_else(|| format!("no line for {thing:?} in {:?}", status.panel))
}

/// Chooses a line of the open panel and lets the server act on it.
pub(super) fn choose(session: &mut Session, choice: u8) -> Result<PlayerStatus, String> {
    session.set(|input| {
        input.choice = choice;
        input.choice_presses += 1;
    });
    session.run("choosing from the panel", 0.2)?;
    Ok(session.status())
}

/// Plays a scripted session on `physics` in a made-up town: stop someone
/// on the street, ask the way and take a parcel along, walk in through a shop's door, buy a
/// bottle of water at the counter where the parcel is paid for, drink it, and walk out again. Then two
/// short sessions: one at night, when the shop is closed, and one without
/// the starting gear, where the jetpack does not start.
pub fn check_town(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TownReport, String> {
    use PlayerActivity::OnFoot;
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        // An errand may be to a shop across the street.
        let _ = config.rules.set("work.least_m", 0.0);
        // What a bottle costs on a day without an offer.
        let _ = config.rules.set("economy.offer_share", 0.0);
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town settling", 1.0)?;
    let start = session.status();
    expect(
        start.money_cents == 25_000 && start.panel.is_empty(),
        || format!("the player should start with $250 and nothing open: {start:?}"),
    )?;

    // Someone on the street: walk at whoever is nearest until they are in reach.
    let on_street = |people: Vec<(f64, f64)>| -> Vec<(f64, f64)> {
        people
            .into_iter()
            .filter(|(_, north)| *north < SHOP_NORTH_M - HOUSE_HALF_DEPTH_M - 1.0)
            .collect()
    };
    let people_on_the_street = on_street(session.people()).len();
    expect(people_on_the_street >= 2, || {
        format!("only {people_on_the_street} people are on the street at midday")
    })?;
    session.set(|input| {
        input.forward = 1.0;
        input.sprint = true;
    });
    let mut at = stood;
    let mut met = false;
    for _ in 0..(90.0 * super::RATE_HZ) as u32 {
        let nearest = on_street(session.people())
            .into_iter()
            .map(|(east, north)| (east - at.east_m, north - at.north_m))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        if let Some((east, north)) = nearest {
            session.set(|input| input.heading_rad = east.atan2(north) as f32);
        }
        if let Some(moment) = session.step()? {
            at = moment;
        }
        if session.status().prompt.starts_with("Press E to talk to") {
            met = true;
            break;
        }
    }
    expect(met, || {
        format!("nobody on the street could be caught up with: {at:?}")
    })?;
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
        input.use_presses += 1;
    });
    session.run("stopping someone", 0.3)?;
    let greeted = session.status();
    expect(
        greeted.panel.len() == 9 && !greeted.panel[1].is_empty() && greeted.prompt.is_empty(),
        || format!("the person did not answer: {greeted:?}"),
    )?;
    let talked_to = greeted.panel[0].clone();
    let them_before = on_street(session.people());
    let asked = choose(&mut session, choice_for(&greeted, "nearest shop")?)?;
    let directions = asked.panel.get(1).cloned().unwrap_or_default();
    session.run("listening", 1.0)?;
    let voices = |session: &Session| {
        let noises = &lock(&session.shared).noises;
        let said = [NoiseKind::Says, NoiseKind::Asks];
        noises.iter().filter(|it| said.contains(&it.kind)).count()
    };
    let spoke = voices(&session);
    expect(spoke >= 2, || {
        format!("their greeting and their answer were heard as {spoke} voices")
    })?;
    // Whoever is being talked to stands still for it.
    let them_after = on_street(session.people());
    let stayed = them_before.iter().any(|before| {
        (before.0 - at.east_m).hypot(before.1 - at.north_m) < 4.0
            && them_after
                .iter()
                .any(|after| (before.0 - after.0).hypot(before.1 - after.1) < 0.01)
    });
    expect(stayed, || {
        "the person walked off while being talked to".to_owned()
    })?;
    // They have a parcel to send to the shop.
    let errand = choose(&mut session, choice_for(&asked, "any work")?)?;
    expect(errand.panel[1].contains("take this parcel to"), || {
        format!("there was no work to be had: {errand:?}")
    })?;
    let parted = choose(&mut session, choice_for(&errand, "Goodbye")?)?;
    expect(parted.panel.is_empty(), || {
        format!("saying goodbye did not end the talk: {parted:?}")
    })?;

    // To the front of the shop, then in through the door in its south wall.
    let door_north_m = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
    session.set(|input| {
        input.forward = 1.0;
        input.sprint = true;
    });
    let mut reached = false;
    for _ in 0..(120.0 * super::RATE_HZ) as u32 {
        let (east, north) = (SHOP_EAST_M - at.east_m, door_north_m - 4.0 - at.north_m);
        if east.hypot(north) < 0.4 {
            reached = true;
            break;
        }
        session.set(|input| input.heading_rad = east.atan2(north) as f32);
        if let Some(moment) = session.step()? {
            at = moment;
        }
    }
    expect(reached, || {
        format!("the player did not get to the front of the shop: {at:?}")
    })?;
    // Stop, so a run's momentum does not carry the walker past the door,
    // then walk at the middle of the doorway and on inside.
    session.set(|input| {
        input.forward = 0.0;
        input.sprint = false;
    });
    at = session.run("stopping in front of the shop", 1.0)?;
    session.set(|input| input.forward = 1.0);
    let mut inside = None;
    for _ in 0..(20.0 * super::RATE_HZ) as u32 {
        let (east, north) = (SHOP_EAST_M - at.east_m, door_north_m + 2.0 - at.north_m);
        session.set(|input| input.heading_rad = east.atan2(north) as f32);
        if let Some(moment) = session.step()? {
            at = moment;
        }
        if at.north_m > door_north_m + 1.0 {
            inside = Some(at);
            break;
        }
    }
    let inside = inside
        .ok_or_else(|| format!("the player did not get in through the shop's door: {at:?}"))?;
    session.set(|input| input.forward = 0.0);
    session.run("stopping at the counter", 0.5)?;
    let at_counter = session.status();
    expect(at_counter.prompt.starts_with("Press E to shop at "), || {
        format!("nobody offers to serve at the counter: {at_counter:?}")
    })?;
    let shop = at_counter.prompt["Press E to shop at ".len()..].to_owned();
    expect(directions.contains(&shop), || {
        format!("the directions {directions:?} do not name the shop {shop:?}")
    })?;

    // The errand is in the save, for the parcel to be brought another day.
    let save = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SaveGame>())
        .cloned()
        .ok_or("the session keeps no save")?;
    expect(save.errand.is_some(), || {
        "the save does not hold the errand".to_owned()
    })?;

    // Hand over the parcel by asking to be served, and buy some water.
    session.set(|input| input.use_presses += 1);
    session.run("asking to be served", 0.3)?;
    let shelves = session.status();
    expect(
        shelves
            .panel
            .first()
            .is_some_and(|line| line.starts_with(&shop)),
        || format!("the shop's shelves are not shown: {shelves:?}"),
    )?;
    let earned_cents = shelves.money_cents - at_counter.money_cents;
    expect(
        earned_cents >= 400 && shelves.panel[1].contains("parcel"),
        || format!("bringing a parcel earned {earned_cents} cents: {shelves:?}"),
    )?;
    let bought = choose(&mut session, choice_for(&shelves, "Bottle of water")?)?;
    let paid_cents = shelves.money_cents - bought.money_cents;
    expect((180..=220).contains(&paid_cents), || {
        format!("a bottle of water cost {paid_cents} cents: {bought:?}")
    })?;
    choose(&mut session, 0)?;

    // Tire, then drink it.
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.3)?;
    let bag = session.status();
    let water = choice_for(&bag, "Bottle of water")?;
    let before = f64::from(bag.stamina);
    let drunk = choose(&mut session, water)?;
    let after = f64::from(drunk.stamina);
    expect(
        after > before + 0.05 && choice_for(&drunk, "Bottle of water").is_err(),
        || format!("drinking the water did nothing: {before} to {after}, {drunk:?}"),
    )?;
    session.set(|input| input.bag_presses += 1);
    session.run("closing the bag", 0.3)?;
    expect(session.status().panel.is_empty(), || {
        "the bag did not close".to_owned()
    })?;

    // Open the shelves again and walk out: they close behind the player.
    session.set(|input| input.use_presses += 1);
    session.run("asking to be served again", 0.3)?;
    expect(!session.status().panel.is_empty(), || {
        "the shelves did not open a second time".to_owned()
    })?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = std::f32::consts::PI;
    });
    session.until("walking out of the shop", 20.0, |m| {
        m.north_m < door_north_m - 6.0
    })?;
    let left = session.status();
    expect(
        left.panel.is_empty() && left.money_cents == bought.money_cents,
        || format!("the shelves followed the player out: {left:?}"),
    )?;
    let frames = session.frames;

    // Carried on from that save, the same parcel is still worth its pay.
    let mut later = Session::start(physics(), Coast::with_town()?, |config| {
        config.load = Some(save);
        config.start = Coast::with_town()
            .map(|coast| coast.place(SHOP_EAST_M, door_north_m + 1.0))
            .unwrap_or(config.start);
    })?;
    later.until("standing in the shop another day", 20.0, |m| {
        m.activity == OnFoot
    })?;
    later.run("the town settling", 1.0)?;
    let before_cents = later.status().money_cents;
    later.set(|input| input.use_presses += 1);
    later.run("bringing the parcel", 0.3)?;
    let brought = later.status();
    expect(brought.money_cents - before_cents == earned_cents, || {
        format!("the parcel from the save earned otherwise than {earned_cents} cents: {brought:?}")
    })?;

    // At three in the morning the shop is shut and the street is empty.
    let mut night = Session::start(physics(), Coast::with_town()?, |config| {
        config.set_local_hour(3.0);
        config.start = Coast::with_town()
            .map(|coast| coast.place(SHOP_EAST_M, door_north_m + 1.0))
            .unwrap_or(config.start);
    })?;
    night.until("standing in the shop at night", 20.0, |m| {
        m.activity == OnFoot
    })?;
    night.run("the town settling", 1.0)?;
    let shut = night.status();
    expect(shut.prompt.contains("is closed"), || {
        format!("the shop should be closed at night: {shut:?}")
    })?;
    night.set(|input| input.use_presses += 1);
    night.run("trying the closed shop", 0.3)?;
    expect(night.status().panel.is_empty(), || {
        "a closed shop served someone".to_owned()
    })?;
    let out_at_night = night.people().len();
    expect(out_at_night <= 2, || {
        format!("{out_at_night} people are out at three in the morning")
    })?;

    // Without the starting gear the jetpack does not start.
    let mut bare = Session::start(physics(), Coast::with_town()?, |config| {
        config.rules = ow_rules::RuleSet::parse("economy.starter_gear 0").unwrap_or_default();
    })?;
    bare.until("standing with no gear", 20.0, |m| m.activity == OnFoot)?;
    bare.set(|input| input.gear_presses += 1);
    let grounded = bare.run("pressing the gear control with no gear", 1.0)?;
    expect(grounded.activity == OnFoot, || {
        format!("a jetpack nobody carries started: {grounded:?}")
    })?;

    Ok(TownReport {
        people_on_the_street,
        talked_to,
        directions,
        shop,
        inside_m: inside.north_m - door_north_m,
        paid_cents,
        earned_cents,
        money_left_cents: left.money_cents,
        stamina: (before, after),
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_start_within_a_house_is_moved_outside_its_walls() {
        let (east_m, north_m) = (super::super::HOUSE_EAST_M, super::super::HOUSE_NORTH_M);
        let coast = Coast::with_town().unwrap();
        let mut session = Session::start(Box::new(NullPhysics::new()), coast, |config| {
            config.start = Coast::with_town()
                .unwrap()
                .place(east_m + 1.0, north_m + 1.0);
        })
        .unwrap();
        let stood = session
            .until("standing", 20.0, |m| m.activity == PlayerActivity::OnFoot)
            .unwrap();
        let (east, north) = (
            (stood.east_m - east_m).abs(),
            (stood.north_m - north_m).abs(),
        );
        assert!(
            east > super::super::HOUSE_HALF_WIDTH_M || north > HOUSE_HALF_DEPTH_M,
            "{stood:?}"
        );
        assert!(east < 12.0 && north < 12.0, "{stood:?}");
    }

    #[test]
    fn a_player_asks_the_way_and_buys_water_on_the_null_adapter() {
        let report = check_town(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(
            report.money_left_cents,
            25_000 + report.earned_cents - report.paid_cents
        );
        assert!(report.inside_m > 1.0, "{report:?}");
    }
}
