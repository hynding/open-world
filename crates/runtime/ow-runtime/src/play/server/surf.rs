//! The surf: breakers running in to the beach, and players riding them.
//!
//! The breakers are `ow_ocean::SurfRules`. This module shows the ones
//! near each player as low ridges on the water, as tall as the depth
//! under them makes them, and picks up a player who has a board and is
//! paddling a breaker's way as its crest reaches them. The ride itself
//! is moved with the players on foot, in `walk`.

use super::PlayServer;
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::GearKind;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_ocean::SurfRules;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use std::collections::{BTreeMap, BTreeSet};

/// How long the ridge drawn for a breaker is, along its crest, in metres.
const RIDGE_LONG_M: f32 = 70.0;
/// How thick a ridge is from back to front, in metres, and how much of its
/// height it is thicker by.
const RIDGE_THICK_M: f32 = 5.0;
const RIDGE_THICKER: f32 = 5.0;
/// In what steps a ridge is told to have grown, in metres, and to have whitened, as
/// a share. What it looks like is sent anew at every step, so not at every tick.
const FACE_STEP_M: f64 = 0.04;
const WHITE_STEP: f64 = 1.0 / 16.0;
/// How much less of a wave turns white in the middle of a rip current, as a share.
const HELD_IN_RIP: f64 = 0.75;
/// The lowest face worth drawing, in metres.
const RIDGE_FROM_M: f64 = 0.12;
/// How many crests ahead of and behind a player are looked at.
const CRESTS_EACH_WAY: i64 = 2;
/// The colours of a breaker's water before it breaks and once it is all
/// white, as linear red, green, blue and alpha.
const WATER_COLOR: [f32; 4] = [0.02, 0.1, 0.12, 1.0];
const WHITE_WATER_COLOR: [f32; 4] = [0.6, 0.7, 0.72, 1.0];
/// The size of a board with someone on it: the board's width, the
/// height of the two and the board's length, in metres.
const SURFER_SIZE_M: Vec3 = Vec3::new(0.55, 1.85, 2.0);
/// The colour of a surfer's wetsuit.
const SURFER_COLOR: [f32; 4] = [0.08, 0.1, 0.14, 1.0];
/// How long a player is told how a ride went, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// How the surf has gone, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SurfWatch {
    /// How many breakers are shown to the players now.
    pub breakers_shown: usize,
    /// The tallest face among them, in metres.
    pub tallest_face_m: f64,
    /// How many waves have been caught.
    pub rides: u32,
    /// How many players are on a wave now.
    pub riding: usize,
    /// How deep the water was where the last wave was caught, in metres.
    pub last_caught_depth_m: f64,
    /// How far the last ride that ended went, in metres.
    pub last_ride_m: f64,
    /// How many rides ended in the shallows, the wave ridden out.
    pub ridden_out: u32,
}

/// How far ahead of its crest, against how thick it is, and how far up its face
/// a wave is ridden.
const RIDER_AHEAD_SHARE: f64 = 0.23;
const RIDER_UP_SHARE: f64 = 0.24;
/// How far over the water the underside of a board is, in metres.
const BOARD_OVER_M: f64 = 0.06;

/// How thick a ridge with a face of so many metres is drawn, in metres.
pub(super) fn thick_m(face_m: f64) -> f32 {
    RIDGE_THICK_M + RIDGE_THICKER * face_m as f32
}

/// How far ahead of its crest and how far over the sea's level a wave with a
/// face of `face_m` metres carries whoever rides it, in metres.
pub(super) fn rider_on(face_m: f64) -> (f64, f64) {
    (
        f64::from(thick_m(face_m)) * RIDER_AHEAD_SHARE,
        face_m * RIDER_UP_SHARE + BOARD_OVER_M,
    )
}

/// The surf of a session.
pub(super) struct Surfing {
    pub(super) rules: SurfRules,
    /// The ridges drawn, by the player they are drawn for and the
    /// number of the crest.
    ridges: BTreeMap<(PeerId, i64), Entity>,
    pub(super) watch: SurfWatch,
}

impl Surfing {
    pub(super) fn new(rules: SurfRules) -> Self {
        Self {
            rules,
            ridges: BTreeMap::new(),
            watch: SurfWatch::default(),
        }
    }
}

/// How near the side of a hull a surfer comes off, in metres.
const HULL_ROOM_M: f64 = 0.8;

/// A boat with nobody in it that lies in the water.
#[derive(Debug, Clone, Copy)]
pub(super) struct EmptyHull {
    at: Geodetic,
    /// The compass direction its bow points, in radians.
    heading_rad: f64,
    /// Half of how wide and of how long it is, in metres.
    half_m: (f64, f64),
}

impl EmptyHull {
    /// Whether someone on a wave at `place` runs into it.
    pub(super) fn is_met_at(&self, place: Geodetic) -> bool {
        let level = Geodetic::new(place.latitude_rad, place.longitude_rad, self.at.height_m);
        let away = LocalFrame::at(self.at).to_local(level.to_ecef());
        let (east, north) = (away.x, -away.z);
        let (sin, cos) = self.heading_rad.sin_cos();
        let (ahead_m, aside_m) = (east * sin + north * cos, east * cos - north * sin);
        ahead_m.abs() < self.half_m.1 + HULL_ROOM_M && aside_m.abs() < self.half_m.0 + HULL_ROOM_M
    }
}

