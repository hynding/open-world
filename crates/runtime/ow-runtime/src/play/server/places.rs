//! Places that players build and put up while the world runs, and the people of places.
//!
//! What stands is a [`PutUpPlaces`] in the server's world. Whenever that changes, the things
//! that are new or different are put up among the landmarks, and what did not change stays as
//! it is, with whoever stands on it. A place that is changed is whole again.
//!
//! The people a mod puts in the world, be it one the world began with or one put up since,
//! are here too. They stay where they are and say what they have to say to whoever talks to
//! them.

use super::challenges::{device_of, name_of};
use super::landmarks::ground_near;
use super::offered::Sight;
use super::town::guises::{sized, top_of};
use super::{PlayServer, Player};
use crate::mods::{added_by, guise_of, pose_of};
use crate::play::replay::Recording;
use crate::{PlaceAsks, PutUpPlaces, ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_math::Vec3;
use ow_mods::Person;
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, ModShown, Modded, PlaceAsk, PutUp, StandingPlace, place_from};
use std::collections::{BTreeMap, BTreeSet};

/// How long a player across a network waits between two asks, in seconds.
const ASK_EVERY_S: f64 = 1.0;
/// How many of their asks wait for that at most.
const MOST_WAITING: usize = 4;
/// How near somebody has to be to be talked to, and how much further up or down, in metres.
const TALK_WITHIN_M: f64 = 2.2;
const LEVEL_WITHIN_M: f64 = 1.5;
/// How long what they say is shown, in seconds: so much, and more for every letter.
const SAID_S: (f64, f64) = (3.0, 0.06);
/// Where somebody belongs: the mods the world began with, or a place by its number.
type Of = Option<u32>;

/// Somebody whom a mod puts in the world.
struct Somebody {
    of: Of,
    who: Person,
    /// They in the world and where they stand, once the ground there is known.
    stands: Option<(Geodetic, Entity)>,
    body: Option<BodyId>,
    /// How many times they were talked to.
    asked: usize,
}

impl Somebody {
    fn new(of: Of, who: &Person) -> Self {
        Self {
            of,
            who: who.clone(),
            stands: None,
            body: None,
            asked: 0,
        }
    }

    fn leave(self, world: &mut World, physics: &mut dyn PhysicsPort) {
        if let Some((_, entity)) = self.stands {
            world.despawn(entity);
        }
        if let Some(body) = self.body {
            // It was made here and is let go once.
            let _ = physics.remove_body(body);
        }
    }
}

/// What is kept about places between ticks.
#[derive(Default)]
pub(super) struct Places {
    /// The places as they stand, by their numbers, as text.
    up: BTreeMap<u32, StandingPlace>,
    /// The change of the list that `up` was last read from.
    read: Option<u64>,
    /// The feet of their things that are known, by the number of the place and theirs.
    feet: BTreeMap<u32, BTreeMap<u32, f64>>,
    /// The players who know what stands.
    told: BTreeSet<PeerId>,
    people: Vec<Somebody>,
    /// When players across a network may ask again, in seconds of play.
    asks_from_s: BTreeMap<PeerId, f64>,
    /// What they have asked and has not had its turn, in the order it came.
    waiting: Vec<(PeerId, PlaceAsk)>,
    /// What the recording being made says that stands.
    noted: BTreeMap<u32, String>,
}

/// What is known of the places in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlaceWatch {
    /// How many places players have put up.
    pub up: usize,
    /// How many things of those stand, on ground that is known.
    pub standing: usize,
    /// How many people of mods and places are out.
    pub people: usize,
    /// How many people of mods and places have said something.
    pub talked: u32,
}

impl Places {
    /// The places that are up, by their numbers.
    pub(super) fn up(&self) -> impl Iterator<Item = &ow_mods::Mod> {
        self.up.values().map(|it| &it.place)
    }

    /// With the people of the mods the world begins with.
    pub(super) fn new(mods: &[ow_mods::Mod]) -> Self {
        let people = mods.iter().flat_map(|it| &it.things.people);
        Self {
            people: people.map(|who| Somebody::new(None, who)).collect(),
            ..Self::default()
        }
    }

