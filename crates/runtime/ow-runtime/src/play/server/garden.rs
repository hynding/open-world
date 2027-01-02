//! What players plant and tend: beds of vegetables and flowers, and trees of their own.
//!
//! Whoever has seeds in the hand digs a bed in the earth in front of them and sows it, and
//! whoever has a young tree plants it. A bed grows while its soil is moist, from the rain or a
//! watering can; left dry for long it dies. What is ripe its owner picks. A spade takes away
//! what one has planted. Both last with the world.

use super::growing::{apart_m, on_map};
use super::offered::Sight;
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_built::{BuiltTile, GeoPoint, PlantedBy, TreeSpecies, Young};
use ow_destruction::Material;
use ow_ecology::{Bed, GrowthRules, crop_facts};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::{Crop, Effect, YoungTree};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, Dents, KeptBed, KeptGarden, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// How wide and how deep a bed is before whoever dug it, and how high its soil is heaped, in
/// metres.
const BED_M: Vec3 = Vec3::new(1.9, 0.13, 1.1);
/// How far before somebody the middle of a bed they dig is, and a tree they plant, in metres.
const BED_AHEAD_M: f64 = 1.25;
const TREE_AHEAD_M: f64 = 1.1;
/// How far from that place a bed or a tree may be and still be the one that is meant, in
/// metres.
const MEANT_WITHIN_M: f64 = 1.35;
/// How far from the middle of a bed somebody can pick from it, in metres.
const PICKED_WITHIN_M: f64 = 2.0;
/// How far apart beds are at least, and how far a bed and a tree are, and two trees, in metres.
const BEDS_APART_M: f64 = 2.0;
const BED_TO_TREE_M: f64 = 1.1;
const TREES_APART_M: f64 = 1.8;
/// The room a bed and a tree need on open ground to each side, in metres.
const BED_ROOM_M: f64 = 0.8;
const TREE_ROOM_M: f64 = 1.0;
/// How much soil they need over the rock, in metres.
const BED_SOIL_M: f64 = 0.2;
const TREE_SOIL_M: f64 = 0.45;
/// How old a tree is that is planted from a pot, and from an acorn, in years.
const POT_YEARS: f32 = 0.9;
const ACORN_YEARS: f32 = 0.05;
/// How much further on a young tree is for being watered on a day, in years.
const WATERED_YEARS: f32 = 0.08;
/// Up to which share of its height a tree can be dug up and potted again.
const POTTED_BELOW: f64 = 0.4;
/// How near a player beds are shown, and from how far they are not any more, in metres.
const SHOWN_WITHIN_M: f64 = 140.0;
const HIDDEN_BEYOND_M: f64 = 170.0;
/// How often the beds are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// In how many steps what grows in a bed gets larger.
const STEPS: f32 = 12.0;
/// From which share of ripe on it takes its colour.
const TURNS_FROM: f32 = 0.7;
/// From which step of moisture on the soil is called moist.
const MOIST_FROM: f32 = 0.15;
/// How long one works at it before the next, and how long word of it is shown, in seconds.
const EVERY_S: f64 = 0.7;
const TOLD_FOR_S: f64 = 3.0;
/// How hard the earth is hit, in joules, to be heard.
const DIG_J: f64 = 20.0;
/// Dry and wet earth, green, and what has died, as linear red, green, blue and alpha.
const DRY: [f32; 4] = [0.17, 0.11, 0.065, 1.0];
const WET: [f32; 4] = [0.075, 0.046, 0.028, 1.0];
const GREEN: [f32; 4] = [0.1, 0.3, 0.06, 1.0];
const DEAD: [f32; 4] = [0.3, 0.2, 0.09, 1.0];
const SECONDS_A_DAY: f64 = 86_400.0;
/// A step of the clock longer than this goes by the rain of the whole day, in days.
const LONG_DAYS: f64 = 0.05;
/// Mixed into what a tree that is planted comes to.
const TREE_SALT: u64 = 0x6f72_6368_6172;

