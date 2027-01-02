//! Animals around the players.
//!
//! The world is cut into cells a few hundred metres across. Each cell
//! has one spot, drawn from the cell's own number, where a flock or a pod
//! may gather; what lives there follows from what the spot is (sea,
//! shore, town or open land), and whether it is out follows from the
//! hour and the weather. Groups appear near the players and are taken
//! away far from them, so there is wildlife wherever the players go
//! without the whole coast being simulated.

use super::PlayServer;
use super::beast::{Downed, Hurt, beast_body, beast_transform, in_its_way};
use super::weather::wind_of;
use crate::play::GroundTiles;
use crate::{ServerContext, spawn_replicated};
use errands::{Mood, minds_m};
use ow_bodies::BodyPlan;
use ow_entity::{Entity, World};
use ow_flight::hits_person;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;
use ow_wildlife::{Errand, Group, Habitat, Species, TerritoryRules, WildlifeRules};
use rivals::Told;
use std::collections::BTreeMap;

mod errands;
mod inspected;
mod rivals;

/// The number of cells to a degree of latitude: cells about 280 m across.
const CELLS_PER_DEGREE: f64 = 400.0;
/// How many cells around a player are looked at, each way.
const CELLS_AROUND: i64 = 2;
/// How near a player a group's spot must be for the group to be put
/// out, in metres.
const APPEAR_WITHIN_M: f64 = 420.0;
/// How far from every player a group's spot must be for the group to be
/// taken away, in metres.
const VANISH_BEYOND_M: f64 = 650.0;
/// How far from a spot the sea is looked for to call the spot a shore,
/// in metres.
const SHORE_REACH_M: f64 = 140.0;
/// How many buildings a tile must hold for a spot in it to be town.
const TOWN_BUILDINGS: usize = 12;
/// How far below the sea's level the ground must be to be sea, in metres.
const SEA_DEPTH_M: f64 = 0.5;
/// How often the cells are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// How near a player an animal must be for anyone to come up against it,
/// and for it to look where it is going, in metres.
const SOLID_WITHIN_M: f64 = 120.0;
/// A vehicle slower than this frightens no animal, in metres per second.
const FAST_M_S: f64 = 4.0;
/// How near somebody is when what swims makes way for them instead of being solid, in metres
/// from its nose or its tail.
const SWIMMERS_GIVE_WAY_M: f64 = 2.5;
/// How far ahead a bird or a dolphin looks, in seconds of its way.
const LOOKS_AHEAD_S: f64 = 1.2;
/// How far ahead an animal on foot looks, in metres.
const WALKER_LOOKS_M: f64 = 1.2;
/// Ground whose normal points up more than this is a slope to walk up, not
/// a wall.
const SLOPE_UP: f64 = 0.5;
/// How far over a spot roofs are looked for, in metres.
const LOOK_FROM_M: f64 = 350.0;
/// How far over a roof a bird is put out, in metres.
const OVER_ROOFS_M: f64 = 4.0;
/// How much of a deer's or a coyote's height its legs are.
const LEGS_SHARE: f32 = 0.48;
/// How wide an animal is to something small that flies at it, as a share of
/// its length: about halfway between its flank and its chest.
const SHOT_WIDTH_SHARE: f64 = 0.35;
/// How long a player is told they hit an animal, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// Mixed into a cell's number to seed what lives there.
const WILDLIFE_SALT: u64 = 0x0077_696c_646c_6966;
/// Mixed in as well for the small animals of a cell.
const UNDERFOOT_SALT: u64 = 0x7761_7272_656e;
/// The most of the animals out that may be small ones, so that they leave
/// room for the rest.
const UNDERFOOT_SHARE: f64 = 0.35;
/// Nothing is put out on foot in town under anything higher than this, in metres.
const ROOF_FROM_M: f64 = 1.2;
/// How long a day and a year are, in seconds and in days.
const SECONDS_PER_DAY: f64 = 86_400.0;
const YEAR_DAYS: f64 = 365.2425;
/// One in so many of a herd that has young is one of them.
const YOUNG_EVERY: usize = 3;
/// How far off a hunter knows of something to run after and makes for it, in metres.
const SMELLS_WITHIN_M: f64 = 170.0;
/// How far off a hunter sees something to run after, and how near it comes before that runs,
/// in metres.
const HUNTS_WITHIN_M: f64 = 24.0;
const FLEES_HUNTER_M: f64 = 13.0;
/// A bird that stands has its nose up by this, in radians, which tells whoever draws it that
/// it does: no other bird that goes so slowly has.
const STANDS_PITCH_RAD: f64 = 0.4;
/// How deep the sea must be for a bird to plunge into it, in metres.
const PLUNGE_DEPTH_M: f64 = 1.2;
/// How long before the end of a shoal those leave that came for it, in seconds.
const SHOAL_ENDS_S: f64 = 8.0;
/// Birds come to a shoal when at least so many of their kind are about, 0 to 1.
const CALLED_SHARE: f64 = 0.25;
/// How many looks there are before groups come from afar: what is there when the first player
/// comes has been there.
const LOOKS_AT_FIRST: u32 = 4;
/// How many patches small animals may have in a cell.
const PATCHES: u8 = 3;

/// Where a group lives: a cell by its row and column, and which of the
/// groups there it is. The first is of any animal, and the others are of the
/// small ones underfoot.
pub(super) type Haunt = (i64, i64, u8);

