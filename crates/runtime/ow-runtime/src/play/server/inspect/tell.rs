//! What is told of each kind of thing, and the changes offered with it.

use super::{LARGEST_FRAME_M, Rights, tile_id};
use crate::ServerContext;
use crate::play::server::damage::{Damage, foot_of, frame_of, tells_of_post};
use crate::play::server::parts::in_words;
use crate::play::server::town::Around;
use crate::play::server::traffic::speed_text;
use crate::play::server::{CarUnit, PlayServer};
use ow_built::{Building, Purpose, Tree, footprint_m2};
use ow_destruction::{Condition, ObjectKey, ObjectKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::{Readout, Subject, TileAt};
use ow_math::{DVec3, Transform};
use ow_port_net::PeerId;
use ow_session::{Appearance, NetId, Offered, OfferedPlace, PrimitiveShape, StandIn};
use ow_vehicles::{Build, has_flat_tyres};

/// The height of a storey, for how many a building has, in metres.
const STOREY_M: f64 = 3.2;
/// A door is no farther from the wall it is in than this, in metres.
const DOOR_BY_WALL_M: f64 = 1.5;
/// The parts of a building's record that are its walls.
const WALL_BITS: u64 = (1 << ow_built::WALL_SECTIONS) - 1;
/// Whatever moves slower than this stands, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.2;
/// What the tank of a car is when it is empty, as a share.
const EMPTY: f64 = 0.001;
/// How deep the sea has to be over the ground for that to be the sea, in metres.
const SEA_FROM_M: f64 = 0.02;

/// The outline of a building in metres east and north of a place.
pub(super) fn outline_of(building: &Building, from: Geodetic) -> Vec<(f64, f64)> {
    let frame = LocalFrame::at(from);
    let corners = building.footprint.iter().map(|corner| {
        let at = Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, from.height_m);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    });
    corners.collect()
}

/// The middle of a building's foot, and how far its corners are from there at most, in metres.
pub(super) fn middle_of(building: &Building) -> Option<(Geodetic, f64)> {
    let first = building.footprint.first()?;
    let base_m = f64::from(building.base_m);
    let first = Geodetic::from_degrees(first.latitude_deg, first.longitude_deg, base_m);
    let outline = outline_of(building, first);
    let count = outline.len().max(1) as f64;
    let sum = outline
        .iter()
        .fold((0.0, 0.0), |sum, at| (sum.0 + at.0, sum.1 + at.1));
    let (east, north) = (sum.0 / count, sum.1 / count);
    let far_m = outline
        .iter()
        .map(|at| (at.0 - east).hypot(at.1 - north))
        .fold(0.0, f64::max);
    let middle = LocalFrame::at(first).to_world(DVec3::new(east, 0.0, -north));
    Some((Geodetic::from_ecef(middle), far_m))
}

/// What a building is for, in words.
pub(super) fn purpose_words(purpose: Purpose) -> &'static str {
    match purpose {
        Purpose::Other => "a building",
        Purpose::Workshop => "a workshop or a store",
        Purpose::Church => "a church",
        Purpose::Glasshouse => "a glasshouse",
        Purpose::School => "a school",
        Purpose::Office => "an office building",
        Purpose::Flats => "a block of flats",
        Purpose::House => "a house",
    }
}

fn percent(share: f64) -> String {
    format!("{:.0}%", share * 100.0)
}

/// What a tree is called.
pub(super) fn tree_words(tree: &Tree) -> String {
    match tree.species.name() {
        "tree" => "a tree".to_owned(),
        kind => format!("a tree: {kind}"),
    }
}

/// What one of its kind is called: "a van", "an oven", and "curtains" where there are several.
fn with_article(words: &str) -> String {
    let is_several = words.ends_with('s') && !words.ends_with("ss");
    match words {
        _ if is_several => words.to_owned(),
        words if words.starts_with(['a', 'e', 'i', 'o', 'S']) => format!("an {words}"),
        words => format!("a {words}"),
    }
}

