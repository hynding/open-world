//! People who meet on the lawns of the parks: for yoga in the morning and to exercise in the
//! afternoon. One of them leads, the others do as they see a little later, and there are mats
//! left for players who want to join in.

use super::car_fires::Hull;
use super::offered::Sight;
use super::playground::{AtPlay, On};
use super::town::{guises, on_the_street};
use super::{PlayServer, Player};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_agents::identity;
use ow_built::{Lawn, MEETS_IN_M, lawns};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{ExerciseRules, Meeting, Move};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

/// How near a player a lawn is on which people meet, how far off they go again, and how far off
/// nobody sees them come or go, in metres.
const SET_UP_WITHIN_M: f64 = 130.0;
const TAKEN_BEYOND_M: f64 = 160.0;
const STAY_WITHIN_M: f64 = 45.0;
/// The places there are, in rows of three, how far apart they are to the side and behind each
/// other, and how far before the first row the one who leads them is, in metres.
const ROW: usize = 3;
pub(super) const PLACES: usize = 9;
const APART_M: (f64, f64) = (2.3, 2.7);
const LEADS_AT_M: f64 = 4.6;
/// How large a mat is, in metres, how far it stands out of the grass, and the colours there
/// are.
const MAT_M: Vec3 = Vec3::new(0.66, 0.02, 1.85);
const MAT_UP_M: f64 = 0.012;
const MATS: [[f32; 4]; 5] = [
    [0.16, 0.08, 0.3, 1.0],
    [0.04, 0.2, 0.24, 1.0],
    [0.3, 0.06, 0.12, 1.0],
    [0.07, 0.16, 0.07, 1.0],
    [0.05, 0.08, 0.22, 1.0],
];
/// How near the middle of a free mat somebody is who can join in, in metres.
const REACH_M: f64 = 1.5;
/// How wide, high and long a mat is as somebody who looks at it finds it, in metres.
const MAT_SEEN_M: (f64, f64, f64) = (0.7, 0.1, 1.9);
/// How much the ground may rise or fall where they meet, in metres.
const LEVEL_WITHIN_M: f64 = 1.3;
/// Whoever exercises keeps so far from a car or a crate, in metres, and without so many places
/// that are free nobody meets.
const KEEPS_OFF_M: f64 = 1.3;
const FEWEST_PLACES: usize = 5;
/// Rain from which nobody meets, in millimetres an hour.
const RAINED_OFF_MM_H: f64 = 0.3;
/// How long the others take until they do what they see, in seconds, and how far into what they
/// do they are at most when a player first comes near.
const LATE_S: (f64, f64) = (0.3, 1.9);
/// How far from their mat somebody has been taken elsewhere, in metres.
const TAKEN_AWAY_M: f64 = 3.0;
const LEAVES_FROM: f32 = 0.5;
const LOOKS_EVERY_TICKS: u64 = 30;
const TOLD_FOR_S: f64 = 6.0;
/// Mixed into the numbers of the session for who comes.
const EXERCISE_SALT: u64 = 0x6578_6572_6369;

/// A lawn: the tile it is in and its number there.
pub(super) type Key = (TileId, usize);

/// Somebody who takes part.
struct Partaker {
    entity: Entity,
    look: Appearance,
    late_s: f64,
    does: StandIn,
}

/// A meeting that goes on.
struct Group {
    lawn: Lawn,
    meeting: Meeting,
    /// How high the ground is in the middle, in metres above the ellipsoid.
    ground_m: f64,
    /// The one who leads, and then the others by their places.
    leader: Partaker,
    people: BTreeMap<usize, Partaker>,
    /// The places that a car, a crate or the like stood on when they came.
    taken: BTreeSet<usize>,
    mats: Vec<Entity>,
}

/// What goes on on the lawns, kept as a resource of the server's world for checks and tools to
/// read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ExerciseWatch {
    /// The meetings near players: where each is, what for, how many take part, and a place that
    /// is free.
    pub groups: Vec<(Geodetic, Meeting, usize, Option<Geodetic>)>,
    /// What those who lead are doing.
    pub does: Vec<StandIn>,
    /// How many times a player joined in, and how many times it did one good.
    pub joined: (u32, u32),
    /// How many places stay empty because a car, a crate or the like stands there.
    pub taken: usize,
}

