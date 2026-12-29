//! Coin telescopes, such as those on a pier: whoever puts a coin in sees far things near for a
//! while.

use super::town::market::solid_of;
use super::{PlayServer, Player, deck_under};
use crate::telescope_mesh::{TELESCOPE_M, telescope_solids};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use std::collections::BTreeMap;

/// How near a player a telescope is set up, and beyond which it is taken away, in metres.
const SET_UP_WITHIN_M: f64 = 220.0;
const TAKEN_BEYOND_M: f64 = 260.0;
/// How near one has to be to look through it, in metres.
const REACH_M: f64 = 1.3;
/// How far behind it whoever looks through stands, in metres.
const STANDS_BEHIND_M: f64 = 0.55;
/// A stick pushed less than this is not a step.
const STEPS_FROM: f32 = 0.3;

/// Where a coin telescope stands in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedTelescope {
    /// The place. Its height does not count.
    pub at: Geodetic,
    /// The compass direction it looks before anybody has turned it, in radians.
    pub faces_rad: f64,
    /// About how high the deck is it stands on, in metres above the ellipsoid, where it is not
    /// on the ground.
    pub deck_m: Option<f64>,
}

/// Somebody at a telescope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Looks {
    /// Which one, in the order of the configuration.
    telescope: usize,
    /// How long it is open yet, in seconds.
    left_s: f64,
}

/// A telescope that is set up.
struct SetUp {
    foot: Geodetic,
    entity: Entity,
    solid: Option<BodyId>,
}

/// The telescopes near players, by their places in the configuration.
#[derive(Default)]
pub(super) struct Telescopes(BTreeMap<usize, SetUp>);

/// What is known of the telescopes, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TelescopeWatch {
    /// Where those stand that are set up.
    pub feet: Vec<Geodetic>,
    /// How many players look through one.
    pub looking: usize,
}

impl PlayServer {
    /// The telescope a player could look through, if nobody else does.
    fn telescope_near(&self, player: &Player) -> Option<usize> {
        if !Self::has_hands_free(player) || player.character.mode != Mode::OnFoot {
            return None;
        }
        let here = player.place.to_ecef();
        let (index, _) = self
            .telescopes
            .0
            .iter()
            .map(|(index, telescope)| (*index, telescope.foot.to_ecef().distance(here)))
            .filter(|(_, away_m)| *away_m < REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let is_taken = self
            .players
            .values()
            .filter_map(|other| other.looks)
            .any(|looks| looks.telescope == index);
        (!is_taken).then_some(index)
    }

    /// What the use control would do with a telescope.
    pub(super) fn telescope_prompt(&self, player: &Player) -> Option<String> {
        if let Some(looks) = player.looks {
            let left_s = looks.left_s.max(0.0).ceil() as u64;
            return Some(format!(
                "Move to step back. {}:{:02} left",
                left_s / 60,
                left_s % 60
            ));
        }
        self.telescope_near(player)?;
        let price = self.telescope_price_cents();
        Some(if price <= 0 {
            "Press E to look through the telescope".to_owned()
        } else if player.inventory.money_cents < price {
            format!("The telescope takes {}", dollars(price))
        } else {
            format!("Press E to look through for {}", dollars(price))
        })
    }

    fn telescope_price_cents(&self) -> i64 {
        (self.town.economy.telescope_price.max(0.0) * 100.0).round() as i64
    }

    /// The use control at a telescope. Returns whether the press was used up.
    pub(super) fn use_telescope(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.looks.is_some() {
            self.steps_back(peer);
            return true;
        }
        let Some(telescope) = self.telescope_near(player) else {
            return false;
        };
        let price = self.telescope_price_cents();
        let left_s = self.town.economy.telescope_open_s.max(1.0);
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if price > 0 && player.inventory.pay(price).is_err() {
            return true;
        }
        player.looks = Some(Looks { telescope, left_s });
        player.fighter.bout.call_off();
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player looks through a telescope for {}", dollars(price)),
        );
        true
    }

