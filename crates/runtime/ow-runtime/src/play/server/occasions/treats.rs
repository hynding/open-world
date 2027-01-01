//! Children who go from door to door on the last evening of October, and the sweets there are
//! for a player who does.

use super::super::town::festive::{Front, way_to};
use super::super::{PlayServer, Player};
use super::{Figure, Offer, SEEN_WITHIN_M, VANISH_BEYOND_M, from_there, is_in_reach, nearest_m};
use crate::ServerContext;
use ow_agents::{Beat, BeatStop, Holiday};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_session::StandIn;
use std::collections::BTreeSet;

/// How near a player the houses are that they go to, in metres.
const HOUSES_WITHIN_M: f64 = 140.0;
/// How many houses one group goes to at least and at most.
const HOUSES: (usize, usize) = (3, 7);
/// How far it is from the path of one house to that of the next at most, in metres, and how
/// far apart the places are at which it is seen whether a road lies between.
const NEXT_WITHIN_M: f64 = 60.0;
const LOOKED_EVERY_M: f64 = 2.5;
/// How fast they go, in metres per second, and how long they stand at a door, in seconds.
const WALKS_M_S: f64 = 1.15;
const AT_DOOR_S: f64 = 9.0;
/// How long after one another they come, in seconds, and how far to the side of one another.
const BEHIND_S: f64 = 1.1;
const ASIDE_M: [f64; 4] = [-0.45, 0.45, 0.0, -0.3];
/// How near a door one has to be, in metres.
const DOOR_REACH_M: f64 = 1.8;
/// What a player is given.
const SWEETS: &str = "sweets";
/// How many places in its round a group may set out from.
const SETS_OUT: u32 = 16;
/// How tall children are against a grown person, from the least to the most.
const CHILD_SHARE: (f64, f64) = (0.62, 0.82);
const SHIRTS: [[f32; 4]; 5] = [
    [0.65, 0.08, 0.05, 1.0],
    [0.05, 0.2, 0.55, 1.0],
    [0.7, 0.35, 0.02, 1.0],
    [0.1, 0.4, 0.15, 1.0],
    [0.35, 0.08, 0.4, 1.0],
];

struct Group {
    /// The house their round begins at.
    first: u64,
    frame: LocalFrame,
    beat: Beat,
    /// How far into the round they were when the session began, in seconds.
    ahead_s: f64,
    members: Vec<Figure>,
}

/// The children who are out.
#[derive(Default)]
pub(super) struct Treats {
    groups: Vec<Group>,
    /// The houses each player has been to, by the day.
    given: BTreeSet<(PeerId, i64, u64)>,
    /// The doors near a player with sweets behind them.
    doors: Vec<Front>,
}

impl Treats {
    pub(super) fn places(&self) -> impl Iterator<Item = Geodetic> {
        let members = self.groups.iter().flat_map(|group| &group.members);
        members.map(|figure| figure.place)
    }
}

impl Group {
    /// Where the member of a number is at a moment, and which way they look.
    fn place(&self, number: usize, seconds: f64) -> (Geodetic, f64) {
        let now = self
            .beat
            .at(seconds + self.ahead_s - number as f64 * BEHIND_S);
        let at = self.frame.to_world(DVec3::new(now.at.0, 0.0, -now.at.1));
        let aside_m = ASIDE_M[number % ASIDE_M.len()];
        let at = Geodetic::from_ecef(at);
        (
            from_there(at, now.heading_rad, (aside_m, 0.0)),
            now.heading_rad,
        )
    }
}

impl PlayServer {
    /// Whether whoever goes straight from one place to another crosses a road.
    fn crosses_a_road(&self, from: Geodetic, to: Geodetic) -> bool {
        let (long_m, way_rad) = way_to(from, to);
        let steps = (long_m / LOOKED_EVERY_M).ceil() as u32;
        (0..=steps).any(|step| {
            let ahead_m = long_m * f64::from(step) / f64::from(steps.max(1));
            self.town
                .is_driven(from_there(from, way_rad, (0.0, ahead_m)))
        })
    }

    /// Has groups of children set out near the players on their evening, and go home after it.
    pub(super) fn look_for_treats(&mut self, players: &[DVec3], context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let mut groups = std::mem::take(&mut self.occasions.treats.groups);
        groups.retain(|group| {
            let away = group
                .members
                .iter()
                .map(|figure| nearest_m(players, figure.place.to_ecef()));
            let away_m = away.fold(f64::MAX, f64::min);
            let first = group.members.first().map(|figure| figure.place.to_ecef());
            let is_on = first.is_some_and(|at| self.has_treats(seconds, at));
            let stays = away_m < VANISH_BEYOND_M && (is_on || away_m < SEEN_WITHIN_M);
            if !stays {
                for figure in &group.members {
                    context.world.despawn(figure.entity);
                }
            }
            stays
        });
        let mut fronts: Vec<Front> = Vec::new();
        for player in players {
            if self.has_treats(seconds, *player) {
                for front in self.town.fronts_near(*player, HOUSES_WITHIN_M) {
                    let is_new = !fronts.iter().any(|other| other.building == front.building);
                    if is_new && self.is_dressed(Holiday::Halloween, front.building, seconds) {
                        fronts.push(front);
                    }
                }
            }
        }
        self.occasions.watch.treat_doors = fronts.iter().map(|front| front.door).collect();
        self.occasions.treats.doors.clone_from(&fronts);
        let most = self.occasions.holiday.treats_groups.max(0.0) as usize;
        if groups.len() < most {
            // Each round begins at a house no other one goes to.
            let taken: BTreeSet<u64> = groups.iter().map(|group| group.first).collect();
            let begin = fronts
                .iter()
                .filter(|front| !taken.contains(&front.building))
                .min_by_key(|front| SeededRng::new(front.building ^ seconds as u64).next_u64());
            let round = begin.and_then(|begin| self.round_from(*begin, &fronts));
            if let Some(group) =
                round.and_then(|round| self.sets_out(round, seconds, players, context))
            {
                let at = group.members.first().map(|figure| figure.place);
                if let Some(at) = at {
                    Self::log_occasion("children go from door to door", at, context);
                }
                groups.push(group);
            }
        }
        self.occasions.treats.groups = groups;
    }