/// The lawns that people meet on.
pub(super) struct Exercise {
    pub(super) rules: ExerciseRules,
    settled: BTreeSet<TileId>,
    all: BTreeMap<Key, Lawn>,
    out: BTreeMap<Key, Group>,
    watch: ExerciseWatch,
}

impl Exercise {
    pub(super) fn new(rules: ExerciseRules) -> Self {
        Self {
            rules,
            settled: BTreeSet::new(),
            all: BTreeMap::new(),
            out: BTreeMap::new(),
            watch: ExerciseWatch::default(),
        }
    }
}

/// How high the mouth of whoever leads is over their feet, in metres.
const MOUTH_UP_M: f64 = 1.55;

/// The figure of somebody who does something.
fn figure_of(does: Move) -> StandIn {
    match does {
        Move::Stands => StandIn::Person,
        Move::Reaches => StandIn::YogaReaching,
        Move::Tree => StandIn::YogaTree,
        Move::Warrior => StandIn::YogaWarrior,
        Move::DownDog => StandIn::YogaDownDog,
        Move::Seated => StandIn::YogaSeated,
        Move::StarJumps => StandIn::StarJumping,
        Move::Squats => StandIn::Squatting,
        Move::PushUps => StandIn::PushingUp,
        Move::SideBends => StandIn::SideBending,
    }
}

/// What is heard as whoever leads a meeting goes over to something else: a word of what comes
/// next, and a bowl as everybody sits down.
fn says_of(meeting: Meeting, does: StandIn) -> Option<NoiseKind> {
    match (meeting, does) {
        (_, StandIn::Person) => None,
        (Meeting::Yoga, StandIn::YogaSeated) => Some(NoiseKind::SingingBowl),
        (Meeting::Yoga, _) => Some(NoiseKind::Guides),
        (Meeting::Fitness, _) => Some(NoiseKind::Coaches),
    }
}

/// Where a place is, to the right of the middle and ahead of it, in metres. Those in the middle
/// of a row come first.
fn place_of(place: usize) -> (f64, f64) {
    let (row, column) = (place / ROW, place % ROW);
    let aside = [0.0, -1.0, 1.0][column];
    (aside * APART_M.0, 1.4 - row as f64 * APART_M.1)
}

/// The place so far to the right of the middle of a lawn and ahead of it, in metres, at a height
/// in metres above the ellipsoid.
fn on_lawn(lawn: &Lawn, (right_m, ahead_m): (f64, f64), height_m: f64) -> Geodetic {
    let middle =
        Geodetic::from_degrees(lawn.point.latitude_deg, lawn.point.longitude_deg, height_m);
    let (sin, cos) = lawn.heading_rad.sin_cos();
    let (east, north) = (sin * ahead_m + cos * right_m, cos * ahead_m - sin * right_m);
    let at = LocalFrame::at(middle).to_world(DVec3::new(east, 0.0, -north));
    Geodetic {
        height_m,
        ..Geodetic::from_ecef(at)
    }
}

/// A figure that does something else.
fn doing(look: &Appearance, does: StandIn) -> Appearance {
    let mut look = look.clone();
    if let Appearance::Figure { kind, .. } = &mut look {
        *kind = does;
    }
    look
}

/// Which of these places something stands on, or so near that nobody could stretch there.
fn taken_by(stand: &[Hull], places: &[Geodetic]) -> BTreeSet<usize> {
    let is_taken = |at: Geodetic| {
        let up_m = |it: &Hull| (it.place.height_m - at.height_m).abs();
        (stand.iter()).any(|it| up_m(it) < LEVEL_WITHIN_M && it.off_m(at) < KEEPS_OFF_M)
    };
    (places.iter().enumerate())
        .filter(|(_, at)| is_taken(**at))
        .map(|(place, _)| place)
        .collect()
}

impl Group {
    fn vanish(self, world: &mut World) {
        let people = self.people.into_values().map(|one| one.entity);
        for entity in people.chain([self.leader.entity]).chain(self.mats) {
            world.despawn(entity);
        }
    }

    fn middle(&self) -> Geodetic {
        on_lawn(&self.lawn, (0.0, 0.0), self.ground_m)
    }
}

