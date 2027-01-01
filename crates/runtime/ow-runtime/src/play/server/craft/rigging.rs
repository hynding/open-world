//! The flaps of an aeroplane and the wheels that fold away under it: the levers that its pilot
//! moves, and how others see them.

use super::kind::Craft;
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_entity::{Entity, World};
use ow_flight::{PlaneMake, Rigging};
use ow_port_net::PeerId;
use ow_session::{Appearance, FlownRigging, Rigged};

/// How long a pilot is told why a lever does not move, in seconds.
const TOLD_FOR_S: f64 = 4.0;
/// A pilot who comes down below this height with the wheels up is reminded of them, in metres,
/// if they fly slower than this, in metres per second.
const REMINDED_BELOW_M: f32 = 180.0;
const REMINDED_SLOWER_THAN_M_S: f64 = 95.0;
/// Whoever has the engines at more than this share of their strength does not mean to land.
const REMINDED_BELOW_POWER: f64 = 0.6;

/// How an aeroplane that is rigged so is drawn and heard.
pub(in crate::play::server) fn shown(rigging: &Rigging, make: PlaneMake) -> Rigged {
    Rigged {
        flaps: rigging.flaps,
        wheels_up: make.folds() && !rigging.wheels,
        runs: false,
    }
}

/// Shows an aeroplane rigged so.
pub(in crate::play::server) fn show(world: &mut World, entity: Entity, rigged: Rigged) {
    let is_new = matches!(
        world.get::<Appearance>(entity),
        Some(Appearance::Figure { dents, .. }) if dents.rigged() != rigged
    );
    if is_new && let Some(Appearance::Figure { dents, .. }) = world.get_mut::<Appearance>(entity) {
        *dents = dents.with_rigged(rigged);
    }
}

/// What the pilot of a craft is told of how it is rigged, if it is an aeroplane.
pub(in crate::play::server) fn told(craft: &Craft) -> Option<FlownRigging> {
    let Craft::Plane { make, rigging, .. } = craft else {
        return None;
    };
    Some(FlownRigging {
        flaps: rigging.flaps,
        wheels: rigging.wheels,
        folds: make.folds(),
        flaps_out: rigging.flaps_out as f32,
        wheels_out: rigging.wheels_out as f32,
        runs: rigging.runs as f32,
    })
}

/// Whether the pilot of a craft that is `above_m` metres up is about to come down on its belly.
pub(super) fn wants_wheels(craft: &Craft, above_m: f32) -> bool {
    match craft {
        Craft::Plane { flyer, rigging, .. } => {
            !rigging.wheels
                && rigging.runs < REMINDED_BELOW_POWER
                && above_m < REMINDED_BELOW_M
                && flyer.velocity.y < 0.0
                && flyer.velocity.length() < REMINDED_SLOWER_THAN_M_S
        }
        _ => false,
    }
}

impl PlayServer {
    /// Moves the flaps of the aeroplane that a player flies on by a notch. Returns false when
    /// they fly none.
    pub(in crate::play::server) fn flaps_pressed(&mut self, peer: PeerId) -> bool {
        let unit = self.crafts.iter_mut().find(|it| it.rider == Some(peer));
        let Some(Craft::Plane {
            rigging, wrecked, ..
        }) = unit.map(|unit| &mut unit.craft)
        else {
            return false;
        };
        if !*wrecked {
            rigging.next_flaps();
        }
        true
    }

    /// Folds the wheels of the aeroplane that a player flies away or lets them down. Returns
    /// false when they fly none.
    pub(in crate::play::server) fn wheels_pressed(
        &mut self,
        peer: PeerId,
        context: &ServerContext<'_>,
    ) -> bool {
        let most_m_s = self.gear.jet.wheels_bear_m_s;
        let unit = self.crafts.iter_mut().find(|it| it.rider == Some(peer));
        let Some(Craft::Plane {
            flyer,
            make,
            rigging,
            on_ground,
            wrecked,
            ..
        }) = unit.map(|unit| &mut unit.craft)
        else {
            return false;
        };
        let words = if *wrecked {
            return true;
        } else if make.floats() {
            "It stands on floats, which do not fold."
        } else if !make.folds() {
            "Its wheels are fixed and do not fold."
        } else if *on_ground {
            "The wheels stay down while it stands on them."
        } else if !rigging.wheels && flyer.velocity.length() > most_m_s {
            "You are too fast to lower the wheels. Slow down first."
        } else {
            rigging.wheels = !rigging.wheels;
            return true;
        };
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((words.to_owned(), until_s));
        }
        true
    }
}
