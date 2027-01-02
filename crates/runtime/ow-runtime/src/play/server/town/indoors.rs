//! Officers who follow a player into a building, up its stairs and through its rooms.
//!
//! An officer goes in by the way a person can: through a doorway that stands open or a hole in
//! a wall, over floors and up flights of stairs, found by feeling for walls and floors a few steps
//! at a time ([`ow_agents::RoomSearch`]). They run to where they see the player or saw them last,
//! and then go from room to room and from storey to storey, slower, each officer to where none
//! has looked. Once all of it has been looked through they come out and look round outside.
//!
//! It stays fair to whoever hides. An officer inside sees only what is before them and hears
//! only somebody who walks about upright near by, so that a player who keeps low behind a couch may
//! be walked past, and slip out behind them. Windows, the lift and the roof lead out as well. An
//! officer who stands in the hall as the lift leaves sees where it goes to, and one who looks for
//! somebody has its doors open where it stands.

use super::law::Officer;
use super::{Town, apart, offset};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_agents::{ROOM_STEP_M, RoomFloor, RoomGoal, RoomPlace, RoomSearch, RoomWay};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot, wrap_angle};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use std::collections::VecDeque;

/// How many places all the officers together feel for in one tick.
pub(super) const PLACES_A_TICK: u32 = 14;
/// How many places outside are felt for as fast as one inside.
const OUTSIDE_TIMES: u32 = 4;
/// How often it is looked whether an officer or a player is inside, in ticks.
const LOOKS_EVERY_TICKS: u64 = 10;
/// From how high over the floor it is looked for a roof, and how far up, in metres.
const ROOF_FROM_M: f64 = 1.2;
const ROOF_WITHIN_M: f64 = 14.0;
/// How far to each side it is looked for as well, in metres.
const ROOF_BESIDE_M: f64 = 0.5;
/// How far over the ground somebody under the open sky is no longer on it, in metres: up steps,
/// and in a jump.
const OFF_GROUND_M: f64 = 0.7;
const JUMPS_M: f64 = 1.6;
/// The highest an officer steps up and down, in metres.
const STEP_UP_M: f64 = 0.5;
const STEP_DOWN_M: f64 = 0.6;
/// How far beside a place the floor is felt for once more, in metres.
const BESIDE_SEAM_M: f64 = 0.04;
/// How far over the floor a wall is felt for, low and high, in metres.
const FEELS_LOW_M: f64 = 0.45;
const FEELS_HIGH_M: f64 = 1.3;
/// Half the width of an officer, in metres.
const HALF_WIDE_M: f64 = 0.15;
/// The same outside: how far a step goes, how far up or down, half the width that is felt for
/// and how far over the ground, in metres.
const STREET_STEP_M: f64 = 1.0;
const STREET_RISE_M: f64 = 0.8;
const STREET_HALF_WIDE_M: f64 = 0.25;
const STREET_FEELS_M: f64 = 0.8;
/// How long they stand and look for the way outside at most, in seconds.
const STANDS_S: f64 = 4.0;
/// How near the way in an officer goes on by it, in metres.
const FROM_DOOR_M: f64 = 1.5;
/// How many things that are no walls a line is followed through.
const THROUGH: usize = 6;
/// How near an officer on their way in starts to look for the way, in metres.
const FINDS_WAY_WITHIN_M: f64 = 90.0;
/// How far from where a way leads the player may be before another is looked for, in metres,
/// over the floor and up or down.
const STILL_THERE_M: f64 = 1.5;
/// How near a place an officer has come to it, in metres.
const THERE_M: f64 = 0.4;
/// How far an officer goes straight for a player they see, in metres.
const STRAIGHT_WITHIN_M: f64 = 15.0;
/// How far up or down somebody is on another storey, in metres.
const STOREY_APART_M: f64 = 1.8;
/// How long an officer waits who has found no way, in seconds, and how many times they look
/// before they go round another way.
const RESTS_S: f64 = 3.0;
const MOST_TRIES: u32 = 3;
/// How near a building nobody can get into an officer begins to look round it, in metres.
const NEAR_M: f64 = 25.0;
/// How far off they are then, in metres.
const ROUND_FROM_M: f64 = 40.0;
/// How far apart places are that count as looked at, in metres, and how many are kept.
const LOOKED_APART_M: f64 = 1.5;
const MOST_LOOKED: usize = 400;
/// How far to each side of where they face an officer inside sees, in radians, and how near
/// they notice somebody at their back, in metres.
const SEES_ASIDE_RAD: f64 = 1.75;
const NOTICES_M: f64 = 1.3;
/// Whoever is faster than this is heard, in metres per second.
const HEARD_M_S: f32 = 1.0;
/// How near the lift an officer sees where it goes to, in metres.
const SEES_LIFT_WITHIN_M: f64 = 9.0;
/// How long an officer takes to ride to the roof or back, in seconds.
const RIDES_S: f64 = 7.0;
/// How long a player is told that officers are inside, in seconds. Short, since it hides what a
/// lift or a door before them offers.
const TOLD_S: f64 = 3.0;
/// What they are told.
const COME_IN: &str = "The police are coming into the building.";

