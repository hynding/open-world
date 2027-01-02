//! People hired to come along.
//!
//! Someone hired walks where the player walked, a few steps behind, and
//! carries things for them. They run when they are left behind, get into
//! whatever the player drives or rides that has room for them and out of it
//! again, go with them to a neighbouring server and into a saved game, and go
//! back to their own day when
//! the time paid for is over, when they are told to, or when they have been
//! left too far behind.

use super::super::traffic::PATH_WITHIN_M;
use super::riders::nearest_path;
use super::{Fighter, Panel, Person, Topic, Town, apart, given, offset, on_the_street, say};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::craft::Craft;
use crate::play::server::offered::Sight;
use crate::play::server::{PlayServer, Player};
use crate::spawn_replicated;
use ow_agents::{Composure, Deed, Identity, Stance, Walker};
use ow_character::Mode;
use ow_entity::Entity;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{Transform, hypot};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, KeptCompanion};
use std::collections::{BTreeMap, VecDeque};

/// How near whoever hired them someone stops, in metres.
const KEEPS_BEHIND_M: f64 = 1.7;
/// How much further behind each one more along walks, in metres.
const NEXT_BEHIND_M: f64 = 0.8;
/// How far apart the steps they follow are, in metres.
const STEP_EVERY_M: f64 = 0.6;
/// The most steps they remember: enough for as far as they may be left.
const STEPS_MOST: usize = 600;
/// How far behind they start to run, in metres.
const RUNS_BEYOND_M: f64 = 4.0;
/// How near a car they are to get into it, in metres.
const GETS_IN_WITHIN_M: f64 = 4.5;
/// How near a boat, a submersible or an aeroplane they are to get in.
const GETS_ABOARD_WITHIN_M: f64 = 8.0;
/// How near the middle of a bus, a tram or a train they are to get on.
const GETS_ON_WITHIN_M: f64 = 16.0;
/// How near a player who goes over to a neighbouring server they are to go
/// too, in metres.
const CROSSES_WITHIN_M: f64 = 40.0;
/// How long the way they walk is where no road is near, in metres.
const PACES_M: f64 = 20.0;
/// How far behind the player they stand when they get out, in metres.
const GETS_OUT_BEHIND_M: f64 = 0.9;
/// How near the player must be to talk to someone who is along, in metres.
const TOLD_WITHIN_M: f64 = 3.0;
/// How long a player is told what someone said, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// How far off somebody may be whom a player who died goes on as, in metres.
const SOMEBODY_WITHIN_M: f64 = 400.0;
/// How much higher or lower, in metres.
const SOMEBODY_LEVEL_M: f64 = 40.0;

/// Someone's agreement to come along.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Hired {
    /// Whom they go with.
    by: PeerId,
    /// The second of play it is over.
    until_s: f64,
    /// Where the player walked, the oldest first.
    steps: VecDeque<Geodetic>,
    wants: Wants,
}

/// What somebody wants of the player they have to do with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Wants {
    /// To go along with them for a wage.
    Company,
    /// Only a ride: they wait where they are until the car stands by them.
    Ride,
    /// What they ordered: they wait at their door.
    Order,
    /// The bag that was snatched from them: they wait where they are.
    Bag,
    /// Nothing: they have a part in a mission, which says where they go.
    Part,
    /// To go along with them because they have a part in a mission.
    PartAlong,
}

impl Wants {
    /// Whether they go where the player goes.
    fn goes_along(self) -> bool {
        matches!(self, Self::Company | Self::PartAlong)
    }
}

impl Hired {
    /// What they do with whom, and why, for whoever looks at them closely. `name_of` is what a
    /// player is called.
    pub(super) fn told(&self, name_of: &dyn Fn(PeerId) -> String) -> (String, String) {
        let whom = if self.by == NOBODY {
            "somebody".to_owned()
        } else {
            name_of(self.by)
        };
        match self.wants {
            Wants::Company => (
                format!("goes along with {whom}"),
                "they were hired".to_owned(),
            ),
            Wants::Ride => (
                "waits for a ride".to_owned(),
                format!("{whom} is to take them somewhere"),
            ),
            Wants::Order => (
                "waits at their door".to_owned(),
                format!("{whom} brings what they ordered"),
            ),
            Wants::Bag => (
                "waits where they are".to_owned(),
                format!("their bag was snatched, and {whom} is after it"),
            ),
            Wants::Part => (
                "does what a mission says".to_owned(),
                "they have a part in it".to_owned(),
            ),
            Wants::PartAlong => (
                format!("goes along with {whom}"),
                "they have a part in a mission".to_owned(),
            ),
        }
    }
}

/// Whom somebody goes with who has a part in a mission and goes with nobody:
/// no player has this number.
const NOBODY: PeerId = PeerId(u64::MAX);
/// How far beside a vehicle somebody stands who gets out before the player, in
/// metres, and how slowly it goes by then, in metres per second.
const GETS_OUT_BESIDE_M: f64 = 2.4;
const GETS_OUT_BELOW_M_S: f32 = 0.8;

