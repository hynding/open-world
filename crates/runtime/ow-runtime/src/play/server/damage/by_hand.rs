//! Cutting a length of fence out by hand, and putting one back.

use super::{Damage, Post, StandingKey, Top, Trunk};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_built::BarrierKind;
use ow_destruction::{Condition, impact_energy_j};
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

/// How far a place is from the foot of a length of fence, along the ground
/// in metres. None for whatever is no fence.
fn from_fence(place: DVec3, foot: Geodetic, top: Top) -> Option<f64> {
    let Top::Panel(side) = top else {
        return None;
    };
    if side.kind == BarrierKind::Hedge {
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

    /// The length of fence that is down nearest a place and within a tool's
    /// reach of it, and where its foot was.
    fn fallen_fence<'a>(
        &self,
        posts: impl Iterator<Item = (TileId, &'a [Post])>,
        place: DVec3,
    ) -> Option<(StandingKey, Geodetic, Top)> {
        posts
            .flat_map(|(tile, posts)| posts.iter().map(move |post| (tile, post)))
            .filter_map(|(tile, (object, (point, base_m), _, top))| {
                let foot = Geodetic::from_degrees(
                    point.latitude_deg,
                    point.longitude_deg,
                    (*base_m).into(),
                );
                let far = from_fence(place, foot, *top)?;
                (far <= FENCE_REACH_M && self.book.condition(tile, *object).is_destroyed())
                    .then_some(((tile, *object), foot, *top, far))
            })
            .min_by(|a, b| a.3.total_cmp(&b.3))
            .map(|(key, foot, top, _)| (key, foot, top))
    }
}

impl PlayServer {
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

/// The way a cut length falls: level, away from whoever stands at `from`.
fn falls_away(trunk: &Trunk, from: DVec3) -> Vec3 {
    let up = LocalFrame::at(trunk.foot).up;
    let away = trunk.foot_ecef - from;
    (away - up * away.dot(up))
        .normalize_or(DVec3::ZERO)
        .as_vec3()
        * FALLS_AT_M_S
}
