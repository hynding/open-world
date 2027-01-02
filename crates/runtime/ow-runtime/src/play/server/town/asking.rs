//! Asking people things: those on the street, whoever works in a shop or a hall, and those who
//! sit there.
//!
//! Everybody can be asked the same few things from a list, or anything in a player's own words,
//! which [`understand`] makes out as far as it goes. What they know is what is so in the world:
//! where things are, what the sky will do and what goes on near by. A dialogue adapter, if there
//! is one, may put what is not a fact in better words.

use super::super::occasions::parade::Procession;
use super::buskers::StageKind;
use super::halls::HallKey;
use super::onlook::seen_from;
use super::{MAX_SPEECH, PANEL_REACH_M, Panel, Premises, Town, apart, given};
use crate::ServerContext;
use crate::dates::clock_text;
use crate::play::server::offered::{SITTING_M, Sight};
use crate::play::server::{PlayServer, Player};
use ow_agents::{
    Answer, Goal, Happening, Identity, Impression, Outlook, Question, Seen, Stance, Standing,
    Topic, answer, goal_of, plain_words, say, understand,
};
use ow_built::Hall;
use ow_economy::ShopKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::hypot;
use ow_port_dialogue::DialogueRequest;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sky::WorldTime;
use ow_weather::WeatherKind;
use std::collections::BTreeSet;

/// What the line of a list begins with that has a player say something in their own words. A
/// client opens the line to type in when it is chosen.
pub(crate) const OWN_WORDS: &str = "8 Say it in your own words";
/// The line that leads to all of this from another list.
pub(super) const MORE: &str = "Ask about something else";

/// How far ahead people know the weather, in hours.
const KNOWS_WEATHER_H: u32 = 18;
/// The hours of the day at which it gets light and dark, as people speak of it.
const BY_DAY_H: (f64, f64) = (6.0, 19.0);
/// How far off people know of what goes on, in metres.
const KNOWS_WITHIN_M: f64 = 1_200.0;
/// How patient somebody is at least who tells of the shops while more goes on, from 0 to 1.
const CARES_FOR_SHOPS: f64 = 0.5;
/// What is nearer than this needs no telling where it is, in metres.
const RIGHT_HERE_M: f64 = 25.0;
/// How far off somewhere worth going is, at least and at most, in metres, and how many of the
/// nearest of them people name.
const OUTING_M: (f64, f64) = (150.0, 8_000.0);
const OUTINGS: usize = 3;
/// How long people name the same of them, in seconds.
const SAME_OUTING_S: f64 = 3.0;
/// The most places the list of ways has.
const MOST_WAYS: usize = 7;
/// How near somebody on the street is who sits next to a player, in metres.
const SITS_BY_M: f64 = 2.0;
/// Below this share of their health somebody sees that a player is hurt.
const LOOKS_HURT_BELOW: f64 = 0.4;
/// How many letters fit on a line of what somebody says.
const LINE_CHARS: usize = 64;
/// How many letters a word of a name has, at least, that tells it from others.
const TELLING_WORD: usize = 4;

/// Whom a player asks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) enum Whom {
    /// Somebody of the street, by their number.
    Street(u64),
    /// Whoever works at the desk of a hall.
    Desk(HallKey),
    /// Somebody who sits in a hall or at a table, by the number of the seat.
    Seat(HallKey, usize),
    /// The keeper of a shop.
    Keeper(usize),
}

/// What the list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play::server) enum AskPage {
    /// What can be asked.
    Questions,
    /// Where the way can be asked to.
    Ways,
}

/// The players who are talking with somebody of the town, as the play server last saw them. What
/// they type is meant for whoever they talk with.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct InTalk(pub(crate) BTreeSet<PeerId>);

/// What they have typed since, in the order it came.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct SaidInTalk(pub(crate) Vec<(PeerId, String)>);

/// What a player has asked people, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AskingWatch {
    /// How many questions have been answered.
    pub answered: u32,
    /// How many of those were typed.
    pub typed: u32,
    /// How many typed lines nobody understood.
    pub puzzled: u32,
}

/// Whoever is asked.
struct Asked {
    who: Identity,
    /// Where they are.
    at: Geodetic,
    /// What they are and where, as a dialogue adapter is told.
    role: String,
}

/// Somewhere to send a player: what it is called and where it is.
type Place = (String, Geodetic);

/// What somebody at a desk says they do.
fn work_at(hall: Hall) -> &'static str {
    match hall {
        Hall::Office => "I keep the diary here. Everybody wants Tuesday.",
        Hall::Bank => "I count money all day. None of it is mine.",
        Hall::Clinic => "I'm a nurse. Mostly it is feet and sunburn.",
        Hall::Church => "I look after the place, and whoever comes in.",
        Hall::Library => "I'm the librarian. I have read nearly half of them.",
        Hall::Gallery => "I hang the pictures and tell people not to touch.",
        Hall::Gym => "I'm a trainer. Stand up straight!",
        Hall::Hotel => "I'm at the desk. I hand out keys and find lost socks.",
        Hall::School => "I teach history. The past keeps getting longer.",
        Hall::Salon => "I cut hair. People tell me everything.",
        Hall::FireStation => "I'm a firefighter. Most calls are not even fires.",
    }
}

/// What brings somebody to the seat of a hall, or of a restaurant.
fn sits_in(hall: Option<Hall>, which: u64) -> &'static str {
    let of = |lines: [&'static str; 2]| lines[(which % 2) as usize];
    let Some(hall) = hall else {
        return of([
            "The food, of course. You should try the soup.",
            "I'm waiting for a friend who is always late.",
        ]);
    };
    match hall {
        Hall::Office => of([
            "I have an interview. Wish me luck!",
            "I'm waiting to be called in.",
        ]),
        Hall::Bank => of([
            "I want to open an account.",
            "I need a loan for a new roof.",
        ]),
        Hall::Clinic => of([
            "It is my knee. It cracks on the stairs.",
            "Just a check-up, I hope.",
        ]),
        Hall::Church => of(["I come here to think.", "It is the coolest place in town."]),
        Hall::Library => of([
            "I'm reading about shipwrecks.",
            "I only came in for the quiet.",
        ]),
        Hall::Gallery => of([
            "I like the blue one best.",
            "My feet hurt, so I'm looking at this one.",
        ]),
        Hall::Gym => of([
            "I'm resting. I have earned it.",
            "One more round, and then a burger.",
        ]),
        Hall::Hotel => of(["My room is not ready yet.", "I'm waiting for a taxi."]),
        Hall::School => of(["I'm learning Spanish.", "I forgot my homework."]),
        Hall::Salon => of([
            "I'm next. Only a trim.",
            "I want something new. Maybe green?",
        ]),
        Hall::FireStation => of([
            "I'm here to say thank you. They got my cat down.",
            "I want to be a firefighter one day.",
        ]),
    }
}