/// The flat map the breakers are laid out on: metres east and north of
/// where the session starts, true to the ground for as far as surf is
/// looked for.
#[derive(Debug, Clone, Copy)]
pub(super) struct SurfMap(LocalFrame);

impl SurfMap {
    /// Where a place is on the map, in metres east and north.
    pub(super) fn of(&self, at: Geodetic) -> (f64, f64) {
        let local = self.0.to_local(at.to_ecef());
        (local.x, -local.z)
    }

    /// The place on the globe of a place on the map, at height zero.
    pub(super) fn place(&self, east_m: f64, north_m: f64) -> Geodetic {
        let mut at = Geodetic::from_ecef(self.0.to_world(DVec3::new(east_m, 0.0, -north_m)));
        at.height_m = 0.0;
        at
    }
}

impl PlayServer {
    /// The boats that lie in the water with nobody in them.
    pub(super) fn empty_hulls(&self) -> Vec<EmptyHull> {
        let empty = self.crafts.iter().filter(|unit| unit.rider.is_none());
        empty
            .filter_map(|unit| {
                let (width_m, length_m) = unit.craft.hull_size_m(&self.gear)?;
                Some(EmptyHull {
                    at: unit.place,
                    heading_rad: unit.craft.heading_rad(),
                    half_m: (width_m * 0.5, length_m * 0.5),
                })
            })
            .collect()
    }

    /// The map the breakers are laid out on.
    pub(super) fn surf_map(&self) -> SurfMap {
        let start = self.config.start;
        SurfMap(LocalFrame::at(Geodetic::new(
            start.latitude_rad,
            start.longitude_rad,
            0.0,
        )))
    }

    /// What a surfer on a wave is drawn as.
    pub(super) fn surfer_appearance() -> Appearance {
        Appearance::Figure {
            kind: StandIn::Surfer,
            size: SURFER_SIZE_M,
            color: SURFER_COLOR,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        }
    }

    /// How deep the sea is at a place, in metres, if the ground there
    /// is known and under water.
    pub(super) fn sea_depth_m(&self, at: Geodetic) -> Option<f64> {
        let floor = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
        let depth = self.config.ocean.level_m() - floor;
        (depth > 0.0).then_some(depth)
    }

    /// What a player with a board in the surf is told.
    pub(super) fn surf_prompt(&self, peer: PeerId) -> Option<String> {
        let player = self.players.get(&peer)?;
        if player.surf.is_some() {
            return Some("A and D trim along the wave, C comes off".to_owned());
        }
        let rules = &self.surf.rules;
        if rules.enabled < 0.5
            || player.character.mode != Mode::Swimming
            || !self.carries_gear(peer, GearKind::Board)
        {
            return None;
        }
        let depth = self.sea_depth_m(player.place)?;
        let is_surf = depth <= rules.catch_depth_m && depth > rules.end_depth_m;
        (is_surf && self.has_surf_at(player.place))
            .then(|| "Paddle for the beach as a wave reaches you".to_owned())
    }

