//! Coins that players toss into fountains for a wish.
//!
//! Whoever stands at the edge of a fountain's basin with nothing better to use tosses a coin.
//! It flies in an arc to the water, goes in with a small splash and is gone.

use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::LocalFrame;
use ow_inventory::money_text;
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape};
use ow_sound::NoiseKind;
use ow_terrain::Fountain;

/// How far from the edge of the water a coin is tossed from, in metres.
const REACH_M: f64 = 2.0;
/// The farthest a coin is tossed, in metres.
const FARTHEST_M: f64 = 6.0;
/// How far in front of the player and how high over their feet the coin leaves the hand, in
/// metres.
const HAND_M: (f64, f64) = (0.35, 1.2);
/// How long a coin flies, in seconds, and how high over the straight line, in metres.
const FLIES_S: f64 = 0.9;
const ARC_M: f64 = 1.1;
/// How often it turns over on its way.
const TURNS: f32 = 5.0;
/// How wide and how thick a coin is drawn, in metres: twice as large as life, or nobody would
/// see it.
const COIN_M: Vec3 = Vec3::new(0.048, 0.007, 0.048);
/// Silver, as linear red, green, blue and alpha.
const SILVER: [f32; 4] = [0.75, 0.75, 0.78, 1.0];
/// How hard one falls into the water, in joules.
const PLOP_J: f64 = 0.4;
/// How long word of a wish is shown, in seconds.
const TOLD_FOR_S: f64 = 3.0;

/// What has been tossed in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WishWatch {
    /// How many coins were tossed.
    pub tossed: u32,
    /// How many of them have gone into the water.
    pub sunk: u32,
}

/// A coin on its way.
struct Coin {
    entity: Entity,
    way: Way,
    /// The second of play in which it left the hand.
    tossed_s: f64,
}

/// The way of a coin.
struct Way {
    /// Where it leaves the hand and where it goes into the water, in Earth-centred metres.
    from: DVec3,
    to: DVec3,
    /// Which way is up there.
    up: DVec3,
    /// How something that stands there is turned.
    stands: Quat,
}

/// The coins of a session.
#[derive(Default)]
pub(super) struct Wishes {
    flying: Vec<Coin>,
    watch: WishWatch,
}

/// Where a coin is after a share of its way.
fn on_its_way(way: &Way, share: f64) -> Transform {
    let high_m = 4.0 * ARC_M * share * (1.0 - share);
    let at = way.from + (way.to - way.from) * share + way.up * high_m;
    let turned = way.stands * Quat::from_rotation_x(share as f32 * TURNS * std::f32::consts::TAU);
    Transform::from_translation(at).with_rotation(turned)
}

impl PlayServer {
    fn wish_cents(&self) -> i64 {
        (self.refresh_rules.wish_price.max(0.0) * 100.0).round() as i64
    }

    /// The fountain that a player could toss a coin into.
    fn fountain_by(&self, player: &Player) -> Option<Fountain> {
        if self.wish_cents() == 0
            || player.character.mode != Mode::OnFoot
            || !Self::has_hands_free(player)
        {
            return None;
        }
        self.ground.fountain_beside(player.place, REACH_M)
    }

    /// What the use control would do at the edge of a fountain.
    pub(super) fn wish_prompt(&self, player: &Player) -> Option<String> {
        let cents = self.wish_cents();
        self.fountain_by(player)
            .filter(|_| player.inventory.money_cents >= cents)
            .map(|_| {
                let coin = money_text(cents);
                format!("Press E to toss in {coin} and make a wish")
            })
    }

    /// The use control at the edge of a fountain. Returns whether the press was used up.
    pub(super) fn toss_coin(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let cents = self.wish_cents();
        let found = self
            .players
            .get(&peer)
            .and_then(|player| Some((player.place, self.fountain_by(player)?)));
        let Some((place, fountain)) = found else {
            return false;
        };
        let seconds = context.clock.simulated_seconds();
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if player.inventory.pay(cents).is_err() {
            return false;
        }
        player.said = Some(("You make a wish.".to_owned(), seconds + TOLD_FOR_S));
        let frame = LocalFrame::at(place);
        let middle = frame.to_local(fountain.place.to_ecef());
        let far_m = middle.x.hypot(middle.z).max(f64::EPSILON);
        let ahead = DVec3::new(middle.x / far_m, 0.0, middle.z / far_m);
        let lands_m = far_m.min(FARTHEST_M);
        let hand = ahead * HAND_M.0 + DVec3::new(0.0, HAND_M.1, 0.0);
        let way = Way {
            from: frame.to_world(hand),
            to: frame.to_world(ahead * lands_m + DVec3::new(0.0, middle.y, 0.0)),
            up: frame.up,
            stands: frame.orientation().as_quat(),
        };
        let look = Appearance::Primitive {
            shape: PrimitiveShape::Sphere,
            size: COIN_M,
            color: SILVER,
        };
        let entity = spawn_replicated(context.world, on_its_way(&way, 0.0), look).0;
        self.wishes.flying.push(Coin {
            entity,
            way,
            tossed_s: seconds,
        });
        self.wishes.watch.tossed += 1;
        let told = format!(
            "a player tossed a coin into a fountain at {:.6}, {:.6}",
            fountain.place.latitude_deg(),
            fountain.place.longitude_deg()
        );
        context.ports.telemetry.log(Severity::Info, "play", &told);
        true
    }

    /// One tick of the coins on their way.
    pub(super) fn step_wishes(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let Self { wishes, noise, .. } = self;
        wishes.flying.retain(|coin| {
            let share = (seconds - coin.tossed_s) / FLIES_S;
            if share < 1.0 {
                if let Some(shown) = context.world.get_mut::<Transform>(coin.entity) {
                    *shown = on_its_way(&coin.way, share.max(0.0));
                }
                return true;
            }
            noise.make(NoiseKind::Splash, coin.way.to, PLOP_J);
            context.world.despawn(coin.entity);
            wishes.watch.sunk += 1;
            false
        });
        context.world.insert_resource(wishes.watch);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;

    #[test]
    fn a_coin_flies_in_an_arc_from_the_hand_to_the_water() {
        let frame = LocalFrame::at(Geodetic::new(0.6, -2.07, 20.0));
        let way = Way {
            from: frame.to_world(DVec3::new(0.0, 1.2, 0.0)),
            to: frame.to_world(DVec3::new(0.0, 0.2, -4.0)),
            up: frame.up,
            stands: frame.orientation().as_quat(),
        };
        let at = |share: f64| frame.to_local(on_its_way(&way, share).translation);
        assert!((at(0.0) - DVec3::new(0.0, 1.2, 0.0)).length() < 1e-6);
        assert!((at(1.0) - DVec3::new(0.0, 0.2, -4.0)).length() < 1e-6);
        assert!((at(0.5).y - (0.7 + ARC_M)).abs() < 1e-6);
    }
}