/// What the keeper of a shop says they do.
fn keeps_shop(who: &Identity) -> &'static str {
    const LINES: [&str; 3] = [
        "I keep this shop. It opens whether I slept or not.",
        "I sell things. Have a look round!",
        "I'm here every day but the big holidays.",
    ];
    LINES[((who.seed >> 9) % 3) as usize]
}

/// The kinds of shop to go to for something.
fn sold_at(goal: Goal) -> &'static [ShopKind] {
    match goal {
        Goal::Food => &[ShopKind::Food, ShopKind::Cafe],
        Goal::Groceries => &[ShopKind::Grocery],
        Goal::Clothes => &[ShopKind::Clothing],
        Goal::Tools => &[ShopKind::Hardware],
        Goal::Sports => &[ShopKind::Sport],
        Goal::Petrol => &[ShopKind::Fuel],
        Goal::Shop => &[
            ShopKind::Food,
            ShopKind::Cafe,
            ShopKind::Grocery,
            ShopKind::Clothing,
            ShopKind::Sport,
            ShopKind::Hardware,
            ShopKind::General,
            ShopKind::Bar,
        ],
        _ => &[],
    }
}

/// The kind of hall to go to for something.
fn hall_for(goal: Goal) -> Option<Hall> {
    Some(match goal {
        Goal::Doctor => Hall::Clinic,
        Goal::Office => Hall::Office,
        Goal::Bank => Hall::Bank,
        Goal::Church => Hall::Church,
        Goal::Library => Hall::Library,
        Goal::Gallery => Hall::Gallery,
        Goal::Gym => Hall::Gym,
        Goal::Hotel => Hall::Hotel,
        Goal::School => Hall::School,
        Goal::Salon => Hall::Salon,
        _ => return None,
    })
}

/// The compass direction from one place to another, in radians, and how far it is over the
/// ground, in metres.
fn way(from: Geodetic, to: Geodetic) -> (f64, f64) {
    let to = Geodetic {
        height_m: from.height_m,
        ..to
    };
    let local = LocalFrame::at(from).to_local(to.to_ecef());
    (local.x.atan2(-local.z), hypot(local.x, local.z))
}

/// Which of some places plain words name: the one called just that, or the one that alone has
/// some word of theirs in its name.
fn named(plain: &str, places: Vec<Place>) -> Option<Place> {
    let names: Vec<String> = places.iter().map(|(name, _)| plain_words(name)).collect();
    let whole = names.iter().position(|name| plain.contains(name.as_str()));
    let by_a_word = || {
        let has = |name: &str, word: &str| name.split(' ').any(|other| other == word);
        plain
            .split(' ')
            .filter(|word| word.len() >= TELLING_WORD)
            .find_map(|word| {
                let mut of = (0..names.len()).filter(|index| has(&names[*index], word));
                let first = of.next()?;
                // Shops of one name are as good as each other.
                of.all(|other| names[other] == names[first])
                    .then_some(first)
            })
    };
    places.into_iter().nth(whole.or_else(by_a_word)?)
}

/// What somebody says, on as many lines as it takes: a sentence is never cut.
fn in_lines(said: &str) -> Vec<String> {
    let mut lines: Vec<String> = vec![String::new()];
    for sentence in said.split_inclusive(['.', '!', '?']) {
        let Some(line) = lines.last_mut() else {
            continue;
        };
        let is_new = !line.is_empty() && sentence.starts_with(' ');
        if is_new && line.chars().count() + sentence.chars().count() > LINE_CHARS {
            lines.push(sentence.trim_start().to_owned());
        } else {
            line.push_str(sentence);
        }
    }
    lines
}

/// What the weather does from now on, given its kind now and at each hour to come, and in how
/// many hours that is, where it is a change. `hour` is the hour of the day.
fn outlook(kinds: &[WeatherKind], hour: f64) -> (Outlook<'static>, Option<u32>) {
    let Some(now) = kinds.first().copied() else {
        return (Outlook::Fine, None);
    };
    let first = |is_so: &dyn Fn(WeatherKind) -> bool| {
        let at = kinds.iter().position(|kind| is_so(*kind));
        at.map(|at| at as u32)
    };
    let is_low = |kind| matches!(kind, WeatherKind::Fog | WeatherKind::MarineLayer);
    match now {
        WeatherKind::Storm => (Outlook::Storm, None),
        kind if kind.is_wet() => match first(&|kind| !kind.is_wet()) {
            Some(at) => (Outlook::DriesUp(""), Some(at)),
            None => (Outlook::StaysWet, None),
        },
        _ if kinds.iter().any(|kind| kind.is_wet()) => {
            (Outlook::RainComes(""), first(&WeatherKind::is_wet))
        }
        kind if is_low(kind) => match first(&|kind| !is_low(kind)) {
            Some(at) => (Outlook::Lifts(""), Some(at)),
            None => (Outlook::Fog, None),
        },
        WeatherKind::HeatWave => (Outlook::Hot, None),
        WeatherKind::SantaAna => (Outlook::HotWind, None),
        WeatherKind::Overcast => (Outlook::Grey, None),
        _ if (BY_DAY_H.0..BY_DAY_H.1).contains(&hour) => (Outlook::Fine, None),
        _ => (Outlook::FineNight, None),
    }
}

/// What a dialogue adapter wrote, as it can be shown: one line, no longer than was asked for.
/// `None` if nothing is left of it.
pub(super) fn presentable(line: &str) -> Option<String> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let line: String = words
        .join(" ")
        .chars()
        .filter(|letter| !letter.is_control())
        .take(MAX_SPEECH as usize)
        .collect();
    // A line of a list begins with a number, and what somebody says must not pass for one.
    let is_a_choice = line.starts_with(|first: char| first.is_ascii_digit());
    (!line.is_empty()).then(|| {
        if is_a_choice {
            format!("\"{line}\"")
        } else {
            line
        }
    })
}

