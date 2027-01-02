//! What is told of a pet that is looked at, and what can be changed about one.

use super::{PetUnit, Pets};
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_inspect::Readout;
use ow_port_net::PeerId;
use ow_wildlife::PetMood;

fn why(mood: PetMood) -> &'static str {
    match mood {
        PetMood::Stray => "it belongs to nobody and waits for somebody kind",
        PetMood::Following => "its owner goes somewhere",
        PetMood::Sitting => "its owner stands about",
        PetMood::Staying => "it was told to stay",
        PetMood::Waiting => "its owner went where it cannot follow",
        PetMood::Riding => "its owner took it along",
        PetMood::Cowering => "something frightened it",
        PetMood::Fetching => "its owner threw something",
        PetMood::Bringing => "it has what its owner threw",
    }
}

impl Pets {
    fn unit_mut(&mut self, id: u32) -> Option<&mut PetUnit> {
        self.units.iter_mut().find(|unit| unit.id == id)
    }

    /// Every pet that is about: its number, what shows it, where it is and what it is called.
    pub(in crate::play::server) fn about(
        &self,
    ) -> impl Iterator<Item = (u32, Entity, Geodetic, &'static str)> {
        let units = self.units.iter().filter(|unit| unit.shown);
        units.map(|unit| (unit.id, unit.entity, unit.place, unit.name()))
    }

    /// What is told of one of them.
    pub(in crate::play::server) fn tells_of(
        &self,
        id: u32,
        name_of: &dyn Fn(PeerId) -> String,
    ) -> Option<Readout> {
        let unit = self.units.iter().find(|unit| unit.id == id)?;
        let what = unit.kind.word();
        let title = match unit.owner {
            Some(_) => format!("{}, a {what}", unit.name()),
            None => format!("a {what}"),
        };
        let (doing, reason) = match &unit.down {
            Some(_) => ("lies there", "something knocked it over"),
            None => (unit.pet.mood.words(), why(unit.pet.mood)),
        };
        let mut readout = Readout::of(title, doing);
        readout.because(reason);
        readout.fact("speed", format!("{:.1} m/s", unit.pet.speed_m_s));
        readout.fact("trusts", format!("{:.0}%", unit.pet.trust * 100.0));
        if let Some(owner) = unit.owner {
            readout.fact("belongs to", name_of(owner));
        } else if unit.whose.is_some() {
            readout.fact("belongs to", "somebody of the town who looks for it");
        }
        Some(readout)
    }

    /// Sets how far one trusts people, 0 to 1.
    pub(in crate::play::server) fn set_trust(&mut self, id: u32, trust: f64) -> bool {
        self.unit_mut(id).is_some_and(|unit| {
            unit.pet.trust = trust;
            true
        })
    }

    /// Takes one that is nobody's out of the world.
    pub(in crate::play::server) fn remove_stray(&mut self, id: u32, world: &mut World) -> bool {
        let is_it = |unit: &PetUnit| {
            unit.id == id && unit.owner.is_none() && unit.whose.is_none() && unit.down.is_none()
        };
        let Some(at) = self.units.iter().position(is_it) else {
            return false;
        };
        let unit = self.units.remove(at);
        world.despawn(unit.entity);
        true
    }
}