    /// Shows the breakers near the players and puts on a wave whoever
    /// catches one.
    pub(super) fn step_surf(&mut self, inputs: &PlayerInputs, context: &mut ServerContext<'_>) {
        let rules = self.surf.rules;
        let seconds = context.clock.simulated_seconds();
        let sea = self.config.ocean.level_m();
        let toward_rad = rules.toward_deg.to_radians();
        let map = self.surf_map();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        let mut wanted: BTreeSet<(PeerId, i64)> = BTreeSet::new();
        let mut tallest: f64 = 0.0;
        for peer in peers {
            let Some(player) = self.players.get(&peer) else {
                continue;
            };
            if !player.world_known || rules.enabled < 0.5 {
                continue;
            }
            let (east, north) = map.of(player.place);
            let (along, across) = rules.along_across_m(east, north);
            let across = player.surf.map_or(across, |ride| ride.across_m);

            // The breakers ahead of and behind them.
            let nearest = rules.nearest_crest(along, seconds);
            for number in nearest - CRESTS_EACH_WAY..=nearest + CRESTS_EACH_WAY {
                let (e, n) = rules.place_m(rules.crest_along_m(number, seconds), across);
                let mut at = map.place(e, n);
                let Some(depth) = self.sea_depth_m(at) else {
                    continue;
                };
                let face = rules.face_m(depth);
                if face < RIDGE_FROM_M || !self.has_surf_at(at) {
                    continue;
                }
                tallest = tallest.max(face);
                wanted.insert((peer, number));
                at.height_m = sea + face * 0.5 - 0.05;
                let frame = LocalFrame::at(at);
                let transform = Transform::from_translation(frame.origin).with_rotation(
                    (frame.orientation() * DQuat::from_rotation_y(-toward_rad)).as_quat(),
                );
                let in_steps = |value: f64, step: f64| (value / step).round() * step;
                // In the deeper way of a rip waves break less: from the beach it is the calm
                // gap between them.
                let held = 1.0 - HELD_IN_RIP * self.surges.inflow.holds_waves(at);
                let white = in_steps(rules.white_share(depth) * held, WHITE_STEP) as f32;
                let shown_m = in_steps(face, FACE_STEP_M);
                let size = Vec3::new(RIDGE_LONG_M, shown_m as f32, thick_m(shown_m));
                let look = Appearance::Figure {
                    kind: StandIn::Breaker,
                    size,
                    color: [0, 1, 2, 3].map(|channel: usize| {
                        let (water, foam) = (WATER_COLOR[channel], WHITE_WATER_COLOR[channel]);
                        water + (foam - water) * white
                    }),
                    ground_drop: size.y * 0.5,
                    dents: ow_session::Dents::NONE,
                };
                match self.surf.ridges.get(&(peer, number)) {
                    Some(entity) => {
                        if let Some(held) = context.world.get_mut::<Transform>(*entity) {
                            *held = transform;
                        }
                        if let Some(shown) = context.world.get_mut::<Appearance>(*entity)
                            && *shown != look
                        {
                            *shown = look;
                        }
                    }
                    None => {
                        let (entity, _) = spawn_replicated(context.world, transform, look);
                        self.surf.ridges.insert((peer, number), entity);
                    }
                }
            }

            // Whoever is paddling a breaker's way as it reaches them.
            let paddling = player.surf.is_none()
                && player.driving.is_none()
                && player.riding.is_none()
                && player.air.is_none()
                && player.character.mode == Mode::Swimming
                && !player.character.head_under
                && player.character.is_alive()
                && player
                    .inventory
                    .has_gear(GearKind::Board, &self.town.catalogue);
            // The way they paddle, for a wave that breaks over them may turn them round.
            let Some(input) = inputs
                .of(peer)
                .filter(|input| paddling && input.forward > 0.5)
            else {
                continue;
            };
            let heading = f64::from(input.heading_rad + input.right.atan2(input.forward));
            let Some(depth) = self.sea_depth_m(player.place) else {
                continue;
            };
            let last = player.surfed;
            if let Some(ride) = rules
                .catches(east, north, depth, heading, seconds)
                .filter(|ride| Some(ride.number) != last && self.has_surf_at(player.place))
            {
                self.surf.watch.rides += 1;
                self.surf.watch.last_caught_depth_m = depth;
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a player caught a wave in {depth:.1} m of water, its face {:.1} m tall",
                        rules.face_m(depth)
                    ),
                );
                if let Some(player) = self.players.get_mut(&peer) {
                    player.surf = Some(ride);
                    player.surfed = Some(ride.number);
                }
            }
        }
        // Breakers that have run up the beach, or whose player has gone.
        let gone: Vec<(PeerId, i64)> = self
            .surf
            .ridges
            .keys()
            .filter(|key| !wanted.contains(key))
            .copied()
            .collect();
        for key in gone {
            if let Some(entity) = self.surf.ridges.remove(&key) {
                context.world.despawn(entity);
            }
        }
        self.surf.watch.breakers_shown = self.surf.ridges.len();
        self.surf.watch.tallest_face_m = tallest;
        self.surf.watch.riding = self
            .players
            .values()
            .filter(|player| player.surf.is_some())
            .count();
        context.world.insert_resource(self.surf.watch);
    }

    /// Notes the end of a ride of `ridden_m` metres and tells the
    /// player. `came_off` says they left the wave themselves.
    pub(super) fn end_ride(
        &mut self,
        peer: PeerId,
        ridden_m: f64,
        came_off: bool,
        context: &mut ServerContext<'_>,
    ) {
        self.surf.watch.last_ride_m = ridden_m;
        let said = if came_off {
            format!("You came off the wave after {ridden_m:.0} m.")
        } else {
            self.surf.watch.ridden_out += 1;
            format!("You rode the wave {ridden_m:.0} m to the shallows.")
        };
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &if came_off {
                format!("a player came off a wave after {ridden_m:.0} m")
            } else {
                format!("a player rode a wave {ridden_m:.0} m to the shallows")
            },
        );
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, until));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_surfer_meets_a_boat_along_its_whole_length() {
        let at = Geodetic::from_degrees(34.0, -118.5, 0.0);
        let hull = EmptyHull {
            at,
            heading_rad: std::f64::consts::FRAC_PI_2,
            half_m: (1.0, 3.0),
        };
        let off = |east_m: f64, north_m: f64| {
            let place = LocalFrame::at(at).to_world(DVec3::new(east_m, 0.0, -north_m));
            hull.is_met_at(Geodetic::from_ecef(place))
        };
        assert!(off(0.0, 0.0) && off(3.5, 0.0) && off(-3.5, 1.5));
        assert!(!off(4.5, 0.0) && !off(0.0, 2.5));
    }
}