impl Town {
    /// Where whoever is asked is, if they are still there to be asked.
    pub(super) fn is_by_whom(&self, player: &Player, whom: Whom) -> bool {
        match whom {
            Whom::Street(id) => self
                .people
                .iter()
                .find(|other| other.id == id)
                .is_some_and(|other| apart(player.place, other.place).0 <= PANEL_REACH_M),
            Whom::Desk(hall) => PlayServer::is_at_hall(player, &self.halls, hall),
            Whom::Seat(hall, seat) => self
                .halls
                .sitter(hall, seat)
                .is_some_and(|(_, at)| apart(player.place, at).0 <= PANEL_REACH_M),
            Whom::Keeper(shop) => self.shops.get(shop).is_some_and(|unit| {
                unit.is_set_up() && apart(player.place, unit.counter).0 <= PANEL_REACH_M
            }),
        }
    }

    /// Whom a player asks, and where they are.
    fn asked_one(&self, whom: Whom) -> Option<Asked> {
        Some(match whom {
            Whom::Street(id) => {
                let person = self.people.iter().find(|other| other.id == id)?;
                Asked {
                    who: person.identity.clone(),
                    at: person.place,
                    role: "stopped in the street".to_owned(),
                }
            }
            Whom::Desk(hall) => {
                let (who, name, kind, at) = self.halls.desk_of(hall)?;
                Asked {
                    who: who.clone(),
                    at,
                    role: format!("at the desk of {name}, a {}", kind.title()),
                }
            }
            Whom::Seat(hall, seat) => {
                let (id, at) = self.halls.sitter(hall, seat)?;
                let kind = self.halls.kind_of(hall).map_or("restaurant", Hall::title);
                Asked {
                    who: super::identity(id),
                    at,
                    role: format!("sitting in a {kind}"),
                }
            }
            Whom::Keeper(shop) => {
                let unit = self.shops.get(shop)?;
                Asked {
                    who: unit.keeper.clone(),
                    at: unit.counter,
                    role: format!("keeping the counter at {}", unit.shop.name),
                }
            }
        })
    }

    /// Where whoever is asked is, for the sound of their voice.
    pub(super) fn whereabouts_of(&self, whom: Whom) -> Option<Geodetic> {
        self.asked_one(whom).map(|asked| asked.at)
    }
}

impl PlayServer {
    /// The nearest place to go to for something.
    fn place_for(&self, goal: Goal, from: Geodetic) -> Option<Place> {
        let mut found: Vec<Place> = Vec::new();
        let kinds = sold_at(goal);
        let shops = self.town.shops.iter().filter(|unit| {
            unit.premises == Premises::Room && unit.is_set_up() && kinds.contains(&unit.shop.kind)
        });
        found.extend(shops.map(|unit| (unit.shop.name.clone(), unit.door)));
        if let Some(hall) = hall_for(goal) {
            for (tile, worked) in self.ground.built_worked() {
                let doors = worked.halls.iter().filter(|door| {
                    door.hall == hall && !self.town.fallen.contains(&(tile.id, door.building))
                });
                found
                    .extend(doors.map(|door| (hall.name(door.seed), Geodetic::from_ecef(door.at))));
            }
        }
        let refuges = match goal {
            Goal::Doctor => self.config.hospitals.as_slice(),
            Goal::Police => self.config.police_stations.as_slice(),
            _ => &[],
        };
        found.extend(refuges.iter().map(|it| (it.name.clone(), it.place)));
        if goal == Goal::Tram {
            found.extend(self.config.tram_stations.iter().cloned());
        }
        let nearest = |a: &Place, b: &Place| way(from, a.1).1.total_cmp(&way(from, b.1).1);
        found.into_iter().min_by(nearest)
    }

    /// The places everybody knows by name, nearest first, with how far they are in metres.
    fn known_places(&self, from: Geodetic) -> Vec<(Place, f64)> {
        let stops = self.config.cab_stops.iter();
        let mut known: Vec<(Place, f64)> = stops
            .map(|stop| ((stop.name.clone(), stop.place), way(from, stop.place).1))
            .collect();
        known.sort_by(|a, b| a.1.total_cmp(&b.1));
        known
    }

    /// Where the way can be asked to from a list: what each line says, and the place.
    fn ways_from(&self, from: Geodetic) -> Vec<(String, Place)> {
        let goals = [
            (Goal::Food, "Somewhere to eat"),
            (Goal::Groceries, "Groceries"),
            (Goal::Doctor, "A doctor"),
            (Goal::Police, "The police"),
            (Goal::Tram, "The tram"),
        ];
        let mut ways: Vec<(String, Place)> = goals
            .into_iter()
            .filter_map(|(goal, words)| Some((words.to_owned(), self.place_for(goal, from)?)))
            .collect();
        let known = self.known_places(from).into_iter();
        let known = known.filter(|(_, away_m)| *away_m >= OUTING_M.0);
        let room = MOST_WAYS.saturating_sub(ways.len());
        ways.extend(known.take(room).map(|(place, _)| (place.0.clone(), place)));
        ways
    }

    /// The way somewhere, as somebody tells it.
    fn directions(who: &Identity, from: Geodetic, to: Option<&Place>) -> String {
        match to {
            Some((name, place)) => {
                let (bearing_rad, distance_m) = way(from, *place);
                say(
                    who,
                    &Topic::Directions {
                        name,
                        bearing_rad,
                        distance_m,
                    },
                )
            }
            None => say(who, &Topic::NoDirections),
        }
    }