/// Someone who sits in what whoever hired them drives or rides.
pub(super) struct Passenger {
    person: Person,
    by: PeerId,
}

impl Passenger {
    /// Whoever it is.
    pub(super) fn into_person(self) -> Person {
        self.person
    }

    /// The same, while they sit there.
    pub(super) fn person(&self) -> &Person {
        &self.person
    }

    /// Whoever they sit beside.
    pub(super) fn by(&self) -> PeerId {
        self.by
    }

    /// Whether they are the one with a number.
    pub(super) fn is(&self, id: u64) -> bool {
        self.person.id == id
    }
}

impl Town {
    /// Everybody who is along in something: with whom, what shows them, and
    /// how they look on their feet.
    pub(in crate::play::server) fn aboard(
        &self,
    ) -> impl Iterator<Item = (PeerId, Entity, Appearance)> {
        self.passengers.iter().map(|along| {
            let person = &along.person;
            let look = on_the_street(person.identity.seed, self.person_size);
            (along.by, person.entity, look)
        })
    }
}

/// What a player is in that others can get into.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Carriage {
    /// Where it is.
    place: Geodetic,
    /// How near it someone is to get in, in metres.
    within_m: f64,
    /// How many can go with the player.
    room: usize,
    /// What each of them pays, in cents.
    fare_cents: i64,
}

/// Who is along with players, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CompanyWatch {
    /// How many times someone has been hired.
    pub hired: u32,
    /// Where those who are along on foot are.
    pub along: Vec<Geodetic>,
    /// How many sit in what a player drives or rides.
    pub in_cars: usize,
    /// How many people remember a player for harm, and how many as a
    /// friend.
    pub wary: usize,
    /// See `wary`.
    pub friends: usize,
}

impl Hired {
    /// Notes where the player is, if they have gone a step.
    fn follow(&mut self, player: Geodetic) {
        let gone = self
            .steps
            .back()
            .is_none_or(|last| last.to_ecef().distance(player.to_ecef()) >= STEP_EVERY_M);
        if gone {
            self.steps.push_back(player);
            if self.steps.len() > STEPS_MOST {
                self.steps.pop_front();
            }
        }
    }

    /// Goes `go_m` metres from `at` along the player's steps, and says where
    /// that is and which way they face, as east and north.
    fn step(&mut self, at: Geodetic, mut go_m: f64) -> (Geodetic, (f64, f64)) {
        let mut at = at;
        let mut faces = (0.0, 0.0);
        while let Some(next) = self.steps.front().copied() {
            let frame = LocalFrame::at(at);
            let local = frame.to_local(next.to_ecef());
            let (east, north) = (local.x, -local.z);
            let far = hypot(east, north);
            if far > 1e-6 {
                faces = (east / far, north / far);
            }
            if far > go_m {
                let share = go_m / far;
                let rise_m = (next.height_m - at.height_m) * share;
                at = offset(&frame, east * share, north * share, at.height_m + rise_m);
                break;
            }
            go_m -= far;
            at = next;
            self.steps.pop_front();
        }
        (at, faces)
    }
}

impl Person {
    /// Ends their agreement and sends them back to where they were going.
    pub(super) fn is_let_go(&mut self) {
        self.hired = None;
        self.poses = ow_scenario::Pose::Stands;
        if matches!(self.composure, Composure::Calm | Composure::Fleeing { .. }) {
            self.composure = Composure::Returning;
        }
    }
}

impl Town {
    /// Has everyone whom a player had hired go their own way. Whoever sits in their vehicle
    /// gets out of it as they do when it has gone.
    pub(in crate::play::server) fn lets_all_go(&mut self, peer: PeerId) {
        let hired = |person: &Person| person.hired.as_ref().is_some_and(|hired| hired.by == peer);
        for person in self.people.iter_mut().filter(|person| hired(person)) {
            person.is_let_go();
        }
    }

