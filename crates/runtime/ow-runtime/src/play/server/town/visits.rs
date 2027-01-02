//! People from the street who go into a shop: up to its door, in through it, to the counter
//! or along the shelves, and out again, most of them with something in their hand. Somebody
//! timid who runs from trouble goes in as well, and stays until it is over.

use super::buskers::{Music, is_in_building, is_on_road, number_of};
use super::doings::{HIDES, SHOPS};
use super::streets::StreetMap;
use super::treats::Bought;
use super::{KEEPER_DEPTHS_M, Person, ShopUnit, Town, apart, offset};
use crate::play::GroundTiles;
use ow_agents::{Composure, meal_appeal};
use ow_economy::ShopKind;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot};

/// How far before a shop's door people turn to go in, and how far inside it they are when
/// they are through, in metres.
const BEFORE_DOOR_M: f64 = 1.3;
const THROUGH_DOOR_M: f64 = 0.6;
/// Where people stand in a shop: how far to the side of its door and how far in, in metres.
/// Between them there is room for a player at the counter.
const STANDS_AT_M: [(f64, f64); 2] = [(1.35, 1.35), (-1.35, 1.35)];
/// How far apart the places are at which the way to a shop is looked at, in metres.
const LOOK_STEP_M: f64 = 1.0;
/// How far from the door they last came out of people are before they go in anywhere again,
/// in metres.
const BEEN_WITHIN_M: f64 = 40.0;
/// How long somebody who hides stays after they have come in, in seconds at least.
const HIDES_S: f64 = 15.0;
/// How far above or below the street a shop's floor may be, in metres.
const FLOOR_WITHIN_M: f64 = 1.5;

/// How far somebody has got with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// On the way to stand before the door.
    ToDoor,
    /// Going in through it.
    In,
    /// Inside, on the way to where they stand.
    ToPlace,
    /// Standing there.
    There,
    /// On the way back to the door.
    Back,
    /// Going out through it.
    Out,
}

/// Somebody's visit to a shop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Visit {
    /// The number of the shop.
    shop: u64,
    /// Which of the places in it is theirs.
    place: usize,
    before: Geodetic,
    through: Geodetic,
    stands: Geodetic,
    /// Which way they look there, as a compass direction in radians.
    faces_rad: f64,
    step: Step,
    /// How much longer they stay once they are there, in seconds.
    left_s: f64,
    /// What they carry away, if they buy.
    buys: Option<Bought>,
    /// Whether they came to hide.
    pub(super) hides: bool,
}

impl Visit {
    /// What they do about the shop, and why, for whoever looks at them closely.
    pub(super) fn told(&self) -> (String, String) {
        let doing = match self.step {
            Step::ToDoor => "walks over to a shop",
            Step::In => "goes into a shop",
            Step::ToPlace | Step::There => "is in a shop",
            Step::Back | Step::Out => "comes out of a shop",
        };
        let why = if self.hides {
            "they ran in there to hide"
        } else if self.buys.is_some() {
            "they buy something"
        } else {
            "they look round"
        };
        (doing.to_owned(), why.to_owned())
    }

    /// Whether they are inside, or in the door.
    pub(super) fn is_inside(&self) -> bool {
        !matches!(self.step, Step::ToDoor)
    }

    /// Whether they are where they stand.
    pub(super) fn is_there(&self) -> bool {
        self.step == Step::There
    }

    /// Before the door, where whoever is with them waits.
    pub(super) fn before(&self) -> Geodetic {
        self.before
    }
}

/// What people carry away from a kind of shop, if anything.
fn bought_at(kind: ShopKind) -> Option<Bought> {
    match kind {
        ShopKind::Cafe => Some(Bought::Cup),
        // What is drunk in a bar stays there.
        ShopKind::Bar => None,
        _ => Some(Bought::Bag),
    }
}

/// The ways in and the place of a number in a shop, if it has a room with one.
fn way_in(unit: &ShopUnit, place: usize) -> Option<(Geodetic, Geodetic, Geodetic)> {
    let frame = LocalFrame::at(unit.door);
    let counter = frame.to_local(unit.counter.to_ecef());
    let deep_m = hypot(counter.x, counter.z);
    // A shop too shallow for a counter has its keeper in the doorway.
    if deep_m < KEEPER_DEPTHS_M[1] - 0.1 {
        return None;
    }
    let inward = (counter.x / deep_m, -counter.z / deep_m);
    let at = |aside_m: f64, in_m: f64| {
        let east = inward.0 * in_m + inward.1 * aside_m;
        let north = inward.1 * in_m - inward.0 * aside_m;
        offset(&frame, east, north, unit.door.height_m)
    };
    let (aside_m, in_m) = STANDS_AT_M.get(place).copied()?;
    Some((
        at(0.0, -BEFORE_DOOR_M),
        at(0.0, THROUGH_DOOR_M),
        at(aside_m, in_m),
    ))
}

/// Whether there is room in a shop for a counter and somebody before it.
pub(super) fn has_counter(unit: &ShopUnit) -> bool {
    way_in(unit, 0).is_some()
}