/// What an officer knows of the way about a building.
#[derive(Default)]
pub(super) struct Rooms {
    /// Whether they, and where they go to, are inside or up on something.
    pub(super) is_in: bool,
    pub(super) is_target_in: bool,
    /// Whether nothing is between them and the player they see.
    is_straight: bool,
    /// The way they are on, by its steps, and where it leads; nowhere for a look round.
    way: VecDeque<Geodetic>,
    leads_to: Option<Geodetic>,
    search: Option<Feeling>,
    /// The way over the ground to where that begins, and the search for it. Once there was
    /// none they go by what is before them.
    street: VecDeque<Geodetic>,
    street_search: Option<Feeling>,
    is_street_known: bool,
    /// How long they have stood and looked for it, in seconds.
    stands_s: f64,
    /// How much longer they wait before they look for a way again, in seconds, and how many
    /// times there was none.
    rests_s: f64,
    tries: u32,
    /// Whether they went in by a way or after the player, and did not only come under a roof.
    has_come_in: bool,
    /// Whether they have looked through the building, and have come out since.
    pub(super) is_done: bool,
    is_out_again: bool,
    /// Whether the player has been told of them.
    is_told: bool,
    /// How long they have ridden in the lift, in seconds.
    rides_s: f64,
}

/// A search for a way that goes on.
struct Feeling {
    axes: Axes,
    search: RoomSearch,
    leads_to: Option<Geodetic>,
    /// Whether it began where the officer wants to go.
    is_from_there: bool,
}

/// The axes that the steps of a search are laid along: those of the walls.
#[derive(Clone, Copy)]
struct Axes {
    frame: LocalFrame,
    /// The compass direction ahead, in radians.
    ahead_rad: f64,
}

impl Axes {
    fn to_world(self, (right_m, ahead_m, up_m): RoomPlace) -> DVec3 {
        let (sin, cos) = self.ahead_rad.sin_cos();
        let east = ahead_m * sin + right_m * cos;
        let north = ahead_m * cos - right_m * sin;
        self.frame.to_world(DVec3::new(east, up_m, -north))
    }

    fn of_world(self, at: DVec3) -> RoomPlace {
        let local = self.frame.to_local(at);
        let (sin, cos) = self.ahead_rad.sin_cos();
        let (east, north) = (local.x, -local.z);
        (east * cos - north * sin, east * sin + north * cos, local.y)
    }
}

/// The walls and floors of the town as an officer feels for them.
struct Walls<'a> {
    ground: &'a GroundTiles,
    physics: &'a dyn PhysicsPort,
    /// The doors of lifts that stand shut.
    shut: &'a [BodyId],
}

