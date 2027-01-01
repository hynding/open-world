//! Showing the people on what is open to view, each on their seat: whoever
//! steers a boat, sails a dinghy, rides or drives a golf cart, and whoever they have along.

use super::craft::Craft;
use super::{PlayServer, Player};
use crate::ServerContext;
use crate::seats::{aboard, machine_seat, seat};
use ow_entity::Entity;
use ow_math::Transform;
use ow_port_net::PeerId;
use ow_session::{Appearance, StandIn};

/// What someone sits on: where it is, how it looks and how far it heels to
/// starboard, in radians.
struct Mount {
    at: Transform,
    look: Appearance,
    heel_rad: f32,
}

impl Mount {
    /// Where whoever has seat `number` is. Nothing where they are inside.
    fn seat(&self, number: usize) -> Option<Transform> {
        if let Appearance::Machine { kind, joints, .. } = &self.look {
            let (on, _) = (number == 0).then(|| machine_seat(*kind, &joints.joints()))?;
            return Some(aboard(&self.at, &on));
        }
        let Appearance::Figure {
            kind,
            size,
            ground_drop,
            ..
        } = &self.look
        else {
            return None;
        };
        let on = seat(*kind, *size, *ground_drop, number, self.heel_rad)?;
        Some(aboard(&self.at, &on))
    }
}

/// Draws someone at a place, or not at all.
fn show(
    context: &mut ServerContext<'_>,
    entity: Entity,
    at: Option<Transform>,
    look: impl FnOnce() -> Appearance,
) {
    let wanted = if at.is_some() {
        look()
    } else {
        Appearance::Hidden
    };
    if let Some(at) = at
        && let Some(transform) = context.world.get_mut::<Transform>(entity)
    {
        *transform = at;
    }
    if let Some(appearance) = context.world.get_mut::<Appearance>(entity)
        && *appearance != wanted
    {
        *appearance = wanted;
    }
}

/// A figure in another pose.
pub(super) fn posed(mut look: Appearance, pose: StandIn) -> Appearance {
    if let Appearance::Figure { kind, .. } = &mut look {
        *kind = pose;
    }
    look
}

impl PlayServer {
    /// What a player rides, sails or steers.
    fn mount_of(&self, player: &Player, context: &ServerContext<'_>) -> Option<Mount> {
        let (car, craft) = match player.along {
            Some(along) => (
                (self.cars.iter()).find(|unit| unit.net_id == along.vehicle),
                (self.crafts.iter()).find(|unit| unit.net_id == along.vehicle),
            ),
            None => (
                player.driving.and_then(|index| self.cars.get(index)),
                player.riding.and_then(|index| self.crafts.get(index)),
            ),
        };
        if let Some(unit) = car {
            return Some(Mount {
                at: *context.world.get::<Transform>(unit.entity)?,
                look: context.world.get::<Appearance>(unit.entity)?.clone(),
                heel_rad: 0.0,
            });
        }
        let unit = craft?;
        Some(Mount {
            at: *context.world.get::<Transform>(unit.entity)?,
            look: context.world.get::<Appearance>(unit.entity)?.clone(),
            heel_rad: match &unit.craft {
                Craft::Dinghy(dinghy) => dinghy.heel_rad as f32,
                Craft::JetSki(ski) => ski.lean_rad as f32,
                Craft::Paddleboard(board) | Craft::Kayak(board) => board.tips_rad as f32,
                Craft::Windsurfer(surfer) => surfer.boom_rad as f32,
                _ => 0.0,
            },
        })
    }

    /// Puts everybody aboard something open on their seat, once it has moved,
    /// and hides whoever is out of sight inside.
    pub(super) fn show_aboard(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        for player in self.players.values() {
            let car = player.driving.and_then(|index| self.cars.get(index));
            let is_seen = car.is_some_and(|unit| unit.kind.is_open());
            if player.riding.is_none() && !is_seen {
                continue;
            }
            let at = self
                .mount_of(player, context)
                .and_then(|mount| mount.seat(0));
            show(context, player.entity, at, || {
                let on = player.riding.and_then(|index| self.crafts.get(index));
                let pose = match on.map(|unit| &unit.craft) {
                    Some(Craft::Paddleboard(_)) => StandIn::Paddling,
                    Some(Craft::Windsurfer(_)) => StandIn::Windsurfing,
                    Some(Craft::Kayak(_)) => StandIn::Kayaking,
                    Some(Craft::Machine(worked)) => {
                        let machine = &worked.machine;
                        if machine_seat(machine.kind, &machine.joints).1 {
                            StandIn::Sitting
                        } else {
                            StandIn::Person
                        }
                    }
                    None => StandIn::Sitting,
                    _ => StandIn::Riding,
                };
                let mut look = posed(self.person_appearance(), pose);
                if let Appearance::Figure { color, .. } = &mut look {
                    *color = self.color_of(player, seconds);
                }
                look
            });
        }
        let mut shown: Vec<PeerId> = Vec::new();
        for (peer, player) in &self.players {
            let Some(along) = player.along else {
                continue;
            };
            let at = self
                .mount_of(player, context)
                .and_then(|mount| mount.seat(along.seat));
            if at.is_some() {
                shown.push(*peer);
                show(context, player.entity, at, || {
                    let mut look = posed(self.person_appearance(), StandIn::Sitting);
                    if let Appearance::Figure { color, .. } = &mut look {
                        *color = self.color_of(player, seconds);
                    }
                    look
                });
            }
        }
        for (peer, player) in &mut self.players {
            if let Some(along) = &mut player.along {
                along.is_shown = shown.contains(peer);
            }
        }
        // Friends have the first seats, and the hired those after them.
        let mut along: Vec<(PeerId, usize)> = (self.players.iter())
            .map(|(peer, player)| (*peer, self.friends_aboard(player)))
            .filter(|(_, count)| *count > 0)
            .collect();
        for (by, entity, look) in self.town.aboard() {
            let number = match along.iter_mut().find(|(peer, _)| *peer == by) {
                Some((_, count)) => {
                    *count += 1;
                    *count
                }
                None => {
                    along.push((by, 1));
                    1
                }
            };
            let at = self
                .players
                .get(&by)
                .and_then(|player| self.mount_of(player, context))
                .and_then(|mount| mount.seat(number));
            show(context, entity, at, || posed(look, StandIn::Sitting));
        }
    }
}
