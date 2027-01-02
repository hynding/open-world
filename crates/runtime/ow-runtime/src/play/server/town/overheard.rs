//! What can be overheard: what two who stop to talk say to each other, those who walk together,
//! and the keeper of a shop and whoever is there every day. Whoever is near enough reads it.

use super::{Person, Town, apart, given};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_agents::{Roots, SmallTalk, Talker, Tie, small_talk, the_usual, tie_between};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use ow_sound::NoiseKind;

/// How far apart two set out who live next to each other, in metres.
const NEXT_DOOR_M: f64 = 70.0;
/// How long two who know each other from around the place talk, at least and at most, in seconds.
const TALKS_S: (f64, f64) = (12.0, 24.0);
/// How long it takes two who have met until the first says something, in seconds.
const BEGINS_AFTER_S: f64 = 1.6;
/// The most that those who walk together say at a time.
const MOST_ON_THE_WAY: usize = 4;
/// Nobody says a thing for a player farther off than this many times what can be heard.
const MINDS_TIMES: f64 = 2.5;
/// How long somebody who comes into a shop may take to stand at the counter, in seconds.
const COMES_IN_S: f64 = 40.0;
/// Mixed into the number of whoever leads, for when they next say something.
const COMPANY_SALT: u64 = 0x636f_6d70;

/// Who says something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Voice {
    /// Somebody on the street or in a shop.
    Person(u64),
    /// Whoever keeps the shop of an index.
    Keeper(usize),
}

/// A talk as it goes on.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    who: [Voice; 2],
    talk: SmallTalk,
    /// How many lines have been said, and how long it is until the next, in seconds.
    said: usize,
    next_s: f64,
    /// How much longer they may take to begin, in seconds.
    waits_s: f64,
}

/// Talks that can be overheard.
#[derive(Debug, Clone, Default)]
pub(super) struct Overheard {
    now: Vec<Row>,
    /// Who walks with others and when they have said enough to be still for a while, in seconds
    /// of play.
    still: Vec<(u64, f64)>,
    /// Who has just gone into the shop of an index where they are every day.
    pub(super) guests: Vec<(u64, usize)>,
    /// How many talks have begun.
    turns: u64,
    pub(super) watch: OverheardWatch,
}

/// What could be overheard, for checks and tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverheardWatch {
    /// How many talks of two who met there have been with something said in them.
    pub talks: u32,
    /// How many of those were of people who walk together.
    pub on_the_way: u32,
    /// How many were of a keeper and somebody who comes in every day.
    pub at_counters: u32,
    /// How many lines were said.
    pub said: u32,
    /// How many of them a player heard.
    pub heard: u32,
}

impl Person {
    fn roots(&self) -> Roots {
        Roots {
            id: self.id,
            shop: self.ways.usual.as_ref().map(|(_, number, _)| *number),
        }
    }

    fn talker(&self) -> Talker<'_> {
        Talker {
            who: &self.identity,
            news: self.news.map(|news| (news.what, news.is_told)),
        }
    }
}

impl Town {
    /// What two people on the street are to each other, if anything.
    pub(super) fn tie_of(&self, one: &Person, other: &Person) -> Option<Tie> {
        if self.living.goals < 0.5 {
            let knows = self.daily.talks_with(one.id, other.id);
            return knows.map(|_| Tie::Friends);
        }
        let lives_near = match (one.ways.from, other.ways.from) {
            (Some(from), Some(there)) => from.distance(there) < NEXT_DOOR_M,
            _ => false,
        };
        let is_known = self.daily.talks_with(one.id, other.id).is_some();
        tie_between(one.roots(), other.roots(), lives_near, is_known)
    }

    /// How long two people stop to talk who come near each other, in seconds, if they do.
    pub(super) fn talks_for_s(&self, one: &Person, other: &Person) -> Option<f64> {
        if let Some(for_s) = self.daily.talks_with(one.id, other.id) {
            return Some(for_s);
        }
        self.tie_of(one, other)?;
        let (first, second) = (one.id.min(other.id), one.id.max(other.id));
        Some(
            SeededRng::new(first)
                .fork(second)
                .range(TALKS_S.0, TALKS_S.1),
        )
    }

    /// Has two who have stopped for each other for so many seconds say something.
    pub(super) fn begin_talk(&mut self, who: [u64; 2], for_s: f64) {
        let speaks_s = self.living.speaks_for_s.max(0.5);
        let most = (for_s / speaks_s).floor().max(2.0) as usize;
        self.talk_between(who, None, most);
    }

    fn talk_between(&mut self, who: [u64; 2], tie: Option<Tie>, most: usize) -> bool {
        if self.living.overheard_within_m <= 0.0 {
            return false;
        }
        let [one, other] = who.map(|id| self.people.iter().find(|person| person.id == id));
        let (Some(one), Some(other)) = (one, other) else {
            return false;
        };
        let Some(tie) = tie.or_else(|| self.tie_of(one, other)) else {
            return false;
        };
        let turn = self.overheard.turns;
        let talk = small_talk((one.talker(), other.talker()), tie, self.today, turn, most);
        self.overheard.turns += 1;
        self.overheard.now.push(Row {
            who: who.map(Voice::Person),
            talk,
            said: 0,
            next_s: BEGINS_AFTER_S,
            waits_s: 0.0,
        });
        self.overheard.watch.talks += 1;
        true
    }