    /// Everything that goes on now, with where it is if it is at one place: what matters most
    /// first, and the nearest of each kind.
    fn happenings(&self, from: Geodetic, seconds: f64) -> Vec<(Happening, Option<(f64, f64)>)> {
        let mut found: Vec<(Happening, Option<(f64, f64)>)> = Vec::new();
        let kind_of = |kind: StageKind| match kind {
            StageKind::Guitar => Some(Happening::Guitar),
            StageKind::Stall => Some(Happening::Market),
            StageKind::Concert => Some(Happening::Band),
            StageKind::Film => Some(Happening::Film),
            StageKind::IceCream => Some(Happening::IceCream),
            // Nobody has to be told of that.
            StageKind::Gate | StageKind::Bar => None,
            StageKind::Sight(off_m) => Some(match seen_from(off_m) {
                Seen::Fire => Happening::Fire,
                Seen::Water => Happening::Water,
                Seen::Hurt => Happening::Hurt,
                _ => Happening::Helpers,
            }),
        };
        let sights = self.sights(&[from.to_ecef()]);
        let on = self.town.concerts_on();
        let stages = sights.into_iter().chain(on);
        found.extend(
            stages.filter_map(|stage| Some((kind_of(stage.kind)?, Some(way(from, stage.at))))),
        );
        let stalls = self
            .town
            .shops
            .iter()
            .filter(|unit| unit.premises == Premises::Stall && unit.is_set_up());
        found.extend(stalls.map(|unit| (Happening::Market, Some(way(from, unit.door)))));
        let plays = self.town.people.iter().filter(|person| person.plays());
        found.extend(plays.map(|person| (Happening::Guitar, Some(way(from, person.place)))));
        found.retain(|(_, way)| way.is_none_or(|(_, away_m)| away_m <= KNOWS_WITHIN_M));
        let weather = self.weather_near(from.to_ecef());
        let outdoors = weather.outdoor_share();
        let goes = self.procession(seconds, outdoors);
        for (is_so, what) in [
            (!self.has_power_at(from), Happening::PowerOut),
            (goes == Some(Procession::Parade), Happening::Parade),
            (matches!(goes, Some(Procession::March(_))), Happening::March),
            (self.has_air_show(seconds, &weather), Happening::AirShow),
            (
                self.fireworks_of(seconds, &weather).is_some(),
                Happening::Fireworks,
            ),
        ] {
            found.extend(is_so.then_some((what, None)));
        }
        let away_m = |way: Option<(f64, f64)>| way.map_or(0.0, |(_, away_m)| away_m);
        found.sort_by(|a, b| a.0.cmp(&b.0).then(away_m(a.1).total_cmp(&away_m(b.1))));
        found.dedup_by_key(|(what, _)| *what);
        for (_, way) in &mut found {
            *way = way.filter(|(_, away_m)| *away_m > RIGHT_HERE_M);
        }
        found
    }

    /// What somebody has to say of the town: its festival, what is short in the shops and which
    /// of them is new. Not everybody cares, unless there is nothing else to tell.
    fn town_talk(
        &self,
        who: &Identity,
        at: Geodetic,
        seconds: f64,
        is_quiet: bool,
    ) -> Option<String> {
        let outdoors = self.weather_near(at.to_ecef()).outdoor_share();
        if let Some(held) = self.festival_held(seconds, outdoors) {
            return Some(held.festival.is_on_words().to_owned());
        }
        if !is_quiet && who.traits.patience < CARES_FOR_SHOPS {
            return None;
        }
        let of_shops = self.town.shop_talk(at, KNOWS_WITHIN_M);
        of_shops.or_else(|| self.festival_told(seconds).map(str::to_owned))
    }

    /// What somebody says of the weather.
    fn weather_told(&self, who: &Identity, at: Geodetic, seconds: f64) -> String {
        let now = self.world_time(seconds);
        let later = |hours: u32| now.plus_seconds(f64::from(hours) * 3_600.0);
        let kinds: Vec<WeatherKind> = (0..=KNOWS_WEATHER_H)
            .map(|hours| self.weather_at(later(hours), at).kind)
            .collect();
        let (outlook, from) = outlook(&kinds, self.weather_model.local_hour(now));
        // Nobody knows it to the minute.
        let clock = from.map(|hours| {
            let hour = self.weather_model.local_hour(later(hours));
            clock_text(hour.round())
        });
        let clock = clock.unwrap_or_default();
        let told = match outlook {
            Outlook::DriesUp(_) => Outlook::DriesUp(&clock),
            Outlook::RainComes(_) => Outlook::RainComes(&clock),
            Outlook::Lifts(_) => Outlook::Lifts(&clock),
            other => other,
        };
        answer(who, &Answer::Weather(told))
    }

    /// Somewhere worth going, as somebody tells it. In the rain it has a roof.
    fn outing_told(&self, who: &Identity, at: Geodetic, seconds: f64) -> String {
        let is_wet = self.weather_at(self.world_time(seconds), at).kind.is_wet();
        let dry = [Goal::Gallery, Goal::Library]
            .into_iter()
            .filter(|_| is_wet)
            .find_map(|goal| self.place_for(goal, at));
        let known = self.known_places(at).into_iter();
        let known = known.filter(|(_, away_m)| (OUTING_M.0..OUTING_M.1).contains(away_m));
        let mut near: Vec<Place> = known.take(OUTINGS).map(|(place, _)| place).collect();
        let turn = who.seed.wrapping_add((seconds / SAME_OUTING_S) as u64);
        let one = (!near.is_empty()).then(|| near.swap_remove((turn % near.len() as u64) as usize));
        let Some((name, place)) = dry.or(one) else {
            return answer(who, &Answer::NoOuting);
        };
        let (bearing_rad, distance_m) = way(at, place);
        answer(
            who,
            &Answer::Outing {
                name: &name,
                bearing_rad,
                distance_m,
            },
        )
    }

    /// What somebody makes of a player.
    fn impression(&self, peer: PeerId, whom: Whom) -> Impression {
        let Some(player) = self.players.get(&peer) else {
            return Impression::default();
        };
        let full = self.character_rules.health.max(1.0);
        let standing = player.attention.standing(&self.town.law);
        Impression {
            is_known: match whom {
                Whom::Street(id) => {
                    let recall = player.regard.recall(self.missions.own_of(id));
                    recall.is_some_and(|recall| recall.times > 1)
                }
                _ => false,
            },
            stance: match whom {
                Whom::Street(id) => self.stance(player, id),
                _ => Stance::Stranger,
            },
            is_wanted: matches!(standing, Standing::Sought(_)),
            is_hurt: player.character.health / full < LOOKS_HURT_BELOW,
            smells: self.smells(peer),
        }
    }

