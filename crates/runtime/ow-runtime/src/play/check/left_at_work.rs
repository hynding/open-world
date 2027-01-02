//! The headless check of players who leave in the middle of work that others can go on with.
//!
//! Ada works a crane that stands on the map and takes pipes from there with it, and leaves with
//! them on the hook. She is back beside the crane and not inside it, whether the server went on
//! meanwhile or another one was started with the world it had kept, and there the crane and the
//! pipes stand where the map has them. Then she takes a box that is for a shop and leaves with
//! it: the box is with the others again, and she can take one when she is back.

use super::sharing::{ADA, Two};
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, expect};
use crate::play::{DeliveryWatch, Lasting, MachineWatch, PlayConfig};
use ow_built::OutdoorKind;
use ow_economy::ShopKind;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};
use ow_weather::WeatherKind;

/// The number Ada says hello with, by which she is known when she is back.
const ADAS: u64 = 31;
/// Where the crane and the pipes stand, in metres east and north of the start.
const CRANE_AT_M: (f64, f64) = (20.0, 20.0);
const PIPES_AT_M: (f64, f64) = (23.6, 21.0);
/// How near the middle of a crane is inside of it, in metres.
const INSIDE_WITHIN_M: f64 = 0.6;
/// The hour goods come at, and where Ada and Bo look on from, in metres east of the door and
/// north of the front.
const MORNING_H: f64 = 9.0;
const LOOKS_FROM_M: (f64, f64) = (-9.0, -3.5);

/// What the check of leaving in the middle of work measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeftAtWorkReport {
    /// How far from the middle of the crane Ada was back, in metres: on the same server and on
    /// the next.
    pub back_m: [f64; 2],
    /// Whether pipes were on the hook. Not with an adapter in which nothing can be lifted.
    pub lifted: bool,
    /// How many boxes stood before the shop once she had left with one.
    pub boxes: u32,
}

fn away_m(two: &Two, seat: usize, from: (f64, f64)) -> f64 {
    let at = two.at(seat);
    (at.0 - from.0).hypot(at.1 - from.1)
}

/// Seats Ada again, after Bo, and gives her seat.
fn comes_back(two: &mut Two) -> Result<usize, String> {
    two.table.sit_as("Ada", ADAS);
    let seat = two.table.seats.len() - 1;
    two.doing("Ada coming back", seat, 30.0, PlayerActivity::OnFoot)?;
    two.run(1.0);
    Ok(seat)
}

fn for_cranes(config: &mut PlayConfig) {
    config.lasting = Lasting::ForAll;
    for (rule, value) in [("traffic.density", 0.0), ("machine.workers", 0.0)] {
        let _ = config.rules.set(rule, value);
    }
}

/// Ada leaves with pipes on the hook of a crane. Returns how far from it she is back, and
/// whether she had lifted them.
fn crane(physics: &impl Fn() -> Box<dyn PhysicsPort>) -> Result<([f64; 2], bool), String> {
    const OFFER: &str = "Press E to work the crane";
    let lifts = physics().capabilities().collisions;
    let mut coast = Coast::new()?;
    coast.outdoors = vec![
        (OutdoorKind::QuayCrane, CRANE_AT_M),
        (OutdoorKind::PipeStack, PIPES_AT_M),
    ];
    let mut two = Two::strangers(&coast, physics(), for_cranes)?;
    two.walk(ADA, (CRANE_AT_M.0 - 1.2, CRANE_AT_M.1 - 1.8), 0.8)?;
    two.until(OFFER, ADA, 12.0, |told| told.prompt == OFFER)?;
    two.press(ADA);
    two.doing("working the crane", ADA, 3.0, PlayerActivity::Operating)?;
    if lifts {
        two.set(ADA, |input| input.right = 0.5);
        let hooks = |two: &mut Two| {
            two.until("the pipes being below", ADA, 25.0, |told| {
                told.prompt == "Press G to hook up what is below"
            })
        };
        hooks(&mut two)?;
        two.set(ADA, |input| {
            input.right = 0.0;
            input.grapple_presses += 1;
        });
        two.run(1.5);
        let world = two.table.server.world();
        let watch = world.resource::<MachineWatch>();
        expect(watch.is_some_and(|watch| !watch.loads.is_empty()), || {
            format!("nothing is hooked up: {watch:?}")
        })?;
    }
    let kept = two.table.server.world().resource::<SaveGame>().cloned();
    let kept = kept.ok_or("the server keeps no world")?;

    two.table.leave(ADA);
    two.run(2.0);
    let seat = comes_back(&mut two)?;
    let same_m = away_m(&two, seat, CRANE_AT_M);
    drop(two);

    let kept = SaveGame::decode(&kept.encode()).map_err(|error| error.to_string())?;
    let destroyed = (kept.damage.tiles())
        .flat_map(|(_, damage)| damage.iter())
        .count();
    expect(destroyed == 0, || {
        format!("{destroyed} things that were only taken are kept as broken")
    })?;
    let mut two = Two::strangers(&coast, physics(), |config| {
        for_cranes(config);
        config.load = Some(kept);
    })?;
    two.run(1.0);
    let next_m = away_m(&two, ADA, CRANE_AT_M);
    two.until(OFFER, ADA, 12.0, |told| told.prompt == OFFER)
        .map_err(|error| format!("the crane is gone with the server: {error}"))?;
    let back_m = [same_m, next_m];
    expect(
        (back_m.iter()).all(|far_m| (INSIDE_WITHIN_M..4.0).contains(far_m)),
        || format!("Ada is back inside the crane or far from it: {back_m:?}"),
    )?;
    Ok((back_m, lifts))
}

