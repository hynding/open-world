//! Taking things apart by hand: cutting a length of fence out, unbolting what stands along a
//! street and knocking through a wall. Fences and street things can be put back.

use super::{Damage, Post, StandingKey, Top, Trunk};
use crate::ServerContext;
use crate::play::server::breach::BuildingKey;
use crate::play::server::{PlayServer, Player};
use ow_built::{BarrierKind, FittingKind, GeoPoint, WALL_SECTIONS, breach_of, wall_section_near};
use ow_destruction::{Condition, ObjectKey, ObjectKind, impact_energy_j};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::Item;
use ow_math::{DVec3, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;

/// How far a tool reaches to the foot of a fence, in metres.
const FENCE_REACH_M: f64 = 1.8;
/// Nobody may stand nearer than this to where a fence is put back, in
/// metres.
const CLEAR_M: f64 = 0.7;
/// The speed a cut length falls away at, in metres per second.
const FALLS_AT_M_S: f32 = 1.2;
/// The weight behind the sound of cutting, in kilograms.
const CUT_SOUNDS_KG: f64 = 20.0;

/// How far a wrench reaches to the middle of what stands along a street, in metres.
const BOLT_REACH_M: f64 = 1.9;
/// How far a sledgehammer reaches to a wall, in metres, and how far up its foot may be.
const WALL_REACH_M: f64 = 1.9;
const WALL_FOOT_M: f64 = 1.5;
/// How many seconds of sprinting it takes out of somebody to knock through a wall.
const BLOWS_TAKE_S: f64 = 3.0;

/// What a wrench takes off its bolts. The pumps of a gas station are the fire brigade's.
fn is_bolted(top: Top) -> Option<FittingKind> {
    match top {
        Top::Fitting(FittingKind::Pump | FittingKind::TramStop | FittingKind::Helipad, _) => None,
        Top::Fitting(kind, _) => Some(kind),
        _ => None,
    }
}

/// How far a place is from the foot of a length of fence, along the ground
/// in metres. None for whatever is no fence.
fn from_fence(place: DVec3, foot: Geodetic, top: Top) -> Option<f64> {
    let Top::Panel(side) = top else {
        return None;
    };
    if side.kind != BarrierKind::Fence {
        return None;
    }
    let at = LocalFrame::at(foot).to_local(place);
    let (east, north) = side.half_m;
    let along =
        ((at.x * east - at.z * north) / (east * east + north * north).max(1e-6)).clamp(-1.0, 1.0);
    Some((at.x - east * along).hypot(-at.z - north * along))
}

impl Damage {
    /// The standing length of fence nearest a place and within a tool's
    /// reach of it.
    fn standing_fence(&self, place: DVec3) -> Option<StandingKey> {
        self.trunks
            .iter()
            .filter_map(|(key, trunk)| Some((*key, from_fence(place, trunk.foot, trunk.top)?)))
            .filter(|(_, far)| *far <= FENCE_REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(key, _)| key)
    }

    /// What stands on bolts nearest a place and within reach of a wrench, and what it is.
    fn standing_fitting(&self, place: DVec3) -> Option<(StandingKey, FittingKind)> {
        self.trunks
            .iter()
            .filter_map(|(key, trunk)| {
                let kind = is_bolted(trunk.top)?;
                Some((*key, kind, trunk.foot_ecef.distance(place)))
            })
            .filter(|(.., far)| *far <= BOLT_REACH_M)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(key, kind, _)| (key, kind))
    }

    /// The length of fence that is down nearest a place and within a tool's
    /// reach of it, and where its foot was.
    fn fallen_fence<'a>(
        &self,
        posts: impl Iterator<Item = (TileId, &'a [Post])>,
        place: DVec3,
    ) -> Option<(StandingKey, Geodetic, Top)> {
        let far = |foot, top| from_fence(place, foot, top).filter(|far| *far <= FENCE_REACH_M);
        self.fallen(posts, &far)
    }

    /// What is down of `posts` that is nearest, as `far` says of a foot and what stood there, in
    /// metres, where it is near enough at all.
    fn fallen<'a>(
        &self,
        posts: impl Iterator<Item = (TileId, &'a [Post])>,
        far: &dyn Fn(Geodetic, Top) -> Option<f64>,
    ) -> Option<(StandingKey, Geodetic, Top)> {
        posts
            .flat_map(|(tile, posts)| posts.iter().map(move |post| (tile, post)))
            .filter_map(|(tile, (object, (point, base_m), _, top))| {
                let foot = Geodetic::from_degrees(
                    point.latitude_deg,
                    point.longitude_deg,
                    (*base_m).into(),
                );
                let far = far(foot, *top)?;
                let is_down = self.book.condition(tile, *object).is_destroyed();
                is_down.then_some(((tile, *object), foot, *top, far))
            })
            .min_by(|a, b| a.3.total_cmp(&b.3))
            .map(|(key, foot, top, _)| (key, foot, top))
    }
}