    /// What somebody answers to a question. The other value says whether it tells of facts of
    /// the world, which are never put in other words.
    fn answer_to(
        &self,
        peer: PeerId,
        (whom, asked): (Whom, &Asked),
        question: Question,
        seconds: f64,
    ) -> (String, bool) {
        let who = &asked.who;
        let words = |of: &Answer<'_>| (answer(who, of), false);
        let clock = |at: WorldTime| clock_text(self.weather_model.local_hour(at));
        let now = self.world_time(seconds);
        let hour = self.hour(seconds);
        match question {
            Question::Hello => {
                let topic = match (whom, self.players.get(&peer)) {
                    (Whom::Street(id), Some(player)) => self.greeting_for(player, id, seconds),
                    _ => Topic::Greeting,
                };
                (say(who, &topic), false)
            }
            Question::Goodbye => (say(who, &Topic::Farewell), false),
            Question::HowAreYou => {
                let (topic, day) = match whom {
                    Whom::Street(id) => self.how_is(id, hour, seconds),
                    _ => (Topic::HowAreYou, None),
                };
                let said = say(who, &topic);
                (
                    day.map_or(said.clone(), |day| format!("{said} {day}")),
                    false,
                )
            }
            Question::Name => words(&Answer::Name),
            Question::Work => match whom {
                Whom::Desk(hall) => {
                    let kind = self.town.halls.kind_of(hall);
                    (kind.map_or("", work_at).to_owned(), false)
                }
                Whom::Keeper(_) => (keeps_shop(who).to_owned(), false),
                Whom::Street(_) | Whom::Seat(..) => words(&Answer::Work),
            },
            Question::Home => match whom {
                Whom::Desk(hall) => (self.town.halls.about(hall), true),
                Whom::Seat(hall, _) => {
                    let kind = self.town.halls.kind_of(hall);
                    (sits_in(kind, who.seed >> 11).to_owned(), false)
                }
                Whom::Street(_) | Whom::Keeper(_) => words(&Answer::Home),
            },
            Question::ForWork => {
                let has_some = match whom {
                    Whom::Street(_) | Whom::Keeper(_) => true,
                    Whom::Desk(hall) => self.town.halls.kind_of(hall) == Some(Hall::Office),
                    Whom::Seat(..) => false,
                };
                words(if has_some {
                    &Answer::ForWork
                } else {
                    &Answer::Unknown
                })
            }
            Question::You => words(&Answer::You(self.impression(peer, whom))),
            Question::Weather => (self.weather_told(who, asked.at, seconds), true),
            Question::News => {
                // What they have seen themselves comes first.
                let own = match whom {
                    Whom::Street(id) => self.news_of(id),
                    Whom::Keeper(shop) => self.guest_told(shop, seconds),
                    _ => None,
                };
                let told = own.unwrap_or_else(|| {
                    let on = self.happenings(asked.at, seconds);
                    let is_urgent = on
                        .first()
                        .is_some_and(|(what, _)| *what <= Happening::PowerOut);
                    if !is_urgent
                        && let Some(told) = self.town_talk(who, asked.at, seconds, on.is_empty())
                    {
                        return told;
                    }
                    let first = on.first();
                    let told = first.map_or(Answer::NothingNew, |(what, way)| {
                        Answer::Happening(*what, *way)
                    });
                    answer(who, &told)
                });
                (told, true)
            }
            Question::ToDo => (self.outing_told(who, asked.at, seconds), true),
            Question::Way(goal) => {
                let to = self.place_for(goal.unwrap_or(Goal::Shop), asked.at);
                (Self::directions(who, asked.at, to.as_ref()), true)
            }
            Question::Time => (answer(who, &Answer::Time(&clock(now))), true),
            Question::Tide => {
                let (high, low) = self.tides_after(now);
                let told = match (high, low) {
                    (Some(high), Some(low)) => answer(
                        who,
                        &Answer::Tides {
                            high: &clock(high),
                            low: &clock(low),
                        },
                    ),
                    _ => answer(who, &Answer::Unknown),
                };
                (told, true)
            }
            Question::Sunset => {
                let told = match self.sunset_after(now, asked.at) {
                    Some(at) => answer(who, &Answer::Sunset(&clock(at))),
                    None => answer(who, &Answer::Unknown),
                };
                (told, true)
            }
            Question::Joke => words(&Answer::Joke),
            Question::Thanks => words(&Answer::Welcome),
            Question::Sorry => words(&Answer::Forgiven),
            Question::Insult => words(&Answer::Rebuke),
            Question::Help => words(&Answer::Help),
        }
    }

    /// Whether somebody wants nothing to do with a player.
    fn is_refused(&self, peer: PeerId, whom: Whom) -> bool {
        self.impression(peer, whom).stance == Stance::Wary
    }

    /// Asks a dialogue adapter, if there is one, for better words than the scripted ones.
    fn ask_for_better(
        &mut self,
        peer: PeerId,
        asked: &Asked,
        (words, scripted): (Option<&str>, &str),
        context: &mut ServerContext<'_>,
    ) {
        if !context.ports.dialogue.available() {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let weather = self.weather_at(self.world_time(seconds), asked.at).kind;
        let on = self.happenings(asked.at, seconds);
        let on = on
            .first()
            .map(|(what, way)| answer(&asked.who, &Answer::Happening(*what, *way)));
        let id = context.ports.dialogue.request(DialogueRequest {
            speaker: format!(
                "{}, {} years old, {}",
                asked.who.name, asked.who.age, asked.role
            ),
            situation: format!(
                "It is {} and the weather is: {}. {}",
                clock_text(self.hour(seconds)),
                weather.words(),
                on.unwrap_or_default()
            ),
            player_line: words.map(str::to_owned),
            scripted_fallback: scripted.to_owned(),
            max_characters: MAX_SPEECH,
        });
        // An answer that is still to come would be to an earlier question.
        self.town.asked.retain(|_, other| *other != peer);
        self.town.asked.insert(id, peer);
    }

    /// Opens the list of what somebody can be asked.
    pub(super) fn begin_asking(&mut self, peer: PeerId, whom: Whom, said: Option<String>) {
        let Some(asked) = self.town.asked_one(whom) else {
            return;
        };
        let said = said.unwrap_or_else(|| answer(&asked.who, &Answer::AnythingElse));
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Ask {
                whom,
                page: AskPage::Questions,
                said,
            };
        }
    }

    /// The seat nearest a player with somebody from the town on it, within reach.
    fn sitter_by(&self, player: &Player) -> Option<(Whom, Identity)> {
        let (hall, seat, id) = self.town.halls.sitter_near(player.place)?;
        Some((Whom::Seat(hall, seat), super::identity(id)))
    }

    /// The same for a player on their feet, unless a free seat is nearer: they may sit down.
    fn sitter_before(&self, player: &Player) -> Option<(Whom, Identity)> {
        let (whom, who) = self.sitter_by(player)?;
        let sits = self.town.whereabouts_of(whom)?.to_ecef();
        let away_m = sits.distance(player.place.to_ecef());
        let is_nearest = self
            .seat_away_m(player)
            .is_none_or(|seat_m| away_m < seat_m);
        is_nearest.then_some((whom, who))
    }