impl PlayServer {
    /// The ground at a place on a lawn, in metres above the ellipsoid.
    fn lawn_m(&self, at: Geodetic) -> Option<f64> {
        (self.ground).surface_m(at.latitude_rad, at.longitude_rad, at.height_m)
    }

    /// The free mat a player stands on: the lawn and the number of the place.
    fn free_mat(&self, player: &Player) -> Option<(Key, usize)> {
        if self.exercise.out.is_empty() || !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        let mut nearest: Option<(f64, (Key, usize))> = None;
        for (key, group) in &self.exercise.out {
            if group.middle().to_ecef().distance(here) > MEETS_IN_M + 2.0 {
                continue;
            }
            for place in (0..PLACES).filter(|place| self.is_free_mat(*key, group, *place)) {
                let at = on_lawn(&group.lawn, place_of(place), player.place.height_m);
                let away_m = at.to_ecef().distance(here);
                if away_m < REACH_M && nearest.is_none_or(|(least_m, _)| away_m < least_m) {
                    nearest = Some((away_m, (*key, place)));
                }
            }
        }
        nearest.map(|(_, mat)| mat)
    }

    fn is_free_mat(&self, key: Key, group: &Group, place: usize) -> bool {
        !group.people.contains_key(&place)
            && !group.taken.contains(&place)
            && !self.players.values().any(|player| {
                (player.at_play).is_some_and(
                    |play| matches!(play.on, On::Mat(of, at, _) if (of, at) == (key, place)),
                )
            })
    }

    /// The mat a player could join in on.
    pub(super) fn exercise_sight(&self, player: &Player) -> Option<Sight> {
        let (key, place) = self.free_mat(player)?;
        let group = self.exercise.out.get(&key)?;
        let at = on_lawn(&group.lawn, place_of(place), player.place.height_m);
        Some(Sight::spot(at, 0.0, MAT_SEEN_M))
    }

    /// What the use control would do by people who exercise, or among them.
    pub(super) fn exercise_prompt(&self, player: &Player) -> Option<String> {
        if let Some(On::Mat(..)) = player.at_play.map(|play| play.on) {
            return Some("Press E to stop".to_owned());
        }
        let (key, _) = self.free_mat(player)?;
        let words = match self.exercise.out.get(&key)?.meeting {
            Meeting::Yoga => "Press E to join in the yoga",
            Meeting::Fitness => "Press E to exercise with them",
        };
        Some(words.to_owned())
    }

    /// The use control on a mat. Returns whether the press was used up.
    pub(super) fn use_mat(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if let Some(On::Mat(..)) = player.at_play.map(|play| play.on) {
            self.leave_mat(peer);
            return true;
        }
        let Some((key, place)) = self.free_mat(player) else {
            return false;
        };
        let Some(group) = self.exercise.out.get(&key) else {
            return false;
        };
        let at = on_lawn(&group.lawn, place_of(place), player.place.height_m);
        let height_m = self.lawn_m(at).unwrap_or(player.place.height_m);
        let at = Geodetic { height_m, ..at };
        let heading_rad = group.lawn.heading_rad;
        let (figure, words) = (
            group.leader.does,
            match group.meeting {
                Meeting::Yoga => "a player joined in the yoga",
                Meeting::Fitness => "a player exercises with others",
            },
        );
        if let Some(player) = self.players.get_mut(&peer) {
            player.at_play = Some(AtPlay {
                on: On::Mat(key, place, 0.0),
                shown: Self::person_transform(at, heading_rad),
                figure,
            });
            player.place = at;
            player.character.facing_rad = heading_rad;
            player.character.velocity = DVec3::ZERO;
            player.fighter.bout.call_off();
        }
        self.exercise.watch.joined.0 += 1;
        context.ports.telemetry.log(Severity::Info, "play", words);
        true
    }