    /// Takes the person out of the street who walks along there nearest to a place and has
    /// nobody with them, if there is one. Gives the number they are made from, their name,
    /// where they were and the way they faced, in radians clockwise from north.
    pub(in crate::play::server) fn takes_out_nearest(
        &mut self,
        from: Geodetic,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<(u64, String, Geodetic, f64)> {
        let (index, _) = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, person)| person.is_free() && person.beside().is_none())
            .map(|(index, person)| (index, apart(from, person.place)))
            .filter(|(_, (away_m, up_m))| {
                *away_m < SOMEBODY_WITHIN_M && up_m.abs() < SOMEBODY_LEVEL_M
            })
            .min_by(|(_, one), (_, other)| one.0.total_cmp(&other.0))?;
        let mut person = self.people.remove(index);
        person.vanish(physics, world);
        // Nobody else comes to walk there while the player is near.
        let slot = self
            .stretches
            .get_mut(&person.tile)
            .and_then(|list| list.get_mut(person.stretch))
            .and_then(|stretch| stretch.slots.get_mut(person.slot));
        if let Some(slot) = slot {
            slot.out = false;
            slot.has_left = true;
        }
        let name = person.identity.name.clone();
        Some((person.id, name, person.place, person.heading_rad))
    }

    /// Someone hired by a player and near a place.
    fn along_near(&self, peer: PeerId, place: Geodetic) -> Option<&Person> {
        self.people
            .iter()
            .filter(|person| person.is_with(peer) && !person.composure.is_down())
            // Whoever waits for a car, or for their bag, has not come along.
            .filter(|person| {
                person
                    .hired
                    .as_ref()
                    .is_some_and(|it| it.wants == Wants::Company)
            })
            .map(|person| (person, apart(place, person.place)))
            .filter(|(_, (flat, up))| *flat <= TOLD_WITHIN_M && up.abs() <= TOLD_WITHIN_M)
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(person, _)| person)
    }
}

impl Person {
    /// Has them wait where they are for a ride with a player.
    pub(super) fn waits_for(&mut self, peer: PeerId) {
        self.waits(peer, Wants::Ride);
    }

    /// Has them wait where they are for a player to bring back what was snatched from them.
    pub(super) fn waits_robbed(&mut self, peer: PeerId) {
        self.waits(peer, Wants::Bag);
    }

    /// Has them wait at their door for what a player brings them.
    pub(super) fn waits_for_order(&mut self, peer: PeerId) {
        self.waits(peer, Wants::Order);
    }

    /// Has them wait for nobody any more, and be free to do something else at once.
    pub(super) fn is_done_waiting(&mut self) {
        self.hired = None;
    }

    fn waits(&mut self, peer: PeerId, wants: Wants) {
        self.music = None;
        self.hired = Some(Hired {
            by: peer,
            until_s: f64::INFINITY,
            steps: VecDeque::new(),
            wants,
        });
    }

    /// Has them play a part in a mission from now on: going along with a
    /// player, or where the mission has them go.
    pub(super) fn plays_a_part(&mut self, along_with: Option<PeerId>) {
        let wants = match along_with {
            Some(_) => Wants::PartAlong,
            None => Wants::Part,
        };
        self.at_stop = None;
        self.poses = ow_scenario::Pose::Stands;
        self.waits(along_with.unwrap_or(NOBODY), wants);
    }

    /// Whether they have a part in a mission.
    pub(super) fn has_part(&self) -> bool {
        (self.hired.as_ref()).is_some_and(|it| matches!(it.wants, Wants::Part | Wants::PartAlong))
    }

    /// Whether they have one and go where it says, and not where a player
    /// goes.
    pub(super) fn stays_in_part(&self) -> bool {
        self.hired
            .as_ref()
            .is_some_and(|it| it.wants == Wants::Part)
    }

    /// Has them walk to a car at a place, or stand where they are.
    pub(super) fn walks_up_to(&mut self, car: Option<Geodetic>) {
        if let Some(hired) = &mut self.hired {
            hired.steps.clear();
            hired.steps.extend(car);
        }
    }

    /// Whether they go with a player.
    pub(super) fn is_with(&self, peer: PeerId) -> bool {
        self.hired.as_ref().is_some_and(|hired| hired.by == peer)
    }
}

impl Town {
    /// Somebody with a number, on the street or in what a player drives.
    pub(super) fn somebody(&mut self, id: u64) -> Option<&mut Person> {
        let aboard = self.passengers.iter_mut().map(|along| &mut along.person);
        self.people.iter_mut().chain(aboard).find(|it| it.id == id)
    }

    /// Whether somebody with a number sits in what a player drives or rides.
    pub(super) fn sits_along(&self, id: u64) -> bool {
        self.passengers.iter().any(|along| along.is(id))
    }

    /// Takes somebody with a number out of the world, wherever they are.
    pub(super) fn take_away(&mut self, id: u64, world: &mut World, physics: &mut dyn PhysicsPort) {
        for mut person in self.people.extract_if(.., |it| it.id == id) {
            person.vanish(physics, world);
        }
        for mut along in self.passengers.extract_if(.., |it| it.is(id)) {
            along.person.vanish(physics, world);
        }
    }