/// A group that is out.
struct GroupUnit {
    cell: Haunt,
    group: Group,
    /// The frame at the group's spot, at the height of the ground or
    /// the sea there.
    frame: LocalFrame,
    /// The height of the ground or the sea at the spot, in metres.
    surface_m: f64,
    /// The animals as they are in the world, in the group's order.
    beasts: Vec<Beast>,
    /// What it has on its mind.
    mood: Mood,
}

/// One animal in the world.
struct Beast {
    entity: Entity,
    /// How large it is against a grown one, and its colour.
    grown: f32,
    color: [f32; 4],
    /// Where it is.
    place: Geodetic,
    /// What others come up against, while anyone is near enough to.
    body: Option<BodyId>,
    /// Set while it lies where a vehicle has knocked it, or gets up.
    down: Option<Downed>,
}

/// The animals.
pub(super) struct Wildlife {
    pub(super) rules: WildlifeRules,
    territory: TerritoryRules,
    groups: Vec<GroupUnit>,
    since_looked: u64,
    /// What was last written to the log.
    told: String,
    /// How many animals vehicles have hit in this session.
    struck: u32,
    /// How many leaps out of the water there were.
    leaps: u32,
    /// How many times a bird has fallen on a fish, and one animal run after another.
    plunges: u32,
    chases: u32,
    /// How many times one has set off after a rival on its ground, and when it was last asked
    /// who strays.
    driven_off: u32,
    asked: u64,
    /// How often the cells have been looked over.
    looks: u32,
    /// Where somebody has eaten out of doors lately, and until when that draws birds, in
    /// seconds.
    food: Vec<(DVec3, f64)>,
    /// How many times a group has gone along with a boat or looked at somebody who swims.
    company: u32,
}

/// How the animals of a session are, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WildlifeWatch {
    /// Every animal out: its species, where it is, whether it flees and
    /// whether it lies where a vehicle has knocked it.
    pub animals: Vec<(Species, Geodetic, bool, bool)>,
    /// How many of them are solid now.
    pub solid: usize,
    /// How many times a vehicle has hit one in this session.
    pub struck: u32,
    /// How many times one has leapt out of the water and fallen back.
    pub leaps: u32,
    /// How many times a bird has fallen on a fish with its wings folded.
    pub plunges: u32,
    /// How many times one animal has set off after another.
    pub chases: u32,
    /// How many times one has set off after a rival that was on its ground.
    pub driven_off: u32,
    /// How many birds stand on the ground.
    pub standing: usize,
    /// How many animals are at a shoal of fish.
    pub feeding: usize,
    /// How many are on their way off, for their time is over.
    pub leaving: usize,
    /// How many times some have gone along with a boat or round somebody who swims.
    pub company: u32,
}

/// The parts of an animal of a species that is so large against a grown one.
fn plan_of(species: Species, grown: f32) -> BodyPlan {
    let mass = species.mass_kg() as f32 * grown.powi(3);
    let size = size_of(species) * grown;
    if species.flies() {
        BodyPlan::bird(size, mass)
    } else {
        // Nothing hits what swims: it dives.
        BodyPlan::four_legged(size, LEGS_SHARE, mass)
    }
}

/// The size of an animal of a species as it is drawn, in metres.
pub(super) fn size_of(species: Species) -> Vec3 {
    let (width, height, length) = species.size_m();
    Vec3::new(width as f32, height as f32, length as f32)
}

pub(super) fn figure_of(species: Species) -> StandIn {
    match species {
        Species::Dolphin => StandIn::Dolphin,
        Species::Deer => StandIn::Deer,
        Species::Coyote => StandIn::Coyote,
        Species::Rabbit => StandIn::Rabbit,
        Species::Raccoon => StandIn::Raccoon,
        // A house cat is drawn as a small one of these.
        Species::Bobcat | Species::Cat => StandIn::Bobcat,
        Species::MountainLion => StandIn::MountainLion,
        Species::Skunk => StandIn::Skunk,
        Species::Opossum => StandIn::Opossum,
        Species::GrayWhale => StandIn::Whale,
        Species::SeaLion => StandIn::SeaLion,
        Species::HarbourSeal => StandIn::HarbourSeal,
        Species::WhiteShark => StandIn::Shark,
        _ => StandIn::Bird,
    }
}

/// How high above its origin the middle of an animal is, in metres.
fn middle_m(species: Species) -> f64 {
    species.size_m().1 * 0.6
}

impl GroupUnit {
    /// Shows every animal where it has been put.
    fn shows(&mut self, world: &mut World) {
        for (animal, beast) in self.group.animals.iter().zip(&mut self.beasts) {
            beast.place = place_in(&self.frame, animal.position);
            beast.place.height_m = self.surface_m + animal.position.y;
            if let Some(shown) = world.get_mut::<Transform>(beast.entity) {
                *shown = beast_transform(beast.place, animal.heading_rad(), 0.0);
            }
        }
    }

    /// Takes every animal of the group out of the world.
    fn vanish(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        for beast in &mut self.beasts {
            if let Some(mut down) = beast.down.take() {
                down.end(physics, world);
            }
            if let Some(body) = beast.body.take() {
                let _ = physics.remove_body(body);
            }
            world.despawn(beast.entity);
        }
    }
}