    /// A place as a player is told of it.
    fn shown(it: &StandingPlace, own: bool) -> Vec<u8> {
        Modded::Put(Box::new(PutUp {
            number: it.number,
            by: it.owner.clone(),
            own,
            shown: ModShown {
                id: it.place.id.clone(),
                title: it.place.title.clone(),
                version: it.place.version,
                things_text: it.place.things_text.clone(),
                things: it.place.things.clone(),
                files: Vec::new(),
            },
        }))
        .encode()
    }

    /// What is known of the feet of a place.
    fn feet_of(&self, number: u32) -> Option<Vec<u8>> {
        let feet = self.feet.get(&number)?;
        let feet = feet.iter().map(|(thing, m)| (*thing, *m)).collect();
        Some(Modded::PutFeet { number, feet }.encode())
    }
}

fn send(peer: PeerId, bytes: Vec<u8>, context: &mut ServerContext<'_>) {
    // One that cannot be sent to is on its way out.
    let _ = (context.ports.net).send(peer, Delivery::ReliableOrdered, bytes);
}

fn say(peer: PeerId, words: &str, context: &mut ServerContext<'_>) {
    send(peer, Modded::Said(words.to_owned()).encode(), context);
}

impl PlayServer {
    /// Does what players asked about places, puts up what is new, and has everybody know.
    pub(super) fn step_places(&mut self, context: &mut ServerContext<'_>) {
        let asks = context
            .world
            .resource_mut::<PlaceAsks>()
            .map(|asks| std::mem::take(&mut asks.0))
            .unwrap_or_default();
        if let Some(playback) = &self.playback {
            for (number, text) in playback.places_now() {
                self.place_as_recorded(number, text.as_deref(), context);
            }
        } else {
            for (peer, ask) in asks {
                if self.players.contains_key(&peer) {
                    self.have_wait(peer, ask, context);
                }
            }
            self.take_place_asks(context);
        }
        self.put_up_what_is_new(context);
        self.tell_places(context);
        self.seat_people(context);
        let watch = PlaceWatch {
            up: self.places.up.len(),
            standing: self.places.feet.values().map(BTreeMap::len).sum(),
            people: (self.places.people.iter())
                .filter(|it| it.stands.is_some())
                .count(),
            talked: self.places_talked,
        };
        context.world.insert_resource(watch);
    }

    /// Takes note of what a player asks. Whoever builds sends their place again and again,
    /// and of those that have not had their turn the last is the one that counts.
    fn have_wait(&mut self, peer: PeerId, ask: PlaceAsk, context: &mut ServerContext<'_>) {
        let id_of = |ask: &PlaceAsk| match ask {
            PlaceAsk::Put(text) => text.lines().next().map(str::to_owned),
            PlaceAsk::TakeDown(_) => None,
        };
        let id = id_of(&ask);
        let waiting = &mut self.places.waiting;
        let same = waiting
            .iter_mut()
            .rfind(|(of, it)| *of == peer && id.is_some() && id_of(it) == id);
        if let Some(same) = same {
            same.1 = ask;
        } else if waiting.iter().filter(|(of, _)| *of == peer).count() < MOST_WAITING {
            waiting.push((peer, ask));
        } else {
            say(peer, "Not so fast: ask again in a moment", context);
        }
    }

    /// Does what players asked whose turn it is.
    fn take_place_asks(&mut self, context: &mut ServerContext<'_>) {
        // Whoever plays on their own server does there as they like.
        let is_own = !context.ports.net.capabilities().remote;
        let seconds = context.clock.simulated_seconds();
        for (peer, ask) in std::mem::take(&mut self.places.waiting) {
            let from_s = self.places.asks_from_s.entry(peer).or_insert(0.0);
            if !is_own && seconds < *from_s {
                self.places.waiting.push((peer, ask));
                continue;
            }
            *from_s = seconds + ASK_EVERY_S;
            self.take_place_ask(peer, ask, context);
        }
    }

