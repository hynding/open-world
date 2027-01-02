//! Where people on the street are going: the shop where they are every day at the same time,
//! another one for something they need, their home, or somewhere past the next streets. Where a
//! road ends they take the way that brings them nearer.

use super::buskers::number_of;
use super::streets::StreetMap;
use super::visits::has_counter;
use super::{Person, Town};
use ow_agents::{DayPart, Habit, Identity, LivingRules, Purpose, activity_at, bound_line};
use ow_economy::ShopKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};

/// How many people at most are told where to go each time the streets are looked over.
const SENT_AT_ONCE: usize = 24;
/// How far off the homes are that people on the street go to, at least and at most, in metres.
const HOMES_M: (f64, f64) = (40.0, 330.0);
/// How far off the places are that people walk over to, at least and at most, in metres, and how
/// far somebody walks who goes past all that is near.
const AWAY_M: (f64, f64) = (180.0, 3_500.0);
const FAR_M: f64 = 1_500.0;
/// How near a place somebody has been to it, in metres.
const THERE_M: f64 = 45.0;
/// After so many road ends on the way to one place somebody thinks of another.
const MOST_ENDS: u8 = 16;
/// How much longer than the way a metre beside it counts, as a multiple.
const ASIDE_TIMES: f64 = 1.7;
/// How much shorter the way has to be for somebody to turn round at once, in metres.
const TURNS_FOR_M: f64 = 15.0;
/// Mixed into the number of somebody for the way they take out of sight.
const FAR_SALT: u64 = 0x6661_7277;

/// Where somebody is going.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Bound {
    pub(super) purpose: Purpose,
    /// Where that is, in Earth-centred metres.
    pub(super) at: DVec3,
    /// What it is called, if it has a name.
    pub(super) name: Option<String>,
    /// The number of the shop or the house.
    pub(super) number: Option<u64>,
    /// How many ends of roads they have come to on the way.
    ends: u8,
}

/// What somebody has to do with the places round them.
#[derive(Debug, Clone, Default)]
pub(super) struct Ways {
    /// Where they are going.
    pub(super) bound: Option<Bound>,
    /// Where they set out today, in Earth-centred metres.
    pub(super) from: Option<DVec3>,
    /// The time at which they are at the same shop every day, with the number of that shop and
    /// what it is called.
    pub(super) usual: Option<(Habit, u64, String)>,
    /// Whether it has been looked for.
    has_looked: bool,
    /// How many places they have been to since they set out.
    pub(super) been: u32,
    /// The ends of the roads they walked last, which they do not go back to if they can help it.
    ends: [Option<DVec3>; 4],
    next_end: usize,
    /// Whether they have just come from out of sight.
    pub(super) comes_in: bool,
}

impl Ways {
    /// Is done with where they were going.
    pub(super) fn arrives(&mut self) {
        self.bound = None;
        self.been += 1;
        self.ends = [None; 4];
    }

    /// Whether they go where they are every day.
    pub(super) fn goes_as_always(&self) -> bool {
        let bound = self.bound.as_ref();
        bound.is_some_and(|bound| bound.purpose == Purpose::Habit)
    }

    /// Whether they are on their way to the shop or the house of a number.
    pub(super) fn leads_to(&self, number: u64) -> bool {
        self.bound
            .as_ref()
            .is_some_and(|bound| bound.number == Some(number))
    }

    /// Comes to the end of a road.
    pub(super) fn ends_at(&mut self, at: DVec3) {
        self.ends[self.next_end] = Some(at);
        self.next_end = (self.next_end + 1) % self.ends.len();
        if let Some(bound) = &mut self.bound {
            bound.ends = bound.ends.saturating_add(1);
        }
    }

    /// Whether they walked by the end of a road of late.
    pub(super) fn knows_end(&self, at: DVec3) -> bool {
        let mut ends = self.ends.iter().flatten();
        ends.any(|end| end.distance(at) < 4.0)
    }
}