/// Puts a group out at its home, whose height is that of the ground or the sea there. `young` is
/// how large those of it are that are young, if it has any.
fn put_out(
    cell: Haunt,
    mut group: Group,
    home: Geodetic,
    young: Option<f64>,
    physics: &dyn PhysicsPort,
    world: &mut World,
) -> GroupUnit {
    let species = group.species;
    let surface_m = home.height_m;
    let frame = LocalFrame::at(home);
    if species.flies() {
        // Not inside a building: over whatever roof is there.
        for animal in &mut group.animals {
            let mut over = place_in(&frame, animal.position);
            over.height_m = surface_m + LOOK_FROM_M;
            let down = (frame.up * -1.0).as_vec3();
            if let Some(roof) = physics.raycast(over.to_ecef(), down, LOOK_FROM_M, None) {
                let roof_m = LOOK_FROM_M - roof.distance_m + OVER_ROOFS_M;
                animal.position.y = animal.position.y.max(roof_m);
            }
        }
    }
    // Some of a herd are young, but never the first of it.
    let mut looks = cell_rng(cell).fork(2);
    let beasts = group
        .animals
        .iter()
        .enumerate()
        .map(|(index, animal)| {
            let color = species.color_of_one(looks.next_f64());
            let is_young = index % YOUNG_EVERY == YOUNG_EVERY - 1;
            let grown = young.filter(|_| is_young).unwrap_or(1.0) as f32;
            let mut place = place_in(&frame, animal.position);
            place.height_m = surface_m + animal.position.y;
            let (entity, _) = spawn_replicated(
                world,
                beast_transform(place, animal.heading_rad(), 0.0),
                Appearance::Figure {
                    kind: figure_of(species),
                    size: size_of(species) * grown,
                    color,
                    ground_drop: 0.0,
                    dents: ow_session::Dents::NONE,
                },
            );
            Beast {
                entity,
                grown,
                color,
                place,
                body: None,
                down: None,
            }
        })
        .collect();
    GroupUnit {
        cell,
        group,
        frame,
        surface_m,
        beasts,
        mood: Mood::default(),
    }
}

impl Wildlife {
    pub(super) fn new(rules: WildlifeRules, territory: TerritoryRules) -> Self {
        Self {
            rules,
            territory,
            groups: Vec::new(),
            since_looked: LOOK_EVERY_TICKS,
            told: String::new(),
            struck: 0,
            leaps: 0,
            plunges: 0,
            chases: 0,
            driven_off: 0,
            asked: 0,
            looks: 0,
            food: Vec::new(),
            company: 0,
        }
    }

    fn watch(&self) -> WildlifeWatch {
        let beasts = || self.groups.iter().flat_map(|unit| &unit.beasts);
        let about = |is_so: &dyn Fn(&GroupUnit) -> bool| -> usize {
            let units = self.groups.iter().filter(|unit| is_so(unit));
            units.map(|unit| unit.beasts.len()).sum()
        };
        WildlifeWatch {
            animals: self
                .groups
                .iter()
                .flat_map(|unit| {
                    unit.beasts
                        .iter()
                        .zip(&unit.group.animals)
                        .map(|(beast, animal)| {
                            let down = beast.down.is_some();
                            (unit.group.species, beast.place, animal.is_fleeing(), down)
                        })
                })
                .collect(),
            solid: beasts().filter(|beast| beast.body.is_some()).count(),
            struck: self.struck,
            leaps: self.leaps,
            plunges: self.plunges,
            chases: self.chases,
            driven_off: self.driven_off,
            standing: self.groups.iter().map(|unit| unit.group.settled()).sum(),
            feeding: about(&|unit| matches!(unit.group.errand(), Errand::Feeds(_))),
            leaving: about(&|unit| unit.group.is_going()),
            company: self.company,
        }
    }

    /// How many animals lie limp or are getting up from it.
    pub(super) fn limp_count(&self) -> usize {
        self.groups
            .iter()
            .flat_map(|unit| &unit.beasts)
            .filter(|beast| beast.down.as_ref().is_some_and(Downed::is_limp))
            .count()
    }

    /// How far along the way from `from` to `to` in `frame` something small
    /// first meets an animal, as a share of the way.
    pub(super) fn shot_meets(&self, frame: &LocalFrame, (from, to): (DVec3, DVec3)) -> Option<f64> {
        self.groups
            .iter()
            .filter(|unit| !unit.group.species.swims())
            .flat_map(|unit| {
                let (_, height_m, length_m) = unit.group.species.size_m();
                unit.beasts
                    .iter()
                    .filter(|beast| beast.down.is_none())
                    .map(move |beast| (beast.place, height_m, length_m * SHOT_WIDTH_SHARE))
            })
            .filter_map(|(place, height_m, radius_m)| {
                let feet = frame.to_local(place.to_ecef());
                hits_person(from, to, feet, height_m, radius_m)
            })
            .map(|(share, _)| share)
            .min_by(f64::total_cmp)
    }

    /// Whether a body is an animal's.
    pub(super) fn is_an_animal(&self, body: BodyId) -> bool {
        self.groups
            .iter()
            .flat_map(|unit| &unit.beasts)
            .any(|beast| beast.body == Some(body))
    }

    /// Has the animals within `within_m` metres of a place in the world flee
    /// from it. Returns how many do that were not fleeing.
    pub(super) fn startle(&mut self, at: DVec3, within_m: f64) -> u32 {
        let mut fled = 0;
        for unit in &mut self.groups {
            if unit.group.species.swims() {
                continue;
            }
            for (animal, beast) in unit.group.animals.iter_mut().zip(&unit.beasts) {
                let away = beast.place.to_ecef() - at;
                if beast.down.is_none() && away.length() <= within_m {
                    fled += u32::from(!animal.is_fleeing());
                    animal.flee(unit.frame.direction_to_local(away));
                }
            }
        }
        fled
    }