/// What a car of a kind is called.
pub(in crate::play::server) fn car_words(kind: ow_vehicles::CarKind) -> String {
    with_article(kind.name().trim_start_matches("this "))
}

/// Whether a figure is that of a person.
fn is_somebody(kind: StandIn) -> bool {
    use StandIn as It;
    matches!(
        kind,
        It::Person
            | It::Striking
            | It::Guarding
            | It::Sitting
            | It::Riding
            | It::Swimming
            | It::Strumming
            | It::Dancing
            | It::Climbing
            | It::Vaulting
            | It::Kneeling
            | It::OnLadder
            | It::Struggling
            | It::Floating
            | It::Hosing
            | It::Filming
            | It::Crouching
            | It::Drumming
            | It::BearingFlag
            | It::Gowned
            | It::Ghost
            | It::Witch
            | It::Placard
            | It::Beekeeper
            | It::SwingingOut
            | It::SwingingBack
            | It::GoingDown
            | It::OnRings
            | It::Torso
    )
}

/// The name of a figure as words: `PoliceCarThere` is "police car there".
fn in_small_words(kind: StandIn) -> String {
    let mut words = String::new();
    for letter in format!("{kind:?}").chars() {
        if letter.is_uppercase() && !words.is_empty() {
            words.push(' ');
        }
        words.extend(letter.to_lowercase());
    }
    words
}

/// What something loose is that clients are shown.
pub(super) fn looks_like(appearance: &Appearance) -> String {
    match appearance {
        Appearance::Primitive { shape, .. } => match shape {
            PrimitiveShape::Prop(prop) => with_article(&prop.word().replace('-', " ")),
            PrimitiveShape::Broken(_) => "a piece of something broken".to_owned(),
            PrimitiveShape::Cuboid => "a box".to_owned(),
            PrimitiveShape::Sphere => "a ball".to_owned(),
            _ => "something that lies about".to_owned(),
        },
        Appearance::Figure { kind, .. } if is_somebody(*kind) => "somebody".to_owned(),
        Appearance::Figure { kind, .. } => with_article(&in_small_words(*kind)),
        _ => "something".to_owned(),
    }
}

impl PlayServer {
    /// A thing of a tile with what has become of it.
    pub(super) fn condition_of(&self, tile: TileAt, key: ObjectKey) -> Condition {
        self.damage.book.condition(tile_id(tile), key)
    }

    /// The tree that is meant.
    pub(super) fn tree_at(&self, tile: TileAt, index: u32) -> Option<&Tree> {
        let tile = self.ground.built_tile(tile_id(tile))?;
        tile.trees
            .get(index as usize)
            .filter(|tree| !tree.is_gone())
    }

    /// The car that is meant.
    pub(super) fn car_at(&self, id: u64) -> Option<(usize, &CarUnit)> {
        let mut cars = self.cars.iter().enumerate();
        cars.find(|(_, unit)| unit.net_id.0 == id && !unit.gone)
    }