    /// Puts out someone hired elsewhere beside whoever hired them, who stands
    /// at a place and faces a compass direction in radians. Someone who is
    /// out on the street here already is that one.
    fn comes_along(
        &mut self,
        id: u64,
        hired: Hired,
        (at, facing_rad): (Geodetic, f64),
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let (east, north) = facing_rad.sin_cos();
        let beside = offset(
            &LocalFrame::at(at),
            -east * GETS_OUT_BEHIND_M,
            -north * GETS_OUT_BEHIND_M,
            at.height_m,
        );
        if let Some(person) = self.people.iter_mut().find(|person| person.id == id) {
            if person.hired.is_none() && person.composure == Composure::Calm {
                person.hired = Some(hired);
                person.at_stop = None;
                person.crossing = None;
                person.place = beside;
                person.trail = super::Trail::default();
                person.stand_on(ground);
                person.show(world);
            }
            return;
        }
        let mut person = self.someone_at(id, beside, facing_rad, world);
        person.hired = Some(hired);
        person.stand_on(ground);
        person.show(world);
        self.people.push(person);
    }

    /// How somebody with a number looks out of doors.
    pub(in crate::play::server) fn looks_of(&self, id: u64) -> Appearance {
        on_the_street(id, self.person_size)
    }

    /// Has somebody who was elsewhere go about the town as everyone does, from a place and
    /// facing a compass direction in radians.
    pub(in crate::play::server) fn goes_on(
        &mut self,
        id: u64,
        at: Geodetic,
        facing_rad: f64,
        world: &mut World,
    ) {
        let mut person = self.someone_at(id, at, facing_rad, world);
        if self.stretches.contains_key(&person.tile) {
            // Over to the path first, as from a bus.
            person.at_stop = Some(super::AtStop::Leaving);
        }
        self.people.push(person);
    }

    /// Someone who belongs to no place on the streets, put out at a place.
    /// They walk on from there along the nearest road, or to and fro where
    /// there is none.
    pub(super) fn someone_at(
        &self,
        id: u64,
        at: Geodetic,
        facing_rad: f64,
        world: &mut World,
    ) -> Person {
        self.someone_like(id, id, at, facing_rad, world)
    }

    /// The same, for somebody who is and looks like the one with the number `like`.
    pub(super) fn someone_like(
        &self,
        id: u64,
        like: u64,
        at: Geodetic,
        facing_rad: f64,
        world: &mut World,
    ) -> Person {
        let near = nearest_path(&self.stretches, at.to_ecef(), PATH_WITHIN_M);
        let path = near.and_then(|(tile, number, along_m, forward)| {
            let stretch = self.stretches.get(&tile)?.get(number)?;
            Some((tile, number, along_m, forward, stretch))
        });
        let who = self.life.person(like, self.today);
        let mut walker = Walker {
            along_m: 0.0,
            forward: true,
            side_m: 0.0,
            short_m: (0.0, 0.0),
            speed_m_s: who.walking_m_s,
        };
        let mut way = (
            // No tile that holds roads is as large, so none takes them away.
            TileId::containing(0, at.latitude_rad, at.longitude_rad),
            usize::MAX,
            LocalFrame::at(at),
            vec![(0.0, 0.0), (0.0, PACES_M)],
            (None, None),
        );
        if let Some((tile, number, along_m, forward, stretch)) = path {
            walker.along_m = along_m;
            walker.forward = forward;
            walker.side_m = stretch.side_m;
            walker.short_m = stretch.short_m();
            way = (
                tile,
                number,
                stretch.frame,
                stretch.line.clone(),
                stretch.stops,
            );
        }
        let (tile, stretch, frame, line, stops) = way;
        let (entity, _) = spawn_replicated(
            world,
            PlayServer::person_transform(at, facing_rad),
            on_the_street(like, self.person_size),
        );
        Person {
            owed_s: 0.0,
            id,
            identity: who,
            tile,
            stretch,
            // Nobody's place here is theirs.
            slot: usize::MAX,
            frame,
            line,
            walker,
            stops,
            crossing: None,
            on_pavement: false,
            onward: None,
            ends_met: 0,
            at_stop: None,
            rest: None,
            party: None,
            rested_at: None,
            music: None,
            poses: ow_scenario::Pose::Stands,
            runs: false,
            races: false,
            on_wide_path: false,
            on_path: false,
            heard: None,
            at_market: false,
            home: None,
            been_to: None,
            met: None,
            hailed: None,
            news: None,
            done_with: None,
            place: at,
            heading_rad: facing_rad,
            aside_m: 0.0,
            composure: Composure::Calm,
            thrown: None,
            fall: None,
            ragdoll: None,
            is_ill: false,
            treat: None,
            fighter: Fighter::default(),
            foe: None,
            is_cuffed: false,
            hired: None,
            trail: super::Trail::default(),
            entity,
        }
    }
}

impl PlayServer {
    /// Has someone remember what a player did to them. Nobody goes on with
    /// a player who does them harm.
    pub(in crate::play::server) fn note_deed(&mut self, peer: PeerId, id: u64, deed: Deed) {
        if self.town.is_thief(id) {
            return;
        }
        let who = self.missions.own_of(id);
        if let Some(player) = self.players.get_mut(&peer) {
            player.regard.note(who, deed, &self.town.regard);
        }
        if deed == Deed::Harmed {
            self.witnessed(peer, id);
        }
        if matches!(deed, Deed::Harmed | Deed::Held)
            && let Some(person) = self.town.people.iter_mut().find(|person| person.id == id)
            && person.is_with(peer)
            && !person.has_part()
        {
            person.is_let_go();
        }
        if deed == Deed::Harmed {
            self.missions.note_harm(self.lead_of(peer), id);
        }
    }