/// How long the way to a place is for somebody who walks along a line, beside it, and leaves it
/// where that is best, in metres. What is beside the way counts for more.
pub(super) fn way_m(
    line: &[(f64, f64)],
    forward: bool,
    side_m: f64,
    (east, north): (f64, f64),
) -> f64 {
    let mut gone_m = 0.0;
    let mut least_m = f64::MAX;
    let mut walk = |a: (f64, f64), b: (f64, f64)| {
        let (on_east, on_north) = (b.0 - a.0, b.1 - a.1);
        let long_m = hypot(on_east, on_north);
        if long_m <= 0.0 {
            return;
        }
        let (on_east, on_north) = (on_east / long_m, on_north / long_m);
        // To the right of the way for a positive side.
        let from = (
            east - a.0 - on_north * side_m,
            north - a.1 + on_east * side_m,
        );
        let along_m = (from.0 * on_east + from.1 * on_north).clamp(0.0, long_m);
        let beside_m = hypot(from.0 - on_east * along_m, from.1 - on_north * along_m);
        least_m = least_m.min(gone_m + along_m + ASIDE_TIMES * beside_m);
        gone_m += long_m;
    };
    if forward {
        line.windows(2).for_each(|pair| walk(pair[0], pair[1]));
    } else {
        let back = line.windows(2).rev();
        back.for_each(|pair| walk(pair[1], pair[0]));
    }
    least_m
}

