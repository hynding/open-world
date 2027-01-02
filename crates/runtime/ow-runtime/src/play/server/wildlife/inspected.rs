//! What is told of an animal that is looked at, and what can be done to one.

use super::{Beast, Downed, GroupUnit, Wildlife};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::struck::Oncoming;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::Readout;
use ow_math::{DVec3, Quat};
use ow_wildlife::{Animal, Errand};

/// Below this speed an animal stands, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.1;
/// How fast something would have to come at an animal to knock it over as the console does, in
/// metres per second.
const KNOCKED_AT_M_S: f32 = 7.0;

/// What an animal does, and why.
fn doing(unit: &GroupUnit, animal: &Animal, beast: &Beast) -> (&'static str, String) {
    let species = unit.group.species;
    if beast.down.is_some() {
        return (
            "lies there",
            "something knocked it over; it gets up again soon".to_owned(),
        );
    }
    if animal.is_fleeing() {
        return ("flees", "something came too near or was loud".to_owned());
    }
    if animal.is_hunting() {
        return ("hunts", "there is something to eat near by".to_owned());
    }
    if animal.is_driving_off() {
        return ("flies at a rival", "this is its own ground".to_owned());
    }
    if animal.is_plunging() {
        return ("plunges into the sea", "it saw a fish".to_owned());
    }
    if animal.is_afloat() {
        return ("sits on the water", "it has just fished".to_owned());
    }
    if animal.is_leaping() {
        return (
            "leaps out of the water",
            "it does when it is at ease".to_owned(),
        );
    }
    let errand = match unit.group.errand() {
        Errand::Rests(rest) if animal.is_settled() && rest.feeds => {
            Some(("picks at the ground", "there is something to eat here"))
        }
        Errand::Rests(_) if animal.is_settled() => {
            Some(("stands on the sand", "it rests, with its head to the wind"))
        }
        Errand::Rests(_) => Some(("comes down", "the flock means to rest here")),
        Errand::Feeds(_) => Some(("is after fish", "there is a shoal at the top of the water")),
        Errand::Goes(_) => Some(("goes off", "its time of day or its weather is over")),
        Errand::Along(..) => Some(("rides at the bow", "the boat pushes it along")),
        Errand::Circles(_) => Some(("goes round somebody", "it wants to see who swims here")),
        Errand::Roams => None,
    };
    if let Some((doing, why)) = errand {
        return (doing, why.to_owned());
    }
    if animal.is_spent() {
        return (
            "is out of breath",
            "it has just run after something".to_owned(),
        );
    }
    let why = "nothing troubles it, and it stays with its group".to_owned();
    if animal.velocity.length() < STANDS_BELOW_M_S {
        return ("rests or feeds", why);
    }
    let moves = if species.swims() {
        "swims"
    } else if species.walks() {
        "walks about"
    } else {
        "flies"
    };
    (moves, why)
}

impl Wildlife {
    fn beast_of(&self, entity: Entity) -> Option<(&GroupUnit, usize)> {
        self.groups.iter().find_map(|unit| {
            let index = unit.beasts.iter().position(|it| it.entity == entity)?;
            Some((unit, index))
        })
    }

    fn beast_of_mut(&mut self, entity: Entity) -> Option<(&mut GroupUnit, usize)> {
        self.groups.iter_mut().find_map(|unit| {
            let index = unit.beasts.iter().position(|it| it.entity == entity)?;
            Some((unit, index))
        })
    }

    /// Every wild animal that is out: what shows it, where it is and what it is.
    pub(in crate::play::server) fn beasts(
        &self,
    ) -> impl Iterator<Item = (Entity, Geodetic, &'static str)> {
        self.groups.iter().flat_map(|unit| {
            let beasts = unit.beasts.iter();
            beasts.map(|it| (it.entity, it.place, unit.group.species.name()))
        })
    }

    /// What is told of one of them.
    pub(in crate::play::server) fn tells_of(&self, entity: Entity) -> Option<Readout> {
        let (unit, index) = self.beast_of(entity)?;
        let species = unit.group.species;
        let (animal, beast) = (unit.group.animals.get(index)?, unit.beasts.get(index)?);
        let (doing, why) = doing(unit, animal, beast);
        let mut readout = Readout::of(format!("a wild {}", species.name()), doing);
        readout.because(why);
        readout.fact("speed", format!("{:.1} m/s", animal.velocity.length()));
        readout.fact(
            "with it",
            format!("{} more", unit.beasts.len().saturating_sub(1)),
        );
        readout.fact("weighs", format!("{} kg when grown", species.mass_kg()));
        readout.fact("shy", format!("flees from {:.0} m away", species.shy_m()));
        let is_young = beast.grown < 0.9;
        readout.fact("age", if is_young { "young" } else { "grown" });
        Some(readout)
    }

    /// Frightens one of them by something at a place.
    pub(in crate::play::server) fn frighten_beast(&mut self, entity: Entity, by: DVec3) -> bool {
        let Some((unit, index)) = self.beast_of_mut(entity) else {
            return false;
        };
        let by = unit.frame.to_local(by);
        let animal = unit.group.animals.get_mut(index);
        animal.is_some_and(|animal| {
            animal.flee(animal.position - by);
            true
        })
    }
}

impl PlayServer {
    /// Knocks a wild animal over, the way from `by`.
    pub(in crate::play::server) fn knock_beast(&mut self, entity: Entity, by: DVec3) -> bool {
        let conflict = self.town.conflict;
        let Some((unit, index)) = self.wildlife.beast_of_mut(entity) else {
            return false;
        };
        let species = unit.group.species;
        let heading_rad = unit
            .group
            .animals
            .get(index)
            .map_or(0.0, Animal::heading_rad);
        let Some(beast) = unit
            .beasts
            .get_mut(index)
            .filter(|beast| beast.down.is_none() && !species.swims())
        else {
            return false;
        };
        let middle = beast.place.to_ecef();
        let up = LocalFrame::at(beast.place).up;
        let way = middle - by;
        let level = (way - up * way.dot(up)).normalize_or(DVec3::X);
        let blow = Oncoming {
            by: None,
            name: "the console",
            in_traffic: false,
            middle,
            rotation: Quat::IDENTITY,
            velocity: level.as_vec3() * KNOCKED_AT_M_S,
            half_m: (0.5, 0.5),
        };
        beast.down = Downed::by(&blow, beast.place, heading_rad, &conflict);
        beast.down.is_some()
    }

    /// Takes a wild animal out of the world.
    pub(in crate::play::server) fn remove_beast(
        &mut self,
        entity: Entity,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some((unit, index)) = self.wildlife.beast_of_mut(entity) else {
            return false;
        };
        unit.group.animals.remove(index);
        let mut beast = unit.beasts.remove(index);
        let physics = context.ports.physics.as_mut();
        if let Some(mut down) = beast.down.take() {
            down.end(physics, context.world);
        }
        if let Some(body) = beast.body {
            let _ = physics.remove_body(body);
        }
        context.world.despawn(beast.entity);
        true
    }
}