    fn take_place_ask(&mut self, peer: PeerId, ask: PlaceAsk, context: &mut ServerContext<'_>) {
        let is_own = !context.ports.net.capabilities().remote;
        let (token, moderates) = device_of(peer, context);
        let moderates = moderates || is_own;
        if context.world.resource::<PutUpPlaces>().is_none() {
            context.world.insert_resource(PutUpPlaces::default());
        }
        match ask {
            PlaceAsk::Put(text) => {
                let most = if moderates {
                    ow_session::MOST_PUT_UP
                } else {
                    self.lobby_rules.places_each.max(0.0) as usize
                };
                let name = name_of(peer, context);
                let put = place_from(&text).and_then(|place| {
                    if most == 0 {
                        return Err("Only moderators put places up on this server".to_owned());
                    }
                    if token == 0 && !is_own {
                        return Err(
                            "Putting a place up needs a device this server can tell from others"
                                .to_owned(),
                        );
                    }
                    let map = &place.things.map;
                    let changed = map.taken.len() + map.added.len();
                    if !moderates && changed > self.lobby_rules.places_take.max(0.0) as usize {
                        return Err("The place changes more of the map than this server lets \
                                    players change"
                            .to_owned());
                    }
                    let title = place.title.clone();
                    let list = context.world.resource_mut::<PutUpPlaces>();
                    let Some(list) = list else {
                        return Err("No place can be put up here".to_owned());
                    };
                    let stood =
                        (list.0.iter()).any(|it| it.token == token && it.place.id == place.id);
                    list.0.put(token, &name, place, most)?;
                    Ok((title, stood))
                });
                match put {
                    // Whoever builds sees what they change.
                    Ok((_, stood)) if is_own || stood => {}
                    Ok((title, _)) => {
                        let line = format!("{name} puts up the place \"{title}\"");
                        context.ports.telemetry.log(Severity::Info, "play", &line);
                        say(peer, &format!("{title} is up for everybody here"), context);
                    }
                    Err(problem) => say(peer, &problem, context),
                }
            }
            PlaceAsk::TakeDown(number) => {
                let list = context.world.resource_mut::<PutUpPlaces>();
                let taken = list.map_or(Err("That place is not up any more"), |list| {
                    list.0.take_down(number, token, moderates)
                });
                match taken {
                    Ok(title) => {
                        let line = format!("a player took the place \"{title}\" down");
                        context.ports.telemetry.log(Severity::Info, "play", &line);
                        say(peer, &format!("{title} is not up any more"), context);
                    }
                    Err(problem) => say(peer, problem, context),
                }
            }
        }
    }

    /// Puts a place up, or takes it down, as a recording says.
    fn place_as_recorded(
        &mut self,
        number: u32,
        text: Option<&str>,
        context: &mut ServerContext<'_>,
    ) {
        if context.world.resource::<PutUpPlaces>().is_none() {
            context.world.insert_resource(PutUpPlaces::default());
        }
        let Some(list) = context.world.resource_mut::<PutUpPlaces>() else {
            return;
        };
        list.0
            .set(number, text.and_then(|text| place_from(text).ok()));
    }

    /// Reads what stands from the list, if that has changed.
    fn put_up_what_is_new(&mut self, context: &mut ServerContext<'_>) {
        let list = context.world.resource::<PutUpPlaces>();
        let changes = list.map(|list| list.0.changes());
        if changes.is_none() || changes == self.places.read {
            return;
        }
        self.places.read = changes;
        let now: BTreeMap<u32, StandingPlace> = list
            .map(|list| {
                let places = list.0.iter();
                places.map(|it| (it.number, it.clone())).collect()
            })
            .unwrap_or_default();
        let before = std::mem::take(&mut self.places.up);
        let numbers: BTreeSet<u32> = before.keys().chain(now.keys()).copied().collect();
        for number in numbers {
            let (was, is) = (before.get(&number), now.get(&number));
            if was == is {
                continue;
            }
            let things = |it: Option<&StandingPlace>| {
                it.map(|it| (it.place.title.clone(), it.place.things.clone()))
            };
            if things(was) != things(is) {
                self.mend_place(number, context);
                let added =
                    is.map_or_else(Vec::new, |it| added_by(&it.place.title, &it.place.things));
                let physics = context.ports.physics.as_mut();
                let kept_feet = self.landmarks.put_up(number, added, physics);
                self.places.feet.insert(number, kept_feet);
                self.replace_people(number, is, context);
            }
            let message = is.map_or_else(|| Modded::Down(number).encode(), |_| Vec::new());
            for peer in self.places.told.clone() {
                match is {
                    Some(it) => {
                        let own = self.is_own_place(it, peer, context);
                        send(peer, Places::shown(it, own), context);
                        if let Some(feet) = self.places.feet_of(number) {
                            send(peer, feet, context);
                        }
                    }
                    None => send(peer, message.clone(), context),
                }
            }
            if is.is_none() {
                self.places.feet.remove(&number);
            }
        }
        self.places.up = now;
        self.change_map();
    }