/// The part of a line that is still before somebody so many metres along it.
fn rest_of(line: &[(f64, f64)], along_m: f64, forward: bool) -> Vec<(f64, f64)> {
    let mut gone_m = 0.0;
    let mut before = Vec::new();
    let mut after = Vec::new();
    for pair in line.windows(2) {
        let [a, b] = pair else { continue };
        let long_m = hypot(b.0 - a.0, b.1 - a.1);
        let share = (along_m - gone_m) / long_m.max(1e-9);
        if share >= 1.0 {
            before.push(*a);
        } else if share > 0.0 {
            let at = (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
            before.extend([*a, at]);
            after.extend([at, *b]);
        } else {
            if after.is_empty() {
                after.push(*a);
            }
            after.push(*b);
        }
        gone_m += long_m;
    }
    if forward { after } else { before }
}

/// A shop people can go to.
struct Door {
    number: u64,
    kind: ShopKind,
    at: DVec3,
    name: String,
    /// The hours it is open for.
    is_open: bool,
    index: usize,
}

/// Whether somebody is at a kind of shop every day in a part of it.
fn is_a_haunt(kind: ShopKind, part: DayPart) -> bool {
    match kind {
        ShopKind::Cafe => part != DayPart::Evening,
        ShopKind::Food => part != DayPart::Afternoon,
        ShopKind::Grocery => part != DayPart::Noon,
        ShopKind::Bar => part == DayPart::Evening,
        _ => false,
    }
}

impl Person {
    /// Whether they go where they like: not those who run, or who are led or paid.
    fn goes_somewhere(&self) -> bool {
        !self.runs && !self.races && !self.leads_tour() && self.hired.is_none() && !self.at_market
    }

    /// Turns round if that is the much shorter way to where they are going.
    fn turns_to_it(&mut self) {
        let Some(bound) = &self.ways.bound else {
            return;
        };
        if self.crossing.is_some() {
            return;
        }
        let local = self.frame.to_local(bound.at);
        let goal = (local.x, -local.z);
        let ahead_m = |forward: bool, side_m: f64| {
            let rest = rest_of(&self.line, self.walker.along_m, forward);
            way_m(&rest, forward, side_m, goal)
        };
        let (forward, side_m) = (self.walker.forward, self.walker.side_m);
        if ahead_m(!forward, -side_m) + TURNS_FOR_M < ahead_m(forward, side_m) {
            self.walker.turn_back();
        }
    }

    /// Becomes somebody else, who comes from out of sight the other way, past a player if there
    /// is one.
    pub(super) fn comes_in(&mut self, id: u64, who: Identity, player: Option<DVec3>) {
        let here = self.place.to_ecef();
        self.walker.turn_back();
        self.walker.speed_m_s = who.walking_m_s;
        self.heading_rad += std::f64::consts::PI;
        (self.id, self.identity) = (id, who);
        (self.ends_met, self.onward) = (0, None);
        (self.met, self.heard) = (super::Lately::default(), super::Lately::default());
        (self.hailed, self.news, self.gesture) = (None, None, None);
        (self.been_to, self.rested_at, self.treat) = (None, None, None);
        (self.fighter, self.foe) = (super::Fighter::default(), None);
        (self.runs, self.at_market) = (false, false);
        self.ways = Ways {
            comes_in: true,
            bound: player.map(|player| {
                // Not all of them right past, but a little to one side or the other.
                let to = player - here;
                let on = to * (1.0 / to.length().max(1.0));
                let up = LocalFrame::at(self.place).up;
                let mut rng = SeededRng::new(id ^ FAR_SALT);
                let aside = on.cross(up) * rng.range(-0.6, 0.6);
                Bound {
                    purpose: Purpose::Away,
                    at: here + (on + aside) * FAR_M,
                    name: None,
                    number: None,
                    ends: 0,
                }
            }),
            ..Ways::default()
        };
    }

    /// What they say of where they are going.
    pub(super) fn bound_told(&self, hour: f64, is_working_day: bool) -> Option<String> {
        let bound = self.ways.bound.as_ref()?;
        let activity = activity_at(&self.identity, hour, is_working_day);
        let habit = self.ways.usual.as_ref().map(|(habit, ..)| *habit);
        bound_line(
            &self.identity,
            bound.purpose,
            bound.name.as_deref(),
            activity,
            habit,
        )
    }
}

impl Town {
    /// The doors people can go to now.
    fn doors_open(&self, hour: f64) -> Vec<Door> {
        let units = self.shops.iter().enumerate().filter(|(_, unit)| {
            unit.is_indoors()
                && unit.is_set_up()
                && unit.shop.kind != ShopKind::Fuel
                && has_counter(unit)
        });
        units
            .map(|(index, unit)| Door {
                number: number_of(unit),
                kind: unit.shop.kind,
                at: unit.door.to_ecef(),
                name: unit.shop.name.clone(),
                is_open: unit.shop.is_open(hour, &self.economy),
                index,
            })
            .collect()
    }

    /// Has those who are going nowhere think of somewhere to go, at an hour of the day. `known`
    /// are places everybody knows by name.
    pub(super) fn send_people(&mut self, hour: f64, known: &[(String, Geodetic)]) {
        let living = self.living;
        if living.goals < 0.5 {
            return;
        }
        let today = self.today;
        let is_idle = |person: &Person| {
            let is_done = person.ways.bound.as_ref().is_some_and(|bound| {
                bound.ends > MOST_ENDS
                    || bound.purpose == Purpose::Away
                        && bound.at.distance(person.place.to_ecef()) < THERE_M
            });
            person.goes_somewhere()
                && person.is_walking()
                && (is_done || person.ways.bound.is_none())
        };
        if !self.people.iter().any(is_idle) {
            return;
        }
        let doors = self.doors_open(hour);
        let mut sent = 0;
        for person in &mut self.people {
            if !is_idle(person) {
                continue;
            }
            sent += 1;
            if sent > SENT_AT_ONCE {
                break;
            }
            if person.ways.bound.is_some() {
                person.ways.arrives();
            }
            let here = person.place.to_ecef();
            let from = *person.ways.from.get_or_insert(here);
            if !person.ways.has_looked && !doors.is_empty() {
                person.ways.has_looked = true;
                let habit = living.habit_of(&person.identity);
                person.ways.usual = habit.and_then(|habit| {
                    let near: Vec<&Door> = doors
                        .iter()
                        .filter(|door| {
                            is_a_haunt(door.kind, habit.part())
                                && door.at.distance(from) < living.shops_within_m
                                && (self.shops.get(door.index)).is_some_and(|unit| {
                                    unit.shop.is_open(habit.hour + 0.2, &self.economy)
                                })
                        })
                        .collect();
                    let numbers: Vec<u64> = near.iter().map(|door| door.number).collect();
                    let index = LivingRules::picks(&person.identity, Purpose::Habit, &numbers)?;
                    let door = near.get(index)?;
                    Some((habit, door.number, door.name.clone()))
                });
            }
            let usual = person.ways.usual.as_ref().and_then(|(habit, number, _)| {
                let is_due = person.ways.been == 0 && habit.is_due(hour);
                let mut doors = doors.iter();
                doors.find(|door| is_due && door.is_open && door.number == *number)
            });
            let bound = |purpose, at, name, number| Bound {
                purpose,
                at,
                name,
                number,
                ends: 0,
            };
            person.ways.bound = Some(if let Some(door) = usual {
                let (name, number) = (Some(door.name.clone()), Some(door.number));
                bound(Purpose::Habit, door.at, name, number)
            } else {
                let day = today + i64::from(person.ways.been) * 7_919;
                let purpose = living.purpose_of(&person.identity, hour, day);
                let errand = (purpose == Purpose::Errand && person.ways.been % 2 == 0)
                    .then(|| {
                        let is_near = |door: &&Door| {
                            door.is_open && door.at.distance(here) < living.shops_within_m
                        };
                        let near: Vec<&Door> = doors.iter().filter(is_near).collect();
                        let of_today = |door: &&Door| door.number ^ day as u64;
                        let numbers: Vec<u64> = near.iter().map(of_today).collect();
                        let index =
                            LivingRules::picks(&person.identity, Purpose::Errand, &numbers)?;
                        near.get(index).copied()
                    })
                    .flatten();
                let house = (purpose == Purpose::Home && self.daily.homes >= 0.5)
                    .then(|| {
                        let houses = self.doors.values().flatten();
                        let near = houses.filter(|house| {
                            (HOMES_M.0..HOMES_M.1).contains(&house.gate.distance(from))
                        });
                        let near: Vec<(u64, DVec3)> =
                            near.map(|house| (house.number, house.gate)).collect();
                        let numbers: Vec<u64> = near.iter().map(|(number, _)| *number).collect();
                        let index = LivingRules::picks(&person.identity, Purpose::Home, &numbers)?;
                        near.get(index).copied()
                    })
                    .flatten();
                match (errand, house) {
                    (Some(door), _) => {
                        let (name, number) = (Some(door.name.clone()), Some(door.number));
                        bound(Purpose::Errand, door.at, name, number)
                    }
                    (None, Some((number, gate))) => bound(Purpose::Home, gate, None, Some(number)),
                    (None, None) => {
                        let (at, name) = away_from(person, day, known);
                        bound(Purpose::Away, at, name, None)
                    }
                }
            });
            person.turns_to_it();
        }
    }
}

/// Somewhere past the next streets: a place everybody knows, or just one way or another.
fn away_from(person: &Person, day: i64, known: &[(String, Geodetic)]) -> (DVec3, Option<String>) {
    let mut rng = SeededRng::new(person.id ^ FAR_SALT).fork(day as u64);
    let here = person.place.to_ecef();
    let is_named = rng.next_f64() < 0.6;
    let near: Vec<&(String, Geodetic)> = known
        .iter()
        .filter(|(_, at)| is_named && (AWAY_M.0..AWAY_M.1).contains(&at.to_ecef().distance(here)))
        .collect();
    if let Some((name, at)) = near.get(rng.index(near.len().max(1))) {
        return (at.to_ecef(), Some(name.clone()));
    }
    let (sin, cos) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
    let far = DVec3::new(sin * FAR_M, 0.0, -cos * FAR_M);
    (LocalFrame::at(person.place).to_world(far), None)
}

/// Whether a place is beside a road and not on one that cars use, half way there and there.
pub(super) fn is_off_roads(stretches: &StreetMap, from: DVec3, to: DVec3) -> bool {
    [0.35, 0.7, 1.0].into_iter().all(|share| {
        let at = Geodetic::from_ecef(from.lerp(to, share));
        !super::buskers::is_on_road(stretches, at)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINE: [(f64, f64); 3] = [(0.0, 0.0), (0.0, 60.0), (40.0, 60.0)];

    #[test]
    fn the_way_along_a_line_ends_where_it_is_left() {
        // Right beside the way, forty metres on.
        assert!((way_m(&LINE, true, 3.0, (3.0, 40.0)) - 40.0).abs() < 1e-9);
        // The other way round it is beyond the far end, and on the other side of the street.
        let back_m = way_m(&LINE, false, 3.0, (3.0, 40.0));
        assert!(
            (back_m - (60.0 + ASIDE_TIMES * 6.0)).abs() < 1e-9,
            "{back_m}"
        );
        assert!(way_m(&LINE, true, 3.0, (100.0, 60.0)) > 150.0);
    }

    #[test]
    fn what_is_left_of_a_line_is_what_lies_ahead() {
        assert_eq!(
            rest_of(&LINE, 20.0, true),
            [(0.0, 20.0), (0.0, 60.0), (0.0, 60.0), (40.0, 60.0)][..2]
                .iter()
                .copied()
                .chain([(40.0, 60.0)])
                .collect::<Vec<_>>()
        );
        assert_eq!(rest_of(&LINE, 20.0, false), [(0.0, 0.0), (0.0, 20.0)]);
        assert_eq!(rest_of(&LINE, 0.0, true), LINE);
    }
}