/// What players grow, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GardenWatch {
    /// How many times beds were sown, how many trees were planted, how often something was
    /// watered and how often picked.
    pub sown: u32,
    /// See `sown`.
    pub planted: u32,
    /// See `sown`.
    pub watered: u32,
    /// See `sown`.
    pub picked: u32,
    /// The beds there are: where each is, and how far what grows in it is, from 0 to 1, if
    /// anything does.
    pub beds: Vec<(Geodetic, Option<f32>)>,
}

/// How a bed looks: what grows in it, in which step, whether it is moist and whether it died.
type Look = (Option<(Crop, u8)>, bool, bool);

struct BedUnit {
    at: Geodetic,
    heading_rad: f64,
    owner: u64,
    bed: Option<Bed>,
    shown: Option<(Look, Vec<Entity>)>,
}

/// The gardens of a world.
pub(super) struct Gardens {
    beds: Vec<BedUnit>,
    /// The moment of the world's clock up to which the beds have been followed, in seconds.
    until_s: Option<f64>,
    /// The day on which each tree of a player was last watered.
    watered: BTreeMap<(TileId, u32), i64>,
    /// Whose what each player plants is.
    who: BTreeMap<PeerId, u64>,
    watch: GardenWatch,
}

impl Gardens {
    pub(super) fn new(kept: &KeptGarden) -> Self {
        let beds = kept.beds.iter().map(|kept| BedUnit {
            at: Geodetic::new(kept.latitude_rad, kept.longitude_rad, kept.height_m),
            heading_rad: kept.heading_rad,
            owner: kept.owner,
            bed: kept.bed,
            shown: None,
        });
        Self {
            beds: beds.collect(),
            until_s: None,
            watered: BTreeMap::new(),
            who: BTreeMap::new(),
            watch: GardenWatch::default(),
        }
    }

    /// The bed nearest to a place within so many metres that is as asked.
    fn nearest(&self, at: DVec3, within_m: f64, is_it: impl Fn(&BedUnit) -> bool) -> Option<usize> {
        let beds = (self.beds.iter().enumerate()).filter(|(_, unit)| is_it(unit));
        beds.map(|(index, unit)| (unit.at.to_ecef().distance(at), index))
            .filter(|(away_m, _)| *away_m <= within_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, index)| index)
    }
}

/// The model of a crop.
fn prop_of(crop: Crop) -> Prop {
    match crop {
        Crop::Tomatoes => Prop::TomatoPlants,
        Crop::Lettuce => Prop::LettuceRows,
        Crop::Beans => Prop::BeanPoles,
        Crop::Corn => Prop::CornRows,
        Crop::Pumpkins => Prop::PumpkinPatch,
        Crop::Sunflowers => Prop::Sunflowers,
    }
}

/// The colour of what is picked from a crop, which is green until it is nearly ripe.
fn color_of(crop: Crop, share: f32) -> [f32; 4] {
    let ripe = match crop {
        Crop::Tomatoes => [0.7, 0.05, 0.03],
        Crop::Lettuce => [0.2, 0.45, 0.08],
        Crop::Beans => [0.08, 0.3, 0.05],
        Crop::Corn => [0.85, 0.55, 0.08],
        Crop::Pumpkins => [0.85, 0.25, 0.02],
        Crop::Sunflowers => [0.9, 0.5, 0.02],
    };
    let turned = ((share - TURNS_FROM) / (1.0 - TURNS_FROM)).clamp(0.0, 1.0);
    std::array::from_fn(|at| {
        let green = GREEN.get(at).copied().unwrap_or(1.0);
        let ripe = ripe.get(at).copied().unwrap_or(1.0);
        green + (ripe - green) * turned
    })
}