impl Walls<'_> {
    /// How far along the straight way from one place to another there is a wall or a floor, in
    /// metres, and the way it faces, if there is. People, cars and doors that open are none.
    fn met(&self, from: DVec3, to: DVec3) -> Option<(f64, DVec3)> {
        let far_m = (to - from).length();
        if far_m < 1e-6 {
            return None;
        }
        let way = (to - from) / far_m;
        let (mut gone_m, mut through) = (0.0, None);
        for _ in 0..THROUGH {
            let left_m = far_m - gone_m;
            let at = from + way * gone_m;
            let hit = self.physics.raycast(at, way.as_vec3(), left_m, through)?;
            if self.ground.is_fixed(hit.body) || self.shut.contains(&hit.body) {
                return Some((gone_m + hit.distance_m, hit.normal.as_dvec3()));
            }
            // A line may begin within somebody: past all of them, not only their skin.
            through = Some(hit.body);
            gone_m += hit.distance_m;
            if gone_m >= far_m {
                return None;
            }
        }
        None
    }

    /// The height of the floor under a place from a little over it, in metres above it.
    fn floor_m(&self, at: DVec3, up: DVec3) -> Option<f64> {
        let over_m = STEP_UP_M * 2.0;
        let aside = up.cross(DVec3::Z).normalize_or(DVec3::X) + up.cross(DVec3::X);
        // Two pieces of floor may meet right there, and a line pass between them.
        [DVec3::ZERO, aside * BESIDE_SEAM_M]
            .into_iter()
            .find_map(|off| {
                let at = at + off;
                let (met_m, _) = self.met(at + up * over_m, at - up * STEP_DOWN_M)?;
                (met_m > 0.0).then_some(over_m - met_m)
            })
    }

    /// Whether somebody is inside, or up on something: anywhere but on the ground under the
    /// open sky, or less than `off_m` metres over it.
    fn holds(&self, at: Geodetic, off_m: f64) -> bool {
        let up = LocalFrame::at(at).up;
        let feet = at.to_ecef();
        // A ceiling may not quite reach the wall beside a doorway.
        let along = up.cross(DVec3::Z).normalize_or(DVec3::X) * ROOF_BESIDE_M;
        let across = up.cross(along);
        let mut places = [DVec3::ZERO, along, -along, across, -across].into_iter();
        let has_roof = places.any(|off| {
            let at = feet + off;
            self.met(at + up * ROOF_FROM_M, at + up * ROOF_WITHIN_M)
                .is_some()
        });
        has_roof || {
            let ground = self
                .ground
                .surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
            ground.is_some_and(|ground_m| at.height_m - ground_m > off_m)
        }
    }

    /// The axes of the walls round a place: those of the nearest.
    fn axes(&self, at: Geodetic) -> Axes {
        const WAYS: u32 = 8;
        const WITHIN_M: f64 = 8.0;
        let frame = LocalFrame::at(at);
        let eyes = DVec3::new(0.0, FEELS_HIGH_M, 0.0);
        let mut nearest: Option<(f64, f64)> = None;
        for way in 0..WAYS {
            let (sin, cos) = (std::f64::consts::TAU * f64::from(way) / f64::from(WAYS)).sin_cos();
            let to = eyes + DVec3::new(sin, 0.0, -cos) * WITHIN_M;
            let Some((met_m, normal)) = self.met(frame.to_world(eyes), frame.to_world(to)) else {
                continue;
            };
            let normal = frame.to_local(frame.origin + normal);
            // A sloping ceiling says nothing.
            if normal.y.abs() < 0.3 && nearest.is_none_or(|(least_m, _)| met_m < least_m) {
                nearest = Some((met_m, normal.x.atan2(-normal.z)));
            }
        }
        Axes {
            frame,
            ahead_rad: nearest.map_or(0.0, |(_, rad)| rad),
        }
    }

    /// Whether an officer can go straight from one place to another on the same floor.
    fn is_clear(&self, from: Geodetic, to: Geodetic) -> bool {
        const LOOKS_M: f64 = 0.5;
        let frame = LocalFrame::at(from);
        let there = frame.to_local(to.to_ecef());
        let far_m = hypot(there.x, there.z);
        if there.y.abs() > STEP_UP_M {
            return false;
        }
        if far_m < 1e-3 {
            return true;
        }
        let aside = DVec3::new(-there.z, 0.0, there.x) * (HALF_WIDE_M / far_m);
        let sides = [
            (aside, FEELS_LOW_M),
            (-aside, FEELS_LOW_M),
            (DVec3::ZERO, FEELS_HIGH_M),
        ];
        let is_open = sides.into_iter().all(|(aside, up_m)| {
            let off = aside + DVec3::Y * up_m;
            let (from, to) = (frame.to_world(off), frame.to_world(there + off));
            self.met(from, to).is_none()
        });
        let looks = (far_m / LOOKS_M).ceil() as u32;
        is_open
            && (1..looks).all(|look| {
                let at = there * (f64::from(look) / f64::from(looks));
                self.floor_m(frame.to_world(at), frame.up)
                    .is_some_and(|off_m| off_m.abs() < STEP_UP_M)
            })
    }
}

/// The same, seen along the axes of a search.
struct Along<'a>(&'a Walls<'a>, Axes);

