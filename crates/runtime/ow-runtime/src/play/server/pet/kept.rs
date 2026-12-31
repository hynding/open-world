//! Pets whose owner goes and comes back, in a session or from one to the next.

use super::{BESIDE_OWNER_M, NEXT_RAD, PetUnit};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_session::KeptPet;
use ow_wildlife::{Pet, PetKind, PetMood};

impl PlayServer {
    /// Puts the pets of a save where they were left, each once the ground there has come.
    pub(super) fn put_out_kept_pets(&mut self, context: &mut ServerContext<'_>) {
        for kept in std::mem::take(&mut self.pets.kept) {
            let Some(kind) = PetKind::from_number(kept.kind) else {
                continue;
            };
            // One that follows its owner comes in with them, wherever that is.
            let owner = self
                .players
                .iter()
                .filter(|(_, player)| !kept.stays && player.world_known)
                .find(|(peer, _)| self.kept_under(**peer, context) == Some(kept.owner))
                .map(|(_, player)| player.place);
            let (latitude_rad, longitude_rad) = owner
                .map_or((kept.latitude_rad, kept.longitude_rad), |at| {
                    (at.latitude_rad, at.longitude_rad)
                });
            let Some(height_m) = self.ground.height_m(latitude_rad, longitude_rad) else {
                self.pets.kept.push(kept);
                continue;
            };
            let place = Geodetic::new(latitude_rad, longitude_rad, height_m);
            let mut pet = Pet::staying(kept.heading_rad);
            pet.trust = f64::from(kept.trust);
            let looks = (kind, kept.coat, kept.name);
            let unit = self.pets.put_out(looks, pet, place, context);
            unit.whose = Some(kept.owner);
            unit.was_staying = kept.stays;
            if kind == PetKind::Dog {
                // Whoever has a dog has made friends with the stray.
                self.pets.placed = true;
            }
        }
    }

    /// The pets as they are kept, of everyone who will be known again.
    pub(in crate::play::server) fn kept_pets(&self) -> Vec<KeptPet> {
        let is_lasting = self.is_lasting();
        let out = self.pets.units.iter().filter_map(|unit| {
            let owner = unit.whose.filter(|owner| *owner == 0 || is_lasting)?;
            Some(KeptPet {
                owner,
                kind: unit.kind.number(),
                coat: unit.coat,
                name: unit.name,
                trust: unit.pet.trust.clamp(0.0, 1.0) as f32,
                latitude_rad: unit.place.latitude_rad,
                longitude_rad: unit.place.longitude_rad,
                heading_rad: unit.pet.heading_rad,
                stays: if unit.owner.is_some() {
                    unit.pet.mood == PetMood::Staying
                } else {
                    unit.was_staying
                },
            })
        });
        self.pets.kept.iter().copied().chain(out).collect()
    }

    /// What a pet does about an owner who has left or is back.
    pub(super) fn look_for_owner(&self, unit: &mut PetUnit, context: &ServerContext<'_>) {
        // An owner who has left the session leaves a stray behind, but where the world lasts
        // it waits for them.
        if unit
            .owner
            .is_some_and(|owner| !self.players.contains_key(&owner))
        {
            unit.owner = None;
            let (heading_rad, trust) = (unit.pet.heading_rad, unit.pet.trust);
            if unit.whose.is_some() && self.is_lasting() {
                unit.was_staying = unit.pet.mood == PetMood::Staying;
                unit.pet = Pet::staying(heading_rad);
                unit.pet.trust = trust;
            } else {
                unit.whose = None;
                unit.pet = Pet::stray(heading_rad);
            }
        }
        let Some(whose) = unit.whose.filter(|_| unit.owner.is_none()) else {
            return;
        };
        let back = self
            .players
            .iter()
            .filter(|(_, player)| player.world_known)
            .find(|(peer, _)| self.kept_under(**peer, context) == Some(whose));
        let Some((peer, player)) = back else {
            return;
        };
        unit.owner = Some(*peer);
        if unit.was_staying {
            return;
        }
        // It is with them again, and so are the others, each on a side of its own.
        let _ = unit.pet.speak_to();
        let bearing = std::f64::consts::FRAC_PI_2 + f64::from(unit.id) * NEXT_RAD;
        let beside = DVec3::new(bearing.sin(), 0.0, -bearing.cos()) * BESIDE_OWNER_M;
        let at = Geodetic::from_ecef(LocalFrame::at(player.place).to_world(beside));
        let height_m =
            self.ground
                .surface_m(at.latitude_rad, at.longitude_rad, player.place.height_m);
        let sea_m = self.config.ocean.level_m();
        if let Some(height_m) = height_m.filter(|height_m| *height_m > sea_m) {
            unit.place = Geodetic { height_m, ..at };
        }
    }
}