    fn is_own_place(&self, it: &StandingPlace, peer: PeerId, context: &ServerContext<'_>) -> bool {
        let (token, moderates) = device_of(peer, context);
        let is_own = !context.ports.net.capabilities().remote;
        is_own || moderates || token != 0 && it.token == token
    }

    /// Has those people of a place who are still in it stay as they are, and the rest go and
    /// come.
    fn replace_people(
        &mut self,
        number: u32,
        place: Option<&StandingPlace>,
        context: &mut ServerContext<'_>,
    ) {
        let mut before = Vec::new();
        let mut people = Vec::new();
        for it in std::mem::take(&mut self.places.people) {
            if it.of == Some(number) {
                before.push(it);
            } else {
                people.push(it);
            }
        }
        for who in place.iter().flat_map(|it| &it.place.things.people) {
            let same = before.iter().position(|it| {
                // What they say is no reason to go and come back.
                let says = who.says.clone();
                Person {
                    says,
                    ..it.who.clone()
                } == *who
            });
            people.push(match same {
                Some(at) => {
                    let mut it = before.remove(at);
                    it.who = who.clone();
                    it
                }
                None => Somebody::new(Some(number), who),
            });
        }
        for gone in before {
            gone.leave(context.world, context.ports.physics.as_mut());
        }
        self.places.people = people;
    }

    /// Tells players who have come in what stands, and everybody of ground that has just
    /// become known.
    fn tell_places(&mut self, context: &mut ServerContext<'_>) {
        let players = &self.players;
        self.places.told.retain(|peer| players.contains_key(peer));
        self.places
            .asks_from_s
            .retain(|peer, _| players.contains_key(peer));
        self.places
            .waiting
            .retain(|(peer, _)| players.contains_key(peer));
        let mut news: BTreeMap<u32, Vec<(u32, f64)>> = BTreeMap::new();
        for ((number, thing), height_m) in self.landmarks.take_put_feet() {
            news.entry(number).or_default().push((thing, height_m));
        }
        for (number, feet) in news {
            let known = self.places.feet.entry(number).or_default();
            known.extend(feet.iter().copied());
            let message = Modded::PutFeet { number, feet }.encode();
            for peer in &self.places.told {
                send(*peer, message.clone(), context);
            }
        }
        let new: Vec<PeerId> = (self.players.keys())
            .copied()
            .filter(|peer| !self.places.told.contains(peer))
            .collect();
        for peer in new {
            self.places.told.insert(peer);
            for (number, it) in &self.places.up {
                let own = self.is_own_place(it, peer, context);
                send(peer, Places::shown(it, own), context);
                if let Some(feet) = self.places.feet_of(*number) {
                    send(peer, feet, context);
                }
            }
        }
    }

