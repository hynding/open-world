//! What is told of somebody of the town who is looked at: what they are about, and why.

use super::buskers::Music;
use super::riders::AtStop;
use super::{Person, Town};
use crate::play::server::PlayServer;
use ow_agents::{Activity, Composure, GroupKind, Identity, Mood, Occupation, Seen, activity_at};
use ow_entity::Entity;
use ow_geo::Geodetic;
use ow_inspect::Readout;
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;

/// What is known of whoever is told of, besides themselves.
pub(in crate::play::server) struct Around<'a> {
    /// The hour of the local day, and whether it is one of work.
    pub(in crate::play::server) when: (f64, bool),
    /// What a player is called.
    pub(in crate::play::server) name_of: &'a dyn Fn(PeerId) -> String,
}

/// What somebody does for a living, as it is said of them.
fn works_as(occupation: Occupation) -> &'static str {
    match occupation {
        Occupation::Office => "works at a desk",
        Occupation::ShopStaff => "works in a shop",
        Occupation::Student => "is at college",
        Occupation::Retired => "is retired",
        Occupation::Visitor => "is visiting",
        Occupation::Outdoor => "works outdoors",
    }
}

/// What this time of the day is for, for somebody.
fn time_for(activity: Activity) -> &'static str {
    match activity {
        Activity::Sleep => "at this hour they would sleep",
        Activity::Home => "at this hour they are free and near home",
        Activity::Commute => "at this hour they go to work or come from it",
        Activity::Work => "at this hour they work",
        Activity::Errand => "at this hour they get what they need",
        Activity::Leisure => "at this hour they are out for its own sake",
    }
}

fn seen(what: Seen) -> &'static str {
    match what {
        Seen::Harm => "somebody was hurt",
        Seen::Fire => "something burns",
        Seen::Water => "water comes out of the ground",
        Seen::Hurt => "somebody lies hurt",
        Seen::Helpers => "the police, the fire brigade or an ambulance came",
        Seen::Music => "somebody plays music",
        Seen::Crash => "a car crashed",
        Seen::Blast => "something blew up",
        Seen::Collapse => "something big came down",
        Seen::TreeDown => "a tree fell",
        Seen::Hail => "it hailed",
        Seen::Goal => "somebody scored",
        Seen::Rescue => "somebody was helped",
        Seen::Theft => "somebody stole something",
        Seen::Gift => "somebody gave them something",
        _ => "something goes on in town",
    }
}

/// How somebody feels, in a word.
fn feels(mood: Mood) -> &'static str {
    match mood {
        Mood::Merry => "merry",
        Mood::Content => "content",
        Mood::Low => "low",
        Mood::Shaken => "shaken",
        Mood::Cross => "cross",
    }
}

/// How much longer something lasts, in seconds.
fn for_more(left_s: f64) -> String {
    format!("for {:.0} s more", left_s.max(0.0))
}

