//! Up in the crowns of trees: whoever has climbed to where the limbs of one begin sits down on
//! a branch, looks about from there, and climbs down again or jumps off.
//!
//! Leaves hide whoever sits among them from the eyes of officers some way off.

use super::playground::{AtPlay, On};
use super::{PlayServer, Player};
use crate::play::server::damage::StandingKey;
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_built::Perch;
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

/// How far over a branch the hands of somebody are who holds on to the trunk with their feet
/// on it, in metres.
pub(super) const HOLDS_OVER_M: f64 = 1.1;
/// How far under a branch somebody may still be who sits down on it, in metres.
const SITS_FROM_M: f64 = 0.35;
/// How far under the top of the branch their feet hang, in metres.
const FEET_UNDER_M: f64 = 0.42;
/// How far round the trunk from each other people sit in one tree, in radians.
const SITS_APART_RAD: f64 = 1.25;
/// How thick the limb is where they sit, as a share of its model.
const LIMB_THICK: f32 = 1.0;
/// How near a trunk somebody stands who can take hold of it, in metres from its bark, and
/// how slowly they go, in metres per second.
const TOLD_WITHIN_M: f64 = 0.9;
const STANDS_M_S: f32 = 0.2;
/// How far from the trunk somebody holds on to it, in metres.
const HOLDS_OUT_M: f64 = 0.35;
/// How fast somebody goes out who jumps off a branch, and up, in metres per second.
const JUMPS_M_S: (f64, f64) = (1.4, 1.2);
/// From how far off leaves hide somebody, in metres.
pub(super) const HIDDEN_BEYOND_M: f64 = 9.0;
/// Whoever is farther than this from where they were put has been taken elsewhere, in metres.
const TAKEN_AWAY_M: f64 = 3.0;
/// How near somebody of the town has to be to call up to them, in metres.
const CALLS_WITHIN_M: f64 = 16.0;
/// What they call.
const CALLS: [&str; 4] = [
    "Careful up there!",
    "How is the view from up there?",
    "I have not climbed a tree in years.",
    "Hold on tight up there!",
];

/// Where somebody sits in a tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seat {
    tree: StandingKey,
    foot: DVec3,
    /// The compass direction the branch grows out to, in radians.
    out_rad: f64,
    perch: Perch,
    /// Whether it has leaves enough to hide them.
    pub(super) is_hidden: bool,
}

/// A tree that somebody can sit in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Crown {
    pub(super) key: StandingKey,
    /// Its foot, in Earth-centred metres.
    pub(super) foot: DVec3,
    /// How thick its trunk is from its middle, in metres.
    pub(super) radius_m: f64,
    pub(super) perch: Perch,
}

/// What goes on in the trees, kept as a resource of the server's world for checks and tools to
/// read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TreetopWatch {
    /// How many players sit on a branch.
    pub up: usize,
    /// How many times a player sat down on one in this session.
    pub sat_down: u32,
    /// How many times somebody of the town called up to one.
    pub called: u32,
}

/// Who sits in the trees.
#[derive(Default)]
pub(super) struct Treetops {
    /// The branches that are shown, each by who sits on it.
    limbs: BTreeMap<PeerId, Entity>,
    /// Whom somebody has called up to since they climbed up.
    called: BTreeMap<PeerId, bool>,
    watch: TreetopWatch,
}

impl Seat {
    /// A place so high over the foot of the tree and so far out along the branch, in metres.
    fn at(&self, up_m: f64, out_m: f64) -> Geodetic {
        let frame = LocalFrame::at(Geodetic::from_ecef(self.foot));
        let way = ow_character::heading_vector(self.out_rad) * out_m + DVec3::Y * up_m;
        Geodetic::from_ecef(frame.to_world(way))
    }

    /// The ground under somebody on it.
    pub(super) fn under(&self) -> Geodetic {
        self.at(0.0, self.perch.out_m)
    }

    /// Which way somebody on it looks: across the branch, in radians.
    fn looks_rad(&self) -> f64 {
        self.out_rad + FRAC_PI_2
    }

    fn body(&self) -> Transform {
        let feet = self.at(self.perch.up_m - FEET_UNDER_M, self.perch.out_m);
        PlayServer::person_transform(feet, self.looks_rad())
    }

    fn limb(&self) -> (Transform, Appearance) {
        let size = Prop::TreeLimb.size_m();
        let middle = self.at(self.perch.up_m, f64::from(size.z) * 0.5);
        let frame = LocalFrame::at(middle);
        let turned = frame.orientation() * DQuat::from_rotation_y(-self.out_rad);
        let look = Appearance::Primitive {
            shape: PrimitiveShape::Prop(Prop::TreeLimb),
            size: Vec3::new(size.x, size.y * LIMB_THICK, size.z),
            color: self.perch.bark,
        };
        let at = Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
        (at, look)
    }
}