    fn steps_back(&mut self, peer: PeerId) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.looks = None;
        }
    }

    /// One tick of the telescopes and of those who look through them.
    pub(super) fn step_telescopes(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.config.telescopes.is_empty() {
            return;
        }
        self.set_telescopes_up(context);
        let telescopes = &self.telescopes.0;
        for (peer, player) in &mut self.players {
            let Some(looks) = &mut player.looks else {
                continue;
            };
            looks.left_s -= dt;
            let input = inputs.of(*peer).copied().unwrap_or_default();
            let ends = looks.left_s <= 0.0
                || input.forward.abs() > STEPS_FROM
                || input.right.abs() > STEPS_FROM
                || input.jump
                || player.composure.is_down()
                || !player.character.is_alive();
            let Some(telescope) = telescopes.get(&looks.telescope).filter(|_| !ends) else {
                player.looks = None;
                continue;
            };
            // Whoever turns it goes round it.
            let heading_rad = f64::from(input.heading_rad);
            let behind = ow_character::heading_vector(heading_rad) * -STANDS_BEHIND_M;
            let frame = ow_geo::LocalFrame::at(telescope.foot);
            let at = Geodetic::from_ecef(frame.to_world(behind));
            player.place =
                Geodetic::new(at.latitude_rad, at.longitude_rad, telescope.foot.height_m);
            player.character.facing_rad = heading_rad;
            player.character.velocity = DVec3::ZERO;
            player.speed_m_s = 0.0;
            player.climb_m_s = 0.0;
            player.above_m = 0.0;
            let turned = Self::person_transform(telescope.foot, heading_rad);
            let _ = context.world.insert(telescope.entity, turned);
        }
        let watch = TelescopeWatch {
            feet: telescopes.values().map(|it| it.foot).collect(),
            looking: self.players.values().filter(|p| p.looks.is_some()).count(),
        };
        context.world.insert_resource(watch);
    }

    /// Sets up those near players and takes the others away.
    fn set_telescopes_up(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let away_m = |at: Geodetic| {
            let at = at.to_ecef();
            watchers
                .iter()
                .map(|watcher| watcher.distance(at))
                .fold(f64::MAX, f64::min)
        };
        let physics = context.ports.physics.as_mut();
        self.telescopes.0.retain(|_, telescope| {
            let stays = away_m(telescope.foot) < TAKEN_BEYOND_M;
            if !stays {
                context.world.despawn(telescope.entity);
                if let Some(body) = telescope.solid {
                    let _ = physics.remove_body(body);
                }
            }
            stays
        });
        for (index, placed) in self.config.telescopes.iter().enumerate() {
            let at = placed.at;
            if self.telescopes.0.contains_key(&index)
                || away_m(at) > SET_UP_WITHIN_M
                || Self::is_ceded(&self.ceded, at.to_ecef())
                || !self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
            {
                continue;
            }
            let under = self
                .ground
                .surface_m(at.latitude_rad, at.longitude_rad, 0.0);
            // A deck comes with the buildings, some time after the ground.
            let under = match placed.deck_m {
                Some(deck_m) => {
                    under.and_then(|ground_m| deck_under(physics, at, deck_m, ground_m))
                }
                None => under,
            };
            let Some(height_m) = under else {
                continue;
            };
            let foot = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
            let (entity, _) = spawn_replicated(
                context.world,
                Self::person_transform(foot, placed.faces_rad),
                Appearance::Figure {
                    kind: StandIn::Telescope,
                    size: TELESCOPE_M,
                    color: [1.0; 4],
                    ground_drop: 0.0,
                    dents: Dents::NONE,
                },
            );
            let solid = solid_of(physics, foot, placed.faces_rad, &telescope_solids());
            let telescope = SetUp {
                foot,
                entity,
                solid,
            };
            self.telescopes.0.insert(index, telescope);
        }
    }
}

/// An amount of money in words.
fn dollars(cents: i64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