    fn leave_mat(&mut self, peer: PeerId) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.at_play = None;
            player.character.mode = Mode::Falling;
            player.character.velocity = DVec3::ZERO;
            player.place.height_m += 0.02;
        }
    }

    /// One tick of those who meet on the lawns.
    pub(super) fn step_exercise(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.exercise.rules.enabled < 0.5 {
            return;
        }
        if context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            self.settle_lawns();
            self.have_groups_meet(context);
        }
        let now_s = context.clock.simulated_seconds();
        let rules = self.exercise.rules;
        for group in self.exercise.out.values_mut() {
            let leads_to = figure_of(rules.move_at(group.meeting, now_s - group.leader.late_s));
            if leads_to != group.leader.does
                && let Some(says) = says_of(group.meeting, leads_to)
                && let Some(stands) = context.world.get::<Transform>(group.leader.entity)
            {
                // From the mouth of whoever leads.
                let feet = stands.translation;
                let mouth = feet + feet.normalize_or(DVec3::Y) * MOUTH_UP_M;
                self.noise.make(says, mouth, 0.0);
            }
            for one in group.people.values_mut().chain([&mut group.leader]) {
                let does = figure_of(rules.move_at(group.meeting, now_s - one.late_s));
                if does != one.does {
                    one.does = does;
                    let _ = context.world.insert(one.entity, doing(&one.look, does));
                }
            }
        }
        self.players_join_in(inputs, (now_s, dt), context);
        let out = &self.exercise.out;
        let groups = out.iter().map(|(key, group)| {
            let mut free = (0..PLACES).filter(|place| self.is_free_mat(*key, group, *place));
            let free = free.next().map(|place| {
                let at = on_lawn(&group.lawn, place_of(place), group.ground_m);
                Geodetic {
                    height_m: self.lawn_m(at).unwrap_or(at.height_m),
                    ..at
                }
            });
            (group.middle(), group.meeting, group.people.len() + 1, free)
        });
        let groups = groups.collect();
        let does = out.values().map(|group| group.leader.does).collect();
        let taken = out.values().map(|group| group.taken.len()).sum();
        let watch = &mut self.exercise.watch;
        (watch.groups, watch.does, watch.taken) = (groups, does, taken);
        context.world.insert_resource(watch.clone());
    }

    /// Has the players on mats do as they see, and get up.
    fn players_join_in(
        &mut self,
        inputs: &PlayerInputs,
        (now_s, dt): (f64, f64),
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.exercise.rules;
        let mut leave = Vec::new();
        for (peer, player) in &mut self.players {
            let Some(play) = &mut player.at_play else {
                continue;
            };
            let On::Mat(key, _, been_s) = &mut play.on else {
                continue;
            };
            let input = inputs.of(*peer).copied().unwrap_or_default();
            let group = self.exercise.out.get(key);
            let there = play.shown.translation;
            let is_away = player.place.to_ecef().distance(there) > TAKEN_AWAY_M;
            let walks = input.forward.abs().max(input.right.abs()) > LEAVES_FROM;
            let falls = player.composure.is_down() || !player.character.is_alive();
            let Some(group) = group.filter(|_| !is_away && !falls && !walks && !input.jump) else {
                leave.push((*peer, is_away));
                continue;
            };
            let was_s = *been_s;
            *been_s += dt;
            if was_s < rules.good_after_s && *been_s >= rules.good_after_s {
                let whole = self.character_rules.health;
                let health = &mut player.character.health;
                *health = (*health + rules.heals.max(0.0) * whole).min(whole.max(*health));
                let says = match group.meeting {
                    Meeting::Yoga => "You feel calm and well stretched.",
                    Meeting::Fitness => "You feel strong and awake.",
                };
                player.said = Some((says.to_owned(), now_s + TOLD_FOR_S));
                self.exercise.watch.joined.1 += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    "a player has taken part for long enough to feel better",
                );
            }
            play.figure = figure_of(rules.move_at(group.meeting, now_s - LATE_S.0));
            player.place = Geodetic::from_ecef(play.shown.translation);
            player.character.facing_rad = group.lawn.heading_rad;
            player.character.velocity = DVec3::ZERO;
            (player.climb_m_s, player.above_m) = (0.0, 0.0);
            player.speed_m_s = 0.0;
        }
        for (peer, is_away) in leave {
            if is_away {
                if let Some(player) = self.players.get_mut(&peer) {
                    player.at_play = None;
                }
            } else {
                self.leave_mat(peer);
            }
        }
    }

    /// Learns of the lawns in the tiles that are here.
    pub(super) fn settle_lawns(&mut self) {
        let here: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        if here == self.exercise.settled {
            return;
        }
        self.exercise.all.retain(|(tile, _), _| here.contains(tile));
        for tile in self.ground.built_tiles() {
            if !self.exercise.settled.contains(&tile.id) {
                let found = lawns(tile).into_iter().enumerate();
                (self.exercise.all).extend(found.map(|(number, lawn)| ((tile.id, number), lawn)));
            }
        }
        self.exercise.settled = here;
    }

    /// Whether a place is within `room_m` metres of where people meet on a lawn at `now_s`, in
    /// seconds of the world.
    pub(super) fn is_met_on(&self, place: Geodetic, room_m: f64, now_s: f64) -> bool {
        let hour = self.local_hours(now_s).rem_euclid(24.0);
        self.exercise.rules.meeting_at(hour).is_some()
            && self.exercise.all.values().any(|lawn| {
                let to = LocalFrame::at(place).to_local(on_lawn(lawn, (0.0, 0.0), 0.0).to_ecef());
                to.x.hypot(to.z) < MEETS_IN_M + room_m
            })
    }

    /// Has people meet on the lawns near players, and go home.
    fn have_groups_meet(&mut self, context: &mut ServerContext<'_>) {
        if self.exercise.all.is_empty() && self.exercise.out.is_empty() {
            return;
        }
        let local_hours = self.local_hours(context.clock.simulated_seconds());
        let day = (local_hours / 24.0).floor().max(0.0) as u64;
        let rules = self.exercise.rules;
        let meeting = rules.meeting_at(local_hours.rem_euclid(24.0));
        let watchers = self.watchers();
        let away_m = |at: Geodetic| {
            let at = at.to_ecef();
            let far = watchers.iter().map(|watcher| watcher.distance(at));
            far.fold(f64::MAX, f64::min)
        };
        let gone: Vec<Key> = (self.exercise.out.iter())
            .filter(|(key, group)| {
                let (at, off_m) = (group.middle(), away_m(group.middle()));
                let is_over = meeting != Some(group.meeting)
                    || self.weather_near(at.to_ecef()).rain_mm_h >= RAINED_OFF_MM_H;
                off_m > TAKEN_BEYOND_M
                    || !self.exercise.all.contains_key(key)
                    || (is_over && off_m > STAY_WITHIN_M)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            if let Some(group) = self.exercise.out.remove(&key) {
                group.vanish(context.world);
            }
        }
        let Some(meeting) = meeting else { return };
        let mut in_the_way: Option<Vec<Hull>> = None;
        let seed = self.config.weather_seed ^ EXERCISE_SALT;
        let wanted: Vec<(Key, Lawn)> = (self.exercise.all.iter())
            .filter(|(key, _)| !self.exercise.out.contains_key(key))
            .map(|(key, lawn)| (*key, *lawn))
            .collect();
        for (key, lawn) in wanted {
            let middle = on_lawn(&lawn, (0.0, 0.0), lawn.ground_m);
            if away_m(middle) > SET_UP_WITHIN_M
                || Self::is_ceded(&self.ceded, middle.to_ecef())
                || self.weather_near(middle.to_ecef()).rain_mm_h >= RAINED_OFF_MM_H
            {
                continue;
            }
            let number =
                seed ^ (u64::from(key.0.x) << 32) ^ u64::from(key.0.y) ^ ((key.1 as u64) << 60);
            let come = rules.come(number, meeting, day);
            if come == 0 {
                continue;
            }
            let number = SeededRng::new(number).fork(day).next_u64();
            let stand =
                in_the_way.get_or_insert_with(|| self.what_stands_about(&*context.ports.physics));
            let gathered = self.gathers((lawn, meeting), (number, come), stand, context.world);
            if let Some(group) = gathered {
                let at = group.middle();
                let what = match meeting {
                    Meeting::Yoga => "do yoga",
                    Meeting::Fitness => "exercise",
                };
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "{} people {what} on the grass at {:.6}, {:.6}",
                        group.people.len() + 1,
                        at.latitude_deg(),
                        at.longitude_deg()
                    ),
                );
                self.exercise.out.insert(key, group);
            }
        }
    }

    /// The cars and the loose things there are, by the ground each takes up.
    fn what_stands_about(&self, physics: &dyn PhysicsPort) -> Vec<Hull> {
        let loose = self.props.iter().filter_map(|prop| {
            let at = physics.body_state(prop.body).ok()?.transform.translation;
            let half_m = f64::from(prop.size_m.x.max(prop.size_m.z)) * 0.5;
            Some(Hull::of_a_thing(Geodetic::from_ecef(at), half_m))
        });
        let cars = self.all_hulls().into_iter().map(|(_, hull)| hull);
        cars.chain(loose).collect()
    }

    /// Has so many people come to a lawn, if it is level enough.
    fn gathers(
        &self,
        (lawn, meeting): (Lawn, Meeting),
        (number, come): (u64, usize),
        stand: &[Hull],
        world: &mut World,
    ) -> Option<Group> {
        let ground_m = self.lawn_m(on_lawn(&lawn, (0.0, 0.0), lawn.ground_m))?;
        let spots: Vec<Geodetic> = (0..PLACES)
            .map(place_of)
            .chain([(0.0, LEADS_AT_M)])
            .map(|off| {
                let at = on_lawn(&lawn, off, ground_m);
                let height_m = self.lawn_m(at)?;
                let is_level = (height_m - ground_m).abs() < LEVEL_WITHIN_M;
                is_level.then_some(Geodetic { height_m, ..at })
            })
            .collect::<Option<_>>()?;
        let taken = taken_by(stand, &spots);
        // Nobody leads from under a car, and two or three are no class.
        if taken.contains(&PLACES) || taken.len() > PLACES - FEWEST_PLACES {
            return None;
        }
        let size = self.person_size();
        let mut mats = Vec::new();
        let mut rng = SeededRng::new(number);
        let mut someone = |at: Geodetic, heading_rad: f64, late_s: f64, world: &mut World| {
            let id = rng.next_u64();
            let look = on_the_street(id, size);
            let shown = Self::person_transform(at, heading_rad);
            let (entity, _) = spawn_replicated(world, shown, look.clone());
            // Nobody does star jumps with a bag on their back or in a long dress.
            let guise = guises::guise_of(&identity(id)).for_a_run();
            guises::put_on(world, entity, guise);
            Partaker {
                entity,
                look,
                late_s,
                does: StandIn::Person,
            }
        };
        let (places, lead) = spots.split_at(PLACES);
        let leader = someone(*lead.first()?, lawn.heading_rad + PI, 0.0, world);
        // Who comes late takes what place is left.
        let mut order: Vec<usize> = (0..PLACES).collect();
        let mut drawn = SeededRng::new(number).fork(1);
        for index in (1..PLACES).rev() {
            order.swap(index, drawn.index(index + 1));
        }
        order.retain(|place| !taken.contains(place));
        // There is always room for some players.
        let come = come.min(order.len().saturating_sub(2));
        let mut people = BTreeMap::new();
        for place in order.iter().take(come) {
            if let Some(at) = places.get(*place) {
                let late_s = drawn.range(LATE_S.0, LATE_S.1);
                people.insert(*place, someone(*at, lawn.heading_rad, late_s, world));
            }
        }
        for (place, at) in spots.iter().enumerate() {
            let color = MATS[drawn.index(MATS.len())];
            if taken.contains(&place) {
                continue;
            }
            let lies = Geodetic {
                height_m: at.height_m + MAT_UP_M - f64::from(MAT_M.y) * 0.5,
                ..*at
            };
            let mat = Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: MAT_M,
                color,
            };
            let shown = Self::person_transform(lies, lawn.heading_rad);
            mats.push(spawn_replicated(world, shown, mat).0);
        }
        Some(Group {
            lawn,
            meeting,
            ground_m,
            leader,
            people,
            taken,
            mats,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_crate_takes_the_places_beside_it_and_no_others() {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 20.0));
        let at = |east_m: f64, up_m: f64| {
            Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, up_m, 0.0)))
        };
        let places = [at(0.0, 0.0), at(2.0, 0.0), at(5.0, 0.0)];
        let a_crate = Hull::of_a_thing(at(1.0, 0.4), 0.4);
        assert_eq!(taken_by(&[a_crate], &places), BTreeSet::from([0, 1]));
        // One on the roof beside the lawn takes none.
        assert!(taken_by(&[Hull::of_a_thing(at(1.0, 4.0), 0.4)], &places).is_empty());
    }
}
