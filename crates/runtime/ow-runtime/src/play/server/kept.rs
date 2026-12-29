//! The motorcycles, boats and aircraft a saved game keeps.

use super::craft::{Craft, CraftUnit};
use super::garage::THEIRS_WITHIN_M;
use super::handover::arriving_craft;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_session::{HandedRide, KeptCraft, MAX_KEPT_CRAFTS, RideKind};

/// One that is kept this near where a session starts takes the place of the
/// one of its kind that would be put out there, in metres.
const STANDS_IN_WITHIN_M: f64 = 2.0 * THEIRS_WITHIN_M;

/// What a vehicle is called in a save, or nothing for a wreck or a skateboard.
pub(super) fn kind_of(craft: &Craft) -> Option<RideKind> {
    Some(match craft {
        Craft::Plane { wrecked, .. } | Craft::Helicopter { wrecked, .. } if *wrecked => {
            return None;
        }
        Craft::Plane { floats: true, .. } => RideKind::Seaplane,
        Craft::Plane { .. } => RideKind::Aeroplane,
        Craft::Helicopter { .. } => RideKind::Helicopter,
        Craft::Boat(_) => RideKind::Boat,
        Craft::Dinghy(_) => RideKind::Dinghy,
        Craft::JetSki(_) => RideKind::JetSki,
        Craft::Paddleboard(_) => RideKind::Paddleboard,
        Craft::Windsurfer(_) => RideKind::Windsurfer,
        Craft::Bike(_) => RideKind::Motorcycle,
        Craft::Cycle(_) => RideKind::Bicycle,
        Craft::Scooter(_) => RideKind::Scooter,
        Craft::DockCycle(_) => RideKind::DockBicycle,
        // It is in its rider's bag.
        Craft::Skateboard(_) => return None,
        Craft::Horse { .. } => RideKind::Horse,
        Craft::Sub(_) => RideKind::Submersible,
    })
}

/// Which of the vehicles a session puts out near its start is of a kind. The
/// dinghy, the jet ski and the boards come with the boat.
fn put_out_as(kind: RideKind) -> Option<usize> {
    match kind {
        RideKind::Aeroplane => Some(0),
        RideKind::Motorcycle => Some(1),
        RideKind::Boat => Some(2),
        RideKind::Submersible => Some(3),
        RideKind::Bicycle => Some(4),
        RideKind::Helicopter => Some(5),
        RideKind::Dinghy
        | RideKind::JetSki
        | RideKind::Paddleboard
        | RideKind::Windsurfer
        | RideKind::Seaplane
        | RideKind::Scooter
        | RideKind::DockBicycle
        | RideKind::Horse => None,
    }
}

impl PlayServer {
    /// One of these vehicles as a save has it, or nothing for a wreck.
    fn kept_craft(&self, unit: &CraftUnit) -> Option<KeptCraft> {
        let kind = kind_of(&unit.craft)?;
        let aloft = matches!(
            unit.craft,
            Craft::Plane {
                on_ground: false,
                ..
            } | Craft::Helicopter {
                on_ground: false,
                ..
            }
        );
        Some(KeptCraft {
            kind,
            latitude_rad: unit.place.latitude_rad,
            longitude_rad: unit.place.longitude_rad,
            height_m: (!aloft && !kind.floats())
                .then(|| unit.place.height_m - unit.craft.stands_m(&self.gear)),
            heading_rad: unit.craft.heading_rad(),
            fuel: unit.fuel.clamp(0.0, 1.0) as f32,
            health: unit.wear.health as f32,
            parts: unit.wear.parts(),
        })
    }

    /// The motorcycles, boats and aircraft a player would miss: those by
    /// houses that are owned, those near the player, and those of the save
    /// they carried on from that nobody has come near yet. A helicopter that
    /// waits on a helipad is the pad's, a scooter or a dock's
    /// bicycle is only on hire, and a horse belongs to its stables.
    pub(super) fn kept_crafts(&self, player: &Player) -> Vec<KeptCraft> {
        let here = player.place.to_ecef();
        self.crafts
            .iter()
            .filter(|unit| {
                let at = unit.place.to_ecef();
                (at.distance(here) <= THEIRS_WITHIN_M || self.is_by_a_home(at))
                    && !self.pads.put_out_at(at)
                    && !matches!(
                        unit.craft,
                        Craft::Scooter(_) | Craft::DockCycle(_) | Craft::Horse { .. }
                    )
            })
            .filter_map(|unit| self.kept_craft(unit))
            .chain(self.crafts_due.iter().copied())
            .take(MAX_KEPT_CRAFTS)
            .collect()
    }

    /// Puts what the save a session was carried on from has to ride, sail
    /// and fly where it was left, once the ground there has come.
    pub(super) fn stand_crafts_due(&mut self, context: &mut ServerContext<'_>) {
        let start = self.config.start.to_ecef();
        for kept in &self.crafts_due {
            let at = Geodetic::new(
                kept.latitude_rad,
                kept.longitude_rad,
                self.config.start.height_m,
            );
            if let Some(slot) = put_out_as(kept.kind)
                && at.to_ecef().distance(start) <= STANDS_IN_WITHIN_M
            {
                self.craft_spawned[slot] = true;
            }
        }
        let (ready, due): (Vec<KeptCraft>, Vec<KeptCraft>) = std::mem::take(&mut self.crafts_due)
            .into_iter()
            .partition(|kept| {
                self.ground
                    .is_ready_at(kept.latitude_rad, kept.longitude_rad)
            });
        self.crafts_due = due;
        let sea_m = self.config.ocean.level_m();
        for kept in ready {
            let ground = self.ground.height_m(kept.latitude_rad, kept.longitude_rad);
            let Some(ground_m) = ground else {
                continue;
            };
            let height_m = if kept.kind == RideKind::Submersible {
                sea_m - self.gear.sub.surfaced_depth_m()
            } else if kept.kind.floats() {
                sea_m
            } else {
                // On the deck or the roof it stood on, and never in the
                // ground. One that was over the sea has gone down in it.
                let stood_m = kept.height_m.unwrap_or(ground_m).max(ground_m);
                if stood_m < sea_m && kept.kind != RideKind::Seaplane {
                    continue;
                }
                stood_m.max(sea_m)
            };
            let still = HandedRide {
                kind: kept.kind,
                look: 0,
                heading_rad: kept.heading_rad,
                speed_m_s: 0.0,
                height_m,
                climb_m_s: 0.0,
                throttle: 0.0,
                on_ground: true,
                fuel: kept.fuel,
                health: kept.health,
                parts: kept.parts,
            };
            let height_m = height_m + arriving_craft(&still, height_m).stands_m(&self.gear);
            let craft = arriving_craft(&still, height_m);
            let place = Geodetic::new(kept.latitude_rad, kept.longitude_rad, height_m);
            let index = self.add_craft(context, craft, place, kept.heading_rad);
            if let Some(unit) = self.crafts.get_mut(index) {
                unit.fuel = f64::from(kept.fuel);
            }
            self.wear_craft(index, (kept.health, kept.parts), context);
        }
    }
}