impl PlayServer {
    /// Unbolts what stands along the street in front of a player, or bolts on again what is
    /// down there. Returns what to say about it.
    pub(in crate::play::server) fn unbolt_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let here = player.place.to_ecef();
        let nothing = format!("{name}: for a bench, a bin or a sign. Stand by one.");
        if !Self::has_hands_free(player) {
            return nothing;
        }
        if let Some((key, kind)) = self.damage.standing_fitting(here) {
            let mut condition = self.damage.book.condition(key.0, key.1);
            condition.hit(1.0);
            self.damage.book.set(key.0, key.1, condition);
            let physics = context.ports.physics.as_mut();
            if let Some(trunk) = self.damage.drop_trunk(key, physics) {
                self.noise.make(NoiseKind::Ratchet, here, 0.0);
                self.noise.make(
                    NoiseKind::Broke(trunk.top.material()),
                    trunk.foot_ecef,
                    impact_energy_j(CUT_SOUNDS_KG, f64::from(FALLS_AT_M_S)),
                );
                let away = falls_away(&trunk, here);
                self.damage.fell(key, &trunk, away, context);
            }
            let line = format!("a player took a {} apart", kind.name());
            context.ports.telemetry.log(Severity::Info, "play", &line);
            return format!("{name}: you took the {} apart.", kind.name());
        }
        let far = |foot: Geodetic, top: Top| {
            is_bolted(top)?;
            Some(foot.to_ecef().distance(here)).filter(|far| *far <= BOLT_REACH_M)
        };
        let posts = self
            .ground
            .built_worked()
            .map(|(tile, worked)| (tile.id, worked.posts.as_slice()));
        let Some((key, foot, top)) = self.damage.fallen(posts, &far) else {
            return nothing;
        };
        let kind = is_bolted(top).map_or("", FittingKind::name);
        let at = foot.to_ecef();
        let mut players = self.players.values();
        if players.any(|player| player.place.to_ecef().distance(at) < CLEAR_M) {
            return format!("{name}: stand clear of where the {kind} was.");
        }
        self.damage.book.set(key.0, key.1, Condition::AS_BUILT);
        self.damage.sweep(key, context);
        self.noise.make(NoiseKind::Ratchet, here, 0.0);
        let line = format!("a player put a {kind} together again");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        format!("{name}: the {kind} is together again.")
    }

    /// Knocks through the wall in front of a player. Returns what to say about it.
    pub(in crate::play::server) fn knock_through_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let place = player.place;
        let found = Some(player)
            .filter(|player| Self::has_hands_free(player))
            .and_then(|_| self.wall_by(place));
        let Some((key, section)) = found else {
            let facing_rad = player.character.facing_rad;
            if let Some(is_broken) = self.beat_panel(peer, (facing_rad, true), context) {
                return if is_broken {
                    format!("{name}: you knocked it to pieces.")
                } else {
                    format!("{name}: one more blow and it is down.")
                };
            }
            return format!("{name}: for a wall. Stand by one.");
        };
        if player.character.stamina_s < BLOWS_TAKE_S {
            return format!("{name}: you are out of breath. Wait a moment.");
        }
        let Some(building) = self.building(key).cloned() else {
            return String::new();
        };
        if !self.bring_down(context, key, &building, section, true) {
            return format!("{name}: there is no more wall here.");
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.character.stamina_s -= BLOWS_TAKE_S;
        }
        let _ = self.offend_if_seen(peer, ow_agents::Offence::Damage, context);
        let line = "a player knocked through a wall";
        context.ports.telemetry.log(Severity::Info, "play", line);
        format!("{name}: you knocked through the wall.")
    }

    /// The building with a wall that still stands within reach of a place, and which section of
    /// it is nearest.
    fn wall_by(&self, place: Geodetic) -> Option<(BuildingKey, u32)> {
        let at = GeoPoint::new(place.longitude_deg(), place.latitude_deg());
        let here = place.to_ecef();
        let mut nearest: Option<(BuildingKey, u32, f64)> = None;
        for (tile, worked) in self.ground.built_worked() {
            let buildings = (0_u32..).zip(&tile.buildings).zip(&worked.reaches);
            for ((index, building), reach) in buildings {
                let is_near = reach.is_some_and(|(middle, reach_m)| {
                    middle.distance(here) < reach_m + WALL_REACH_M
                });
                let object = ObjectKey::new(ObjectKind::Building, index);
                let condition = self.damage.book.condition(tile.id, object);
                if !is_near || condition.is_destroyed() {
                    continue;
                }
                let Some((faced, away_m)) = wall_section_near(building, at) else {
                    continue;
                };
                // Beside a hole, what still stands at its edge is what there is to hit.
                let edge = |section: &u32| {
                    let hole = breach_of(building, *section)?;
                    let middle = Geodetic::from_degrees(
                        hole.point.latitude_deg,
                        hole.point.longitude_deg,
                        place.height_m,
                    );
                    let far_m = middle.to_ecef().distance(here) - hole.width_m * 0.5;
                    (far_m <= WALL_REACH_M).then_some((*section, far_m))
                };
                let standing = if condition.wall_is_lost(faced) {
                    (0..WALL_SECTIONS)
                        .filter(|section| !condition.wall_is_lost(*section))
                        .filter_map(|section| edge(&section))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map(|(section, _)| section)
                } else {
                    Some(faced)
                };
                let Some(section) = standing else {
                    continue;
                };
                let is_level = breach_of(building, section).is_some_and(|hole| {
                    (place.height_m - f64::from(hole.base_m)).abs() < WALL_FOOT_M
                });
                if is_level
                    && away_m <= WALL_REACH_M
                    && nearest.is_none_or(|(.., least)| away_m < least)
                {
                    nearest = Some(((tile.id, index), section, away_m));
                }
            }
        }
        nearest.map(|(key, section, _)| (key, section))
    }

    /// Cuts out the length of fence in front of a player. Returns what to
    /// say about it.
    pub(in crate::play::server) fn cut_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> String {
        let name = &item.name;
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        let here = player.place.to_ecef();
        let found = Some(player)
            .filter(|player| Self::has_hands_free(player))
            .and_then(|_| self.damage.standing_fence(here));
        let Some(key) = found else {
            return format!("{name}: for a fence. Stand by one.");
        };
        let mut condition = self.damage.book.condition(key.0, key.1);
        condition.hit(1.0);
        self.damage.book.set(key.0, key.1, condition);
        let physics = context.ports.physics.as_mut();
        if let Some(trunk) = self.damage.drop_trunk(key, physics) {
            let away = falls_away(&trunk, here);
            self.noise.make(
                NoiseKind::Broke(trunk.top.material()),
                trunk.foot_ecef,
                impact_energy_j(CUT_SOUNDS_KG, f64::from(FALLS_AT_M_S)),
            );
            self.damage.fell(key, &trunk, away, context);
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player cut through a fence");
        format!("{name}: you cut through the fence.")
    }

    /// Puts back the length of fence that is down in front of a player, for
    /// one use of `item`. Returns what to say about it, `None` when no
    /// fence is down there.
    pub(in crate::play::server) fn put_up_by_hand(
        &mut self,
        peer: PeerId,
        item: &Item,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let name = &item.name;
        let player = self
            .players
            .get(&peer)
            .filter(|p| Self::has_hands_free(p))?;
        let posts = self
            .ground
            .built_worked()
            .map(|(tile, worked)| (tile.id, worked.posts.as_slice()));
        let (key, foot, top) = self.damage.fallen_fence(posts, player.place.to_ecef())?;
        let in_the_way = |player: &Player| {
            from_fence(player.place.to_ecef(), foot, top).is_some_and(|far| far < CLEAR_M)
        };
        if self.players.values().any(in_the_way) {
            return Some(format!("{name}: stand clear of where the fence was."));
        }
        self.players
            .get_mut(&peer)?
            .inventory
            .use_item(&item.id, &self.town.catalogue)
            .ok()?;
        self.damage.book.set(key.0, key.1, Condition::AS_BUILT);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player put a fence back up");
        Some(format!("{name}: used. The fence is up again."))
    }
}

impl Damage {
    /// Takes away what lies about of something that is put together again.
    pub(in crate::play::server) fn sweep(
        &mut self,
        key: StandingKey,
        context: &mut ServerContext<'_>,
    ) {
        let is_of_it = |piece: &super::PieceUnit| piece.of == Some(key);
        for piece in self.pieces.iter().filter(|piece| is_of_it(piece)) {
            if let Some(body) = piece.body {
                let _ = context.ports.physics.remove_body(body);
            }
            context.world.despawn(piece.entity);
        }
        self.pieces.retain(|piece| !is_of_it(piece));
    }
}

/// The way a cut length falls: level, away from whoever stands at `from`.
fn falls_away(trunk: &Trunk, from: DVec3) -> Vec3 {
    let up = LocalFrame::at(trunk.foot).up;
    let away = trunk.foot_ecef - from;
    (away - up * away.dot(up))
        .normalize_or(DVec3::ZERO)
        .as_vec3()
        * FALLS_AT_M_S
}