    /// The houses of a round, from one to the nearest that is left on the same side of the road.
    fn round_from(&self, begin: Front, fronts: &[Front]) -> Option<Vec<Front>> {
        let mut round = vec![begin];
        while let Some(last) = round.last().filter(|_| round.len() < HOUSES.1).copied() {
            let next = fronts
                .iter()
                .filter(|front| !round.iter().any(|been| been.building == front.building))
                .map(|front| (way_to(last.gate, front.gate).0, front))
                .filter(|(away_m, front)| {
                    *away_m < NEXT_WITHIN_M && !self.crosses_a_road(last.gate, front.gate)
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, next)) = next else { break };
            round.push(*next);
        }
        (round.len() >= HOUSES.0).then_some(round)
    }

    /// A group that is on its round where no player sees it appear.
    fn sets_out(
        &self,
        round: Vec<Front>,
        seconds: f64,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) -> Option<Group> {
        let first = round.first()?;
        let frame = LocalFrame::at(first.gate);
        let plan = |at: Geodetic| {
            let local = frame.to_local(at.to_ecef());
            (local.x, -local.z)
        };
        let mut stops = Vec::new();
        for front in &round {
            let (gate, door) = (plan(front.gate), plan(front.door));
            stops.push(BeatStop::passing(gate));
            stops.push(BeatStop {
                at: door,
                waits_s: AT_DOOR_S,
                faces_rad: Some((door.0 - gate.0).atan2(door.1 - gate.1)),
            });
            stops.push(BeatStop::passing(gate));
        }
        // Back along the street the way they came.
        let back = round.iter().rev().skip(1);
        stops.extend(back.map(|front| BeatStop::passing(plan(front.gate))));
        let beat = Beat::new(stops, WALKS_M_S)?;
        let mut rng = SeededRng::new(first.building);
        let many = 3 + rng.index(3);
        let mut group = Group {
            first: first.building,
            frame,
            beat,
            ahead_s: 0.0,
            members: Vec::new(),
        };
        let round_s = group.beat.round_s();
        let hidden = (0..SETS_OUT).find(|part| {
            group.ahead_s = round_s * f64::from(*part) / f64::from(SETS_OUT);
            (0..many).all(|number| {
                let (at, _) = group.place(number, seconds);
                nearest_m(players, at.to_ecef()) > SEEN_WITHIN_M
            })
        });
        // Whoever has only just come finds them there.
        if hidden.is_none() && seconds > super::TOLD_FOR_S {
            return None;
        }
        let grown = self.person_size();
        for number in 0..many {
            let is_grown = number + 1 == many;
            let share = if is_grown {
                1.0
            } else {
                rng.range(CHILD_SHARE.0, CHILD_SHARE.1)
            };
            let kind = match rng.index(5) {
                _ if is_grown => StandIn::Person,
                0 | 1 => StandIn::Ghost,
                2 | 3 => StandIn::Witch,
                _ => StandIn::Person,
            };
            let share = share as f32;
            let size = Vec3::new(grown.x * share, grown.y * share, grown.z * share);
            let color = SHIRTS[rng.index(SHIRTS.len())];
            let (at, heading_rad) = group.place(number, seconds);
            let height_m = self
                .ground
                .height_m(at.latitude_rad, at.longitude_rad)
                .unwrap_or(first.gate.height_m);
            let place = Geodetic { height_m, ..at };
            group.members.push(Figure::new(
                context.world,
                (kind, size, color),
                (place, heading_rad),
            ));
        }
        Some(group)
    }

    pub(super) fn treats_go_on(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let ground = &self.ground;
        for group in &mut self.occasions.treats.groups {
            let places: Vec<_> = (0..group.members.len())
                .map(|number| group.place(number, seconds))
                .collect();
            for (figure, (at, heading_rad)) in group.members.iter_mut().zip(places) {
                figure.goes(at, heading_rad, ground, context.world);
            }
        }
    }

    pub(super) fn treat_offer(&self, peer: PeerId, player: &Player) -> Option<Offer> {
        let treats = &self.occasions.treats;
        let front = treats.doors.iter().find(|front| {
            let level = Geodetic {
                height_m: player.place.height_m,
                ..front.door
            };
            is_in_reach(player, level, DOOR_REACH_M)
        })?;
        let been = treats
            .given
            .iter()
            .any(|(who, _, building)| (*who, *building) == (peer, front.building));
        (!been).then_some(Offer::Treat(front.building))
    }

    pub(super) fn take_treat(&mut self, peer: PeerId, building: u64, seconds: f64) -> String {
        let day = (self.local_hours(seconds) / 24.0).floor() as i64;
        let treats = &mut self.occasions.treats;
        treats.given.retain(|(_, on, _)| *on == day);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player
            .inventory
            .add(SWEETS, 1, &self.town.catalogue)
            .is_err()
        {
            return "You cannot carry any more.".to_owned();
        }
        treats.given.insert((peer, day, building));
        self.occasions.watch.treats += 1;
        "Happy Halloween! Here is a bag of sweets.".to_owned()
    }
}