    /// What the use control would do beside somebody who sits in a hall or at a table.
    pub(super) fn sitter_prompt(&self, player: &Player) -> Option<String> {
        let (_, who) = self.sitter_before(player)?;
        Some(format!("Press E to talk to {}", given(&who)))
    }

    /// Whoever sits there.
    pub(in crate::play::server) fn sitter_sight(&self, player: &Player) -> Option<Sight> {
        let (whom, _) = self.sitter_before(player)?;
        let at = self.town.whereabouts_of(whom)?;
        Some(Sight::spot(at, 0.0, SITTING_M))
    }

    /// Who sits next to a player who sits: at the same table, on the same bench or beside them.
    pub(in crate::play::server) fn neighbour(&self, player: &Player) -> Option<(Whom, Identity)> {
        let on_the_street = || {
            let person = self.town.person_near(player.place, SITS_BY_M)?;
            Some((Whom::Street(person.id), person.identity.clone()))
        };
        self.sitter_by(player).or_else(on_the_street)
    }

    /// Has a player who sits speak to who sits next to them. Returns whether anybody does.
    pub(in crate::play::server) fn speak_to_neighbour(&mut self, peer: PeerId) -> bool {
        let player = self.players.get(&peer);
        let Some((whom, who)) = player.and_then(|player| self.neighbour(player)) else {
            return false;
        };
        let topic = if self.is_refused(peer, whom) {
            Topic::WaryGreeting
        } else {
            Topic::Greeting
        };
        self.begin_asking(peer, whom, Some(say(&who, &topic)));
        true
    }

    /// The use control beside somebody who sits in a hall or at a table. Returns whether the
    /// press was used up.
    pub(super) fn use_sitter(&mut self, peer: PeerId) -> bool {
        let player = self.players.get(&peer);
        let Some((whom, who)) = player.and_then(|player| self.sitter_before(player)) else {
            return false;
        };
        self.begin_asking(peer, whom, Some(say(&who, &Topic::Greeting)));
        true
    }

    /// The lines of what somebody can be asked.
    pub(super) fn asking_lines_of(&self, whom: Whom, page: AskPage, said: &str) -> Vec<String> {
        let Some(asked) = self.town.asked_one(whom) else {
            return Vec::new();
        };
        let heading = match whom {
            Whom::Street(_) | Whom::Seat(..) => asked.who.name.clone(),
            Whom::Desk(hall) => {
                let name = self
                    .town
                    .halls
                    .desk_of(hall)
                    .map_or("", |(_, name, ..)| name);
                format!("{}, {name}", given(&asked.who))
            }
            Whom::Keeper(shop) => {
                let unit = self.town.shops.get(shop);
                let name = unit.map_or("", |unit| unit.shop.name.as_str());
                format!("{}, {name}", given(&asked.who))
            }
        };
        let mut lines = vec![heading];
        lines.extend(in_lines(said));
        match page {
            AskPage::Questions => {
                let here = match whom {
                    Whom::Desk(_) => "6 What is this place?",
                    Whom::Seat(..) => "6 What brings you here?",
                    Whom::Street(_) | Whom::Keeper(_) => "6 Do you live near here?",
                };
                let leaves = match whom {
                    Whom::Seat(..) => "0 Leave",
                    _ => "9 Back",
                };
                lines.extend(
                    [
                        "1 What do you do?",
                        "2 What will the weather be like?",
                        "3 What is going on around here?",
                        "4 How do I get somewhere?",
                        "5 What is there to do here?",
                        here,
                        "7 What do you think of me?",
                        OWN_WORDS,
                        leaves,
                    ]
                    .map(str::to_owned),
                );
            }
            AskPage::Ways => {
                let ways = self.ways_from(asked.at);
                let ways = (1..).zip(&ways);
                lines.extend(ways.map(|(number, (words, _))| format!("{number} {words}")));
                lines.push("9 Back".to_owned());
            }
        }
        lines
    }