    /// Has those who walk together near one of `players` say something now and then.
    fn talk_on_the_way(&mut self, players: &[DVec3], seconds: f64) {
        let rules = self.living;
        let every_s = rules.company_talks_every_s;
        if every_s <= 0.0 {
            return;
        }
        let within_m = rules.overheard_within_m * MINDS_TIMES;
        self.overheard
            .still
            .retain(|(_, until_s)| *until_s > seconds);
        let mut begin = Vec::new();
        for person in &self.people {
            let Some(leads) = person.beside() else {
                continue;
            };
            let at = person.place.to_ecef();
            let is_taken = |id: u64| {
                self.overheard.still.iter().any(|(who, _)| *who == id)
                    || begin.iter().any(|[who, _]: &[u64; 2]| *who == id)
            };
            if is_taken(leads)
                || !players.iter().any(|eye| eye.distance(at) < within_m)
                || person.is_indoors()
            {
                continue;
            }
            begin.push([leads, person.id]);
        }
        for who in begin {
            let turn = self.overheard.turns;
            let mut rng = SeededRng::new(who[0] ^ COMPANY_SALT).fork(turn);
            let until_s = seconds + every_s * rng.range(0.6, 1.4);
            self.overheard.still.push((who[0], until_s));
            let who = if rng.chance(0.5) {
                who
            } else {
                [who[1], who[0]]
            };
            if self.talk_between(who, Some(Tie::Together), MOST_ON_THE_WAY) {
                self.overheard.watch.on_the_way += 1;
            }
        }
    }

    /// Has the keepers of shops greet those who have just come in as they do every day.
    fn greet_guests(&mut self) {
        for (id, shop) in std::mem::take(&mut self.overheard.guests) {
            let person = self.people.iter().find(|person| person.id == id);
            let (Some(person), Some(unit)) = (person, self.shops.get(shop)) else {
                continue;
            };
            self.overheard.now.push(Row {
                who: [Voice::Keeper(shop), Voice::Person(id)],
                talk: the_usual(&unit.keeper, &person.identity, self.today),
                said: 0,
                next_s: 0.8,
                waits_s: COMES_IN_S,
            });
            self.overheard.watch.at_counters += 1;
        }
    }

    /// Who speaks and where they are, if they are still at it with the other one.
    fn voice(&self, voice: Voice, with: Voice) -> Option<(String, Geodetic, bool)> {
        match (voice, with) {
            (Voice::Keeper(shop), _) => {
                let unit = self.shops.get(shop)?;
                Some((given(&unit.keeper).to_owned(), unit.counter, true))
            }
            (Voice::Person(id), _) => {
                let person = self.people.iter().find(|person| person.id == id)?;
                let (is_at_it, is_there) = match with {
                    Voice::Keeper(_) => {
                        let visit = person.visit()?;
                        (true, visit.is_there())
                    }
                    Voice::Person(other) => {
                        let goes_with = person.chats_with() == Some(other)
                            || person.beside() == Some(other)
                            || (self.people.iter())
                                .any(|it| it.id == other && it.beside() == Some(id));
                        (goes_with, true)
                    }
                };
                let is_calm = person.composure == ow_agents::Composure::Calm;
                (is_at_it && is_calm)
                    .then(|| (given(&person.identity).to_owned(), person.place, is_there))
            }
        }
    }
}

impl PlayServer {
    /// Goes on with what people say to each other for `dt` seconds.
    pub(super) fn step_overheard(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.living;
        let seconds = context.clock.simulated_seconds();
        let places = self.players.values().map(|player| player.place.to_ecef());
        let players: Vec<DVec3> = places.collect();
        self.town.talk_on_the_way(&players, seconds);
        self.town.greet_guests();
        let mut going = Vec::new();
        for mut row in std::mem::take(&mut self.town.overheard.now) {
            let [one, other] = row.who;
            let (Some(first), Some(second)) =
                (self.town.voice(one, other), self.town.voice(other, one))
            else {
                continue;
            };
            if !first.2 || !second.2 {
                row.waits_s -= dt;
                if row.waits_s > 0.0 {
                    going.push(row);
                }
                continue;
            }
            row.next_s -= dt;
            if row.next_s <= 0.0 {
                let Some((is_first, line)) = row.talk.lines.get(row.said) else {
                    continue;
                };
                let (name, at, _) = if *is_first { &first } else { &second };
                let kind = if line.ends_with('?') {
                    NoiseKind::Asks
                } else {
                    NoiseKind::Says
                };
                let within_m = rules.overheard_within_m;
                let was_heard = self.says_aloud((name, *at), line, kind, within_m, seconds);
                let watch = &mut self.town.overheard.watch;
                watch.said += 1;
                watch.heard += u32::from(was_heard);
                row.said += 1;
                row.next_s = rules.speaks_for_s.max(0.5);
            }
            going.push(row);
        }
        self.town.overheard.now = going;
        context.world.insert_resource(self.town.overheard.watch);
    }

