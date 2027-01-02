//! Boats that are towed in.
//!
//! A mission can put out a boat that is to be brought somewhere. Whoever comes up to it at the
//! wheel of a motorboat has it on a line from then on, and it goes along behind them until they
//! get out. Nobody has to tie a knot: at sea there is nothing to stand on for that.

use super::PlayServer;
use super::craft::Craft;
use super::haul::stretched;
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3, wrap_angle};
use ow_port_net::PeerId;
use ow_session::{Appearance, NetId, PrimitiveShape};

/// How near the middle of a motorboat has to come to that of another to take it in tow, in
/// metres.
const TIED_WITHIN_M: f64 = 18.0;
/// How long the line between them is, in metres.
const LINE_M: f64 = 9.0;
/// How far the ends of the line are from the middle of each boat, at the stern of one and the bow
/// of the other, and how high over the water, in metres.
const STERN_M: f64 = 2.8;
const BOW_M: f64 = 2.0;
const OVER_WATER_M: f64 = 0.6;
/// How thick the line is drawn, in metres, and its colour.
const LINE_THICK_M: f32 = 0.04;
const LINE_COLOR: [f32; 4] = [0.85, 0.82, 0.7, 1.0];
/// How much of the way to the line the bow turns in a second for each metre it is pulled along.
const TURNS_PER_M: f64 = 0.5;
/// How fast a motorboat gets with another in tow, in metres per second, and how much of what it
/// has over that it loses in a second.
const TOWS_AT_M_S: f64 = 8.0;
const SLOWS_PER_S: f64 = 1.5;
/// How long a player is told that they have it on a line, in seconds.
const TOLD_FOR_S: f64 = 6.0;

/// One boat on a line behind another.
#[derive(Debug)]
pub(super) struct BoatTow {
    /// Who steers the boat in front.
    by: PeerId,
    /// The boat behind.
    towed: NetId,
    /// What is drawn between them.
    line: Entity,
}

/// Whether a scenario can have one of this kind towed.
fn is_hull(craft: &mut Craft) -> Option<&mut f64> {
    match craft {
        Craft::Boat(boat) => Some(&mut boat.heading_rad),
        Craft::Dinghy(dinghy) => Some(&mut dinghy.hull.heading_rad),
        _ => None,
    }
}

/// Where a place on a boat is, so far ahead of its middle in metres.
fn on_hull(place: Geodetic, heading_rad: f64, ahead_m: f64) -> DVec3 {
    let ahead = ow_character::heading_vector(heading_rad) * ahead_m;
    LocalFrame::at(place).to_world(ahead + DVec3::new(0.0, OVER_WATER_M, 0.0))
}

impl PlayServer {
    /// Ties on what is to be towed, pulls along what is and lets go of what nobody tows.
    pub(super) fn step_boat_tows(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.tie_boats(context);
        let mut tows = std::mem::take(&mut self.boat_tows);
        tows.retain(|tow| {
            let goes_on = self.pull_boat(tow, dt, context);
            if !goes_on {
                context.world.despawn(tow.line);
            }
            goes_on
        });
        self.boat_tows = tows;
    }

    /// The motorboat a player steers, as its number among the vehicles.
    fn motorboat_of(&self, peer: PeerId) -> Option<usize> {
        let index = self.players.get(&peer)?.riding?;
        let unit = self.crafts.get(index)?;
        (matches!(unit.craft, Craft::Boat(_)) && unit.rider == Some(peer)).then_some(index)
    }

    fn tie_boats(&mut self, context: &mut ServerContext<'_>) {
        let now = context.clock.simulated_seconds();
        for (owner, towed) in self.stage.towed() {
            if self.boat_tows.iter().any(|tow| tow.towed == towed) {
                continue;
            }
            let Some(lies) = (self.crafts.iter())
                .find(|unit| unit.net_id == towed && unit.rider.is_none())
                .map(|unit| unit.place)
            else {
                continue;
            };
            let may = |peer: PeerId| {
                owner.is_none_or(|owner| owner == peer || self.friends.are(owner, peer))
            };
            let by = (self.players.keys().copied()).find(|peer| {
                let boat = self.motorboat_of(*peer).and_then(|it| self.crafts.get(it));
                may(*peer)
                    && self.boat_tows.iter().all(|tow| tow.by != *peer)
                    && boat.is_some_and(|boat| {
                        boat.net_id != towed
                            && boat.place.to_ecef().distance(lies.to_ecef()) <= TIED_WITHIN_M
                    })
            });
            let Some(by) = by else {
                continue;
            };
            let (line, _) = spawn_replicated(
                context.world,
                Transform::from_translation(lies.to_ecef()),
                Appearance::Primitive {
                    shape: PrimitiveShape::Cuboid,
                    size: Vec3::new(LINE_THICK_M, LINE_THICK_M, 1.0),
                    color: LINE_COLOR,
                },
            );
            self.boat_tows.push(BoatTow { by, towed, line });
            if let Some(player) = self.players.get_mut(&by) {
                let words = "You have it on a line. It comes along behind you.".to_owned();
                player.said = Some((words, now + TOLD_FOR_S));
            }
        }
    }

    /// Pulls one along. Whether it is still towed.
    fn pull_boat(&mut self, tow: &BoatTow, dt: f64, context: &mut ServerContext<'_>) -> bool {
        let Some(front) = self.motorboat_of(tow.by) else {
            return false;
        };
        let Some(Craft::Boat(boat)) = self.crafts.get_mut(front).map(|unit| &mut unit.craft) else {
            return false;
        };
        if boat.speed_m_s > TOWS_AT_M_S {
            boat.speed_m_s -= (boat.speed_m_s - TOWS_AT_M_S) * (SLOWS_PER_S * dt).min(1.0);
        }
        let heading_rad = boat.heading_rad;
        let Some(stern) =
            (self.crafts.get(front)).map(|unit| on_hull(unit.place, heading_rad, -STERN_M))
        else {
            return false;
        };
        let Some(unit) =
            (self.crafts.iter_mut()).find(|unit| unit.net_id == tow.towed && unit.rider.is_none())
        else {
            return false;
        };
        let place = unit.place;
        let Some(heading_rad) = is_hull(&mut unit.craft) else {
            return false;
        };
        let frame = LocalFrame::at(place);
        let way = frame.to_local(stern) - frame.to_local(on_hull(place, *heading_rad, BOW_M));
        let level = DVec3::new(way.x, 0.0, way.z);
        let pulled_m = (level.length() - LINE_M).max(0.0);
        if pulled_m > 0.0 {
            let to_rad = level.x.atan2(-level.z);
            let turn = wrap_angle(to_rad - *heading_rad);
            *heading_rad += turn * (pulled_m * TURNS_PER_M).min(1.0);
            let moved = Geodetic::from_ecef(frame.to_world(level * (pulled_m / level.length())));
            unit.place = Geodetic::new(moved.latitude_rad, moved.longitude_rad, place.height_m);
        }
        let bow = on_hull(unit.place, *heading_rad, BOW_M);
        if let Some(shown) = context.world.get_mut::<Transform>(tow.line) {
            *shown = stretched(stern, bow);
        }
        true
    }
}