/// The side of a trunk nearest to one, as a compass direction in radians, on which nobody sits
/// who would be in the way. `None` when they sit all round it.
fn free_side(wanted_rad: f64, taken: &[f64]) -> Option<f64> {
    let is_free = |side_rad: f64| {
        let mut others = taken.iter();
        others.all(|other| (other - side_rad).cos() < SITS_APART_RAD.cos() + 1e-9)
    };
    let beside = taken
        .iter()
        .flat_map(|other| [other - SITS_APART_RAD, other + SITS_APART_RAD]);
    std::iter::once(wanted_rad)
        .chain(beside)
        .filter(|side_rad| is_free(*side_rad))
        .max_by(|a, b| {
            let near = |side_rad: f64| (side_rad - wanted_rad).cos();
            near(*a).total_cmp(&near(*b))
        })
}

impl PlayServer {
    /// The branch a player who has climbed a trunk could sit down on.
    fn branch_near(&self, player: &Player, seconds: f64) -> Option<Seat> {
        if !player.character.is_on_ladder() || !player.character.is_alive() {
            return None;
        }
        let here = player.place.to_ecef();
        let crown = self.damage.crowns().find(|crown| {
            let frame = LocalFrame::at(Geodetic::from_ecef(crown.foot));
            let from = frame.to_local(here);
            from.x.hypot(from.z) < crown.radius_m + 1.0
                && (from.y - crown.perch.up_m).abs() < SITS_FROM_M
        })?;
        let frame = LocalFrame::at(Geodetic::from_ecef(crown.foot));
        let from = frame.to_local(here);
        let day = self.day_of_year(seconds);
        let mut tiles = self.ground.built_tiles();
        let tree = tiles
            .find(|tile| tile.id == crown.key.0)
            .and_then(|tile| tile.trees.get(crown.key.1.index as usize));
        let taken =
            self.players
                .values()
                .filter_map(|other| match other.at_play.map(|play| play.on) {
                    Some(On::Branch(seat)) if seat.tree == crown.key => Some(seat.out_rad),
                    _ => None,
                });
        let taken: Vec<f64> = taken.collect();
        Some(Seat {
            tree: crown.key,
            foot: crown.foot,
            out_rad: free_side(from.x.atan2(-from.z), &taken)?,
            perch: crown.perch,
            is_hidden: tree.is_none_or(|tree| ow_built::hides_climbers(tree.species, day)),
        })
    }

    /// What the use control would do for somebody who holds on to a trunk, or stands by one.
    pub(super) fn branch_prompt(&self, player: &Player, seconds: f64) -> Option<String> {
        self.branch_near(player, seconds)
            .map(|_| "Press E to sit on a branch".to_owned())
    }