impl RoomFloor for Along<'_> {
    fn step(&self, from: RoomPlace, to: (f64, f64)) -> Option<f64> {
        let Self(walls, axes) = self;
        let at = axes.to_world((to.0, to.1, from.2));
        let rise_m = walls.floor_m(at, axes.frame.up)?;
        if !(-STEP_DOWN_M..=STEP_UP_M).contains(&rise_m) {
            return None;
        }
        let up_m = from.2 + rise_m;
        let (right_m, ahead_m) = (to.0 - from.0, to.1 - from.1);
        let far_m = hypot(right_m, ahead_m).max(1e-6);
        // With room before them where they come to stand.
        let on = 1.0 + HALF_WIDE_M / far_m;
        let aside = (
            -ahead_m / far_m * HALF_WIDE_M,
            right_m / far_m * HALF_WIDE_M,
        );
        let is_open = [(1.0, FEELS_LOW_M), (-1.0, FEELS_LOW_M), (0.0, FEELS_HIGH_M)]
            .into_iter()
            .all(|(side, over_m)| {
                let off = (aside.0 * side, aside.1 * side);
                let begins = axes.to_world((from.0 + off.0, from.1 + off.1, from.2 + over_m));
                let ends = axes.to_world((
                    from.0 + right_m * on + off.0,
                    from.1 + ahead_m * on + off.1,
                    from.2 + rise_m * on + over_m,
                ));
                walls.met(begins, ends).is_none()
            });
        is_open.then_some(up_m)
    }

    fn is_outside(&self, at: RoomPlace) -> bool {
        let Self(walls, axes) = self;
        !walls.holds(Geodetic::from_ecef(axes.to_world(at)), OFF_GROUND_M)
    }
}

/// The ground outside, seen along the axes of a search.
struct Outside<'a>(&'a Walls<'a>, Axes);

impl RoomFloor for Outside<'_> {
    fn step(&self, from: RoomPlace, to: (f64, f64)) -> Option<f64> {
        let Self(walls, axes) = self;
        let near = Geodetic::from_ecef(axes.to_world((to.0, to.1, from.2)));
        let ground = walls.ground;
        let ground_m = ground.surface_m(near.latitude_rad, near.longitude_rad, near.height_m)?;
        let rise_m = ground_m - near.height_m;
        if rise_m.abs() > STREET_RISE_M {
            return None;
        }
        let far_m = hypot(to.0 - from.0, to.1 - from.1).max(1e-6);
        let aside = (
            -(to.1 - from.1) / far_m * STREET_HALF_WIDE_M,
            (to.0 - from.0) / far_m * STREET_HALF_WIDE_M,
        );
        let is_open = [-1.0, 1.0].into_iter().all(|side| {
            let off = (aside.0 * side, aside.1 * side);
            let begins = (from.0 + off.0, from.1 + off.1, from.2 + STREET_FEELS_M);
            let ends = (to.0 + off.0, to.1 + off.1, from.2 + rise_m + STREET_FEELS_M);
            let (begins, ends) = (axes.to_world(begins), axes.to_world(ends));
            walls.met(begins, ends).is_none()
        });
        is_open.then_some(from.2 + rise_m)
    }

    fn is_outside(&self, _: RoomPlace) -> bool {
        false
    }
}

impl Rooms {
    /// The player has been seen or heard, so that every room may be looked at again.
    pub(super) fn looks_anew(&mut self) {
        (self.is_done, self.is_out_again) = (false, false);
    }

    /// Forgets the way they are on.
    fn stop(&mut self) {
        self.way.clear();
        self.search = None;
        self.forget_street();
        self.leads_to = None;
        self.is_straight = false;
        self.rides_s = 0.0;
    }

    fn forget_street(&mut self) {
        self.street.clear();
        self.street_search = None;
        self.is_street_known = false;
        self.stands_s = 0.0;
    }

    /// Whether the way they are on, or look for, leads to a place, or to nowhere in particular.
    fn is_for(leads_to: Option<Geodetic>, target: Option<Geodetic>) -> bool {
        match (leads_to, target) {
            (Some(leads_to), Some(target)) => {
                let (away_m, up_m) = apart(leads_to, target);
                away_m < STILL_THERE_M && up_m.abs() < STILL_THERE_M
            }
            (None, None) => true,
            _ => false,
        }
    }
}

fn is_there(at: Geodetic, target: Geodetic, within_m: f64) -> bool {
    let (away_m, up_m) = apart(at, target);
    away_m < within_m && up_m.abs() < 1.0
}