/// Ada leaves with a box for a shop. Returns how many stand there then.
fn goods(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut coast = Coast::with_town()?;
    coast.shop_kind = ShopKind::Grocery;
    let front_m = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
    let looks_from = (SHOP_EAST_M + LOOKS_FROM_M.0, front_m + LOOKS_FROM_M.1);
    let mut two = Two::strangers(&coast, physics, |config| {
        config.start = coast.place(looks_from.0, looks_from.1);
        let rules = [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("street.buskers", 0.0),
            ("street.markets", 0.0),
            ("tenancy.enabled", 0.0),
            ("handling.enabled", 0.0),
            ("dog.present", 0.0),
            ("quarrel.enabled", 0.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("time.fixed_hour", MORNING_H),
            ("delivery.share", 1.0),
            ("delivery.from_hour", MORNING_H - 0.5),
            ("delivery.until_hour", MORNING_H),
        ];
        for (rule, value) in rules {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let watch = |two: &Two| -> DeliveryWatch {
        let world = two.table.server.world();
        world
            .resource::<DeliveryWatch>()
            .cloned()
            .unwrap_or_default()
    };
    let boxes = |two: &Two| watch(two).boxes.first().map_or(0, |it| it.1);
    for _ in 0..40 {
        two.run(1.0);
        if boxes(&two) > 0 {
            break;
        }
    }
    let came = watch(&two);
    let (pile, _) = *came.boxes.first().ok_or("no goods come")?;
    let pile = two.table.frame.to_local(pile.to_ecef());
    let pile = (pile.x, -pile.z);
    two.walk(ADA, pile, 1.3)?;
    let take = |told: &ow_session::PlayerStatus| told.prompt.contains("take a box in to");
    two.until("a box being offered", ADA, 12.0, take)?;
    let before = watch(&two);
    two.press(ADA);
    two.until("being told where to", ADA, 6.0, |told| {
        told.prompt.contains("Box for")
    })?;
    two.table.leave(ADA);
    two.run(2.0);
    let after = watch(&two);
    // The driver may have taken some in meanwhile.
    let taken_in = after.brought - before.brought;
    let (had, has) = (
        before.boxes.first().map_or(0, |it| it.1),
        after.boxes.first().map_or(0, |it| it.1),
    );
    expect(has + taken_in >= had, || {
        format!("the box Ada left with is gone: {before:?}, {after:?}")
    })?;
    let seat = comes_back(&mut two)?;
    two.walk(seat, pile, 1.3)?;
    two.until("a box being offered again", seat, 12.0, take)?;
    Ok(has)
}

/// Plays two players on the adapters `physics` makes, one of whom leaves in the middle of
/// work, and reports how it went, or says what went wrong.
pub fn check_left_at_work(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<LeftAtWorkReport, String> {
    let (back_m, lifted) = crane(&physics)?;
    let boxes = goods(physics())?;
    Ok(LeftAtWorkReport {
        back_m,
        lifted,
        boxes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_leaves_in_the_middle_of_work_can_go_on_with_it() {
        let report = check_left_at_work(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.boxes > 0, "{report:?}");
    }
}