impl Person {
    /// What they do, and why. What takes the most hold of them comes first.
    fn doing(&self, town: &Town, around: &Around<'_>) -> (String, Vec<String>) {
        let given = |id: u64| {
            let other = town.people.iter().find(|it| it.id == id);
            other.map_or_else(|| "somebody".to_owned(), |it| it.identity.name.clone())
        };
        let mut why = Vec::new();
        match self.composure {
            Composure::Down { left_s } => {
                why.push(if self.is_ill {
                    "they were taken ill and wait for help".to_owned()
                } else {
                    format!(
                        "something or somebody knocked them over; they lie there {}",
                        for_more(left_s)
                    )
                });
                return ("lies on the ground".to_owned(), why);
            }
            Composure::Rising { .. } => {
                why.push("they were knocked over".to_owned());
                return ("gets up".to_owned(), why);
            }
            Composure::Fleeing { left_s } => {
                if let Some(news) = self.news {
                    why.push(seen(news.what).to_owned());
                }
                why.push(format!("they took fright and run {}", for_more(left_s)));
                return ("runs away".to_owned(), why);
            }
            Composure::Fighting { left_s } => {
                let foe = self
                    .foe
                    .map_or_else(|| "somebody".to_owned(), around.name_of);
                why.push(format!("{foe} struck them"));
                why.push(format!(
                    "they are bold enough and fight on {}",
                    for_more(left_s)
                ));
                return ("fights back".to_owned(), why);
            }
            Composure::Held { left_s } => {
                why.push(if left_s > HELD_BY_THE_CONSOLE_S {
                    "they were told to by the console".to_owned()
                } else {
                    format!("somebody or a net holds them, {}", for_more(left_s))
                });
                return ("stands where they are".to_owned(), why);
            }
            Composure::Returning => {
                why.push("something took them off their way".to_owned());
                return ("walks back to where they were going".to_owned(), why);
            }
            Composure::Calm => {}
        }
        if let Some(hired) = &self.hired {
            let (doing, reason) = hired.told(around.name_of);
            why.push(reason);
            return (doing, why);
        }
        if let Some(crossing) = &self.crossing {
            if crossing.walking {
                why.push("the road was clear, or the cars have red".to_owned());
                return ("crosses a road".to_owned(), why);
            }
            why.push(format!(
                "they wait for a gap or for the lights, for {:.0} s so far",
                crossing.waited_s
            ));
            return ("stands at the edge of a road".to_owned(), why);
        }
        match &self.at_stop {
            Some(AtStop::Coming(_)) => {
                why.push("they want to take a bus or a tram".to_owned());
                return ("walks over to a stop".to_owned(), why);
            }
            Some(AtStop::Waiting(waited_s)) => {
                why.push(format!("no bus has come for {waited_s:.0} s"));
                return ("waits at a stop".to_owned(), why);
            }
            Some(AtStop::Leaving) => {
                why.push("they got off, or had enough of waiting".to_owned());
                return ("walks away from a stop".to_owned(), why);
            }
            Some(AtStop::Round(_)) => {
                why.push("it is theirs, or they just got out".to_owned());
                return ("walks round a parked car".to_owned(), why);
            }
            None => {}
        }
        if let Some(rest) = &self.rest {
            let (doing, reason) = rest.told();
            why.push(reason);
            return (doing.to_owned(), why);
        }
        if let Some(music) = &self.music {
            let (doing, reason) = match music {
                Music::Plays { .. } => (
                    "plays music".to_owned(),
                    "it is their turn on this corner".to_owned(),
                ),
                Music::Stops { left_s, films, .. } => (
                    if *films {
                        "stands and films"
                    } else {
                        "stands and looks"
                    }
                    .to_owned(),
                    format!("something goes on there; they stay {}", for_more(*left_s)),
                ),
                Music::Rounds(_) => ("brings the mail".to_owned(), "it is their round".to_owned()),
                Music::Visits(visit) => visit.told(),
                Music::Chats(chat) => (format!("talks with {}", given(chat.with)), chat.told()),
                Music::Beside(beside) => (
                    format!("walks with {}", given(beside.who)),
                    "they are out together".to_owned(),
                ),
                Music::Halts(halt) => (
                    "stands with those they are out with".to_owned(),
                    format!(
                        "there is something to tell or to see {}",
                        for_more(halt.left_s)
                    ),
                ),
                Music::Moves(_) => (
                    "carries boxes".to_owned(),
                    "somebody moves house today".to_owned(),
                ),
                Music::SetsOut => (
                    "comes out of a house".to_owned(),
                    "they live there and go out".to_owned(),
                ),
                Music::AtHome(_) => ("is at home".to_owned(), "they live there".to_owned()),
                Music::Leaves => (
                    "goes back to the path".to_owned(),
                    "they are done with what they stopped for".to_owned(),
                ),
            };
            why.push(reason);
            return (doing, why);
        }
        let (hour, is_working_day) = around.when;
        why.push(time_for(activity_at(&self.identity, hour, is_working_day)).to_owned());
        why.extend(
            self.bound_told(hour, is_working_day)
                .map(|told| format!("they say: {told}")),
        );
        if self.races {
            return ("runs in a race".to_owned(), why);
        }
        if self.runs {
            return ("goes for a run".to_owned(), why);
        }
        if let Some(party) = &self.party {
            let others = party.group.others.len();
            let with = match party.group.kind {
                GroupKind::Pair => "walks with somebody they live with or know".to_owned(),
                GroupKind::Family => format!("walks with {others} of their family"),
                GroupKind::Friends => format!("walks with {others} friends"),
                GroupKind::Tour => format!("guides {others} visitors"),
            };
            return (with, why);
        }
        (
            if self.on_wide_path {
                "walks along a path"
            } else {
                "walks along the street"
            }
            .to_owned(),
            why,
        )
    }

