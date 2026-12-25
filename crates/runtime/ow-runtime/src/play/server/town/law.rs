//! Pushing people over, and the law's answer to harm.
//!
//! A player on foot can push whoever stands just in front of them: that
//! person sits down a step back and is up again in a moment. Pushes and
//! knock-downs draw the law's attention. A little earns a warning; more
//! sends an officer, who sets out on foot from a road some way off,
//! runs to the player and hands out a penalty. A player who stays far
//! enough away for long enough is lost. Nobody is arrested or hurt.
//! All of it is in the `conflict` and `law` rules.

use super::knock::PUSHED_HIGH;
use super::{Town, apart, offset};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::ragdoll::Fall;
use crate::{ServerContext, spawn_replicated};
use ow_agents::{Deed, SearchEnd, Standing, Thrown};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};

/// The colour of an officer's uniform.
const OFFICER_COLOR: [f32; 4] = [0.08, 0.10, 0.28, 1.0];
/// How long an officer stays beside a player they have stopped, in seconds.
const OFFICER_STAYS_S: f64 = 6.0;
/// How long a player is told what the law has done, in seconds.
const TOLD_FOR_S: f64 = 8.0;
/// How far above and below them a player can push someone, in metres.
const PUSH_HEIGHT_M: f64 = 1.5;

/// What the law has done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LawWatch {
    /// How many times a player has pushed someone over.
    pub pushes: u32,
    /// How many warnings have been given.
    pub warnings: u32,
    /// How many times an officer has set out.
    pub searches: u32,
    /// How many times an officer has stopped a player.
    pub stopped: u32,
    /// How many times a player has been lost.
    pub lost: u32,
    /// What players have been made to pay on being stopped, in cents.
    pub penalties_cents: i64,
    /// Where the officers are.
    pub officers: Vec<Geodetic>,
    /// How far the last officer to stop a player set out from them, in metres.
    pub last_set_out_m: f64,
    /// How long the last officer to stop a player took to arrive, in seconds.
    pub last_arrival_s: f64,
}

/// An officer coming for a player.
pub(in crate::play::server) struct Officer {
    /// Whom they are coming for.
    peer: PeerId,
    place: Geodetic,
    /// The compass direction they face, in radians.
    heading_rad: f64,
    entity: Entity,
    /// How far from the player they set out, in metres.
    set_out_m: f64,
    /// How long they have been coming, in seconds.
    coming_s: f64,
    /// Once they have stopped the player: the seconds they stay.
    stays_s: Option<f64>,
}