    /// Acts on a line chosen from what somebody can be asked.
    pub(super) fn choose_asking_of(
        &mut self,
        peer: PeerId,
        (whom, page): (Whom, AskPage),
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        const BACK: usize = 8;
        let Some(asked) = self.town.asked_one(whom) else {
            return;
        };
        if line == BACK {
            match page {
                AskPage::Ways => self.begin_asking(peer, whom, None),
                AskPage::Questions => self.leave_asking(peer, whom, &asked.who),
            }
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let question = match (page, line) {
            (AskPage::Ways, _) => {
                let ways = self.ways_from(asked.at);
                let Some((_, place)) = ways.get(line) else {
                    return;
                };
                let told = Self::directions(&asked.who, asked.at, Some(place));
                self.show_answer(peer, whom, &asked, (told, false), context);
                return;
            }
            (AskPage::Questions, 0) => Question::Work,
            (AskPage::Questions, 1) => Question::Weather,
            (AskPage::Questions, 2) => Question::News,
            (AskPage::Questions, 3) => {
                if !self.is_refused(peer, whom)
                    && let Some(player) = self.players.get_mut(&peer)
                {
                    player.panel = Panel::Ask {
                        whom,
                        page: AskPage::Ways,
                        said: "Where do you want to go?".to_owned(),
                    };
                    return;
                }
                Question::Way(None)
            }
            (AskPage::Questions, 4) => Question::ToDo,
            (AskPage::Questions, 5) => Question::Home,
            (AskPage::Questions, 6) => Question::You,
            _ => return,
        };
        let told = self.answered(peer, (whom, &asked), question, seconds);
        self.show_answer(peer, whom, &asked, told, context);
    }

    /// The answer to a question, or a refusal, and whether it may be put in other words.
    fn answered(
        &self,
        peer: PeerId,
        (whom, asked): (Whom, &Asked),
        question: Question,
        seconds: f64,
    ) -> (String, bool) {
        if self.is_refused(peer, whom) && question != Question::Goodbye {
            return (say(&asked.who, &Topic::Refusal), false);
        }
        let (told, is_fact) = self.answer_to(peer, (whom, asked), question, seconds);
        (told, !is_fact)
    }

    /// Shows what somebody answered to a line chosen from the list.
    fn show_answer(
        &mut self,
        peer: PeerId,
        whom: Whom,
        asked: &Asked,
        (told, may_reword): (String, bool),
        context: &mut ServerContext<'_>,
    ) {
        self.town.asking_watch.answered += 1;
        if may_reword {
            self.ask_for_better(peer, asked, (None, &told), context);
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let before = match &player.panel {
            Panel::Ask { said, .. } => said.as_str(),
            _ => "",
        };
        let said = again(&asked.who, before, told);
        player.panel = Panel::Ask {
            whom,
            page: AskPage::Questions,
            said,
        };
    }

    /// Goes back to the list from which somebody was asked.
    fn leave_asking(&mut self, peer: PeerId, whom: Whom, who: &Identity) {
        let said = answer(who, &Answer::AnythingElse);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.panel = match whom {
            Whom::Street(person) => Panel::Talk { person, said },
            Whom::Desk(hall) => Panel::Hall {
                hall,
                asks: None,
                said,
            },
            Whom::Keeper(shop) => Panel::Shop {
                shop,
                said: String::new(),
                page: 0,
                doing: super::AtCounter::Asking,
            },
            Whom::Seat(..) => Panel::Closed,
        };
    }

    /// Whom a player talks with, if what they type is meant for somebody.
    fn talks_with(player: &Player) -> Option<Whom> {
        match &player.panel {
            Panel::Ask { whom, .. } => Some(*whom),
            Panel::Talk { person, .. } => Some(Whom::Street(*person)),
            Panel::Hall {
                hall, asks: None, ..
            } => Some(Whom::Desk(*hall)),
            Panel::Shop { shop, .. } => Some(Whom::Keeper(*shop)),
            _ => None,
        }
    }

    /// Answers what players have typed to whom they talk with, and says who does so now.
    ///
    /// A recording of play holds the controls of the players and no words, so an answer changes
    /// what is said and nothing else: neither the list nor the world.
    pub(super) fn step_asking(&mut self, context: &mut ServerContext<'_>) {
        let typed = context.world.remove_resource::<SaidInTalk>();
        for (peer, words) in typed.unwrap_or_default().0 {
            self.answer_words(peer, &words, context);
        }
        let talking = self.players.iter();
        let talking = talking.filter(|(_, player)| Self::talks_with(player).is_some());
        let now = InTalk(talking.map(|(peer, _)| *peer).collect());
        if context.world.resource::<InTalk>() != Some(&now) {
            context.world.insert_resource(now);
        }
        context.world.insert_resource(self.town.asking_watch);
    }

    /// Answers a line a player typed.
    fn answer_words(&mut self, peer: PeerId, words: &str, context: &mut ServerContext<'_>) {
        let whom = self.players.get(&peer).and_then(Self::talks_with);
        let Some((whom, asked)) = whom.and_then(|whom| Some((whom, self.town.asked_one(whom)?)))
        else {
            return;
        };
        let seconds = context.clock.simulated_seconds();
        let plain = plain_words(words);
        let understood = understand(words);
        let place = matches!(understood, None | Some(Question::Way(_)))
            .then(|| self.named_place(&plain, understood, asked.at))
            .flatten();
        let (told, may_reword) = match (place, understood) {
            (Some(_), _) if self.is_refused(peer, whom) => (say(&asked.who, &Topic::Refusal), true),
            (Some(place), _) => (Self::directions(&asked.who, asked.at, Some(&place)), false),
            (None, Some(question)) => self.answered(peer, (whom, &asked), question, seconds),
            (None, None) => {
                self.town.asking_watch.puzzled += 1;
                (answer(&asked.who, &Answer::Puzzled), true)
            }
        };
        self.town.asking_watch.answered += 1;
        self.town.asking_watch.typed += 1;
        if self.town.asking_watch.typed == 1 {
            // Once is enough to say that it works; what is said stays between the two.
            let line = "a player says something to somebody in their own words";
            context.ports.telemetry.log(Severity::Info, "play", line);
        }
        if may_reword {
            self.ask_for_better(peer, &asked, (Some(words), &told), context);
        } else {
            self.town.asked.retain(|_, other| *other != peer);
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        if let Panel::Ask { said, .. }
        | Panel::Talk { said, .. }
        | Panel::Hall { said, .. }
        | Panel::Shop { said, .. } = &mut player.panel
        {
            *said = again(&asked.who, said, told);
        }
    }

    /// The place that plain words name, unless they ask for the nearest of a kind.
    fn named_place(
        &self,
        plain: &str,
        understood: Option<Question>,
        from: Geodetic,
    ) -> Option<Place> {
        let stops = self.known_places(from).into_iter().map(|(place, _)| place);
        let mut places: Vec<Place> = stops.collect();
        places.extend(self.config.tram_stations.iter().cloned());
        places.extend(self.town.shop_doors());
        let place = named(plain, places)?;
        let asks_for_a_kind = matches!(understood, Some(Question::Way(Some(_))));
        let is_whole = plain.contains(&plain_words(&place.0));
        // "The nearest library" is no shop that has "library" in its name.
        (is_whole || !asks_for_a_kind || goal_of(plain).is_none()).then_some(place)
    }
}

/// What somebody says who may just have said the same.
fn again(who: &Identity, before: &str, told: String) -> String {
    if before.ends_with(&told) && !told.ends_with('?') {
        format!("{} {told}", answer(who, &Answer::SaidBefore))
    } else {
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_agents::compass_words;

    fn at(latitude: f64, longitude: f64) -> Geodetic {
        Geodetic::from_degrees(latitude, longitude, 0.0)
    }

    #[test]
    fn the_weather_to_come_is_told_by_what_changes() {
        use WeatherKind::{Clear, Fog, Rain, Storm};
        assert_eq!(outlook(&[Clear; 5], 12.0), (Outlook::Fine, None));
        assert_eq!(outlook(&[Clear; 5], 23.0), (Outlook::FineNight, None));
        assert_eq!(outlook(&[Rain; 5], 12.0), (Outlook::StaysWet, None));
        assert_eq!(
            outlook(&[Rain, Rain, Clear], 12.0),
            (Outlook::DriesUp(""), Some(2))
        );
        assert_eq!(
            outlook(&[Clear, Clear, Clear, Rain], 12.0),
            (Outlook::RainComes(""), Some(3))
        );
        assert_eq!(outlook(&[Fog, Clear], 8.0), (Outlook::Lifts(""), Some(1)));
        assert_eq!(outlook(&[Storm, Clear], 8.0), (Outlook::Storm, None));
    }

    #[test]
    fn a_place_is_found_by_its_name_or_by_a_word_only_it_has() {
        let places = || {
            vec![
                ("Santa Monica Pier".to_owned(), at(34.011, -118.495)),
                ("Santa Monica Beach".to_owned(), at(34.01, -118.498)),
                ("Getty Villa".to_owned(), at(34.044, -118.565)),
            ]
        };
        let name = |words: &str| named(&plain_words(words), places()).map(|(name, _)| name);
        assert_eq!(
            name("Where's the pier?").as_deref(),
            Some("Santa Monica Pier")
        );
        assert_eq!(
            name("santa monica beach").as_deref(),
            Some("Santa Monica Beach")
        );
        assert_eq!(name("the Getty?").as_deref(), Some("Getty Villa"));
        assert_eq!(name("is this Santa Monica"), None);
    }

    #[test]
    fn what_is_said_is_cut_between_sentences() {
        let said =
            "Try Blue Wave Coffee. It's about 400 metres north-east of here. You can't miss it.";
        let lines = in_lines(said);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines.join(" "), said);
        assert_eq!(in_lines("Yes?"), ["Yes?"]);
        assert_eq!(in_lines(""), [""]);
        assert_eq!(
            compass_words(way(at(34.0, -118.5), at(34.01, -118.5)).0),
            "north"
        );
    }

    #[test]
    fn what_an_adapter_writes_is_shown_on_one_line_and_never_as_a_choice() {
        assert_eq!(
            presentable("  Hello\nthere ").as_deref(),
            Some("Hello there")
        );
        assert_eq!(presentable("1 Buy").as_deref(), Some("\"1 Buy\""));
        assert_eq!(presentable(" \n "), None);
        let long = "a".repeat(900);
        assert_eq!(presentable(&long).map(|line| line.len()), Some(160));
    }

    /// Every line that people say when they are asked, by somebody whose name is `NAME`.
    fn everything_said() -> Vec<String> {
        let mut rng = ow_math::SeededRng::new(9);
        let mut lines: Vec<String> = Vec::new();
        lines.extend(super::super::parties::everything_said_of_company());
        lines.extend(super::super::tenancy::everything_said_of_shops());
        lines.extend(crate::play::server::guessing::everything_asked());
        lines.extend(super::super::overheard::everything_said_by_the_living());
        let hurts = Impression {
            is_hurt: true,
            ..Impression::default()
        };
        let smells = Impression {
            smells: true,
            ..Impression::default()
        };
        let is_wanted = Impression {
            is_wanted: true,
            ..Impression::default()
        };
        let of = |stance| Impression {
            stance,
            ..Impression::default()
        };
        let way = Some((1.0, 350.0));
        let mut asked = vec![
            Answer::Name,
            Answer::Work,
            Answer::Home,
            Answer::You(hurts),
            Answer::You(smells),
            Answer::You(is_wanted),
            Answer::You(Impression {
                is_known: true,
                ..Impression::default()
            }),
            Answer::You(of(Stance::Wary)),
            Answer::You(of(Stance::Stranger)),
            Answer::You(of(Stance::Friend)),
            Answer::NothingNew,
            Answer::Outing {
                name: "7",
                bearing_rad: 1.0,
                distance_m: 900.0,
            },
            Answer::NoOuting,
            Answer::Time("12:30"),
            Answer::Tides {
                high: "8:15",
                low: "14:20",
            },
            Answer::Sunset("17:40"),
            Answer::ForWork,
            Answer::Joke,
            Answer::Welcome,
            Answer::Forgiven,
            Answer::Rebuke,
            Answer::Help,
            Answer::Puzzled,
            Answer::Unknown,
            Answer::SaidBefore,
            Answer::AnythingElse,
        ];
        asked.extend(
            [
                Outlook::StaysWet,
                Outlook::DriesUp("15:00"),
                Outlook::RainComes("15:00"),
                Outlook::Storm,
                Outlook::Lifts("11:00"),
                Outlook::Fog,
                Outlook::Hot,
                Outlook::HotWind,
                Outlook::Grey,
                Outlook::Fine,
                Outlook::FineNight,
            ]
            .map(Answer::Weather),
        );
        use Happening as H;
        for what in [
            H::Fire,
            H::Hurt,
            H::Water,
            H::Helpers,
            H::PowerOut,
            H::Parade,
            H::Fireworks,
            H::Band,
            H::Film,
            H::Market,
            H::Guitar,
            H::IceCream,
        ] {
            asked.extend([Answer::Happening(what, way), Answer::Happening(what, None)]);
        }
        for _ in 0..400 {
            let mut who = ow_agents::identity(rng.next_u64());
            who.name = "7 7".to_owned();
            lines.extend(asked.iter().map(|asked| answer(&who, asked)));
            lines.push(keeps_shop(&who).to_owned());
        }
        for hall in Hall::ALL {
            lines.push(work_at(hall).to_owned());
            lines.extend((0..2).map(|which| sits_in(Some(hall), which).to_owned()));
        }
        lines.extend((0..2).map(|which| sits_in(None, which).to_owned()));
        for line in ["This is 7. We never close.", MORE, OWN_WORDS] {
            lines.push(line.to_owned());
        }
        lines.push("This is 7. We are open from 9 to 17.".to_owned());
        lines.push("Press E to talk to 7. Move to get up".replace(" E ", " 7 "));
        lines.push("As I said. I'm a nurse. Mostly it is feet and sunburn.".to_owned());
        lines
    }

    #[test]
    fn everything_people_say_is_in_every_book() {
        use crate::settings::Language;
        // As the panel cuts it, or on one line.
        let lines: BTreeSet<String> = everything_said()
            .into_iter()
            .flat_map(|said| in_lines(&said).into_iter().chain([said]))
            .collect();
        assert!(lines.len() > 150, "{}", lines.len());
        let is_missed = |line: &&String| {
            let arabic = Language::Arabic.line(line);
            let has_words = line.contains(char::is_alphabetic);
            arabic.contains(|letter: char| letter.is_ascii_alphabetic())
                || (has_words && Language::Spanish.line(line) == **line)
        };
        let missed: Vec<&String> = lines.iter().filter(is_missed).collect();
        assert!(missed.is_empty(), "{missed:#?}");
    }
}