/// Whether the way between two places near each other crosses no road for cars and no
/// building.
pub(super) fn is_clear_way(
    stretches: &StreetMap,
    ground: &GroundTiles,
    from: Geodetic,
    to: Geodetic,
) -> bool {
    let steps = (apart(from, to).0 / LOOK_STEP_M).ceil().max(1.0);
    let (a, b) = (from.to_ecef(), to.to_ecef());
    (1..=steps as usize).all(|step| {
        let at = Geodetic::from_ecef(a.lerp(b, step as f64 / steps));
        !is_on_road(stretches, at) && !is_in_building(ground, at)
    })
}

impl Person {
    /// Their visit to a shop, if they are on one.
    pub(super) fn visit(&self) -> Option<&Visit> {
        match &self.music {
            Some(Music::Visits(visit)) => Some(visit),
            _ => None,
        }
    }

    /// Whether they are inside a shop.
    pub(super) fn is_in_shop(&self) -> bool {
        self.visit().is_some_and(Visit::is_inside)
    }

    /// Goes on with their visit for `dt` seconds. Returns whether it is over.
    pub(super) fn goes_shopping(
        &mut self,
        dt: f64,
        pace: f64,
        bought_lasts_s: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) -> bool {
        let Some(Music::Visits(mut visit)) = self.music else {
            return true;
        };
        let to = match visit.step {
            Step::ToDoor | Step::Out => visit.before,
            Step::In | Step::Back => visit.through,
            Step::ToPlace | Step::There => visit.stands,
        };
        let is_there = self.go_toward(to, dt * pace, ground, world);
        self.stands_on_floor(&visit, world);
        if visit.step == Step::There {
            if self.heading_rad != visit.faces_rad {
                self.heading_rad = visit.faces_rad;
                self.show(world);
            }
            // Nobody goes out again into what they hide from.
            if self.composure == Composure::Calm {
                visit.left_s -= dt;
            }
            if visit.left_s <= 0.0 {
                visit.step = Step::Back;
                if let Some(bought) = visit.buys {
                    self.takes(bought, bought_lasts_s, world);
                }
            }
        } else if is_there {
            visit.step = match visit.step {
                Step::ToDoor => Step::In,
                Step::In => Step::ToPlace,
                Step::ToPlace | Step::There => Step::There,
                Step::Back => Step::Out,
                Step::Out => return true,
            };
        }
        self.music = Some(Music::Visits(visit));
        false
    }

    /// Puts their feet on the floor of the shop, or on the step to its door.
    fn stands_on_floor(&mut self, visit: &Visit, world: &mut World) {
        let floor_m = visit.through.height_m;
        let share = match visit.step {
            Step::ToDoor => return,
            Step::In | Step::Out => {
                let left_m = apart(self.place, visit.through).0;
                1.0 - (left_m / (BEFORE_DOOR_M + THROUGH_DOOR_M)).clamp(0.0, 1.0)
            }
            Step::ToPlace | Step::There | Step::Back => 1.0,
        };
        self.place.height_m += (floor_m - self.place.height_m) * share;
        self.show(world);
    }
}

impl Town {
    /// Has the customer of a number come in to a shop, to stand there until they are served.
    /// Returns whether there was room for them.
    pub(super) fn customer_comes(
        &mut self,
        shop: usize,
        id: u64,
        ground: &GroundTiles,
        world: &mut World,
    ) -> bool {
        let Some(unit) = self.shops.get(shop) else {
            return false;
        };
        let number = number_of(unit);
        let mut visits = self.people.iter().filter_map(Person::visit);
        let taken: Vec<usize> = visits
            .by_ref()
            .filter(|visit| visit.shop == number)
            .map(|visit| visit.place)
            .collect();
        let spot = (0..STANDS_AT_M.len())
            .filter(|place| !taken.contains(place))
            .find_map(|place| {
                let ways = way_in(unit, place)?;
                is_in_building(ground, ways.2).then_some((place, ways))
            });
        let Some((place, (before, through, stands))) = spot else {
            return false;
        };
        let look = |from: Geodetic, to: Geodetic| {
            let local = LocalFrame::at(from).to_local(to.to_ecef());
            local.x.atan2(-local.z)
        };
        let faces_rad = look(stands, unit.counter);
        let door = unit.door;
        let mut person = self.someone_at(id, before, look(before, through), world);
        person.stand_on(ground);
        person.show(world);
        person.been_to = Some(door);
        person.music = Some(Music::Visits(Visit {
            shop: number,
            place,
            before,
            through,
            stands,
            faces_rad,
            step: Step::In,
            left_s: f64::INFINITY,
            buys: None,
            hides: false,
        }));
        self.people.push(person);
        self.customers.push(id);
        true
    }

    /// Whether a customer stands before the counter by now. `None` when they are not in the
    /// shop any more.
    pub(super) fn customer_is_there(&self, id: u64) -> Option<bool> {
        let person = self.people.iter().find(|person| person.id == id)?;
        person.visit().map(Visit::is_there)
    }