    /// How far the nearest animal of a species that is on its feet is from a place in the
    /// world, in metres.
    pub(super) fn nearest_m(&self, species: Species, at: DVec3) -> f64 {
        self.groups
            .iter()
            .filter(|unit| unit.group.species == species)
            .flat_map(|unit| &unit.beasts)
            .filter(|beast| beast.down.is_none())
            .map(|beast| beast.place.to_ecef().distance(at))
            .fold(f64::MAX, f64::min)
    }

    /// Which cat of the town is nearest to a place, within so many metres of it.
    fn nearest_cat(&self, place: Geodetic, within_m: f64) -> Option<(usize, usize)> {
        let at = place.to_ecef();
        let groups = self.groups.iter().enumerate();
        groups
            .filter(|(_, unit)| unit.group.species == Species::Cat)
            .flat_map(|(group, unit)| {
                let beasts = unit.beasts.iter().enumerate();
                beasts.map(move |(index, beast)| ((group, index), beast))
            })
            .filter(|(_, beast)| beast.down.is_none())
            .map(|(which, beast)| (which, beast.place.to_ecef().distance(at)))
            .filter(|(_, away_m)| *away_m <= within_m)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(which, _)| which)
    }

    /// Where the nearest cat of the town within so many metres of a place is.
    pub(super) fn cat_near(&self, place: Geodetic, within_m: f64) -> Option<Geodetic> {
        let (group, index) = self.nearest_cat(place, within_m)?;
        Some(self.groups.get(group)?.beasts.get(index)?.place)
    }

    /// Takes that cat out of the wild. Returns where it was, the way it faced in radians and
    /// its colour. No other comes in its place while anyone is near.
    pub(super) fn take_cat(
        &mut self,
        place: Geodetic,
        within_m: f64,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<(Geodetic, f64, [f32; 4])> {
        let (group, index) = self.nearest_cat(place, within_m)?;
        let unit = self.groups.get_mut(group)?;
        let animal = unit.group.animals.remove(index);
        let beast = unit.beasts.remove(index);
        if let Some(body) = beast.body {
            let _ = physics.remove_body(body);
        }
        world.despawn(beast.entity);
        Some((beast.place, animal.heading_rad(), beast.color))
    }

    /// Where every animal is, with its species.
    pub(super) fn animals(&self) -> Vec<(Species, Geodetic)> {
        self.groups
            .iter()
            .flat_map(|unit| {
                unit.beasts
                    .iter()
                    .map(|beast| (unit.group.species, beast.place))
            })
            .collect()
    }

    /// How many animals of each species are out, as words for the log.
    fn words(&self) -> String {
        let mut counts: BTreeMap<Species, usize> = BTreeMap::new();
        for unit in &self.groups {
            *counts.entry(unit.group.species).or_default() += unit.group.animals.len();
        }
        if counts.is_empty() {
            return "no animals are about".to_owned();
        }
        counts
            .iter()
            .map(|(species, count)| {
                // One deer and two deer.
                let same = matches!(species, Species::Deer | Species::Quail);
                let s = if *count == 1 || same { "" } else { "s" };
                format!("{count} {}{s}", species.name())
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The cell a place is in.
pub(super) fn cell_of(place: Geodetic) -> (i64, i64) {
    let latitude = place.latitude_rad.to_degrees();
    let longitude = place.longitude_rad.to_degrees();
    (
        (latitude * CELLS_PER_DEGREE).floor() as i64,
        (longitude * CELLS_PER_DEGREE * place.latitude_rad.cos().max(0.01)).floor() as i64,
    )
}

/// A cell's own generator.
pub(super) fn cell_rng((row, column, place): Haunt) -> SeededRng {
    let salt = WILDLIFE_SALT ^ UNDERFOOT_SALT.wrapping_mul(u64::from(place));
    SeededRng::new(salt ^ (row as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)).fork(column as u64)
}

/// The spot in a cell where its group gathers, at height 0.
pub(super) fn spot_of(cell: Haunt, rng: &mut SeededRng) -> Geodetic {
    let latitude = (cell.0 as f64 + rng.range(0.15, 0.85)) / CELLS_PER_DEGREE;
    let across = (cell.1 as f64 + rng.range(0.15, 0.85)) / CELLS_PER_DEGREE;
    let longitude = across / latitude.to_radians().cos().max(0.01);
    Geodetic::from_degrees(latitude, longitude, 0.0)
}

/// What a spot is, the height of the ground or the sea there and how deep the
/// sea is, once the ground around it has arrived.
fn habitat_at(ground: &GroundTiles, spot: Geodetic, sea_m: f64) -> Option<(Habitat, f64, f64)> {
    let height = ground.height_m(spot.latitude_rad, spot.longitude_rad)?;
    let is_sea = |height: f64| height < sea_m - SEA_DEPTH_M;
    if is_sea(height) {
        return Some((Habitat::Sea, sea_m, sea_m - height));
    }
    let frame = LocalFrame::at(spot);
    let near_sea = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
        .into_iter()
        .any(|(east, north): (f64, f64)| {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(
                east * SHORE_REACH_M,
                0.0,
                -north * SHORE_REACH_M,
            )));
            ground
                .height_m(at.latitude_rad, at.longitude_rad)
                .is_some_and(is_sea)
        });
    if near_sea {
        return Some((Habitat::Shore, height, 0.0));
    }
    let in_town = ground.built_tiles().any(|tile| {
        let bounds = tile.id.bounds();
        tile.buildings.len() >= TOWN_BUILDINGS
            && (bounds.south_rad..bounds.south_rad + bounds.height_rad())
                .contains(&spot.latitude_rad)
            && (bounds.west_rad..bounds.west_rad + bounds.width_rad()).contains(&spot.longitude_rad)
    });
    Some((
        if in_town {
            Habitat::Town
        } else {
            Habitat::Hills
        },
        height,
        0.0,
    ))
}

/// Whether something stands over a spot whose ground is at `ground_m`.
fn is_roofed(physics: &dyn PhysicsPort, spot: Geodetic, ground_m: f64) -> bool {
    let over = Geodetic {
        height_m: ground_m + LOOK_FROM_M,
        ..spot
    };
    let down = (LocalFrame::at(spot).up * -1.0).as_vec3();
    physics
        .raycast(over.to_ecef(), down, LOOK_FROM_M - ROOF_FROM_M, None)
        .is_some()
}

impl PlayServer {
    /// Where every animal is, with its species' name.
    pub fn wildlife(&self) -> Vec<(&'static str, Geodetic)> {
        self.wildlife
            .animals()
            .into_iter()
            .map(|(species, place)| (species.name(), place))
            .collect()
    }

    /// Where every animal is, for the digest of the world.
    pub(super) fn wildlife_places(&self) -> Vec<Geodetic> {
        self.wildlife
            .animals()
            .into_iter()
            .map(|(_, place)| place)
            .chain(self.haulouts.places())
            .collect()
    }

    /// Puts out the groups whose spots are near the players and whose
    /// hour and weather it is, and takes away the rest.
    fn look_for_wildlife(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let sea_m = self.config.ocean.level_m();
        let skies = self.skies();
        let density = self.wildlife.rules.density.max(0.0);
        let most = self.wildlife.rules.most_animals.max(0.0) as usize;
        let players: Vec<Geodetic> = self
            .players
            .values()
            .filter(|player| player.world_known)
            .map(|player| player.place)
            .collect();
        let nearest = |at: DVec3| {
            players
                .iter()
                .map(|player| player.to_ecef().distance(at))
                .fold(f64::MAX, f64::min)
        };
        let days = self.world_time(seconds).unix_seconds / SECONDS_PER_DAY;
        let day_of_year = days.rem_euclid(YEAR_DAYS);
        let plenty: BTreeMap<Species, f64> = Species::ALL
            .iter()
            .copied()
            .map(|species| {
                let there_are = self.plenty_of(species) * species.in_season(day_of_year);
                (species, there_are)
            })
            .collect();
        let out = |species: Species, share: f64, at: DVec3| {
            let weather = skies.at(at);
            let there_are = density * plenty.get(&species).copied().unwrap_or(1.0);
            share < species.presence(hour, weather.rain_mm_h, weather.wind_speed_m_s()) * there_are
        };

        let shoals = self.shoals(&players, seconds);
        let called = self.called_to_shoals(&shoals, &players);

        // Take away the groups that are far off, and send off those whose time is over.
        let world = &mut *context.world;
        let physics = context.ports.physics.as_mut();
        self.wildlife.groups.retain_mut(|unit| {
            let mut rng = cell_rng(unit.cell);
            let _spot = spot_of(unit.cell, &mut rng);
            let share = rng.next_f64();
            let is_near = nearest(unit.frame.origin) <= VANISH_BEYOND_M;
            let has_time = if unit.is_for_a_shoal() {
                let mut cells = shoals.iter().map(|(shoal, _)| shoal);
                let is_there = cells.any(|shoal| {
                    (shoal.seed & 0xffff_ffff) as i64 == unit.cell.0 && shoal.left_s > SHOAL_ENDS_S
                });
                is_there && out(unit.group.species, CALLED_SHARE, unit.frame.origin)
            } else {
                out(unit.group.species, share, unit.frame.origin)
            };
            let is_over = unit.group.is_going() || !has_time;
            let stays = is_near && !(is_over && unit.goes_off(&players, seconds));
            if !stays {
                unit.vanish(physics, world);
            }
            stays
        });

        let mut cells: Vec<Haunt> = Vec::new();
        for player in &players {
            let (row, column) = cell_of(*player);
            for d_row in -CELLS_AROUND..=CELLS_AROUND {
                for d_column in -CELLS_AROUND..=CELLS_AROUND {
                    for place in 0..=PATCHES {
                        let cell = (row + d_row, column + d_column, place);
                        if !cells.contains(&cell) {
                            cells.push(cell);
                        }
                    }
                }
            }
        }
        // The larger animals have the first of the room there is.
        cells.sort_unstable_by_key(|(row, column, place)| (*place, *row, *column));
        for cell in cells {
            if self.wildlife.groups.iter().any(|unit| unit.cell == cell) {
                continue;
            }
            let mut rng = cell_rng(cell);
            let spot = spot_of(cell, &mut rng);
            let share = rng.next_f64();
            if nearest(spot.to_ecef()) > APPEAR_WITHIN_M {
                continue;
            }
            let Some((habitat, surface_m, depth_m)) = habitat_at(&self.ground, spot, sea_m) else {
                continue;
            };
            let underfoot = cell.2 > 0;
            let living: Vec<Species> = Species::living_in(habitat)
                .filter(|species| species.is_underfoot() == underfoot)
                .filter(|species| species.needs_depth_m() <= depth_m)
                .filter(|species| species.in_season(day_of_year) > 0.0)
                .flat_map(|species| std::iter::repeat_n(species, species.commonness()))
                .collect();
            let Some(&species) = living.get(rng.index(living.len().max(1))) else {
                continue;
            };
            // A draw of its own, so that all else stays where it was.
            let drawn = cell_rng(cell).fork(1).next_f64();
            let species = species
                .gives_way_to(drawn, &self.wildlife.rules)
                .unwrap_or(species);
            // What is about by night leaves its place to others by day.
            let about = [Some(species), species.by_day()].into_iter().flatten();
            let Some(species) = about
                .into_iter()
                .find(|species| out(*species, share, spot.to_ecef()))
            else {
                continue;
            };
            if species.walks() && habitat == Habitat::Town && is_roofed(physics, spot, surface_m) {
                continue;
            }
            let group = Group::new(species, rng.next_u64());
            let count = |only_small: bool| -> usize {
                let groups = self.wildlife.groups.iter().map(|unit| &unit.group);
                groups
                    .filter(|group| !only_small || group.species.is_underfoot())
                    .map(|group| group.animals.len())
                    .sum()
            };
            let most_small = (most as f64 * UNDERFOOT_SHARE) as usize;
            if count(false) + group.animals.len() > most
                || (underfoot && count(true) + group.animals.len() > most_small)
            {
                continue;
            }
            let home = Geodetic::new(spot.latitude_rad, spot.longitude_rad, surface_m);
            if species == Species::Skunk {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a skunk is about {:.0} m from a player, at {:.6}, {:.6}",
                        nearest(home.to_ecef()),
                        home.latitude_deg(),
                        home.longitude_deg()
                    ),
                );
            }
            let mut unit = put_out(
                cell,
                group,
                home,
                species.young(day_of_year),
                physics,
                world,
            );
            if self.wildlife.looks > LOOKS_AT_FIRST {
                unit.comes_from_afar(&players);
            }
            unit.shows(world);
            self.wildlife.groups.push(unit);
        }

        // Birds from farther off come to a shoal.
        for (species, cell, place) in called {
            // At night they sleep, whatever there is to eat.
            if !out(species, CALLED_SHARE, place.to_ecef()) {
                continue;
            }
            let group = Group::new(species, cell_rng(cell).next_u64());
            let there_are: usize = (self.wildlife.groups.iter())
                .map(|unit| unit.group.animals.len())
                .sum();
            if there_are + group.animals.len() > most {
                continue;
            }
            let home = Geodetic {
                height_m: sea_m,
                ..place
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "{}s come to a shoal of fish {:.0} m from a player",
                    species.name(),
                    nearest(home.to_ecef())
                ),
            );
            let mut unit = put_out(cell, group, home, None, physics, world);
            unit.comes_from_afar(&players);
            unit.shows(world);
            self.wildlife.groups.push(unit);
        }
        self.wildlife.looks = self.wildlife.looks.saturating_add(1);
        self.send_on_errands(seconds, &shoals, context.ports.physics.as_ref());

        let words = self.wildlife.words();
        if words != self.wildlife.told {
            self.wildlife.told.clone_from(&words);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("wildlife around the players: {words}"),
            );
        }
    }

    /// Keeps the animals in step with the players, the hour and the
    /// weather, and moves them for `dt` seconds.
    pub(super) fn step_wildlife(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.wildlife.since_looked += 1;
        if self.wildlife.since_looked >= LOOK_EVERY_TICKS {
            self.wildlife.since_looked = 0;
            self.look_for_wildlife(context);
        }
        let now = context.clock.simulated_seconds();
        let sea_m = self.config.ocean.level_m();
        let skies = self.skies();
        let rules = self.wildlife.rules;
        let conflict = self.town.conflict;
        let vehicles = self.oncoming(context.ports.physics.as_ref());
        let players = self.somebodies();
        let bows = self.bows();
        let mut room = self.may_go_limp();
        let solid = context.ports.physics.capabilities().shape_casts;
        let mut hit: Vec<(PeerId, Species)> = Vec::new();
        // Those that hunt and those they hunt, as they are now.
        let is_afoot = |species: Species| {
            let others = Species::ALL.iter().copied();
            others
                .clone()
                .any(|other| species.hunts(other) || other.hunts(species))
        };
        let afoot: Vec<(Species, DVec3)> = self
            .wildlife
            .groups
            .iter()
            .filter(|unit| is_afoot(unit.group.species))
            .flat_map(|unit| {
                let species = unit.group.species;
                let beasts = unit.beasts.iter().filter(|beast| beast.down.is_none());
                beasts.map(move |beast| (species, beast.place.to_ecef()))
            })
            .collect();
        let watchers: Vec<DVec3> = players.iter().map(|who| who.at).collect();
        let seconds = context.clock.simulated_seconds();
        for told in self.wildlife.hold_ground(dt, &watchers, seconds) {
            let words = match told {
                Told::Calls(species, at) => {
                    if let Some(kind) = rivals::voice_of(species) {
                        self.noise.make(kind, at, 0.0);
                    }
                    continue;
                }
                Told::Strays(species, away_m) => format!(
                    "a {} strays to the ground of a neighbour {away_m:.0} m off",
                    species.name()
                ),
                Told::SetsOff(species, rival, place) => format!(
                    "a {} drives a {} off its ground at {:.6}, {:.6}",
                    species.name(),
                    rival.name(),
                    place.latitude_deg(),
                    place.longitude_deg()
                ),
            };
            context.ports.telemetry.log(Severity::Info, "play", &words);
        }
        for unit in &mut self.wildlife.groups {
            let species = unit.group.species;
            let (low, high) = species.height_band_m();
            let wind = wind_of(skies.at(unit.frame.origin), ((low + high) * 0.5).max(1.0));
            let grown_plan = plan_of(species, 1.0);

            if let Some(words) = unit.keeps_company(&bows, &players, now) {
                self.wildlife.company += 1;
                context.ports.telemetry.log(Severity::Info, "play", words);
            }

            // What frightens them.
            let begs = unit.begs();
            let stood = unit.group.settled();
            for (animal, beast) in unit.group.animals.iter_mut().zip(&unit.beasts) {
                let here = beast.place.to_ecef();
                let from_vehicle = vehicles
                    .iter()
                    .filter(|vehicle| vehicle.speed_m_s() >= FAST_M_S && !species.rides_bows())
                    .map(|vehicle| (vehicle.middle, rules.shuns_vehicles_m));
                let from_people = players
                    .iter()
                    .filter(|who| who.on_foot)
                    // A cat lets whoever has something good for it come near.
                    .filter(|who| !(who.treats && species == Species::Cat))
                    .map(|who| {
                        if animal.is_settled() {
                            (who.at, minds_m(who, begs))
                        } else {
                            (who.at, species.shy_m() * who.shy)
                        }
                    });
                let nearest = from_vehicle
                    .chain(from_people)
                    .filter(|(at, within_m)| at.distance(here) < *within_m)
                    .min_by(|a, b| a.0.distance(here).total_cmp(&b.0.distance(here)));
                if let Some((at, _)) = nearest {
                    animal.flee(unit.frame.direction_to_local(here - at));
                }
            }

            let is_up = unit.group.animals.iter().any(|it| it.is_fleeing());
            if stood > 0 && is_up {
                unit.stays_up(now);
            }

            // What runs after them, and what they run after.
            for (animal, beast) in unit.group.animals.iter_mut().zip(&unit.beasts) {
                if beast.down.is_some() {
                    continue;
                }
                let here = beast.place.to_ecef();
                let nearest = |is_wanted: &dyn Fn(Species) -> bool, within_m: f64| {
                    afoot
                        .iter()
                        .filter(|(other, at)| is_wanted(*other) && at.distance(here) < within_m)
                        .min_by(|a, b| a.1.distance(here).total_cmp(&b.1.distance(here)))
                        .map(|(_, at)| *at)
                };
                if let Some(at) = nearest(&|other| other.hunts(species), FLEES_HUNTER_M) {
                    animal.flee(unit.frame.direction_to_local(here - at));
                }
                if let Some(at) = nearest(&|other| species.hunts(other), HUNTS_WITHIN_M)
                    && animal.hunt(unit.frame.to_local(at))
                {
                    self.wildlife.chases += 1;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a {} runs after something at {:.6}, {:.6}",
                            species.name(),
                            beast.place.latitude_deg(),
                            beast.place.longitude_deg()
                        ),
                    );
                }
            }
            // They go by and by to where there is something to run after.
            if unit.group.is_hungry() {
                let middle = unit.frame.to_world(unit.group.centre());
                let prey = afoot
                    .iter()
                    .filter(|(other, _)| species.hunts(*other))
                    .map(|(_, at)| *at)
                    .filter(|at| at.distance(middle) < SMELLS_WITHIN_M)
                    .min_by(|a, b| a.distance(middle).total_cmp(&b.distance(middle)));
                if let Some(at) = prey {
                    let at = unit.frame.to_local(at);
                    unit.group.make_for(at);
                }
            }
            if species == Species::Pelican || matches!(unit.group.errand(), Errand::Feeds(_)) {
                for (index, beast) in unit.beasts.iter().enumerate() {
                    let place = beast.place;
                    let ground = self
                        .ground
                        .height_m(place.latitude_rad, place.longitude_rad);
                    let is_deep = ground.is_some_and(|ground| ground < sea_m - PLUNGE_DEPTH_M);
                    if is_deep && unit.group.sees_a_fish(index, dt) {
                        self.wildlife.plunges += 1;
                        context.ports.telemetry.log(
                            Severity::Info,
                            "play",
                            &format!(
                                "a {} plunges for a fish at {:.6}, {:.6}",
                                species.name(),
                                place.latitude_deg(),
                                place.longitude_deg()
                            ),
                        );
                    }
                }
            }

            let before = unit.group.animals.clone();
            unit.group.step(dt, wind);
            let errand = unit.group.errand();
            let keeps_place = matches!(errand, Errand::Along(..) | Errand::Rests(_));
            for ((animal, was), beast) in unit.group.animals.iter().zip(&before).zip(&unit.beasts) {
                let at = beast.place.to_ecef();
                if animal.is_leaping() && !was.is_leaping() && species == Species::GrayWhale {
                    let away_m = players
                        .iter()
                        .map(|who| who.at.distance(at))
                        .fold(f64::MAX, f64::min);
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a gray whale leaps out of the water {away_m:.0} m from a player, \
                             at {:.6}, {:.6}",
                            beast.place.latitude_rad.to_degrees(),
                            beast.place.longitude_rad.to_degrees()
                        ),
                    );
                } else if was.is_leaping() && !animal.is_leaping() {
                    self.wildlife.leaps += 1;
                    self.noise.make(NoiseKind::Splash, at, 0.0);
                } else if was.is_plunging() && !animal.is_plunging() {
                    self.noise.make(NoiseKind::Splash, at, 0.0);
                }
            }
            for ((animal, was), beast) in unit
                .group
                .animals
                .iter_mut()
                .zip(before)
                .zip(&mut unit.beasts)
            {
                let physics = context.ports.physics.as_mut();
                let size = size_of(species) * beast.grown;
                if let Some(down) = &mut beast.down {
                    // The rest go on without it.
                    *animal = was;
                    let mut hurt = Hurt {
                        rules: self.ragdoll_rules,
                        room,
                        sea_m,
                        gravity_m_s2: self.gear.nature.gravity_m_s2,
                        ground: &self.ground,
                        physics,
                        world: context.world,
                    };
                    let young = (beast.grown < 1.0).then(|| plan_of(species, beast.grown));
                    let up = down.step(
                        dt,
                        young.as_ref().unwrap_or(&grown_plan),
                        beast.entity,
                        beast.color,
                        &conflict,
                        &mut hurt,
                    );
                    beast.place = down.place();
                    if up {
                        let at = unit.frame.to_local(beast.place.to_ecef());
                        animal.position = DVec3::new(at.x, 0.0, at.z);
                        let away = animal.velocity;
                        animal.flee(away);
                        beast.down = None;
                    }
                    continue;
                }

                let from = beast.place;
                let mut place = place_in(&unit.frame, animal.position);
                // Over whatever is under the animal now: a flock that
                // crosses a hill climbs it, and one over the sea keeps to
                // the sea's level.
                let ground = self
                    .ground
                    .height_m(place.latitude_rad, place.longitude_rad);
                let surface = ground.map_or(unit.surface_m, |ground| ground.max(sea_m));
                place.height_m = if species.swims() {
                    sea_m + animal.position.y
                } else {
                    surface + animal.position.y
                };
                let near = players
                    .iter()
                    .any(|who| who.at.distance(place.to_ecef()) < SOLID_WITHIN_M);
                // Birds on the ground and those beside a bow keep to where they mean to be.
                let solid = solid && !animal.is_settled() && !keeps_place;

                // What is solid is gone round, and nobody walks into the sea.
                let middle = unit.frame.up * middle_m(species);
                let moved = place.to_ecef() - from.to_ecef();
                let step_m = moved.length();
                let way = moved.normalize_or(DVec3::ZERO);
                let mut stopped = false;
                if solid && near && step_m > 1e-6 {
                    let ahead_m = if species.walks() {
                        WALKER_LOOKS_M
                    } else {
                        animal.velocity.length() * LOOKS_AHEAD_S
                    };
                    let wall = in_its_way(
                        physics,
                        from.to_ecef() + middle,
                        way.as_vec3(),
                        step_m + ahead_m,
                        size,
                        beast.body,
                    );
                    if let Some(wall) = wall {
                        let normal = unit.frame.direction_to_local(wall.normal.as_dvec3());
                        let is_slope = species.walks() && normal.y > SLOPE_UP;
                        if !is_slope {
                            animal.turn_along(normal, species.flies());
                            stopped = wall.distance_m < step_m + f64::from(size.z) * 0.5;
                        }
                    }
                }
                if species.walks() && ground.is_some_and(|ground| ground < sea_m) {
                    animal.turn_along(unit.frame.direction_to_local(way * -1.0), false);
                    stopped = true;
                }
                let shoals_m = sea_m - species.needs_depth_m();
                if species.swims() && ground.is_some_and(|ground| ground > shoals_m) {
                    // Back to the deeper water it came from.
                    let back = DVec3::new(-animal.position.x, 0.0, -animal.position.z);
                    animal.turn_along(back.normalize_or(DVec3::X), false);
                    stopped = true;
                }
                if stopped {
                    animal.position = was.position;
                    place = from;
                }
                beast.place = place;

                // Whatever has hit it.
                let struck = vehicles
                    .iter()
                    .filter(|_| rules.harm >= 0.5 && !species.swims())
                    .find(|vehicle| vehicle.strikes(place.to_ecef(), dt * 2.0));
                if let Some(vehicle) = struck
                    && let Some(down) = Downed::by(vehicle, place, animal.heading_rad(), &conflict)
                {
                    beast.down = Some(down);
                    // One more tumbles; whether there is room for another is
                    // asked again next tick.
                    if let Some(body) = beast.body.take() {
                        let _ = physics.remove_body(body);
                    }
                    self.wildlife.struck += 1;
                    hit.extend(vehicle.by.map(|peer| (peer, species)));
                    continue;
                }

                let pitch_rad = if animal.is_settled() {
                    STANDS_PITCH_RAD
                } else {
                    animal.pitch_rad()
                };
                let transform = beast_transform(place, animal.heading_rad(), pitch_rad);
                // The back of what swims is no floor for whoever goes over the side above it.
                let gives_way = species.swims() && {
                    let room_m = f64::from(size.z) * 0.5 + SWIMMERS_GIVE_WAY_M;
                    (players.iter()).any(|who| who.at.distance(place.to_ecef()) < room_m)
                };
                if solid && near && !gives_way && !species.flies() {
                    match beast.body {
                        Some(body) => {
                            let _ = physics.set_body_transform(body, transform);
                        }
                        None => beast.body = beast_body(physics, transform, size),
                    }
                } else if let Some(body) = beast.body.take() {
                    let _ = physics.remove_body(body);
                }
                if let Some(shown) = context.world.get_mut::<Transform>(beast.entity) {
                    *shown = transform;
                }
            }
            room &= !unit.beasts.iter().any(|beast| beast.down.is_some());
        }
        for (peer, species) in hit {
            let name = species.name();
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player hit a {name}, which will get up"),
            );
            if let Some(player) = self.players.get_mut(&peer) {
                let said = format!("You hit a {name}. It is stunned, and will get up.");
                player.said = Some((said, now + TOLD_FOR_S));
            }
        }
        let watch = self.wildlife.watch();
        context.world.insert_resource(watch);
    }
}

/// The place over a spot in a group's axes, at height 0.
fn place_in(frame: &LocalFrame, position: DVec3) -> Geodetic {
    Geodetic::from_ecef(frame.to_world(DVec3::new(position.x, 0.0, position.z)))
}