/// Whether an officer inside who faces a compass direction may see somebody: not at their back.
pub(super) fn faces(at: Geodetic, facing_rad: f64, player: Geodetic) -> bool {
    let to = LocalFrame::at(at).to_local(player.to_ecef());
    let turn = wrap_angle(to.x.atan2(-to.z) - facing_rad);
    hypot(to.x, to.z) < NOTICES_M || turn.abs() < SEES_ASIDE_RAD
}

impl Town {
    /// Where the officers are who are inside a building.
    pub(super) fn officers_inside(&self) -> impl Iterator<Item = Geodetic> + '_ {
        let officers = self.officers.iter().filter(|officer| officer.rooms.is_in);
        officers.map(|officer| officer.place)
    }

    /// A lift that a player was in has let them out: officers who stood by it as it left know
    /// where. `from` is the hall it left.
    pub(super) fn lift_is_watched(&mut self, peer: PeerId, from: Geodetic, to: Geodetic) {
        let mut is_seen = false;
        for officer in &mut self.officers {
            let (away_m, up_m) = apart(officer.place, from);
            is_seen |= officer.peer == peer
                && officer.stays_s.is_none()
                && officer.entity.is_some()
                && away_m < SEES_LIFT_WITHIN_M
                && up_m.abs() < STOREY_APART_M;
        }
        if is_seen {
            self.is_told_of(peer, to);
        }
    }

    /// Has the officers after a player look for them at a place.
    fn is_told_of(&mut self, peer: PeerId, at: Geodetic) {
        self.last_seen.insert(peer, at);
        self.rooms_looked.remove(&peer);
        for officer in self.officers.iter_mut().filter(|it| it.peer == peer) {
            officer.looks_anew();
        }
    }
}

impl PlayServer {
    /// Whether officers who are after a player hear them walk about on their floor.
    pub(super) fn hears_steps(&self, officer: &Officer, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let (away_m, up_m) = apart(officer.place, player.place);
        officer.rooms.is_in
            && !player.is_in_car()
            && !player.character.is_low()
            && player.speed_m_s.abs() > HEARD_M_S
            && away_m < self.town.law.hears_m
            && up_m.abs() < STOREY_APART_M
    }

    /// Notes the places that officers inside have looked at.
    pub(super) fn notes_looked(&mut self, peer: PeerId, officers: &[Officer], is_seen: bool) {
        if is_seen {
            self.town.rooms_looked.remove(&peer);
            return;
        }
        for officer in officers {
            if officer.peer != peer || !officer.rooms.is_in || !officer.is_looking() {
                continue;
            }
            let looked = self.town.rooms_looked.entry(peer).or_default();
            let is_new = !looked
                .iter()
                .any(|at| is_there(officer.place, *at, LOOKED_APART_M));
            if is_new && looked.len() < MOST_LOOKED {
                looked.push(officer.place);
            }
        }
    }

    /// One tick of an officer on foot who is inside a building or goes to somebody who is:
    /// towards `target`, or through its rooms where that is `None`. Returns whether they went;
    /// where not they go on over the ground.
    pub(super) fn goes_inside(
        &mut self,
        officer: &mut Officer,
        target: Option<Geodetic>,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.town.law;
        if rules.goes_in < 0.5 || !context.ports.physics.capabilities().collisions {
            return false;
        }
        let target = target.map(|target| {
            if officer.sees {
                target
            } else {
                self.blocks.out_of_lift(target)
            }
        });
        let shut = self.blocks.shut_doors();
        let turn = context.clock.tick().0 + officer.set_out_m.to_bits();
        let is_turn = turn.is_multiple_of(LOOKS_EVERY_TICKS);
        let mut rooms = std::mem::take(&mut officer.rooms);
        let walls = Walls {
            ground: &self.ground,
            physics: context.ports.physics.as_ref(),
            shut: &shut,
        };
        if is_turn {
            let was_in = rooms.is_in;
            rooms.is_in = rooms.has_come_in && walls.holds(officer.place, OFF_GROUND_M);
            rooms.has_come_in = rooms.is_in;
            rooms.is_out_again |= rooms.is_done && !rooms.is_in;
            rooms.is_target_in = target.is_none_or(|target| walls.holds(target, JUMPS_M));
            let is_sure = officer.sees
                && target.is_some_and(|target| {
                    apart(officer.place, target).0 < STRAIGHT_WITHIN_M
                        && walls.is_clear(officer.place, target)
                });
            rooms.is_straight = is_sure;
            if rooms.is_in && !was_in && rooms.is_target_in && !rooms.is_told {
                rooms.is_told = true;
                self.town.law_watch.went_in += 1;
                officer.shouts(context.clock.simulated_seconds(), &mut self.noise);
                let line = "an officer went into a building after a player";
                context.ports.telemetry.log(Severity::Info, "play", line);
                let until_s = context.clock.simulated_seconds() + TOLD_S;
                if let Some(player) = self.players.get_mut(&officer.peer) {
                    player.said = Some((COME_IN.to_owned(), until_s));
                }
            }
        }
        // Once they know the way they keep to it, wherever it takes them.
        let is_far = rooms.way.is_empty()
            && rooms.search.is_none()
            && target.is_some_and(|at| apart(officer.place, at).0 > FINDS_WAY_WITHIN_M);
        let is_outside = !rooms.is_target_in || is_far || rooms.is_out_again;
        let goes = if !rooms.is_in && is_outside {
            rooms.stop();
            false
        } else {
            self.goes_through(officer, &mut rooms, target, (dt, &shut), context)
        };
        if rooms.is_in && is_turn && self.fixtures.opens_for(officer.place) {
            let at = officer.place.to_ecef();
            self.noise.make(ow_sound::NoiseKind::RoomDoor, at, 0.0);
        }
        if rooms.is_in && is_turn {
            let is_looking = officer.is_looking();
            self.blocks.opens_lift_for(officer.place, is_looking);
        }
        officer.rooms = rooms;
        if goes {
            officer.draws(context.world);
        }
        goes
    }