    /// Has a customer go, with what they have bought, if they have.
    pub(super) fn customer_goes(&mut self, id: u64, with: Option<Bought>) {
        let person = self.people.iter_mut().find(|person| person.id == id);
        if let Some(Music::Visits(visit)) = person.and_then(|person| person.music.as_mut()) {
            visit.buys = with;
            visit.left_s = 0.0;
        }
    }

    /// Has some of those who walk by a shop that is open at an `hour` of the day go in, and
    /// some of those who run from trouble.
    pub(super) fn look_for_shoppers(&mut self, hour: f64, ground: &GroundTiles) {
        let rules = self.daily;
        let most = rules.shoppers_most.max(0.0) as usize;
        if rules.shopping < 0.5 || most == 0 {
            return;
        }
        let mut open: Vec<(usize, u64, DVec3)> = Vec::new();
        for (index, unit) in self.shops.iter().enumerate() {
            if unit.is_indoors()
                && unit.is_set_up()
                && unit.shop.is_open(hour, &self.economy)
                && unit.shop.kind != ShopKind::Fuel
            {
                open.push((index, number_of(unit), unit.door.to_ecef()));
            }
        }
        let mut taken: Vec<(u64, usize)> = self
            .people
            .iter()
            .filter_map(Person::visit)
            .map(|visit| (visit.shop, visit.place))
            .collect();
        let reach_m = rules.shopper_within_m.max(rules.hides_within_m);
        let thief = self.thief_on_the_run();
        for person in &mut self.people {
            let here = person.place;
            if person
                .been_to
                .is_some_and(|door| apart(here, door).0 > BEEN_WITHIN_M)
            {
                person.been_to = None;
            }
            let hides = person.composure.is_fleeing()
                && Some(person.id) != thief
                && person.hired.is_none()
                && person.crossing.is_none()
                && matches!(person.music, None | Some(Music::Leaves))
                && person.identity.traits.boldness < rules.hides_below;
            let is_bound = (person.ways.bound.as_ref()).is_some_and(|bound| bound.number.is_some());
            let browses = person.is_free() && (is_bound || person.been_to.is_none());
            if !hides && !browses {
                continue;
            }
            let at = here.to_ecef();
            let mut near: Vec<(f64, usize, u64)> = open
                .iter()
                .map(|(index, number, door)| (door.distance(at), *index, *number))
                .filter(|(away_m, ..)| *away_m < reach_m)
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (away_m, index, number) in near {
                let Some(unit) = self.shops.get(index) else {
                    continue;
                };
                let kind = unit.shop.kind;
                let appeal = match kind {
                    ShopKind::Food | ShopKind::Cafe => meal_appeal(hour),
                    ShopKind::Grocery | ShopKind::Bar => 1.0,
                    _ => 0.6,
                };
                let is_goal = person.ways.leads_to(number);
                if is_bound && !is_goal && !hides {
                    // They have somewhere else to be.
                    continue;
                }
                let visit = if hides {
                    (away_m < rules.hides_within_m).then_some((HIDES_S, None))
                } else {
                    let visit = if is_goal {
                        Some(rules.goes_to_shop(person.id, number))
                    } else {
                        rules.visits_shop(person.id, number, appeal)
                    };
                    visit
                        .filter(|_| away_m < rules.shopper_within_m)
                        .map(|visit| (visit.for_s, visit.buys.then(|| bought_at(kind)).flatten()))
                };
                let Some((left_s, buys)) = visit else {
                    continue;
                };
                // Whoever hides takes any place there is.
                let places = if hides { STANDS_AT_M.len() } else { most };
                let spot = (0..places.min(STANDS_AT_M.len()))
                    .filter(|place| !taken.contains(&(number, *place)))
                    .find_map(|place| {
                        let (before, through, stands) = way_in(unit, place)?;
                        let is_room = is_in_building(ground, stands)
                            && (here.height_m - through.height_m).abs() < FLOOR_WITHIN_M;
                        is_room.then_some((place, before, through, stands))
                    });
                let Some((place, before, through, stands)) = spot else {
                    continue;
                };
                if !is_clear_way(&self.stretches, ground, here, before) {
                    continue;
                }
                let local = LocalFrame::at(stands).to_local(unit.counter.to_ecef());
                taken.push((number, place));
                person.been_to = Some(unit.door);
                if is_goal {
                    if person.ways.goes_as_always() {
                        self.overheard.guests.push((person.id, index));
                    }
                    person.ways.arrives();
                }
                person.home = None;
                person.music = Some(Music::Visits(Visit {
                    shop: number,
                    place,
                    before,
                    through,
                    stands,
                    faces_rad: local.x.atan2(-local.z),
                    step: Step::ToDoor,
                    left_s,
                    buys,
                    hides,
                }));
                self.daily_watch.went_in += u32::from(!hides);
                self.daily_watch.hid += u32::from(hides);
                let what = if hides { HIDES } else { SHOPS };
                self.begun.push((what, before));
                break;
            }
        }
    }
}