    /// All that is told of them.
    fn told(&self, town: &Town, around: &Around<'_>) -> Readout {
        let (doing, why) = self.doing(town, around);
        let it = &self.identity;
        let mut readout = Readout::of(format!("{}, {}", it.name, it.age), doing);
        readout.why = why;
        readout.fact("living", works_as(it.occupation));
        readout.fact("walks at", format!("{:.2} m/s", it.walking_m_s));
        readout.fact(
            "nature",
            format!(
                "{:.0}% bold, {:.0}% friendly, {:.0}% patient",
                it.traits.boldness * 100.0,
                it.traits.friendliness * 100.0,
                it.traits.patience * 100.0
            ),
        );
        if let Some(news) = self.news {
            let how = if news.is_told { "was told" } else { "saw" };
            readout.fact("speaks of", format!("{how} that {}", seen(news.what)));
        }
        readout.fact("feels", feels(self.mood));
        if let Some((habit, _, shop)) = &self.ways.usual {
            let (hour, minute) = (habit.hour.floor(), (habit.hour.fract() * 60.0).floor());
            readout.fact(
                "every day",
                format!("at {shop} around {hour:02.0}:{minute:02.0}"),
            );
        }
        if self.at_market {
            readout.fact("came for", "the market");
        }
        if self.home.is_some() {
            readout.fact("lives", "in a house on this street");
        }
        if self.treat.is_some() {
            readout.fact("holds", "an ice cream");
        }
        readout.fact("number", format!("{:x}", self.id));
        readout
    }
}

/// Somebody who is held for longer than this is held by the console, in seconds.
const HELD_BY_THE_CONSOLE_S: f64 = 3_600.0;

impl PlayServer {
    /// How many officers are out after somebody.
    pub(in crate::play::server) fn officer_count(&self) -> usize {
        self.town.officers.len()
    }

    /// Whether today is one of work.
    pub(in crate::play::server) fn is_working_day(&self, seconds: f64) -> bool {
        // The days are counted from a Thursday.
        let day = (self.local_hours(seconds) / 24.0).floor().rem_euclid(7.0);
        !(2.0..4.0).contains(&day)
    }

    /// Everybody of the town who is about: their number, what shows them, where they are and
    /// what they are called.
    pub(in crate::play::server) fn townspeople(
        &self,
    ) -> impl Iterator<Item = (u64, Entity, Geodetic, &str)> {
        let along = self.town.passengers.iter().map(|it| it.person());
        let people = self.town.people.iter().chain(along);
        people.map(|it| (it.id, it.entity, it.place, it.identity.name.as_str()))
    }

    /// What is told of one of them.
    pub(in crate::play::server) fn tells_of_person(
        &self,
        id: u64,
        around: &Around<'_>,
    ) -> Option<Readout> {
        let along = self.town.passengers.iter().map(|it| it.person());
        let mut people = self.town.people.iter().chain(along);
        let person = people.find(|it| it.id == id)?;
        Some(person.told(&self.town, around))
    }

    /// Has one of them stand still from now on, or go on with their day.
    pub(in crate::play::server) fn hold_person(&mut self, id: u64, is_held: bool) -> bool {
        let Some(person) = self.town.people.iter_mut().find(|it| it.id == id) else {
            return false;
        };
        let is_up = !person.composure.is_down();
        if is_held && is_up {
            person.composure = Composure::Held { left_s: f64::MAX };
        } else if is_up {
            person.composure = Composure::Returning;
            person.foe = None;
        }
        is_up
    }

    /// Frightens one of them by something at a place.
    pub(in crate::play::server) fn frighten_person(&mut self, id: u64, by: Geodetic) -> bool {
        let rules = self.town.conflict;
        let Some(person) = self.town.people.iter_mut().find(|it| it.id == id) else {
            return false;
        };
        if person.composure.is_held() {
            person.composure = Composure::Calm;
        }
        person.composure.startle(rules.flee_seconds.max(5.0));
        let runs = person.composure.is_fleeing();
        if runs {
            person.runs_away_from(by);
        }
        runs
    }