    /// How someone takes a player.
    pub(super) fn stance(&self, player: &Player, id: u64) -> Stance {
        player
            .regard
            .stance(self.missions.own_of(id), &self.town.regard)
    }

    /// The line of a talk that asks someone along, if anyone may be.
    pub(super) fn hire_line(&self, player: &Player, id: u64) -> Option<String> {
        if self.town.hire.enabled < 0.5 {
            return None;
        }
        let friend = self.stance(player, id) == Stance::Friend;
        Some(format!(
            "5 Come along and carry some things, for {}",
            money_text(self.town.hire.wage_cents(friend))
        ))
    }

    /// Asks someone to come along. Returns what they say.
    pub(super) fn ask_along(
        &mut self,
        peer: PeerId,
        id: u64,
        who: &Identity,
        context: &mut ServerContext<'_>,
    ) -> String {
        let rules = self.town.hire;
        let along = self.town.people.iter().filter(|p| p.is_with(peer)).count();
        let friend = self
            .players
            .get(&peer)
            .is_some_and(|player| self.stance(player, id) == Stance::Friend);
        let wage_cents = rules.wage_cents(friend);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if along as f64 >= rules.most {
            return "You have company enough already.".to_owned();
        }
        if player.inventory.money_cents < wage_cents {
            return format!("For {} I would.", money_text(wage_cents));
        }
        let Some(person) = self.town.people.iter_mut().find(|person| person.id == id) else {
            return String::new();
        };
        if person.composure != Composure::Calm || person.crossing.is_some() {
            return "Not just now.".to_owned();
        }
        player.inventory.money_cents -= wage_cents;
        person.at_stop = None;
        person.music = None;
        person.hired = Some(Hired {
            by: peer,
            until_s: context.clock.simulated_seconds() + rules.minutes.max(0.0) * 60.0,
            steps: VecDeque::new(),
            wants: Wants::Company,
        });
        self.town.company_watch.hired += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player hired someone for {}", money_text(wage_cents)),
        );
        format!(
            "{} Lead the way. I can take {:.0} kilos.",
            if who.traits.friendliness > 0.5 {
                "With pleasure."
            } else {
                "Fine."
            },
            rules.carries_kg.max(0.0)
        )
    }

    /// The use control by someone who is along: they are let go.
    pub(in crate::play::server) fn let_go_along(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer).filter(|p| on_foot(p)) else {
            return false;
        };
        let Some(id) = self.town.along_near(peer, player.place).map(|p| p.id) else {
            return false;
        };
        let Some(person) = self.town.people.iter_mut().find(|person| person.id == id) else {
            return false;
        };
        person.is_let_go();
        let said = format!(
            "{}: {}",
            given(&person.identity),
            say(&person.identity, &Topic::Farewell)
        );
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, context.clock.simulated_seconds() + TOLD_FOR_S));
        }
        true
    }

    /// What the use control would do with someone who is along.
    pub(in crate::play::server) fn company_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        if player.panel != Panel::Closed || !on_foot(player) {
            return None;
        }
        let person = self.town.along_near(peer, player.place)?;
        Some(format!(
            "Press E to tell {} you can manage from here",
            given(&person.identity)
        ))
    }

    /// Whoever those words are about.
    pub(in crate::play::server) fn company_sight(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<Sight> {
        let person = self.town.along_near(peer, player.place)?;
        self.town.person_sight(person.id)
    }

    /// One tick of the people who are along with players.
    pub(super) fn step_company(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.hire;
        let now = context.clock.simulated_seconds();
        let mut told: Vec<(PeerId, String)> = Vec::new();
        self.put_out_company(context);
        let mut carriages = self.carriages();
        self.ride_along(&carriages, context);
        for passenger in &self.town.passengers {
            if let Some(carriage) = carriages.get_mut(&passenger.by) {
                carriage.room = carriage.room.saturating_sub(1);
            }
        }
        let mut places: Vec<PeerId> = Vec::new();
        let mut boards: Vec<usize> = Vec::new();
        for (index, person) in self.town.people.iter_mut().enumerate() {
            let Some(hired) = &mut person.hired else {
                continue;
            };
            let by = hired.by;
            // Where these go is seen to with the missions.
            if hired.wants == Wants::Part {
                continue;
            }
            let Some(player) = self.players.get_mut(&by) else {
                person.is_let_go();
                continue;
            };
            let name = given(&person.identity);
            let (away_m, up_m) = apart(person.place, player.place);
            if now >= hired.until_s {
                told.push((by, format!("{name}: That was the time you paid for. Bye!")));
                person.is_let_go();
                continue;
            }
            let rides = !hired.wants.goes_along();
            if hired.wants == Wants::Company && away_m > rules.loses_beyond_m.max(KEEPS_BEHIND_M) {
                told.push((by, format!("You left {name} behind.")));
                person.is_let_go();
                continue;
            }
            if !rides && on_foot(player) {
                hired.follow(player.place);
            }
            if person.composure.is_down() || person.composure.is_held() {
                continue;
            }
            // They stay by whoever pays them, whatever goes on around them.
            person.composure = Composure::Calm;
            person.crossing = None;
            // Whoever wants a ride is asked by the car's own standing by them.
            let gets_in = !rides || !hired.steps.is_empty();
            if let Some(carriage) = carriages.get_mut(&by)
                && gets_in
                && carriage.room > 0
                && carriage.place.to_ecef().distance(person.place.to_ecef()) <= carriage.within_m
                && player.inventory.pay(carriage.fare_cents).is_ok()
            {
                carriage.room -= 1;
                boards.push(index);
                continue;
            }
            let before_them = places.iter().filter(|other| **other == by).count();
            places.push(by);
            let keeps_m = KEEPS_BEHIND_M + NEXT_BEHIND_M * before_them as f64;
            let behind_m = away_m.max(up_m.abs());
            if rides && hired.steps.is_empty() {
                continue;
            }
            if on_foot(player) && behind_m <= keeps_m {
                continue;
            }
            let runs_m_s = rules.runs_m_s.max(person.walker.speed_m_s);
            let speed_m_s = if rides {
                person.walker.speed_m_s
            } else if behind_m > RUNS_BEYOND_M {
                runs_m_s
            } else {
                person.walker.speed_m_s.max(f64::from(player.speed_m_s))
            };
            let pace = person.fighter.pace(&self.town.strike);
            let (at, faces) = hired.step(person.place, speed_m_s.min(runs_m_s) * pace * dt);
            person.place = at;
            if hypot(faces.0, faces.1) > 0.5 {
                person.heading_rad = faces.0.atan2(faces.1);
            }
            if let Some(transform) = context.world.get_mut::<Transform>(person.entity) {
                *transform = Self::person_transform(person.place, person.heading_rad);
            }
        }
        for index in boards.into_iter().rev() {
            let person = self.town.people.remove(index);
            let Some(by) = person.hired.as_ref().map(|hired| hired.by) else {
                self.town.people.push(person);
                continue;
            };
            if let Some(appearance) = context.world.get_mut::<Appearance>(person.entity) {
                *appearance = Appearance::Hidden;
            }
            self.town.passengers.push(Passenger { person, by });
        }
        for (peer, said) in told {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((said, now + TOLD_FOR_S));
            }
        }
        for (peer, player) in &mut self.players {
            let with_them = |person: &Person| person.is_with(*peer);
            let along = self.town.people.iter().filter(|p| with_them(p)).count()
                + self
                    .town
                    .passengers
                    .iter()
                    .filter(|p| p.by == *peer)
                    .count();
            let helped_kg = along as f64 * rules.carries_kg.max(0.0);
            player.inventory.capacity_kg = self.town.economy.carry_kg + helped_kg;
            // What the hired carry weighs on them.
            player.bag_pace = self.haul.rules.pace_with_bag(
                player.inventory.mass_kg(&self.town.catalogue) - helped_kg,
                self.town.economy.carry_kg,
            );
            player.regard.pass(dt, &self.town.regard);
        }
        self.watch_company(context);
    }

    /// What each player is in that others can get into.
    fn carriages(&self) -> BTreeMap<PeerId, Carriage> {
        let of = |player: &Player| {
            let mut carriage = Carriage {
                place: player.place,
                within_m: GETS_ON_WITHIN_M,
                room: usize::MAX,
                fare_cents: 0,
            };
            if let Some(unit) = player.driving.and_then(|index| self.cars.get(index)) {
                carriage.place = unit.place;
                carriage.within_m = GETS_IN_WITHIN_M;
            } else if let Some(unit) = player.riding.and_then(|index| self.crafts.get(index)) {
                carriage.place = unit.place;
                (carriage.within_m, carriage.room) = match unit.craft {
                    Craft::Boat(_)
                    | Craft::Sub(_)
                    | Craft::Plane { .. }
                    | Craft::Helicopter { .. } => (GETS_ABOARD_WITHIN_M, usize::MAX),
                    // One sits behind whoever rides a motorcycle or jet ski.
                    Craft::Bike(_) | Craft::DirtBike(_) | Craft::JetSki(_) => (
                        GETS_IN_WITHIN_M,
                        usize::from(self.friends_aboard(player) == 0),
                    ),
                    Craft::Cycle(_)
                    | Craft::DockCycle(_)
                    | Craft::Scooter(_)
                    | Craft::Skateboard(_)
                    | Craft::Skates(_)
                    | Craft::Horse { .. }
                    | Craft::Dinghy(_)
                    | Craft::Paddleboard(_)
                    | Craft::Kayak(_)
                    | Craft::Machine(_)
                    | Craft::Windsurfer(_) => return None,
                };
            } else if player.along.is_some() {
                // They look for a place in it as well.
                carriage.within_m = GETS_ABOARD_WITHIN_M;
            } else if let Some(seat) = player.bus {
                carriage.fare_cents = seat.fare_cents;
            } else if player
                .berth
                .is_none_or(|berth| self.trains.is_carousel(berth))
            {
                return None;
            }
            Some(carriage)
        };
        self.players
            .iter()
            .filter_map(|(peer, player)| Some((*peer, of(player)?)))
            .collect()
    }

    /// Whom a player has along, as a save and a neighbouring server are told
    /// of them.
    pub(in crate::play::server) fn company_of(
        &self,
        peer: PeerId,
        seconds: f64,
    ) -> Vec<KeptCompanion> {
        let kept = |person: &Person| {
            let hired = person.hired.as_ref()?;
            if hired.by != peer || hired.wants != Wants::Company {
                return None;
            }
            Some(KeptCompanion {
                id: person.id,
                left_s: (hired.until_s - seconds).max(0.0) as f32,
            })
        };
        let aboard = self.town.passengers.iter().map(|along| &along.person);
        let brings = self.players.get(&peer).map(|player| player.brings.iter());
        self.town
            .people
            .iter()
            .chain(aboard)
            .filter_map(kept)
            .chain(brings.into_iter().flatten().copied())
            .collect()
    }

    /// Takes whoever is with a player out of this world, to go with them to
    /// a neighbouring server, and says who they are.
    pub(in crate::play::server) fn send_company(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> Vec<KeptCompanion> {
        let Some(at) = self.players.get(&peer).map(|player| player.place) else {
            return Vec::new();
        };
        let seconds = context.clock.simulated_seconds();
        let goes = |person: &Person| {
            person.is_with(peer) && {
                let (away_m, up_m) = apart(at, person.place);
                away_m <= CROSSES_WITHIN_M && up_m.abs() <= CROSSES_WITHIN_M
            }
        };
        // Whoever is too far behind to come is let go when the player is gone.
        let left: Vec<u64> = self
            .town
            .people
            .iter()
            .filter(|person| person.is_with(peer) && !goes(person))
            .map(|person| person.id)
            .collect();
        let mut company = self.company_of(peer, seconds);
        company.retain(|companion| !left.contains(&companion.id));
        let physics = context.ports.physics.as_mut();
        let people = std::mem::take(&mut self.town.people);
        let passengers = std::mem::take(&mut self.town.passengers);
        for mut person in people {
            if goes(&person) {
                self.town.goes_home(&mut person, context.world, physics);
            } else {
                self.town.people.push(person);
            }
        }
        for mut passenger in passengers {
            if passenger.by == peer {
                let person = &mut passenger.person;
                self.town.goes_home(person, context.world, physics);
            } else {
                self.town.passengers.push(passenger);
            }
        }
        company
    }

    /// Puts out beside each player whoever they had along where they came
    /// from, once the ground there is known and what they came in is under
    /// them.
    fn put_out_company(&mut self, context: &mut ServerContext<'_>) {
        let now = context.clock.simulated_seconds();
        for (peer, player) in &mut self.players {
            let at = player.place;
            let ready = player.world_known
                && !player.awaits_vehicle
                && self.ground.is_ready_at(at.latitude_rad, at.longitude_rad);
            if !ready || player.brings.is_empty() {
                continue;
            }
            for companion in std::mem::take(&mut player.brings) {
                let hired = Hired {
                    by: *peer,
                    until_s: now + f64::from(companion.left_s),
                    steps: VecDeque::new(),
                    wants: Wants::Company,
                };
                let facing_rad = player.character.facing_rad;
                self.town.comes_along(
                    companion.id,
                    hired,
                    (at, facing_rad),
                    &self.ground,
                    context.world,
                );
            }
        }
    }

    /// Those who sit in what a player drives or rides go where it goes, and
    /// get out when the player stands on their own feet again.
    fn ride_along(
        &mut self,
        carriages: &BTreeMap<PeerId, Carriage>,
        context: &mut ServerContext<'_>,
    ) {
        for mut passenger in std::mem::take(&mut self.town.passengers) {
            let player = self.players.get(&passenger.by);
            // They may have gone over to a friend of whoever they came with.
            let still_goes = (passenger.person.hired.as_ref())
                .is_some_and(|it| it.wants != Wants::Part && it.by == passenger.by);
            // Whoever is to go no farther gets out as soon as it stands.
            let gets_out = !still_goes
                && player.is_some_and(|player| {
                    let car = player.driving.and_then(|index| self.cars.get(index));
                    let speed_m_s = car.map_or(player.speed_m_s, |car| car.car.speed_m_s);
                    speed_m_s.abs() < GETS_OUT_BELOW_M_S && player.above_m < 1.0
                });
            if let Some(player) = player
                && !gets_out
                && (carriages.contains_key(&passenger.by) || !on_foot(player))
            {
                passenger.person.place = player.place;
                self.town.passengers.push(passenger);
                continue;
            }
            let mut person = passenger.person;
            if let Some(player) = player.filter(|player| !on_foot(player)) {
                // Beside it, on the side away from whoever drives.
                let car = player.driving.and_then(|index| self.cars.get(index));
                let heading_rad = car.map_or(player.character.facing_rad, |car| car.heading_rad);
                let (east, north) = heading_rad.sin_cos();
                person.place = offset(
                    &LocalFrame::at(player.place),
                    north * GETS_OUT_BESIDE_M,
                    -east * GETS_OUT_BESIDE_M,
                    player.place.height_m,
                );
                person.heading_rad = heading_rad;
                person.stand_on(&self.ground);
            } else if let Some(player) = player {
                // Behind the player along the side of the car, clear of it.
                let heading_rad = player.character.facing_rad;
                let (east, north) = heading_rad.sin_cos();
                person.place = offset(
                    &LocalFrame::at(player.place),
                    -east * GETS_OUT_BEHIND_M,
                    -north * GETS_OUT_BEHIND_M,
                    player.place.height_m,
                );
                person.heading_rad = heading_rad;
            } else {
                if person.is_with(passenger.by) {
                    person.is_let_go();
                }
                person.place.height_m = self
                    .ground
                    .surface_m(
                        person.place.latitude_rad,
                        person.place.longitude_rad,
                        person.place.height_m,
                    )
                    .unwrap_or(person.place.height_m);
            }
            if let Some(hired) = &mut person.hired {
                hired.steps.clear();
            }
            person.trail = super::Trail::default();
            if let Some(transform) = context.world.get_mut::<Transform>(person.entity) {
                *transform = Self::person_transform(person.place, person.heading_rad);
            }
            if let Some(appearance) = context.world.get_mut::<Appearance>(person.entity) {
                *appearance = on_the_street(person.identity.seed, self.town.person_size);
            }
            self.town.people.push(person);
        }
    }

    /// Writes down who is along, for checks and tools.
    fn watch_company(&mut self, context: &mut ServerContext<'_>) {
        let count = |stance: Stance| {
            self.players
                .values()
                .flat_map(|player| player.regard.all().map(move |(id, _)| (player, id)))
                .filter(|(player, id)| self.stance(player, *id) == stance)
                .count()
        };
        let (wary, friends) = (count(Stance::Wary), count(Stance::Friend));
        let watch = &mut self.town.company_watch;
        (watch.wary, watch.friends) = (wary, friends);
        watch.in_cars = self.town.passengers.len();
        watch.along = self
            .town
            .people
            .iter()
            .filter(|person| person.hired.is_some())
            .map(|person| person.place)
            .collect();
        context.world.insert_resource(watch.clone());
    }
}