    /// The tree a player stands before who could climb it: where its foot is.
    fn tree_before(&self, player: &Player) -> Option<DVec3> {
        let stands = player.character.mode == Mode::OnFoot && player.speed_m_s < STANDS_M_S;
        if !stands || !player.character.is_alive() || !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        let away_m = |crown: &Crown| crown.foot.distance(here) - crown.radius_m;
        (self.damage.crowns_near(here, TOLD_WITHIN_M))
            .filter(|crown| away_m(crown) < TOLD_WITHIN_M)
            .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))
            .map(|crown| crown.foot)
    }

    /// Whether a player stands before a tree they could climb.
    pub(super) fn stands_at_a_tree(&self, player: &Player) -> bool {
        self.tree_before(player).is_some()
    }

    /// What somebody reads who stands before a tree they can climb.
    pub(super) fn climbing_hint(&self, player: &Player) -> Option<String> {
        self.tree_before(player)
            .map(|_| "Press E to climb the tree, then hold forward".to_owned())
    }

    /// The use control before a tree. Returns whether the press was used up.
    pub(super) fn takes_trunk(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(foot) = self.tree_before(player) else {
            return false;
        };
        let to = LocalFrame::at(player.place).to_local(foot);
        if let Some(player) = self.players.get_mut(&peer) {
            player.character.holds_on(to.x.atan2(-to.z));
        }
        true
    }

    /// The use control of somebody who holds on to a trunk. Returns whether the press was used
    /// up.
    pub(super) fn sit_on_branch(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let found = (self.players.get(&peer)).and_then(|player| self.branch_near(player, seconds));
        let (Some(seat), Some(player)) = (found, self.players.get_mut(&peer)) else {
            return false;
        };
        player.at_play = Some(AtPlay {
            on: On::Branch(seat),
            shown: seat.body(),
            figure: StandIn::Sitting,
        });
        player.place = Geodetic::from_ecef(seat.body().translation);
        player.character.facing_rad = seat.looks_rad();
        player.character.velocity = DVec3::ZERO;
        let (at, look) = seat.limb();
        let limb = spawn_replicated(context.world, at, look).0;
        if let Some(before) = self.treetops.limbs.insert(peer, limb) {
            context.world.despawn(before);
        }
        self.treetops.called.insert(peer, false);
        self.treetops.watch.sat_down += 1;
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player sat down in a tree");
        true
    }

    /// Has somebody who sits on a branch take hold of the trunk again, to climb down.
    pub(super) fn climbs_down(&mut self, peer: PeerId, seat: Seat) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.at_play = None;
        // The trunk is slimmer up there than at its foot.
        player.place = seat.at(seat.perch.up_m - 0.05, HOLDS_OUT_M);
        player
            .character
            .holds_on(seat.out_rad + std::f64::consts::PI);
    }

    /// One tick of those who sit in the trees.
    pub(super) fn step_treetops(&mut self, inputs: &PlayerInputs, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let seated: Vec<(PeerId, Seat)> = (self.players.iter())
            .filter_map(|(peer, player)| match player.at_play?.on {
                On::Branch(seat) => Some((*peer, seat)),
                _ => None,
            })
            .collect();
        for (peer, seat) in &seated {
            let stands = self.damage.crowns().any(|crown| crown.key == seat.tree);
            let jumps = inputs.of(*peer).is_some_and(|input| input.jump);
            let Some(player) = self.players.get_mut(peer) else {
                continue;
            };
            let body = seat.body();
            let is_away = player.place.to_ecef().distance(body.translation) > TAKEN_AWAY_M;
            let falls = player.composure.is_down() || !player.character.is_alive() || !stands;
            if is_away {
                player.at_play = None;
            } else if falls || jumps {
                player.at_play = None;
                player.character.mode = Mode::Falling;
                let (on_m_s, up_m_s) = JUMPS_M_S;
                player.character.velocity = if jumps && !falls {
                    ow_character::heading_vector(seat.looks_rad()) * on_m_s + DVec3::Y * up_m_s
                } else {
                    DVec3::ZERO
                };
            } else {
                player.place = Geodetic::from_ecef(body.translation);
                player.character.velocity = DVec3::ZERO;
                (player.speed_m_s, player.climb_m_s) = (0.0, 0.0);
                player.above_m = 0.0;
            }
            let is_up = player.at_play.is_some();
            if is_up && self.treetops.called.get(peer) == Some(&false) {
                let line = CALLS[(context.clock.tick().0 % CALLS.len() as u64) as usize];
                if self.calls_out_to(*peer, line, CALLS_WITHIN_M, seconds) {
                    self.treetops.called.insert(*peer, true);
                    self.treetops.watch.called += 1;
                }
            }
        }
        // A branch is there as long as somebody sits on it.
        let sits = |player: Option<&Player>| {
            player
                .and_then(|player| player.at_play)
                .is_some_and(|play| matches!(play.on, On::Branch(_)))
        };
        let left: Vec<PeerId> = (self.treetops.limbs.keys())
            .filter(|peer| !sits(self.players.get(peer)))
            .copied()
            .collect();
        for peer in left {
            if let Some(limb) = self.treetops.limbs.remove(&peer) {
                context.world.despawn(limb);
            }
            self.treetops.called.remove(&peer);
        }
        self.treetops.watch.up = self.treetops.limbs.len();
        context.world.insert_resource(self.treetops.watch);
    }
}

#[cfg(test)]
mod tests {
    use super::{SITS_APART_RAD, free_side};
    use crate::settings::Language;

    #[test]
    fn friends_in_one_tree_sit_side_by_side_until_it_is_full() {
        let mut taken = Vec::new();
        while let Some(side_rad) = free_side(0.3, &taken) {
            for other in &taken {
                let apart_rad = (side_rad - other).cos().acos();
                assert!(apart_rad > SITS_APART_RAD - 1e-6, "{taken:?} {side_rad}");
            }
            taken.push(side_rad);
        }
        assert_eq!(taken.first(), Some(&0.3));
        assert_eq!(taken.len(), 5, "{taken:?}");
    }

    #[test]
    fn what_is_called_up_a_tree_is_in_every_book() {
        for line in super::CALLS {
            for language in [Language::Spanish, Language::Arabic] {
                assert_ne!(language.line(line), line, "{language:?}");
            }
        }
    }
}