impl Town {
    /// Whoever on their feet stands nearest in front of someone at `from`
    /// facing `heading_rad`, within reach of a push, as things stood at the
    /// tick `seen`, or now when it is 0.
    pub(super) fn in_front(&self, from: Geodetic, heading_rad: f64, seen: u64) -> Option<usize> {
        let rules = self.conflict;
        let (ahead_east, ahead_north) = heading_rad.sin_cos();
        self.people
            .iter()
            .enumerate()
            .filter(|(_, person)| person.composure.can_be_knocked())
            .filter_map(|(index, person)| {
                let stood = person.trail.at(seen).unwrap_or(person.place);
                let (over_m, up_m) = apart(from, stood);
                if over_m > rules.push_reach_m || up_m.abs() > PUSH_HEIGHT_M {
                    return None;
                }
                let pusher = person.frame.to_local(from.to_ecef());
                let there = person.frame.to_local(stood.to_ecef());
                let (east, north) = (there.x, -there.z);
                let ahead = (east - pusher.x) * ahead_east + (north + pusher.z) * ahead_north;
                (ahead > 0.0).then_some((index, over_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Pushes over whoever stands nearest in front of someone at
    /// `from` facing `heading_rad`, as things stood at the tick `seen`, or
    /// now when it is 0. Returns where that person stands and their number.
    fn push(&mut self, from: Geodetic, heading_rad: f64, seen: u64) -> Option<(Geodetic, u64)> {
        let rules = self.conflict;
        let (ahead_east, ahead_north) = heading_rad.sin_cos();
        let index = self.in_front(from, heading_rad, seen)?;
        let person = self.people.get_mut(index)?;
        if !person.composure.push(&rules) {
            return None;
        }
        let (east, north) = person.local();
        person.thrown = Some(Thrown::pushed(
            (east, north, person.place.height_m),
            heading_rad,
            &rules,
        ));
        let along = DVec3::new(ahead_east, 0.0, -ahead_north);
        person.fall = Some(Fall {
            velocity: person.frame.direction_to_world(along).as_vec3()
                * rules.push_m_s.max(0.0) as f32,
            topple: PUSHED_HIGH,
            facing_rad: person.heading_rad,
        });
        person.heading_rad = heading_rad;
        Some((person.place, person.id))
    }

    /// A place on a road about `from_m` metres from `player`, for an
    /// officer to set out from; straight behind where the player faces
    /// when no road is known.
    fn officer_start(&self, player: Geodetic, facing_rad: f64, from_m: f64) -> Geodetic {
        let on_a_road = self
            .stretches
            .values()
            .flatten()
            .flat_map(|stretch| {
                stretch
                    .line
                    .iter()
                    .zip(&stretch.heights)
                    .map(|(point, height_m)| offset(&stretch.frame, point.0, point.1, *height_m))
            })
            .map(|place| (place, (apart(player, place).0 - from_m).abs()))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        match on_a_road {
            Some((place, off_m)) if off_m < from_m * 0.5 => place,
            _ => {
                let frame = LocalFrame::at(player);
                offset(
                    &frame,
                    -facing_rad.sin() * from_m,
                    -facing_rad.cos() * from_m,
                    player.height_m,
                )
            }
        }
    }

    /// Moves an officer towards `target` for `dt` seconds, over the ground.
    fn officer_runs(
        officer: &mut Officer,
        target: Geodetic,
        speed_m_s: f64,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let frame = LocalFrame::at(officer.place);
        let to = frame.to_local(target.to_ecef());
        let (east, north) = (to.x, -to.z);
        let left = east.hypot(north);
        if left > 1e-6 {
            let step = (speed_m_s.max(0.0) * dt).min(left);
            let mut place = offset(
                &frame,
                east / left * step,
                north / left * step,
                officer.place.height_m,
            );
            place.height_m = ground
                .surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
                .unwrap_or(target.height_m);
            officer.place = place;
            officer.heading_rad = east.atan2(north);
        }
        if let Some(transform) = world.get_mut::<Transform>(officer.entity) {
            *transform = PlayServer::person_transform(officer.place, officer.heading_rad);
        }
    }
}

impl PlayServer {
    /// The push control: a player on their feet pushes over whoever
    /// stands just in front of them, as they saw it: `seen_tick` is the
    /// tick their screen was showing, or 0 for now.
    pub(in crate::play::server) fn push_pressed(
        &mut self,
        peer: PeerId,
        seen_tick: u64,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let on_foot = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.composure.is_down();
        if !on_foot {
            return;
        }
        let Some((at, id)) = self
            .town
            .push(player.place, player.character.facing_rad, seen_tick)
        else {
            return;
        };
        self.note_deed(peer, id, Deed::Harmed);
        self.town.law_watch.pushes += 1;
        let within_m = self.town.conflict.push_seen_within_m;
        let ran = self.town.frighten(at, within_m);
        let follows = self.offend(peer, self.town.law.push_heat, context);
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((
                format!("You pushed someone over.{follows}"),
                context.clock.simulated_seconds() + TOLD_FOR_S,
            ));
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player pushed someone over; {ran} people hurried away; {} pushed over \
                 in this session",
                self.town.law_watch.pushes
            ),
        );
    }

    /// Adds to the attention a player has drawn, warns them or sends an
    /// officer, and returns what to tell them about it: nothing, or a
    /// sentence with a space before it.
    pub(in crate::play::server) fn offend(
        &mut self,
        peer: PeerId,
        heat: f64,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        let rules = self.town.law;
        let Some(player) = self.players.get_mut(&peer) else {
            return "";
        };
        match player.attention.offend(heat, &rules) {
            None | Some(Standing::Unnoticed) => "",
            Some(Standing::Warned) => {
                self.town.law_watch.warnings += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    "someone called the police about a player, who was warned",
                );
                " Someone has called the police."
            }
            Some(Standing::Sought) => {
                let (place, facing_rad) = (player.place, player.character.facing_rad);
                let start =
                    self.town
                        .officer_start(place, facing_rad, rules.officer_from_m.max(0.0));
                let set_out_m = apart(place, start).0;
                let size = self.person_size();
                let (entity, _) = spawn_replicated(
                    context.world,
                    Self::person_transform(start, 0.0),
                    Appearance::Figure {
                        kind: StandIn::Person,
                        size: Vec3::new(size.x, size.y, size.z),
                        color: OFFICER_COLOR,
                        ground_drop: 0.0,
                    },
                );
                self.town.officers.push(Officer {
                    peer,
                    place: start,
                    heading_rad: 0.0,
                    entity,
                    set_out_m,
                    coming_s: 0.0,
                    stays_s: None,
                });
                self.town.law_watch.searches += 1;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("an officer set out on foot {set_out_m:.0} m from a player"),
                );
                " An officer is on the way."
            }
        }
    }

    /// One tick of the law: attention fades, officers run to their
    /// players, stop them or lose them, and go.
    pub(in crate::play::server) fn step_law(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.law;
        let now = context.clock.simulated_seconds();
        let mut officers = std::mem::take(&mut self.town.officers);
        officers.retain_mut(|officer| {
            let Some(player) = self.players.get_mut(&officer.peer) else {
                context.world.despawn(officer.entity);
                return false;
            };
            if let Some(stays_s) = &mut officer.stays_s {
                *stays_s -= dt;
                if *stays_s <= 0.0 {
                    context.world.despawn(officer.entity);
                    return false;
                }
                return true;
            }
            officer.coming_s += dt;
            Town::officer_runs(
                officer,
                player.place,
                rules.officer_m_s,
                dt,
                &self.ground,
                context.world,
            );
            let apart_m = apart(officer.place, player.place).0;
            match player.attention.pass(dt, Some(apart_m), &rules) {
                None => true,
                Some(SearchEnd::Stopped { penalty_cents }) => {
                    // A penalty is owed whether or not it can be paid.
                    player.inventory.money_cents -= penalty_cents;
                    player.said = Some((
                        format!(
                            "An officer stopped you. Penalty: {}.",
                            money_text(penalty_cents)
                        ),
                        now + TOLD_FOR_S,
                    ));
                    let watch = &mut self.town.law_watch;
                    watch.stopped += 1;
                    watch.penalties_cents += penalty_cents;
                    watch.last_set_out_m = officer.set_out_m;
                    watch.last_arrival_s = officer.coming_s;
                    officer.stays_s = Some(OFFICER_STAYS_S);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "an officer who set out {:.0} m away reached a player after \
                             {:.0} s; the penalty was {}",
                            officer.set_out_m,
                            officer.coming_s,
                            money_text(penalty_cents)
                        ),
                    );
                    true
                }
                Some(SearchEnd::Lost) => {
                    player.said = Some(("The police have lost you.".to_owned(), now + TOLD_FOR_S));
                    self.town.law_watch.lost += 1;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "an officer lost a player {apart_m:.0} m away after {:.0} s",
                            officer.coming_s
                        ),
                    );
                    context.world.despawn(officer.entity);
                    false
                }
            }
        });
        for (peer, player) in &mut self.players {
            let coming = officers
                .iter()
                .any(|officer| officer.peer == *peer && officer.stays_s.is_none());
            if !coming {
                player.attention.pass(dt, None, &rules);
            }
        }
        self.town.law_watch.officers = officers.iter().map(|officer| officer.place).collect();
        self.town.officers = officers;
        if self
            .town
            .watch_ticks
            .is_multiple_of(super::knock::WATCH_EVERY_TICKS)
        {
            context.world.insert_resource(self.town.law_watch.clone());
        }
    }
}