    /// Has the people of mods and places stand where they belong, once the ground is known.
    fn seat_people(&mut self, context: &mut ServerContext<'_>) {
        if self.places.people.iter().all(|it| it.stands.is_some()) {
            return;
        }
        let near: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        let mut people = std::mem::take(&mut self.places.people);
        for it in people.iter_mut().filter(|it| it.stands.is_none()) {
            let who = &it.who;
            let foot = Geodetic::from_degrees(who.at_deg.0, who.at_deg.1, 0.0);
            let Some(ground_m) = ground_near(foot, &near, &self.ground) else {
                continue;
            };
            let place = Geodetic {
                height_m: ground_m + who.raised_m,
                ..foot
            };
            let guise = guise_of(who.looks);
            let rules = &self.character_rules;
            let size = Vec3::new(
                (rules.radius_m * 1.7) as f32,
                rules.height_m as f32,
                (rules.radius_m * 0.9) as f32,
            );
            let size = sized(size, &guise);
            let look = Appearance::Figure {
                kind: pose_of(who.does),
                size,
                color: top_of(&guise),
                ground_drop: 0.0,
                dents: Dents::NONE,
            };
            let transform = Self::person_transform(place, who.facing_deg.to_radians());
            let (entity, _) = spawn_replicated(context.world, transform, look);
            // It has just been made.
            let _ = context.world.insert(entity, guise);
            it.stands = Some((place, entity));
            it.body = self.person_body(context.ports.physics.as_mut(), place, size.y.into());
        }
        self.places.people = people;
    }

    /// Whom of a mod or a place a player could talk to: the nearest who has something to say.
    fn placed_person_near(&self, player: &Player) -> Option<usize> {
        if self.places.people.is_empty()
            || !Self::has_hands_free(player)
            || player.character.mode != Mode::OnFoot
        {
            return None;
        }
        let near = self.places.people.iter().enumerate();
        near.filter(|(_, it)| !it.who.says.is_empty())
            .filter_map(|(index, it)| {
                let (away_m, up_m) = super::town::apart(player.place, it.stands?.0);
                (away_m <= TALK_WITHIN_M && up_m.abs() <= LEVEL_WITHIN_M).then_some((index, away_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Whoever of a place a player could talk to.
    pub(super) fn placed_person_sight(&self, player: &Player) -> Option<Sight> {
        let one = self.places.people.get(self.placed_person_near(player)?)?;
        Some(Sight::Entity(one.stands?.1))
    }

    /// What the use control would do beside somebody of a mod or a place.
    pub(super) fn placed_person_prompt(&self, player: &Player) -> Option<String> {
        let it = self.places.people.get(self.placed_person_near(player)?)?;
        Some(format!("Press E to talk to {}", it.who.shown_name()))
    }

    /// The use control beside somebody of a mod or a place. Returns whether the press was
    /// used up.
    pub(super) fn talk_to_placed_person(&mut self, peer: PeerId, seconds: f64) -> bool {
        let near = (self.players.get(&peer)).and_then(|player| self.placed_person_near(player));
        let Some(it) = near.and_then(|index| self.places.people.get_mut(index)) else {
            return false;
        };
        let line = it.who.says.get(it.asked % it.who.says.len().max(1));
        let words = format!("{}: {}", it.who.shown_name(), line.map_or("", |it| it));
        it.asked += 1;
        self.places_talked += 1;
        if let Some(player) = self.players.get_mut(&peer) {
            let until_s = seconds + SAID_S.0 + SAID_S.1 * words.chars().count() as f64;
            player.said = Some((words, until_s));
        }
        true
    }

    /// Has the next note tell a new recording all that stands.
    pub(super) fn note_places_anew(&mut self) {
        self.places.noted.clear();
    }

    /// Notes in the recording being made what has been put up and taken down in this tick.
    pub(super) fn note_put_up(&mut self, context: &mut ServerContext<'_>) {
        let Some(recording) = context.world.resource_mut::<Recording>() else {
            return;
        };
        let tick = recording.ticks.len() as u64;
        let (up, noted) = (&self.places.up, &mut self.places.noted);
        noted.retain(|number, _| {
            let stands = up.contains_key(number);
            if !stands {
                recording.places.push((tick, *number, None));
            }
            stands
        });
        for (number, it) in up {
            if noted.get(number) != Some(&it.place.text) {
                noted.insert(*number, it.place.text.clone());
                let text = Some(it.place.text.clone());
                recording.places.push((tick, *number, text));
            }
        }
    }
}