    /// Where a thing is, if it still is anywhere.
    pub(super) fn place_of_subject(
        &self,
        subject: Subject,
        context: &ServerContext<'_>,
    ) -> Option<Geodetic> {
        match subject {
            Subject::Person(id) => {
                let found = self.townspeople().find(|it| it.0 == id);
                found.map(|it| it.2)
            }
            Subject::Player(id) => self.players.get(&PeerId(id)).map(|it| it.place),
            Subject::Car(id) => self.car_at(id).map(|(_, unit)| unit.place),
            Subject::Traffic(id) => {
                let found = self.vehicles_in_traffic().find(|it| it.0 == id);
                found.map(|it| it.2)
            }
            Subject::Craft(id) => {
                let found = self.crafts.iter().find(|unit| unit.net_id.0 == id);
                found.map(|unit| unit.place)
            }
            Subject::Pet(id) => {
                let found = self.pets.about().find(|it| it.0 == id);
                found.map(|it| it.2)
            }
            Subject::Animal(id) | Subject::Loose(id) => {
                let entity = Self::shown(id, context)?;
                let at = context.world.get::<Transform>(entity)?.translation;
                Some(Geodetic::from_ecef(at))
            }
            Subject::Building(tile, index) => {
                middle_of(self.building_at(tile, index)?).map(|(at, _)| at)
            }
            Subject::Tree(tile, index) => {
                let tree = self.tree_at(tile, index)?;
                Some(Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    tree.base_m.into(),
                ))
            }
            Subject::Fixed(tile, number) => self.post_at(tile, number).map(foot_of),
            Subject::Ground(latitude_deg, longitude_deg, height_m) => Some(Geodetic::from_degrees(
                latitude_deg,
                longitude_deg,
                height_m,
            )),
        }
    }

    /// What is framed for a thing.
    pub(super) fn mark_of(&self, subject: Subject, context: &ServerContext<'_>) -> Option<Offered> {
        let of = |entity| {
            let id = context.world.get::<ow_session::Replicated>(entity)?.id;
            Some(Offered::Thing(id))
        };
        match subject {
            Subject::Person(id) => of(self.townspeople().find(|it| it.0 == id)?.1),
            Subject::Player(id) => of(self.players.get(&PeerId(id))?.entity),
            Subject::Traffic(id) => of(self.vehicles_in_traffic().find(|it| it.0 == id)?.1),
            Subject::Pet(id) => of(self.pets.about().find(|it| it.0 == id)?.1),
            Subject::Car(id) | Subject::Craft(id) | Subject::Animal(id) | Subject::Loose(id) => {
                Some(Offered::Thing(NetId(id)))
            }
            Subject::Tree(tile, index) => {
                let tree = self.tree_at(tile, index)?;
                let wide_m = (f64::from(tree.crown_radius_m) * 2.0).min(LARGEST_FRAME_M) as f32;
                let high_m = f64::from(tree.height_m).min(LARGEST_FRAME_M) as f32;
                Some(Offered::Place(OfferedPlace {
                    foot: self.place_of_subject(subject, context)?.to_ecef(),
                    heading_rad: 0.0,
                    size_m: [wide_m, high_m, wide_m],
                }))
            }
            Subject::Fixed(tile, number) => {
                Some(Offered::Place(frame_of(self.post_at(tile, number)?)))
            }
            // Too large for a frame, or nothing.
            Subject::Building(..) | Subject::Ground(..) => None,
        }
    }

    /// What a player is told of a thing, and what they may change about it.
    pub(super) fn tells_of_subject(
        &self,
        peer: PeerId,
        subject: Subject,
        rights: Rights,
        context: &ServerContext<'_>,
    ) -> Option<Readout> {
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        let names = Self::names(context, &peers);
        let name_of = |peer: PeerId| {
            let name = names.get(&peer).cloned();
            name.unwrap_or_else(|| "somebody who left".to_owned())
        };
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let shown = |id: u64| Self::shown(id, context);
        let mut readout = match subject {
            Subject::Person(id) => {
                let around = Around {
                    when: (hour, self.is_working_day(seconds)),
                    name_of: &name_of,
                };
                self.tells_of_person(id, &around)?
            }
            Subject::Player(id) => {
                let is_private = PeerId(id) != peer && !rights.sees_all;
                self.tells_of_player(PeerId(id), is_private, &name_of)?
            }
            Subject::Car(id) => self.tells_of_car(id, &name_of)?,
            Subject::Traffic(id) => self.tells_of_traffic(id, seconds)?,
            Subject::Craft(id) => self.tells_of_craft(id, &name_of)?,
            Subject::Animal(id) => self.wildlife.tells_of(shown(id)?)?,
            Subject::Pet(id) => self.pets.tells_of(id, &name_of)?,
            Subject::Loose(id) => {
                let entity = shown(id)?;
                let told = self.tells_of_officer(entity, &name_of);
                let told = told.or_else(|| self.tells_of_keeper(entity, hour));
                match told {
                    Some(told) => told,
                    None => self.tells_of_loose(entity, context)?,
                }
            }
            Subject::Building(tile, index) => self.tells_of_building(tile, index, hour)?,
            Subject::Tree(tile, index) => self.tells_of_tree(tile, index)?,
            Subject::Fixed(tile, number) => {
                let key = ObjectKey::new(ObjectKind::Prop, number);
                let condition = self.condition_of(tile, key);
                tells_of_post(self.post_at(tile, number)?, condition, self.power.is_on())
            }
            Subject::Ground(latitude_deg, longitude_deg, height_m) => self.tells_of_ground(
                Geodetic::from_degrees(latitude_deg, longitude_deg, height_m),
            ),
        };
        if !matches!(subject, Subject::Ground(..))
            && let (Some(at), Some(player)) = (
                self.place_of_subject(subject, context),
                self.players.get(&peer),
            )
        {
            let away_m = at.to_ecef().distance(player.place.to_ecef());
            readout.fact("away", format!("{away_m:.0} m"));
            if rights.sees_all {
                let (latitude, longitude) = (at.latitude_deg(), at.longitude_deg());
                readout.fact("at", format!("{latitude:.6} {longitude:.6}"));
            }
        }
        if rights.changes {
            self.offer_changes(peer, subject, context, &mut readout);
        }
        Some(readout)
    }

    fn tells_of_player(
        &self,
        peer: PeerId,
        is_private: bool,
        name_of: &dyn Fn(PeerId) -> String,
    ) -> Option<Readout> {
        let player = self.players.get(&peer)?;
        let doing = self.activity(player).words();
        let mut readout = Readout::of(format!("{}, a player", name_of(peer)), doing);
        readout.because("somebody plays them");
        readout.fact("speed", speed_text(f64::from(player.speed_m_s)));
        if is_private {
            return Some(readout);
        }
        readout.fact(
            "health",
            percent(player.character.health / self.character_rules.health.max(1.0)),
        );
        let held = player.inventory.held(&self.town.catalogue);
        readout.fact("holds", held.map_or("nothing", |item| &item.name));
        readout.fact(
            "money",
            ow_inventory::money_text(player.inventory.money_cents),
        );
        readout.fact(
            "carries",
            format!("{:.1} kg", player.inventory.mass_kg(&self.town.catalogue)),
        );
        Some(readout)
    }

    fn tells_of_car(&self, id: u64, name_of: &dyn Fn(PeerId) -> String) -> Option<Readout> {
        let (_, unit) = self.car_at(id)?;
        let speed_m_s = f64::from(unit.car.speed_m_s).abs();
        let title = car_words(unit.kind);
        let mut readout = Readout::of(
            title,
            if speed_m_s < STANDS_BELOW_M_S {
                "stands"
            } else {
                "drives"
            },
        );
        readout.because(match unit.driver {
            Some(peer) => format!("{} is at the wheel", name_of(peer)),
            None if unit.mending => "it is being mended".to_owned(),
            None if unit.charging.is_some() => "it is being charged".to_owned(),
            None => "nobody is in it".to_owned(),
        });
        if unit.health <= 0.0 {
            readout.because("it is wrecked and does not go");
        }
        if unit.fuel <= EMPTY {
            readout.because("there is nothing left to drive on");
        }
        if has_flat_tyres(unit.stages) {
            readout.because("its tyres are flat");
        }
        if let Some(words) = in_words(Build::Car, unit.fixings.parts()) {
            readout.because(words);
        }
        readout.fact("speed", speed_text(speed_m_s));
        readout.fact("strength", percent(unit.health));
        let what = if unit.electric { "battery" } else { "tank" };
        readout.fact(what, percent(unit.fuel));
        readout.fact("weighs", format!("{:.0} kg", unit.made.mass_kg));
        readout.fact("number", id.to_string());
        Some(readout)
    }

    fn tells_of_craft(&self, id: u64, name_of: &dyn Fn(PeerId) -> String) -> Option<Readout> {
        let unit = self.crafts.iter().find(|unit| unit.net_id.0 == id)?;
        let mut readout = Readout::of(unit.craft.noun(), "waits for somebody");
        match unit.rider {
            Some(peer) => {
                let player = self.players.get(&peer);
                let words = player.map_or("in use", |player| self.activity(player).words());
                words.clone_into(&mut readout.doing);
                readout.because(format!("{} has it", name_of(peer)));
                if let Some(player) = player {
                    readout.fact("speed", speed_text(f64::from(player.speed_m_s)));
                }
            }
            None => readout.because("nobody is on it or in it"),
        }
        if unit.is_wrecked() {
            readout.because("it is wrecked");
        }
        readout.fact("strength", percent(unit.wear.health));
        if let Some(holds_l) = unit.tank_l(&self.garage.fuel) {
            let tank = format!("{} of {holds_l:.0} l", percent(unit.fuel));
            readout.fact("tank", tank);
        }
        readout.fact("number", id.to_string());
        Some(readout)
    }

    fn tells_of_loose(
        &self,
        entity: ow_entity::Entity,
        context: &ServerContext<'_>,
    ) -> Option<Readout> {
        let appearance = context.world.get::<Appearance>(entity)?;
        let mut readout = Readout::of(looks_like(appearance), "is there");
        if let Some(car) = self.kerb.parked().find(|it| it.entity() == entity) {
            readout = Readout::of(car.name(), "stands");
            readout.because(car.why());
            if let Some(left) = car.left() {
                readout.fact("tank or battery", percent(left));
            }
        }
        if let Some(prop) = self.props.iter().find(|prop| prop.entity == entity) {
            let state = context.ports.physics.body_state(prop.body).ok();
            let speed_m_s = state.map_or(0.0, |state| f64::from(state.linear_velocity.length()));
            if speed_m_s < STANDS_BELOW_M_S {
                "lies there".clone_into(&mut readout.doing);
                readout.because("nothing moves it; it can be pushed and lifted");
            } else {
                "moves".clone_into(&mut readout.doing);
                readout.because("something pushed it, or it falls or floats");
            }
            readout.fact("weighs", format!("{:.1} kg", prop.mass_kg));
            readout.fact("speed", format!("{speed_m_s:.1} m/s"));
        }
        if let Appearance::Primitive { size, .. } | Appearance::Figure { size, .. } = appearance {
            readout.fact(
                "size",
                format!("{:.2} by {:.2} by {:.2} m", size.x, size.y, size.z),
            );
        }
        Some(readout)
    }

    fn tells_of_building(&self, tile: TileAt, index: u32, hour: f64) -> Option<Readout> {
        let building = self.building_at(tile, index)?;
        let condition = self.condition_of(tile, ObjectKey::new(ObjectKind::Building, index));
        let by_wall = |at: Geodetic| {
            let base_m = f64::from(building.base_m);
            let near_m = f64::from(building.height_m) + DOOR_BY_WALL_M;
            (at.height_m - base_m).abs() < near_m && is_by_wall(&outline_of(building, at))
        };
        let shop = self.shop_where(hour, by_wall);
        let what = purpose_words(building.purpose);
        let title = match shop {
            Some((name, _)) => format!("{name}, in {what}"),
            None => what.to_owned(),
        };
        let has_fallen = condition.is_destroyed() || self.ground.has_fallen(tile_id(tile), index);
        let lost = (condition.lost_walls & WALL_BITS).count_ones();
        let mut readout = Readout::of(
            title,
            if has_fallen {
                "has fallen"
            } else if condition.burning {
                "burns"
            } else if lost > 0 {
                "stands with holes in its walls"
            } else {
                "stands"
            },
        );
        readout.because(if has_fallen {
            "what held it up was broken"
        } else if lost > 0 {
            "what is left of its walls bears it"
        } else {
            "nothing has harmed what bears it"
        });
        if condition.door_steps().is_some() {
            readout.because("somebody lives here, so it holds whatever comes");
        }
        if let Some((_, is_open)) = shop {
            readout.because(if is_open {
                "the shop is open at this hour"
            } else {
                "the shop is shut at this hour"
            });
        }
        if !self.power.is_on() {
            readout.because("it is dark, as the power is cut");
        }
        let high_m = f64::from(building.height_m);
        let storeys = (high_m / STOREY_M).round().max(1.0);
        readout.fact(
            "height",
            format!("{high_m:.1} m, about {storeys:.0} storeys"),
        );
        readout.fact("ground", format!("{:.0} m2", footprint_m2(building)));
        readout.fact("style", building.style.name());
        readout.fact("strength", percent(condition.integrity.into()));
        if lost > 0 {
            readout.fact("walls open", lost.to_string());
        }
        readout.fact(
            "number",
            format!("{}/{}/{} {index}", tile.level, tile.x, tile.y),
        );
        Some(readout)
    }

    fn tells_of_tree(&self, tile: TileAt, index: u32) -> Option<Readout> {
        let tree = self.tree_at(tile, index)?;
        let condition = self.condition_of(tile, Damage::tree_key(index));
        let mut readout = Readout::of(
            tree_words(tree),
            if condition.is_destroyed() {
                "is down"
            } else if condition.burning {
                "burns"
            } else {
                "stands"
            },
        );
        readout.because(if condition.is_destroyed() {
            "it was felled, struck, blown over or burnt"
        } else if condition.burning {
            "fire came to it; rain and water put it out"
        } else if condition.integrity < 1.0 {
            "what has struck it so far was not enough to fell it"
        } else {
            "nothing has harmed it"
        });
        readout.fact("height", format!("{:.1} m", tree.height_m));
        readout.fact(
            "crown",
            format!("{:.1} m across", tree.crown_radius_m * 2.0),
        );
        readout.fact("strength", percent(condition.integrity.into()));
        if condition.burnt > 0.0 {
            readout.fact("burnt", percent(condition.burnt.into()));
        }
        Some(readout)
    }

    fn tells_of_ground(&self, at: Geodetic) -> Readout {
        let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad);
        let sea_m = self.tide_level_m();
        let is_sea = ground_m.is_some_and(|ground_m| ground_m < sea_m - SEA_FROM_M)
            && at.height_m <= sea_m + 1.0;
        let mut readout = if is_sea {
            let mut readout = Readout::of("the sea", "is in the tide");
            let deep_m = sea_m - ground_m.unwrap_or(sea_m);
            readout.fact("depth", format!("{deep_m:.1} m"));
            readout.fact("tide", format!("{sea_m:+.2} m"));
            readout
        } else {
            let mut readout = Readout::of("the ground", "is where it was");
            if let Some(ground_m) = ground_m {
                readout.fact("height", format!("{ground_m:.1} m"));
                if let Some(below) = self.ground.below(at.latitude_rad, at.longitude_rad) {
                    readout.fact("below", below.tell());
                }
            }
            readout
        };
        let (latitude, longitude) = (at.latitude_deg(), at.longitude_deg());
        readout.fact("at", format!("{latitude:.6} {longitude:.6}"));
        readout
    }

    /// Adds the changes that make sense for a thing.
    fn offer_changes(
        &self,
        peer: PeerId,
        subject: Subject,
        context: &ServerContext<'_>,
        to: &mut Readout,
    ) {
        let is_own = match subject {
            Subject::Player(id) => PeerId(id) == peer,
            _ => false,
        };
        let is_parked = |id: u64| {
            let entity = Self::shown(id, context);
            self.kerb.parked().any(|it| Some(it.entity()) == entity)
        };
        let subject = match subject {
            // Whoever changes one has it made a car like those that are driven.
            Subject::Loose(id) if is_parked(id) => Subject::Car(id),
            subject => subject,
        };
        let offers: &[(&str, &str)] = match subject {
            Subject::Person(_) => &[
                ("Have them stay where they are", "stop"),
                ("Have them go on", "on"),
                ("Frighten them", "frighten"),
                ("Knock them over", "knock"),
                ("Make them well again", "heal"),
                ("Have them walk fast", "set walk 2"),
                ("Bring them here", "bring"),
                ("Take them out of the world", "remove"),
            ],
            Subject::Player(_) if is_own => &[
                ("Make yourself well again", "heal"),
                ("Get 100 dollars", "money 100"),
            ],
            Subject::Player(_) => &[
                ("Make them well again", "heal"),
                ("Bring them here", "bring"),
                ("Go to them", "go"),
            ],
            Subject::Car(_) => &[
                ("Make it as good as new", "mend"),
                ("Fill it up", "fill"),
                ("Empty it", "set fuel 0"),
                ("Flatten its tyres", "flat"),
                ("Leave it hardly any strength", "wreck"),
                ("Push it", "push"),
                ("Bring it here", "bring"),
                ("Take it out of the world", "remove"),
            ],
            Subject::Traffic(_) => &[
                ("Have it stand still", "stop"),
                ("Have it drive on", "on"),
                ("Have its engine give up", "breakdown"),
                ("Flatten a tyre", "flat"),
                ("Make it as good as new", "mend"),
                ("Empty it", "set fuel 0"),
                ("Take it out of the world", "remove"),
            ],
            Subject::Craft(_) => &[
                ("Make it as good as new", "mend"),
                ("Fill it up", "fill"),
                ("Empty it", "set fuel 0"),
                ("Leave it hardly any strength", "wreck"),
                ("Go to it", "go"),
                ("Take it out of the world", "remove"),
            ],
            Subject::Animal(_) => &[
                ("Frighten it", "frighten"),
                ("Knock it over", "knock"),
                ("Go to it", "go"),
                ("Take it out of the world", "remove"),
            ],
            Subject::Pet(_) => &[
                ("Have it trust people", "set tame 1"),
                ("Have it trust nobody", "set tame 0"),
                ("Go to it", "go"),
                ("Take it out of the world", "remove"),
            ],
            Subject::Loose(_) => &[
                ("Push it", "push"),
                ("Bring it here", "bring"),
                ("Take it out of the world", "remove"),
            ],
            Subject::Building(..) => &[
                ("Bring it down", "collapse"),
                ("Have it as it was built", "mend"),
                ("Go to it", "go"),
            ],
            Subject::Tree(..) => &[
                ("Bring it down", "fell"),
                ("Set fire to it", "burn"),
                ("Put its fire out", "douse"),
                ("Have it as it was", "mend"),
                ("Go to it", "go"),
            ],
            Subject::Fixed(..) => &[
                ("Bring it down", "fell"),
                ("Have it as it was", "mend"),
                ("Go to it", "go"),
            ],
            Subject::Ground(..) => &[("Go there", "go")],
        };
        for (words, line) in offers {
            to.change(words, line);
        }
    }
}

/// Whether the middle of an outline's metres is in it or close by one of its sides.
fn is_by_wall(outline: &[(f64, f64)]) -> bool {
    if crate::play::server::town::inside(outline, (0.0, 0.0)) {
        return true;
    }
    let ends = outline.iter().copied().cycle().skip(1);
    outline.iter().copied().zip(ends).any(|(one, other)| {
        let side = (other.0 - one.0, other.1 - one.1);
        let long2 = (side.0 * side.0 + side.1 * side.1).max(1e-9);
        let share = (-(one.0 * side.0 + one.1 * side.1) / long2).clamp(0.0, 1.0);
        (one.0 + side.0 * share).hypot(one.1 + side.1 * share) < DOOR_BY_WALL_M
    })
}