    /// Knocks one of them over.
    pub(in crate::play::server) fn knock_person(
        &mut self,
        id: u64,
        world: &mut ow_entity::World,
    ) -> bool {
        let rules = self.town.conflict;
        let Some(person) = self.town.people.iter_mut().find(|it| it.id == id) else {
            return false;
        };
        if person.composure.is_held() {
            person.composure = Composure::Calm;
        }
        let falls = person.composure.fall(&rules);
        if falls {
            person.stumbles(world);
        }
        falls
    }

    /// Makes one of them well and has them get up.
    pub(in crate::play::server) fn heal_person(&mut self, id: u64) -> bool {
        let Some(person) = self.town.people.iter_mut().find(|it| it.id == id) else {
            return false;
        };
        person.is_ill = false;
        person.fighter.injuries = ow_bodies::Injuries::default();
        if matches!(person.composure, Composure::Down { .. }) {
            person.composure = Composure::Down { left_s: 0.0 };
        }
        true
    }

    /// Sets how fast one of them walks, in metres per second.
    pub(in crate::play::server) fn set_person_pace(&mut self, id: u64, walking_m_s: f64) -> bool {
        let person = self.town.people.iter_mut().find(|it| it.id == id);
        person.is_some_and(|person| {
            person.identity.walking_m_s = walking_m_s;
            true
        })
    }

    /// Stands one of them at a place, from where they walk back to their way.
    pub(in crate::play::server) fn move_person(
        &mut self,
        id: u64,
        to: Geodetic,
        world: &mut ow_entity::World,
    ) -> bool {
        let Some(person) = self.town.people.iter_mut().find(|it| it.id == id) else {
            return false;
        };
        if person.composure.is_down() {
            return false;
        }
        person.place = to;
        if person.composure != (Composure::Held { left_s: f64::MAX }) {
            person.composure = Composure::Returning;
        }
        person.show(world);
        true
    }

    /// Takes one of them out of the world.
    pub(in crate::play::server) fn remove_person(
        &mut self,
        id: u64,
        world: &mut ow_entity::World,
        physics: &mut dyn PhysicsPort,
    ) -> bool {
        let is_about = self.townspeople().any(|(known, ..)| known == id);
        self.town.take_away(id, world, physics);
        is_about
    }

    /// The officer whom something shows, as they are told of.
    pub(in crate::play::server) fn tells_of_officer(
        &self,
        entity: Entity,
        name_of: &dyn Fn(PeerId) -> String,
    ) -> Option<Readout> {
        let mut officers = self.town.officers.iter();
        let officer = officers.find(|it| it.entity == Some(entity))?;
        let (doing, why) = officer.told(name_of);
        let mut readout = Readout::of("a police officer", doing);
        readout.why = why;
        Some(readout)
    }

    /// The keeper of a shop whom something shows, as they are told of.
    pub(in crate::play::server) fn tells_of_keeper(
        &self,
        entity: Entity,
        hour: f64,
    ) -> Option<Readout> {
        let mut shops = self.town.shops.iter();
        let unit = shops.find(|it| it.at_work == Some(entity) || it.entities.contains(&entity))?;
        let is_open = unit.shop.is_open(hour, &self.town.economy);
        let keeper: &Identity = &unit.keeper;
        let mut readout = Readout::of(
            format!("{}, {}", keeper.name, keeper.age),
            format!("keeps {}", unit.shop.name),
        );
        readout.because(if is_open {
            "the shop is open"
        } else {
            "the shop is shut at this hour"
        });
        Some(readout)
    }

    /// The shop whose door is where `is_there` says, and whether it is open at this hour.
    pub(in crate::play::server) fn shop_where(
        &self,
        hour: f64,
        is_there: impl Fn(Geodetic) -> bool,
    ) -> Option<(&str, bool)> {
        let unit = self.town.shops.iter().find(|it| is_there(it.door))?;
        let is_open = unit.shop.is_open(hour, &self.town.economy);
        Some((&unit.shop.name, is_open))
    }
}