    fn goes_through(
        &mut self,
        officer: &mut Officer,
        rooms: &mut Rooms,
        target: Option<Geodetic>,
        (dt, shut): (f64, &[BodyId]),
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.town.law;
        let speed_m_s = if officer.sees || !officer.is_looking() {
            rules.indoors_m_s
        } else {
            rules.searches_m_s
        };
        let step_m = speed_m_s.max(0.0) * dt;
        let walls = Walls {
            ground: &self.ground,
            physics: context.ports.physics.as_ref(),
            shut,
        };
        if let Some(target) = target.filter(|_| rooms.is_straight && officer.sees) {
            rooms.way.clear();
            rooms.search = None;
            officer.steps_to(target, step_m);
            rooms.has_come_in |= rooms.is_target_in;
            let up = LocalFrame::at(officer.place).up;
            if let Some(off_m) = walls.floor_m(officer.place.to_ecef(), up) {
                officer.place.height_m += off_m;
            }
            return true;
        }
        // To a roof and from it by the lift.
        let ride = target.and_then(|target| self.blocks.roof_ride(officer.place, target));
        let target = ride.map_or(target, |(waits, _)| Some(waits));
        if let Some((waits, lets_out)) = ride
            && is_there(officer.place, waits, 1.0)
        {
            rooms.rides_s += if self.has_power_at(officer.place) {
                dt
            } else {
                0.0
            };
            if rooms.rides_s > RIDES_S {
                rooms.stop();
                officer.place = lets_out;
                rooms.is_in = true;
            }
            return true;
        }
        if target.is_some_and(|target| rooms.is_in && is_there(officer.place, target, THERE_M)) {
            rooms.way.clear();
            return true;
        }

        // Which way?
        rooms.rests_s = (rooms.rests_s - dt).max(0.0);
        let is_wanted = !Rooms::is_for(rooms.leads_to, target) || rooms.way.is_empty();
        let is_looked_for =
            (rooms.search.as_ref()).is_some_and(|search| Rooms::is_for(search.leads_to, target));
        if is_wanted && !is_looked_for && rooms.rests_s <= 0.0 {
            rooms.search = self.feels(officer, rooms, target, &walls);
            if rooms.search.is_none() {
                rooms.rests_s = RESTS_S;
            }
        }
        let mut is_lost = false;
        if let Some(feeling) = &mut rooms.search {
            let along = Along(&walls, feeling.axes);
            match feeling.search.look(&mut self.town.room_places, &along) {
                RoomWay::Looking => {}
                RoomWay::None => {
                    is_lost = true;
                    rooms.search = None;
                }
                RoomWay::Found(way) => {
                    let axes = feeling.axes;
                    let to_place = |at: RoomPlace| Geodetic::from_ecef(axes.to_world(at));
                    let mut way: VecDeque<Geodetic> = way.into_iter().map(to_place).collect();
                    if feeling.is_from_there {
                        way.make_contiguous().reverse();
                    }
                    // They have gone on meanwhile.
                    let gone = way
                        .iter()
                        .enumerate()
                        .filter(|(_, at)| is_there(officer.place, **at, 3.0))
                        .min_by(|a, b| {
                            let away_m = |at: &Geodetic| apart(officer.place, *at).0;
                            away_m(a.1).total_cmp(&away_m(b.1))
                        })
                        .map_or(0, |(index, _)| index);
                    way.drain(..gone);
                    rooms.leads_to = feeling.leads_to;
                    rooms.way = way;
                    let leads_from = rooms.way.front().zip(rooms.street.back());
                    let is_same =
                        leads_from.is_some_and(|(door, end)| is_there(*end, *door, FROM_DOOR_M));
                    if !is_same {
                        rooms.forget_street();
                    }
                    rooms.tries = 0;
                    rooms.search = None;
                }
            }
        }
        if is_lost {
            rooms.way.clear();
            if target.is_none() {
                // Every room has been looked at.
                rooms.is_done = true;
                self.town.rooms_looked.remove(&officer.peer);
                return true;
            }
            rooms.rests_s = RESTS_S;
            rooms.tries += 1;
            if rooms.is_in || target.is_some_and(|at| apart(officer.place, at).0 < NEAR_M) {
                officer.has_come_near();
            }
            if rooms.is_in && rooms.tries >= MOST_TRIES {
                // The building has been shut round them: out, and round another way.
                rooms.stop();
                (rooms.is_in, rooms.tries) = (false, 0);
                let to = target.unwrap_or(officer.place);
                officer.place = self.town.officer_start(to, 0.0, ROUND_FROM_M);
                return false;
            }
        }
        let Some(first) = rooms.way.front().copied() else {
            return rooms.is_in;
        };
        // Up to the door over the ground.
        if !rooms.is_in && apart(officer.place, first).0 > FROM_DOOR_M {
            if !rooms.is_street_known && rooms.street_search.is_none() {
                rooms.street_search = Some(over_ground(officer.place, first));
            }
            if let Some(feeling) = &mut rooms.street_search {
                let along = Outside(&walls, feeling.axes);
                let mut places = self.town.room_places * OUTSIDE_TIMES;
                let found = feeling.search.look(&mut places, &along);
                self.town.room_places = places / OUTSIDE_TIMES;
                match found {
                    // They look about for a moment.
                    RoomWay::Looking if rooms.stands_s < STANDS_S => {
                        rooms.stands_s += dt;
                        return true;
                    }
                    RoomWay::Looking | RoomWay::None => {}
                    RoomWay::Found(way) => {
                        let axes = feeling.axes;
                        let to_place = |at: RoomPlace| Geodetic::from_ecef(axes.to_world(at));
                        rooms.street = way.into_iter().map(to_place).collect();
                    }
                }
                rooms.street_search = None;
                rooms.is_street_known = true;
            }
            if !rooms.street.is_empty() {
                follows(officer, &mut rooms.street, rules.officer_m_s * dt, &walls);
                return true;
            }
            officer.runs(
                first,
                rules.officer_m_s,
                dt,
                (&self.ground, &self.damage),
                context.ports.physics.as_ref(),
                context.world,
            );
            return true;
        }
        rooms.has_come_in = true;
        rooms.street.clear();
        follows(officer, &mut rooms.way, step_m, &walls);
        if rooms.way.is_empty() {
            rooms.is_in = walls.holds(officer.place, OFF_GROUND_M);
        }
        true
    }