/// What a young tree grows up to be.
fn species_of(tree: YoungTree) -> TreeSpecies {
    match tree {
        YoungTree::Orange => TreeSpecies::Citrus,
        YoungTree::Lemon => TreeSpecies::Lemon,
        YoungTree::Avocado => TreeSpecies::Avocado,
        YoungTree::Fig => TreeSpecies::Fig,
        YoungTree::Peach => TreeSpecies::Peach,
        YoungTree::Pomegranate => TreeSpecies::Pomegranate,
        YoungTree::Olive => TreeSpecies::Olive,
        YoungTree::Oak => TreeSpecies::LiveOak,
    }
}

/// How what grows in a bed is, in words.
fn stage_of(bed: &Bed, rules: &GrowthRules) -> &'static str {
    match bed.grown {
        _ if bed.is_dead(rules) => "withered",
        grown if grown >= 1.0 => "ripe",
        grown if grown >= 0.75 => "nearly ripe",
        grown if grown >= 0.35 => "half grown",
        grown if grown >= 0.08 => "coming up",
        _ => "just sown",
    }
}

/// Those of a player's own trees that are meant by a place: its tile, its number among those
/// that the map does not have, counted on from the map's, and the tree.
type OwnTree = (TileId, u32, Young);

impl PlayServer {
    fn tell_gardener(&mut self, peer: PeerId, what: &str, seconds: f64) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((what.to_owned(), seconds + TOLD_FOR_S));
        }
    }

    /// Whose what a player plants is.
    fn gardens_as(&self, peer: PeerId, context: &ServerContext<'_>) -> u64 {
        // Whoever has no number of their own shares with the others who have none.
        self.kept_under(peer, context).unwrap_or(u64::MAX)
    }

    /// The strike control of somebody with something to sow, to plant or to water with in the
    /// hand, or with a spade before what they have planted, who looks along `heading_rad`.
    /// Returns whether it was used for that.
    pub(super) fn garden(
        &mut self,
        peer: PeerId,
        heading_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let seconds = context.clock.simulated_seconds();
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(held) = player.inventory.held(&self.town.catalogue) else {
            return false;
        };
        let (item, effect) = (held.id.clone(), held.effect);
        let gardens = matches!(
            effect,
            Effect::Sow(_) | Effect::Plant(_) | Effect::Water | Effect::Dig
        );
        if self.growth.rules.gardens < 0.5
            || !gardens
            || !Self::has_hands_free(player)
            || player.holds.is_some()
        {
            return false;
        }
        if seconds < player.digs_from_s {
            return true;
        }
        let place = player.place;
        let ahead = ow_character::heading_vector(heading_rad);
        let before = |out_m: f64| {
            let at = Geodetic::from_ecef(LocalFrame::at(place).to_world(ahead * out_m));
            let height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad);
            Geodetic {
                height_m: height_m.unwrap_or(place.height_m),
                ..at
            }
        };
        let (bed_at, tree_at) = (before(BED_AHEAD_M), before(TREE_AHEAD_M));
        let owner = self.gardens_as(peer, context);
        let sown_before = self.gardens.watch.sown;
        let said = match effect {
            Effect::Sow(crop) => self.sow((peer, owner), (&item, crop), (bed_at, heading_rad)),
            Effect::Plant(tree) => self.plant_tree((peer, owner), (&item, tree), tree_at),
            Effect::Water => self.water_before(bed_at, tree_at),
            _ => match self.dig_up((peer, owner), bed_at, tree_at, context) {
                Some(said) => said,
                None => return false,
            },
        };
        let is_sown = self.gardens.watch.sown > sown_before;
        let heard = match effect {
            Effect::Sow(_) => is_sown.then_some((NoiseKind::Sows, 0.0)),
            Effect::Water => Some((NoiseKind::Waters, 0.0)),
            // A tree takes a hole first.
            _ => Some((NoiseKind::Broke(Material::Soil), DIG_J)),
        };
        if let Some((kind, energy_j)) = heard {
            self.noise.make(kind, bed_at.to_ecef(), energy_j);
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.digs_from_s = seconds + EVERY_S;
            player.character.facing_rad = heading_rad;
        }
        self.tell_gardener(peer, &said, seconds);
        let told = format!("a player in a garden was told: {said}");
        context.ports.telemetry.log(Severity::Info, "play", &told);
        true
    }

    /// How many beds and trees of their own somebody has.
    fn plants_of(&self, owner: u64) -> usize {
        let beds = self.gardens.beds.iter().filter(|it| it.owner == owner);
        let trees = self.growth.owners.iter().filter(|(_, of)| *of == owner);
        beds.count() + trees.count()
    }

    /// A word for the rock less than `deep_m` metres under a place, if there is some.
    fn rock_within(&self, at: Geodetic, deep_m: f64) -> Option<&'static str> {
        let (rock, from_m) = self.ground_below(at).rock?;
        (from_m < deep_m).then_some(rock.word())
    }

    fn has_too_many(&self, owner: u64) -> bool {
        self.plants_of(owner) >= self.growth.rules.most_each.max(0.0) as usize
    }

    /// Whether a tree of the town stands within so many metres of a place.
    fn is_by_a_tree(&self, at: Geodetic, within_m: f64) -> bool {
        let here = on_map(at);
        let wide_rad = 2.0 * within_m / super::EARTH_RADIUS_M;
        let is_near = |tile: &&BuiltTile| {
            let bounds = tile.id.bounds().expanded(wide_rad);
            bounds.contains(at.latitude_rad, at.longitude_rad)
        };
        let mut tiles = self.ground.built_tiles().filter(is_near);
        tiles.any(|tile| {
            (tile.trees.iter()).any(|tree| !tree.is_gone() && apart_m(tree.point, here) < within_m)
        })
    }

    fn sow(
        &mut self,
        (peer, owner): (PeerId, u64),
        (item, crop): (&str, Crop),
        (at, heading_rad): (Geodetic, f64),
    ) -> String {
        let rules = self.growth.rules;
        let here = at.to_ecef();
        let own = |unit: &BedUnit| unit.owner == owner;
        let index = match self.gardens.nearest(here, MEANT_WITHIN_M, own) {
            Some(index) => index,
            None => {
                if (self.gardens.nearest(here, BEDS_APART_M, |_| true)).is_some() {
                    return "There is a bed here already.".to_owned();
                }
                if !self.takes_root(at, BED_ROOM_M) {
                    return "Nothing grows here: it takes open earth.".to_owned();
                }
                if let Some(rock) = self.rock_within(at, BED_SOIL_M) {
                    return format!("The soil is too thin here, with {rock} under it.");
                }
                if self.is_by_a_tree(at, BED_TO_TREE_M) {
                    return "There is a tree in the way.".to_owned();
                }
                if self.has_too_many(owner) {
                    return "You have as much to tend as you can.".to_owned();
                }
                self.gardens.beds.push(BedUnit {
                    at,
                    heading_rad,
                    owner,
                    bed: None,
                    shown: None,
                });
                self.gardens.beds.len() - 1
            }
        };
        let Some(unit) = self.gardens.beds.get_mut(index) else {
            return String::new();
        };
        if unit.bed.is_some_and(|bed| !bed.is_dead(&rules)) {
            return "Something grows in this bed.".to_owned();
        }
        let player = self.players.get_mut(&peer);
        if player.is_none_or(|player| player.inventory.remove(item, 1).is_err()) {
            return String::new();
        }
        unit.bed = Some(Bed::sown(crop));
        self.gardens.watch.sown += 1;
        "You sow it. Keep the soil moist.".to_owned()
    }

    fn plant_tree(
        &mut self,
        (peer, owner): (PeerId, u64),
        (item, tree): (&str, YoungTree),
        at: Geodetic,
    ) -> String {
        if !self.takes_root(at, TREE_ROOM_M) {
            return "Nothing grows here: it takes open earth.".to_owned();
        }
        if let Some(rock) = self.rock_within(at, TREE_SOIL_M) {
            return format!("The soil is too thin here, with {rock} under it.");
        }
        if self.is_by_a_tree(at, TREES_APART_M)
            || (self.gardens.nearest(at.to_ecef(), BEDS_APART_M, |_| true)).is_some()
        {
            return "It would have no room to grow here.".to_owned();
        }
        if self.has_too_many(owner) {
            return "You have as much to tend as you can.".to_owned();
        }
        let Some(tile) = self.tile_at(at).map(|tile| tile.id) else {
            return "Nothing grows here: it takes open earth.".to_owned();
        };
        let player = self.players.get_mut(&peer);
        if player.is_none_or(|player| player.inventory.remove(item, 1).is_err()) {
            return String::new();
        }
        let (point, species) = (on_map(at), species_of(tree));
        let seed = point.longitude_deg.to_bits() ^ point.latitude_deg.to_bits().rotate_left(17);
        let mut rng = SeededRng::new(seed ^ TREE_SALT);
        let young = Young {
            in_place_of: None,
            point,
            base_m: at.height_m as f32,
            species,
            full_height_m: species.height_m(rng.next_f64()) as f32,
            full_crown_m: species.crown_m(rng.next_f64()) as f32,
            since_day: self.growth.grove.day,
            aged: if tree == YoungTree::Oak {
                ACORN_YEARS
            } else {
                POT_YEARS
            },
            by: PlantedBy::Player,
            is_gone: false,
        };
        self.growth.plant(tile, young);
        self.growth.owners.push((point, owner));
        self.gardens.watch.planted += 1;
        "You plant it. It grows over the years.".to_owned()
    }

    /// The tree a player planted that is nearest to a place.
    fn planted_near(&self, at: Geodetic) -> Option<OwnTree> {
        let here = on_map(at);
        let tile = self.tile_at(at)?;
        let mapped = tile.mapped_trees().len() as u32;
        let added = (self.growth.grove.of(tile.id).iter())
            .filter(|young| young.in_place_of.is_none())
            .zip(mapped..);
        added
            .filter(|(young, _)| young.by == PlantedBy::Player && !young.is_gone)
            .map(|(young, number)| (apart_m(young.point, here), (tile.id, number, *young)))
            .filter(|(away_m, _)| *away_m <= MEANT_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, tree)| tree)
    }

    fn water_before(&mut self, bed_at: Geodetic, tree_at: Geodetic) -> String {
        let rules = self.growth.rules;
        let grows = |unit: &BedUnit| unit.bed.is_some_and(|bed| !bed.is_dead(&rules));
        let bed = (self.gardens).nearest(bed_at.to_ecef(), MEANT_WITHIN_M, grows);
        let bed = bed.and_then(|index| self.gardens.beds.get_mut(index)?.bed.as_mut());
        if let Some(bed) = bed {
            bed.water();
            self.gardens.watch.watered += 1;
            return "You water the bed.".to_owned();
        }
        let Some((tile, number, young)) = self.planted_near(tree_at) else {
            return "There is nothing of yours to water here.".to_owned();
        };
        let (day, pace) = (self.growth.grove.day, self.growth.grove.pace);
        if self.gardens.watered.get(&(tile, number)) == Some(&day) || young.is_grown(day, pace) {
            return "The tree has had enough water today.".to_owned();
        }
        let mapped = (self.ground.built_tile(tile)).map_or(0, |tile| tile.mapped_trees().len());
        if let Some(young) = self.growth.grove.find_mut(tile, mapped, number) {
            young.aged += WATERED_YEARS;
        }
        self.growth.note(tile);
        self.gardens.watered.insert((tile, number), day);
        self.gardens.watch.watered += 1;
        "You water the tree.".to_owned()
    }

    /// What a spade does to what its owner has planted. None when there is nothing of theirs.
    fn dig_up(
        &mut self,
        (peer, owner): (PeerId, u64),
        bed_at: Geodetic,
        tree_at: Geodetic,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let rules = self.growth.rules;
        let here = bed_at.to_ecef();
        if let Some(index) = (self.gardens).nearest(here, MEANT_WITHIN_M, |_| true) {
            let unit = self.gardens.beds.get(index)?;
            if unit.owner != owner {
                return Some("This is somebody else's bed.".to_owned());
            }
            if unit.bed.is_some_and(|bed| !bed.is_dead(&rules)) {
                return Some("Something grows in this bed.".to_owned());
            }
            let unit = self.gardens.beds.remove(index);
            for entity in unit.shown.into_iter().flat_map(|(_, entities)| entities) {
                context.world.despawn(entity);
            }
            return Some("You level the bed.".to_owned());
        }
        let (tile, number, young) = self.planted_near(tree_at)?;
        let mine = (self.growth.owners.iter())
            .position(|(at, of)| *of == owner && same_place(*at, young.point))?;
        let share = young.share(self.growth.grove.day, self.growth.grove.pace);
        if share > POTTED_BELOW {
            return Some("The tree has rooted too deep to be dug up.".to_owned());
        }
        let mapped = self.ground.built_tile(tile)?.mapped_trees().len();
        self.growth.grove.find_mut(tile, mapped, number)?.is_gone = true;
        self.growth.note(tile);
        self.growth.owners.remove(mine);
        let key = super::damage::Damage::tree_key(number);
        let condition = self.damage.book.condition(tile, key);
        (self.damage.book).set(tile, key, ow_destruction::Condition::AS_BUILT);
        let potted = YoungTree::ALL
            .iter()
            .filter(|tree| **tree != YoungTree::Oak)
            .find(|tree| species_of(**tree) == young.species)
            .filter(|_| !condition.is_destroyed());
        if let (Some(tree), Some(player)) = (potted, self.players.get_mut(&peer)) {
            let item = format!("young-{}-tree", tree.word());
            if player.inventory.add(&item, 1, &self.town.catalogue).is_ok() {
                return Some("You dig up the tree and pot it.".to_owned());
            }
        }
        Some("You dig up the tree.".to_owned())
    }

    /// The bed a player can pick from, and what there is to pick.
    fn ripe_bed(&self, player: &Player, owner: u64) -> Option<(usize, Bed)> {
        if player.character.mode != ow_character::Mode::OnFoot || !Self::has_hands_free(player) {
            return None;
        }
        let rules = &self.growth.rules;
        let is_ripe = |unit: &BedUnit| {
            unit.owner == owner
                && unit
                    .bed
                    .is_some_and(|it| it.is_ripe() && !it.is_dead(rules))
        };
        let here = player.place.to_ecef();
        let index = self.gardens.nearest(here, PICKED_WITHIN_M, is_ripe)?;
        Some((index, self.gardens.beds.get(index)?.bed?))
    }

    /// What the use control would do by a bed of a player's own.
    pub(super) fn bed_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        let owner = self.gardens.who.get(&peer)?;
        let (_, bed) = self.ripe_bed(player, *owner)?;
        let words = crop_facts(bed.crop).words;
        Some(format!("Press E to pick the {words}"))
    }

    pub(super) fn bed_sight(&self, peer: PeerId, player: &Player) -> Option<Sight> {
        let owner = self.gardens.who.get(&peer)?;
        let (index, bed) = self.ripe_bed(player, *owner)?;
        let unit = self.gardens.beds.get(index)?;
        let high_m = f64::from(prop_of(bed.crop).size_m().y);
        let size_m = (f64::from(BED_M.x), high_m, f64::from(BED_M.z));
        Some(Sight::spot(unit.at, unit.heading_rad, size_m))
    }

    /// How the bed is that a player stands by, if it is theirs.
    pub(super) fn bed_state(&self, peer: PeerId, player: &Player) -> Option<String> {
        let owner = self.gardens.who.get(&peer)?;
        let own = |unit: &BedUnit| unit.owner == *owner && unit.bed.is_some();
        let here = player.place.to_ecef();
        if !Self::has_hands_free(player) {
            return None;
        }
        let index = self.gardens.nearest(here, PICKED_WITHIN_M, own)?;
        let bed = self.gardens.beds.get(index)?.bed?;
        let (words, stage) = (
            crop_facts(bed.crop).words,
            stage_of(&bed, &self.growth.rules),
        );
        let soil = if bed.moist >= MOIST_FROM {
            "the soil is moist"
        } else {
            "the soil is dry"
        };
        Some(format!("Your {words}: {stage}, {soil}"))
    }

    /// The use control by a bed. Returns whether the press was used up.
    pub(super) fn pick_bed(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let owner = self.gardens_as(peer, context);
        let found = (self.players.get(&peer)).and_then(|player| self.ripe_bed(player, owner));
        let Some((index, bed)) = found else {
            return false;
        };
        let facts = crop_facts(bed.crop);
        let (item, count) = facts.gives;
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let inventory = &mut player.inventory;
        let fits = (0..count)
            .take_while(|_| inventory.add(item, 1, &self.town.catalogue).is_ok())
            .count();
        if fits == 0 {
            self.tell_gardener(peer, "You have no room for what is ripe.", seconds);
            return true;
        }
        if let Some(unit) = self.gardens.beds.get_mut(index) {
            let mut after = bed;
            unit.bed = after.pick().then_some(after);
        }
        self.gardens.watch.picked += 1;
        if let Some(player) = self.players.get(&peer) {
            let at = player.place.to_ecef();
            self.noise.make(NoiseKind::Picks, at, 0.0);
        }
        self.tell_gardener(peer, "You pick what is ripe.", seconds);
        let told = format!("a player picked {} from a bed", facts.words);
        context.ports.telemetry.log(Severity::Info, "play", &told);
        true
    }

    /// One tick of the gardens: what grows, and showing it to whoever is near.
    pub(super) fn step_gardens(&mut self, context: &mut ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            return;
        }
        let keys = self.players.keys();
        self.gardens.who = keys
            .map(|peer| (*peer, self.gardens_as(*peer, context)))
            .collect();
        let seconds = context.clock.simulated_seconds();
        let now_s = self.world_time(seconds).unix_seconds;
        let days = (now_s - self.gardens.until_s.unwrap_or(now_s)).max(0.0) / SECONDS_A_DAY;
        self.gardens.until_s = Some(now_s);
        let day_of_year = self.day_of_year(seconds);
        let long_mm = (days > LONG_DAYS).then(|| {
            let day = (self.local_hours(seconds) / 24.0).floor() as i64;
            self.weather_model.day(day, true).rain_mm
        });
        let skies = self.skies();
        let rules = self.growth.rules;
        let watchers = self.watchers();
        let mut beds = std::mem::take(&mut self.gardens.beds);
        for unit in &mut beds {
            if let Some(bed) = &mut unit.bed {
                let now_mm = skies.at(unit.at.to_ecef()).rain_mm_h * 24.0;
                bed.step(days, long_mm.unwrap_or(now_mm), day_of_year, &rules);
            }
            let here = unit.at.to_ecef();
            let within_m = if unit.shown.is_some() {
                HIDDEN_BEYOND_M
            } else {
                SHOWN_WITHIN_M
            };
            let is_near = watchers.iter().any(|at| at.distance(here) < within_m);
            self.show_bed(unit, is_near, context);
        }
        self.gardens.watch.beds = (beds.iter())
            .map(|unit| (unit.at, unit.bed.map(|bed| bed.grown)))
            .collect();
        self.gardens.beds = beds;
        context.world.insert_resource(self.gardens.watch.clone());
    }

    /// Has a bed look as it is, or not be there at all with nobody near.
    fn show_bed(&self, unit: &mut BedUnit, is_near: bool, context: &mut ServerContext<'_>) {
        let rules = &self.growth.rules;
        let is_dead = unit.bed.is_some_and(|bed| bed.is_dead(rules));
        let look: Look = (
            unit.bed.map(|bed| (bed.crop, (bed.grown * STEPS) as u8)),
            unit.bed.is_some_and(|bed| bed.moist >= MOIST_FROM),
            is_dead,
        );
        if is_near
            && unit
                .shown
                .as_ref()
                .is_some_and(|(as_was, _)| *as_was == look)
        {
            return;
        }
        for entity in unit.shown.take().into_iter().flat_map(|(_, all)| all) {
            context.world.despawn(entity);
        }
        if !is_near {
            return;
        }
        let soil = Appearance::Figure {
            kind: StandIn::Heap,
            size: BED_M,
            color: if look.1 { WET } else { DRY },
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let lies = self.as_the_ground_lies(unit.at, unit.heading_rad);
        let mut entities = vec![spawn_replicated(context.world, lies, soil).0];
        if let Some((crop, step)) = look.0 {
            let share = f32::from(step) / STEPS;
            let prop = prop_of(crop);
            let whole = prop.size_m();
            let wide = (BED_M.x * 0.95 / whole.x).min(1.0) * (0.55 + 0.45 * share);
            let deep = (BED_M.z * 0.95 / whole.z).min(1.0) * (0.55 + 0.45 * share);
            let droops = if is_dead { 0.55 } else { 1.0 };
            let high = (0.07 + 0.93 * share) * droops;
            let size = Vec3::new(whole.x * wide, whole.y * high, whole.z * deep);
            let up = LocalFrame::at(unit.at).up * f64::from(BED_M.y * 0.6 + size.y * 0.5);
            let mut stands = lies;
            stands.translation += up;
            let plants = Appearance::Primitive {
                shape: PrimitiveShape::Prop(prop),
                size,
                color: if is_dead { DEAD } else { color_of(crop, share) },
            };
            entities.push(spawn_replicated(context.world, stands, plants).0);
        }
        unit.shown = Some((look, entities));
    }

    /// What a save keeps of what grows.
    pub(super) fn garden_as_kept(&self) -> KeptGarden {
        let beds = self.gardens.beds.iter().map(|unit| KeptBed {
            owner: unit.owner,
            latitude_rad: unit.at.latitude_rad,
            longitude_rad: unit.at.longitude_rad,
            height_m: unit.at.height_m,
            heading_rad: unit.heading_rad,
            bed: unit.bed,
        });
        KeptGarden {
            grove: self.growth.grove.clone(),
            trees: self.growth.owners.clone(),
            beds: beds.collect(),
        }
    }
}

fn same_place(a: GeoPoint, b: GeoPoint) -> bool {
    apart_m(a, b) < 0.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_is_sold_to_be_planted_grows_into_what_its_name_says() {
        let catalogue = ow_inventory::Catalogue::built_in();
        for item in catalogue.items() {
            if let Effect::Plant(tree) = item.effect {
                let species = species_of(tree);
                assert!(species.fruit().is_some(), "{}", item.id);
                assert!(
                    item.id == "acorn" || item.id == format!("young-{}-tree", tree.word()),
                    "{}",
                    item.id
                );
            }
        }
        for crop in Crop::ALL {
            let size = prop_of(*crop).size_m();
            assert!(size.y > 0.2, "{crop:?}");
        }
    }

    #[test]
    fn a_bed_is_told_of_as_it_is() {
        let rules = GrowthRules::default();
        let mut bed = Bed::sown(Crop::Beans);
        assert_eq!(stage_of(&bed, &rules), "just sown");
        bed.grown = 0.5;
        assert_eq!(stage_of(&bed, &rules), "half grown");
        bed.grown = 1.0;
        assert_eq!(stage_of(&bed, &rules), "ripe");
        bed.dry_days = 100.0;
        assert_eq!(stage_of(&bed, &rules), "withered");
    }
}