/// Whether a player walks, and is nowhere else than on their own feet.
pub(in crate::play::server) fn on_foot(player: &Player) -> bool {
    player.driving.is_none()
        && player.riding.is_none()
        && player.air.is_none()
        && player.seat.is_none()
        && player.berth.is_none()
        && player.bus.is_none()
        && player.along.is_none()
        && player.character.mode == Mode::OnFoot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_along_goes_where_the_player_went_and_not_straight_there() {
        let start = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let frame = LocalFrame::at(start);
        let mut hired = Hired {
            by: PeerId(1),
            until_s: 60.0,
            steps: VecDeque::new(),
            wants: Wants::Company,
        };
        // Ten metres east, up a step, then ten metres north.
        for step in 0..=20 {
            hired.follow(offset(&frame, f64::from(step) * 0.5, 0.0, 10.0));
        }
        for step in 0..=20 {
            hired.follow(offset(&frame, 10.0, f64::from(step) * 0.5, 11.0));
        }
        let mut at = start;
        let mut corner_m = f64::INFINITY;
        for _ in 0..200 {
            let (next, _) = hired.step(at, 0.1);
            assert!(at.to_ecef().distance(next.to_ecef()) < 1.1);
            at = next;
            let corner = offset(&frame, 10.0, 0.0, 10.5);
            corner_m = corner_m.min(at.to_ecef().distance(corner.to_ecef()));
        }
        assert!(corner_m < 1.0, "{corner_m}");
        let local = frame.to_local(at.to_ecef());
        assert!(
            (local.x - 10.0).abs() < 0.1 && (-local.z - 9.6).abs() < 1.0,
            "{local:?}"
        );
        assert!((at.height_m - 11.0).abs() < 1e-6);
    }
}