    /// Begins to look for the way of an officer to `target`, or to where nobody has looked. It
    /// begins at whichever end is inside, and stays inside.
    fn feels(
        &self,
        officer: &Officer,
        rooms: &Rooms,
        target: Option<Geodetic>,
        walls: &Walls<'_>,
    ) -> Option<Feeling> {
        // Where the player stands in a jump or beside a rail, there may be no floor.
        let on_floor = |at: Geodetic| {
            let up = LocalFrame::at(at).up;
            let floors = [0.0, 1.0].into_iter().find_map(|down_m| {
                let below = at.to_ecef() - up * down_m;
                Some(walls.floor_m(below, up)? - down_m)
            });
            floors.map(|off_m| Geodetic {
                height_m: at.height_m + off_m,
                ..at
            })
        };
        // Whoever has looked through the building goes out, wherever they look next.
        let is_target_in = rooms.is_target_in && !(rooms.is_done && rooms.is_in);
        let is_from_there = target.is_some() && is_target_in;
        let start = target.filter(|_| is_from_there).unwrap_or(officer.place);
        let start = on_floor(start)?;
        let axes = walls.axes(start);
        let there = |at: Geodetic| axes.of_world(at.to_ecef());
        let goal = match target {
            None => {
                let looked = self.town.rooms_looked.get(&officer.peer);
                let looked = looked.into_iter().flatten().copied();
                RoomGoal::Unlooked(looked.chain([officer.place]).map(there).collect())
            }
            Some(_) if rooms.is_in && is_target_in && rooms.tries == 0 => {
                RoomGoal::To(there(officer.place))
            }
            Some(_) => RoomGoal::Out,
        };
        // From one building to another: out first.
        let is_from_there = is_from_there && !(rooms.is_in && rooms.tries > 0);
        let (axes, start) = if is_from_there || target.is_none() || !is_target_in {
            (axes, start)
        } else {
            let start = on_floor(officer.place)?;
            (walls.axes(start), start)
        };
        Some(Feeling {
            search: RoomSearch::new(axes.of_world(start.to_ecef()), goal, ROOM_STEP_M),
            axes,
            leads_to: target,
            is_from_there,
        })
    }
}