    /// Has somebody of a name say something at a place. Every player who stands within `within_m`
    /// metres and is told nothing else reads it. Returns whether anybody did.
    pub(super) fn says_aloud(
        &mut self,
        (name, at): (&str, Geodetic),
        line: &str,
        kind: NoiseKind,
        within_m: f64,
        seconds: f64,
    ) -> bool {
        let said = format!("{name}: {line}");
        let mut was_heard = false;
        for player in self.players.values_mut() {
            let (away_m, up_m) = apart(player.place, at);
            // What is said to the player themselves comes first.
            let is_quiet = (player.said.as_ref()).is_none_or(|(_, until_s)| *until_s < seconds);
            if away_m < within_m
                && up_m.abs() < 3.0
                && is_quiet
                && player.panel == super::Panel::Closed
            {
                player.said = Some((said.clone(), seconds + super::quarrels::SHOWN_S));
                was_heard = true;
            }
        }
        if was_heard {
            self.noise.make(kind, at.to_ecef(), 0.0);
        }
        was_heard
    }
}

/// Everything people say of what they live through, feel, want and remember, for the phrase
/// books.
#[cfg(test)]
pub(super) fn everything_said_by_the_living() -> Vec<String> {
    use ow_agents::{
        Activity, DayPart, Deed, Event, Expected, Habit, Mood, Purpose, Recall, Seen, Topic,
        bound_line, exclaims, regular_line, say, small_thing,
    };
    let mut rng = SeededRng::new(31);
    let mut lines: Vec<String> = Vec::new();
    // What is read with the name of who says it.
    let mut aloud: Vec<String> = Vec::new();
    let when = [Expected::Later("8:15"), Expected::Now, Expected::Been];
    lines.extend(when.map(|when| regular_line("7", when)));
    let news: Vec<Option<(Seen, bool)>> = Seen::ALL
        .into_iter()
        .flat_map(|what| [Some((what, false)), Some((what, true))])
        .chain([None])
        .collect();
    let deeds = [
        None,
        Some(Deed::Harmed),
        Some(Deed::Held),
        Some(Deed::Saw),
        Some(Deed::Helped),
        Some(Deed::Served),
    ];
    for turn in 0..240_u64 {
        let [who, other] = [0, 1].map(|_| {
            let mut who = ow_agents::identity(rng.next_u64());
            who.name = "7 7".to_owned();
            who
        });
        let day = turn as i64;
        for tie in Tie::ALL {
            let news = news[turn as usize % news.len()];
            let (one, them) = (
                Talker { who: &who, news },
                Talker {
                    who: &other,
                    news: None,
                },
            );
            let talk = small_talk((one, them), tie, day, turn, 9);
            aloud.extend(talk.lines.into_iter().map(|(_, line)| line));
        }
        let usual = the_usual(&who, &other, day).lines;
        aloud.extend(usual.into_iter().map(|(_, line)| line));
        aloud.extend(Event::ALL.map(|event| exclaims(&who, event).to_owned()));
        lines.extend(small_thing(&who, day).map(|(_, line)| line.to_owned()));
        for (purpose, name) in [
            (Purpose::Home, None),
            (Purpose::Away, None),
            (Purpose::Away, Some("7")),
            (Purpose::Errand, Some("7")),
            (Purpose::Habit, Some("7")),
        ] {
            let hour = [8.0, 12.5, 15.5, 19.0][(turn % 4) as usize];
            let (activity, habit) = (Activity::Commute, Some(Habit { hour }));
            lines.extend(bound_line(&who, purpose, name, activity, habit));
        }
        assert!(DayPart::of(8.0) != DayPart::of(19.0));
        let mut topics = vec![];
        for mood in Mood::ALL {
            topics.push(Topic::Feeling(mood));
            topics.extend([false, true].map(|is_wet| Topic::GreetingNow {
                hour: (turn % 24) as f64,
                is_wet,
                mood,
                turn,
            }));
        }
        for deed in deeds {
            aloud.extend([0, 1, 5, 40].map(|days_ago| {
                let times = (turn % 7) as u32;
                let recall = Recall {
                    days_ago,
                    times,
                    deed,
                };
                say(&who, &Topic::GreetingAgain(recall))
            }));
        }
        topics.extend(news.iter().map(|news| Topic::MyDay {
            activity: Activity::Leisure,
            news: *news,
            has_shopped: false,
        }));
        lines.extend(topics.iter().map(|topic| say(&who, topic)));
    }
    lines.extend(aloud.iter().map(|line| format!("7: {line}")));
    lines.extend(aloud);
    lines.sort();
    lines.dedup();
    lines
}
