//! The flaps of an aeroplane and the wheels that fold away under it: the levers that its pilot
//! moves, and how others see them.

use super::GearRules;
use super::kind::Craft;
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_entity::{Entity, World};
use ow_flight::{FLAPS_FULL, PlaneMake, Rigging};
use ow_nature::EARTH_GRAVITY_M_S2;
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
/// From this far over the ground, in metres, with the engines at more than that, a pilot has
/// taken off and is told what to take in.
const AWAY_FROM_M: f32 = 25.0;
/// A pilot of an aeroplane this near to the ground, in metres, who sinks faster than this, in
/// metres per second, is told how to land softly.
const SINKS_BELOW_M: f32 = 30.0;
const SINKS_FROM_M_S: f64 = 3.5;
/// The same when a wing is down by more than this, in radians: a bank not much steeper wrecks an
/// aeroplane that touches the ground with it.
const LEVELS_FROM_RAD: f64 = 0.3;
/// The same when the wing needs more than this share of its greatest lift to carry the weight at
/// the speed there is, in air that weighs so many kilograms in a cubic metre: slower still it
/// drops. Lower than this height over the ground, in metres, it may, for there it is set down.
const SLOW_FROM_LIFT: f64 = 0.85;
const AIR_KG_M3: f64 = 1.2;
const SET_DOWN_BELOW_M: f32 = 8.0;
/// Whoever is set down with the engines at more than this share of their strength floats along.
const FLOATS_ABOVE_POWER: f64 = 0.35;
/// A jet that comes down slower than this has its flaps all the way down, in metres per second.
const LANDS_BELOW_M_S: f64 = 80.0;
/// One that goes slower than this on the ground has yet to take off, in metres per second.
const BEFORE_TAKING_OFF_M_S: f64 = 30.0;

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

/// What the pilot of an aeroplane is told who is about to meet the ground too hard.
pub(super) fn sink_prompt(craft: &Craft, above_m: f32, gear: &GearRules) -> Option<&'static str> {
    let Craft::Plane {
        flyer,
        make,
        rigging,
        on_ground: false,
        wrecked: false,
        ..
    } = craft
    else {
        return None;
    };
    let wing = gear.wing_of(*make, rigging, false);
    let speed_m_s = flyer.velocity.length();
    let presses_n = 0.5 * AIR_KG_M3 * speed_m_s * speed_m_s * wing.area_m2;
    let needs = wing.mass_kg * EARTH_GRAVITY_M_S2 / (presses_n * wing.max_lift).max(1.0);
    if needs > SLOW_FROM_LIFT && (SET_DOWN_BELOW_M..REMINDED_BELOW_M).contains(&above_m) {
        return Some("You fly too slowly. Hold W for more power");
    }
    if above_m > SINKS_BELOW_M || flyer.velocity.y > 0.0 {
        return None;
    }
    if flyer.velocity.y < -SINKS_FROM_M_S {
        return Some("You sink too fast to land. Hold Space to lift the nose");
    }
    if flyer.bank_rad.abs() > LEVELS_FROM_RAD {
        return Some("Let go of A and D to level the wings");
    }
    let floats = (FLOATS_ABOVE_POWER..REMINDED_BELOW_POWER).contains(&rigging.runs);
    (above_m < SET_DOWN_BELOW_M && floats).then_some("Hold S to take the power off and set it down")
}

/// What the pilot of a jet that flies `above_m` metres up had better do with its levers now,
/// if anything: what they know of a light aeroplane does not say.
pub(super) fn lever_prompt(craft: &Craft, above_m: f32) -> Option<&'static str> {
    let Craft::Plane {
        flyer,
        make,
        rigging,
        on_ground,
        wrecked: false,
        ..
    } = craft
    else {
        return None;
    };
    if !make.folds() {
        return None;
    }
    let speed_m_s = flyer.velocity.length();
    if *on_ground {
        let waits = rigging.flaps == 0 && speed_m_s < BEFORE_TAKING_OFF_M_S;
        return waits.then_some("Press F for flaps before you take off");
    }
    let has_power = rigging.runs >= REMINDED_BELOW_POWER;
    // High up it is told in a dive and in a turn too, or the words would come and go.
    let is_away = above_m > REMINDED_BELOW_M || flyer.velocity.y > 0.0;
    if has_power && above_m > AWAY_FROM_M && is_away {
        return match rigging.flaps {
            _ if rigging.wheels => Some("Press G to fold the wheels away"),
            0 => None,
            1 => Some("Press F twice to take the flaps in"),
            _ => Some("Press F to take the flaps in"),
        };
    }
    let lands = !has_power
        && rigging.wheels
        && above_m < REMINDED_BELOW_M
        && flyer.velocity.y < 0.0
        && speed_m_s < LANDS_BELOW_M_S;
    (lands && rigging.flaps < FLAPS_FULL).then_some("Press F for more flaps, to land slower")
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