/// Begins to look for the way over the ground from one place to another.
fn over_ground(from: Geodetic, to: Geodetic) -> Feeling {
    let frame = LocalFrame::at(from);
    let there = frame.to_local(to.to_ecef());
    // Straight there, along the first of its axes.
    let axes = Axes {
        frame,
        ahead_rad: there.x.atan2(-there.z),
    };
    let goal = RoomGoal::To(axes.of_world(to.to_ecef()));
    Feeling {
        axes,
        search: RoomSearch::new((0.0, 0.0, 0.0), goal, STREET_STEP_M),
        leads_to: Some(to),
        is_from_there: false,
    }
}

/// Moves an officer so far along their way.
fn follows(
    officer: &mut Officer,
    way: &mut VecDeque<Geodetic>,
    mut step_m: f64,
    walls: &Walls<'_>,
) {
    while let Some(next) = way.front().copied() {
        let left_m = apart(officer.place, next).0;
        if left_m > step_m {
            let share = step_m / left_m;
            let up_m = next.height_m - officer.place.height_m;
            officer.steps_to(next, step_m);
            officer.place.height_m += up_m * share;
            return;
        }
        step_m -= left_m;
        officer.steps_to(next, left_m);
        officer.place = next;
        way.pop_front();
        // Straight across a room rather than along its walls.
        let far = [12, 6, 3]
            .into_iter()
            .find(|ahead| way.get(*ahead).is_some_and(|at| walls.is_clear(next, *at)));
        if let Some(ahead) = far {
            way.drain(..ahead);
        }
    }
}

impl Officer {
    /// A lift lets them out at a place.
    pub(super) fn is_let_out(&mut self, at: Geodetic) {
        self.place = at;
        self.rooms.stop();
    }

    /// Goes so many metres towards a place at the same height.
    fn steps_to(&mut self, to: Geodetic, step_m: f64) {
        let frame = LocalFrame::at(self.place);
        let there = frame.to_local(to.to_ecef());
        let (east, north) = (there.x, -there.z);
        let far_m = hypot(east, north);
        if far_m < 1e-3 {
            return;
        }
        self.heading_rad = east.atan2(north);
        let share = (step_m / far_m).min(1.0);
        self.place = offset(&frame, east * share, north * share, self.place.height_m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;

    #[test]
    fn the_axes_of_a_search_lead_there_and_back() {
        let at = Geodetic::from_degrees(34.01, -118.49, 12.0);
        let axes = Axes {
            frame: LocalFrame::at(at),
            ahead_rad: 0.7,
        };
        let place = axes.of_world(axes.to_world((3.0, -2.0, 1.5)));
        assert!((place.0 - 3.0).abs() < 1e-6, "{place:?}");
        assert!((place.1 + 2.0).abs() < 1e-6, "{place:?}");
        assert!((place.2 - 1.5).abs() < 1e-6, "{place:?}");
        let ahead = Geodetic::from_ecef(axes.to_world((0.0, 5.0, 0.0)));
        assert!(faces(at, 0.7, ahead));
        assert!(!faces(at, 0.7 + std::f64::consts::PI, ahead));
    }

    #[test]
    fn what_a_player_is_told_is_in_every_book() {
        assert_ne!(Language::Spanish.line(COME_IN), COME_IN);
        assert_ne!(Language::Arabic.line(COME_IN), COME_IN);
    }
}
