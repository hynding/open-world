//! Wild plants around the camera, drawn as the season has them.
//!
//! The land near the camera is cut into cells about 130 m across. Far cells
//! hold only what stands above the rest, plainly drawn; nearer ones hold the
//! scrub between; and the nearest are cut in four, with every blade and
//! flower. Each cell is one mesh. When the season has moved on far enough to
//! see, the meshes are made again a few at a time.

use crate::ClientPorts;
use crate::earth::built::{LEAF_CLEAR_M, LEAF_CUTOFF};
use crate::earth::small::{Home, bees_at_plant, home_at_plant};
use crate::earth::tiles::TileInbox;
use crate::errands::{self, Pictures};
use crate::wild::{Bars, LandSurvey, around, young_in};
use ow_built::{Building, Grove, PavedArea, Road};
use ow_destruction::{DamageBook, ObjectKind};
use ow_ecology::{
    CELL_LEVEL, Detail, EcologyRules, Growth, Plant, PlantForm, Season, YearModel, plants_mesh,
};
use ow_geo::{GeoRect, Geodetic, TileId};
use ow_math::{DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
    TextureFormat,
};
use ow_sky::WorldTime;
use ow_terrain::TerrainTile;
use ow_weather::{Climate, WeatherModel, WeatherRules};
use ow_world::QualityTier;
use std::collections::{BTreeMap, BTreeSet};

/// How much of its full size each of some trees has, by their numbers.
type Shares = BTreeMap<u32, f64>;

/// How far from the camera plants are drawn at each detail, in metres, at
/// the high tier.
const NEAR_M: f64 = 60.0;
const MIDDLE_M: f64 = 300.0;
const FAR_M: f64 = 1_000.0;
/// A cell keeps the detail it has until it is this many times farther than
/// it would be given it, so that a step back and forth makes nothing anew.
const KEEPS: f64 = 1.15;
/// How much making a mesh costs at each detail, and how much may be made in
/// a frame: one near cell, or a few far ones.
const COST: [u32; 3] = [1, 4, 12];
const COST_PER_FRAME: u32 = 12;
/// How many cells' land is looked over in a frame. That takes a few milliseconds each,
/// however plainly the plants on it are drawn.
const SURVEYS_PER_FRAME: u32 = 2;
/// How many cells a frame are looked at for ground that has changed under
/// them.
const CHECKED_PER_FRAME: usize = 4;
/// How far the season has to move for plants to be drawn again: days, and a
/// share of any of the land's numbers.
const DAYS_SEEN: f64 = 4.0;
const GROWTH_SEEN: f64 = 0.06;
/// How far a strong wind bends the tip of a blade of grass, in metres. What
/// is stiffer says so in the mesh.
const SWAY_M: f32 = 0.45;
/// Mixed into the numbers of plants to tell which have something living by them.
const SALT: u64 = 0x686f_6d65;
/// How far a leaf may be moved to take less memory, in metres.
const ROUGH_M: f32 = 0.005;
/// Leaves are matt.
const ROUGHNESS: f32 = 1.0;
/// The metres in a radian of latitude, near enough to measure reach by.
const METRES_PER_RAD: f64 = 6_371_009.0;

/// The levels of the tiles of ground and of buildings that are known at a place, and how often
/// what is built there has been made anew.
pub(crate) type KnownFineness = (u8, u8, u32);

/// What the plants grow on: the layers they are read from.
pub(crate) trait Land {
    /// The height of the ground in metres above the ellipsoid.
    fn height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64>;
    /// How fine what is known at a place is.
    fn fineness(&self, latitude_rad: f64, longitude_rad: f64) -> KnownFineness;
    /// Gives `take` the buildings and roads of every tile that touches an
    /// area.
    fn built_in(&self, area: &GeoRect, take: &mut dyn FnMut(&[Building], &[Road]));
    /// Gives `take` the car parks and aprons of the tiles that touch an area.
    fn paved_in(&self, area: &GeoRect, take: &mut dyn FnMut(&[PavedArea]));
    /// Gives `take` every tile of ground that touches an area.
    fn ground_in(&self, area: &GeoRect, take: &mut dyn FnMut(&TerrainTile));
}

/// The counts of what is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FloraStats {
    /// Pieces of land with plants drawn on them.
    pub cells: usize,
    /// Meshes drawn: up to two for each.
    pub meshes: usize,
    /// Plants in them.
    pub plants: usize,
    /// Triangles in them.
    pub triangles: usize,
    /// Bytes they take.
    pub bytes: u64,
    /// Cells still to be made or made anew.
    pub waiting: usize,
}

/// A cell, or a quarter of one, that is drawn.
struct Drawn {
    detail: Detail,
    /// Which season's looks it has.
    look: u64,
    /// How fine the ground was it was surveyed on.
    fineness: KnownFineness,
    /// What casts shadows and what does not. Nothing at all where nothing
    /// grows.
    held: Vec<(MeshHandle, InstanceHandle)>,
    /// Where something small lives by one of the plants.
    homes: Vec<Home>,
    plants: usize,
    triangles: usize,
    bytes: u64,
}

/// The wild plants.
pub struct FloraLayer {
    drawn: BTreeMap<TileId, Drawn>,
    material: Option<MaterialHandle>,
    /// The picture of leaves, before the material has it.
    leaves: Pictures,
    /// How far plants reach against the high tier.
    reach: f64,
    density: f64,
    /// The season drawn, and its number.
    season: Option<(Season, u64)>,
    /// The land worked out here, for a world with no server to say.
    weather: WeatherModel,
    year: YearModel,
    /// The last cell looked at for changed ground.
    checked: Option<TileId>,
    /// The numbers of the trees brought down in each cell, and the count of
    /// damage records they were read from.
    felled: BTreeMap<TileId, BTreeSet<u32>>,
    damage_seen: Option<u64>,
    /// The trees of each cell that are young, each with how much of its height it has, and the
    /// count of the grove they were read from.
    young: BTreeMap<TileId, BTreeMap<u32, f64>>,
    grove_seen: u64,
    /// Where people rake the sand, each with how far round it in metres.
    kept_clear: Vec<(Geodetic, f64)>,
    waiting: usize,
}

/// The nearest that a point of `area` comes to a place, in metres along the
/// ground.
fn away_m(area: &GeoRect, from: Geodetic) -> f64 {
    let (latitude, longitude) = area.clamp(from.latitude_rad, from.longitude_rad);
    let east = (longitude - from.longitude_rad) * from.latitude_rad.cos();
    (latitude - from.latitude_rad).hypot(east) * METRES_PER_RAD
}

/// How finely ground is told apart where plants are read from it.
fn fineness_under(land: &dyn Land, area: &GeoRect) -> KnownFineness {
    let center = area.center();
    land.fineness(center.latitude_rad, center.longitude_rad)
}

impl FloraLayer {
    /// The day of the year the plants are drawn for, from 0 on 1 January.
    pub(crate) fn day_of_year(&self) -> f64 {
        self.season
            .as_ref()
            .map_or(Season::SPRING.day_of_year, |(season, _)| season.day_of_year)
    }

    /// Where something small lives by a plant within some metres of an eye.
    pub(crate) fn homes_near(&self, eye: DVec3, within_m: f64) -> Vec<Home> {
        let homes = self.drawn.values().flat_map(|drawn| &drawn.homes);
        homes
            .filter(|home| home.at.distance(eye) < within_m)
            .copied()
            .collect()
    }

    /// A layer with nothing drawn yet, whose seasons follow a climate.
    pub fn new(climate: Climate) -> Self {
        Self {
            drawn: BTreeMap::new(),
            material: None,
            leaves: Pictures::of(errands::LEAVES),
            reach: 1.0,
            density: 1.0,
            season: None,
            weather: WeatherModel::new(climate, 0, WeatherRules::default()),
            year: YearModel::new(EcologyRules::default()),
            checked: None,
            felled: BTreeMap::new(),
            damage_seen: None,
            young: BTreeMap::new(),
            grove_seen: 0,
            kept_clear: Vec::new(),
            waiting: 0,
        }
    }

    /// The same layer with nothing growing at some places, such as the courts on the beach,
    /// each with how far round it in metres.
    pub fn keeping_clear(mut self, places: Vec<(Geodetic, f64)>) -> Self {
        self.kept_clear = places;
        self
    }

    /// Sets how far plants reach for a quality tier.
    pub fn set_tier(&mut self, tier: QualityTier) {
        self.reach = match tier {
            QualityTier::Low => 0.4,
            QualityTier::Medium => 0.7,
            QualityTier::High => 1.0,
            QualityTier::Ultra => 1.5,
        };
    }

    /// Sets how many plants there are against what is usual.
    pub fn set_density(&mut self, render: &mut dyn RenderPort, density: f64) {
        let density = density.clamp(0.0, 1.0);
        if (density - self.density).abs() > 1e-6 {
            self.density = density;
            self.clear(render);
        }
    }

    /// Says how the land stands: as the server has it, or `None` to work it
    /// out for the date.
    pub fn set_season(&mut self, time: WorldTime, growth: Option<Growth>) {
        let growth = growth.unwrap_or_else(|| {
            self.year.advance(&self.weather, time);
            self.year.growth()
        });
        let day_of_year = self
            .weather
            .day(self.weather.local_day(time), false)
            .day_of_year;
        let now = Season {
            day_of_year,
            growth,
        };
        match &self.season {
            Some((drawn, _)) if !is_seen(drawn, &now) => {}
            // Numbered from 1: nothing drawn has the looks of season 0.
            Some((_, number)) => self.season = Some((now, number + 1)),
            None => self.season = Some((now, 1)),
        }
    }

    /// Says which trees have been brought down, with a count that goes up
    /// with each new record. Cells where that differs are drawn again.
    pub fn show_damage(&mut self, (damage, count): (&DamageBook, u64)) {
        if self.damage_seen == Some(count) {
            return;
        }
        self.damage_seen = Some(count);
        let felled: BTreeMap<TileId, BTreeSet<u32>> = damage
            .tiles()
            .filter(|(cell, _)| cell.level == CELL_LEVEL)
            .map(|(cell, held)| {
                let down = held.iter().filter(|(key, condition)| {
                    key.kind == ObjectKind::Tree && condition.is_destroyed()
                });
                (cell, down.map(|(key, _)| key.index).collect())
            })
            .filter(|(_, down): &(TileId, BTreeSet<u32>)| !down.is_empty())
            .collect();
        for (id, drawn) in &mut self.drawn {
            let cell = id.ancestor_at(CELL_LEVEL).unwrap_or(*id);
            if felled.get(&cell) != self.felled.get(&cell) {
                drawn.look = 0;
            }
        }
        self.felled = felled;
    }

    /// Says which trees are young, with a count that goes up with each new record, from 1. Cells
    /// where that differs are drawn again.
    pub fn show_grove(&mut self, (grove, count): (&Grove, u64)) {
        if self.grove_seen == count {
            return;
        }
        self.grove_seen = count;
        let young: BTreeMap<TileId, BTreeMap<u32, f64>> = (grove.tiles())
            .filter(|(cell, _)| cell.level == CELL_LEVEL)
            .map(|(cell, _)| (cell, young_in(grove, cell)))
            .collect();
        for (id, drawn) in &mut self.drawn {
            let cell = id.ancestor_at(CELL_LEVEL).unwrap_or(*id);
            if young.get(&cell) != self.young.get(&cell) {
                drawn.look = 0;
            }
        }
        self.young = young;
    }

    /// How the land stands in the season drawn, once that has been said.
    pub(crate) fn growth(&self) -> Option<Growth> {
        self.season.map(|(season, _)| season.growth)
    }

    /// What is drawn.
    pub fn stats(&self) -> FloraStats {
        let mut stats = FloraStats {
            waiting: self.waiting,
            ..FloraStats::default()
        };
        for drawn in self.drawn.values().filter(|drawn| !drawn.held.is_empty()) {
            stats.cells += 1;
            stats.meshes += drawn.held.len();
            stats.plants += drawn.plants;
            stats.triangles += drawn.triangles;
            stats.bytes += drawn.bytes;
        }
        stats
    }

    /// True once nothing more will change for the current view on land that
    /// has all been loaded.
    pub(crate) fn is_settled_on(&self, land: &dyn Land) -> bool {
        self.waiting == 0
            && self
                .drawn
                .iter()
                .all(|(id, drawn)| drawn.fineness == fineness_under(land, &id.bounds()))
    }

    /// Takes every plant away.
    pub fn clear(&mut self, render: &mut dyn RenderPort) {
        for (_, drawn) in std::mem::take(&mut self.drawn) {
            release(render, &drawn);
        }
    }

    /// The detail each cell should have for an eye at `eye`, with how far
    /// it is, nearest first.
    fn wanted(&self, eye: Geodetic, above_ground_m: f64) -> Vec<(TileId, Detail, f64)> {
        let far = FAR_M * self.reach;
        let mut wanted = Vec::new();
        if above_ground_m.is_nan() || above_ground_m >= far || self.density <= 0.0 {
            return wanted;
        }
        let above = above_ground_m.max(0.0);
        let here = GeoRect {
            west_rad: eye.longitude_rad,
            south_rad: eye.latitude_rad,
            east_rad: eye.longitude_rad,
            north_rad: eye.latitude_rad,
        }
        .expanded(far * KEEPS / METRES_PER_RAD / eye.latitude_rad.cos().max(0.1));
        // Whether something at a distance is within a reach, given whether
        // it already was.
        let within = |away: f64, reach_m: f64, was: bool| {
            away < reach_m * self.reach * if was { KEEPS } else { 1.0 }
        };
        let (x0, y0, x1, y1) = TileId::range_covering(CELL_LEVEL, &here);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let Some(cell) = TileId::new(CELL_LEVEL, x, y) else {
                    continue;
                };
                let away = away_m(&cell.bounds(), eye).hypot(above);
                let had = self.drawn.get(&cell).map(|drawn| drawn.detail);
                let quarters = cell.children().unwrap_or([cell; 4]);
                let was_cut = quarters.iter().any(|part| self.drawn.contains_key(part));
                if within(away, NEAR_M, was_cut) {
                    for part in quarters {
                        let away = away_m(&part.bounds(), eye).hypot(above);
                        let was = self
                            .drawn
                            .get(&part)
                            .is_some_and(|drawn| drawn.detail == Detail::Near);
                        let detail = if within(away, NEAR_M, was) {
                            Detail::Near
                        } else {
                            Detail::Middle
                        };
                        wanted.push((part, detail, away));
                    }
                } else if within(away, MIDDLE_M, was_cut || had == Some(Detail::Middle)) {
                    wanted.push((cell, Detail::Middle, away));
                } else if within(away, FAR_M, had.is_some()) {
                    wanted.push((cell, Detail::Far, away));
                }
            }
        }
        wanted.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)));
        wanted
    }

    /// Runs one frame for an eye at `eye`, in Earth-centred metres.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        eye: DVec3,
        land: &dyn Land,
    ) {
        let Some((season, look)) = self.season else {
            return;
        };
        if !self.leaves.are_here(ports, inbox) {
            self.waiting = 1;
            return;
        }
        let eye = Geodetic::from_ecef(eye);
        let above = land
            .height_m(eye.latitude_rad, eye.longitude_rad)
            .map_or(eye.height_m, |ground| eye.height_m - ground);
        let wanted = self.wanted(eye, above);
        let render = ports.render.as_mut();

        // Look a few cells over for finer ground than they were made on.
        let mut looked: Vec<TileId> = self
            .drawn
            .range((
                self.checked
                    .map_or(std::ops::Bound::Unbounded, std::ops::Bound::Excluded),
                std::ops::Bound::Unbounded,
            ))
            .map(|(id, _)| *id)
            .take(CHECKED_PER_FRAME)
            .collect();
        self.checked = looked.last().copied();
        looked.retain(|id| {
            self.drawn
                .get(id)
                .is_some_and(|drawn| drawn.fineness != fineness_under(land, &id.bounds()))
        });
        for id in looked {
            if let Some(drawn) = self.drawn.get_mut(&id) {
                // Kept on show, and made again when its turn comes.
                drawn.look = 0;
            }
        }

        let mut spent = 0;
        self.waiting = 0;
        // Several quarters come from one survey.
        let mut survey: Option<(TileId, Option<LandSurvey>)> = None;
        let mut surveys = 0;
        for (id, detail, _) in &wanted {
            let is_made = self
                .drawn
                .get(id)
                .is_some_and(|drawn| drawn.detail == *detail && drawn.look == look);
            if is_made {
                continue;
            }
            self.waiting += 1;
            let cost = COST.get(*detail as usize).copied().unwrap_or(1);
            if spent > 0 && spent + cost > COST_PER_FRAME {
                continue;
            }
            let Some(cell) = id.ancestor_at(CELL_LEVEL) else {
                continue;
            };
            if survey.as_ref().is_none_or(|(of, _)| *of != cell) {
                if surveys >= SURVEYS_PER_FRAME {
                    continue;
                }
                surveys += 1;
                let mut bars = Bars::default();
                land.built_in(&around(cell), &mut |buildings, roads| {
                    bars.add(cell, buildings, roads);
                });
                land.paved_in(&around(cell), &mut |areas| bars.add_paved(cell, areas));
                land.ground_in(&around(cell), &mut |tile| bars.add_waters(cell, tile));
                bars.add_places(cell, &self.kept_clear);
                let height = |latitude: f64, longitude: f64| land.height_m(latitude, longitude);
                survey = Some((cell, LandSurvey::of(cell, &bars, &height)));
            }
            let Some((_, Some(survey))) = &survey else {
                // Nothing to stand on yet, which is the land's to wait for.
                self.waiting -= 1;
                continue;
            };
            spent += cost;
            let made = make(
                render,
                (&mut self.material, &mut self.leaves),
                survey,
                (*id, *detail),
                (&season, look),
                (self.density, self.felled.get(&cell), self.young.get(&cell)),
                fineness_under(land, &id.bounds()),
            );
            self.waiting -= 1;
            if let Some(old) = self.drawn.insert(*id, made) {
                release(render, &old);
            }
        }

        // Take away what is out of reach, and what others now stand in for.
        let kept: BTreeSet<TileId> = wanted.iter().map(|(id, _, _)| *id).collect();
        let others: Vec<TileId> = self
            .drawn
            .keys()
            .filter(|id| !kept.contains(id))
            .copied()
            .collect();
        for id in others {
            let mut instead = kept.iter().filter(|wanted| {
                wanted.ancestor_at(id.level) == Some(id)
                    || id.ancestor_at(wanted.level) == Some(**wanted)
            });
            if instead.all(|wanted| self.drawn.contains_key(wanted))
                && let Some(old) = self.drawn.remove(&id)
            {
                release(render, &old);
            }
        }
    }
}

/// Whether two seasons are far enough apart to see.
fn is_seen(a: &Season, b: &Season) -> bool {
    let days = (a.day_of_year - b.day_of_year).abs();
    let days = days.min(365.25 - days);
    let growth = [
        a.growth.subsoil - b.growth.subsoil,
        a.growth.grass - b.growth.grass,
        a.growth.scrub - b.growth.scrub,
    ];
    days >= DAYS_SEEN || growth.iter().any(|by| by.abs() >= GROWTH_SEEN)
}

fn release(render: &mut dyn RenderPort, drawn: &Drawn) {
    for (mesh, instance) in &drawn.held {
        let _ = render.despawn_instance(*instance);
        let _ = render.destroy_mesh(*mesh);
    }
}

/// Makes the plants of a cell or a quarter of one.
fn make(
    render: &mut dyn RenderPort,
    (material, leaves): (&mut Option<MaterialHandle>, &mut Pictures),
    survey: &LandSurvey,
    (id, detail): (TileId, Detail),
    (season, look): (&Season, u64),
    (density, felled, young): (f64, Option<&BTreeSet<u32>>, Option<&Shares>),
    fineness: KnownFineness,
) -> Drawn {
    let mut plants = survey.plants(id, detail, density);
    if let Some(felled) = felled {
        for plant in &mut plants {
            plant.felled = plant.kind.form() == PlantForm::Tree && felled.contains(&plant.number);
        }
    }
    for plant in &mut plants {
        let share = young.and_then(|young| young.get(&plant.number));
        if let Some(share) = share.filter(|_| plant.kind.form() == PlantForm::Tree) {
            plant.height_m *= share;
            plant.radius_m *= share;
        }
    }
    let homes = if detail == Detail::Near {
        let cell = SALT ^ u64::from(id.x) ^ u64::from(id.y).rotate_left(32);
        plants
            .iter()
            .flat_map(|plant| {
                let number = u64::from(plant.number).wrapping_mul(0x9E37_79B9_7F4A_7C15);
                let mut homes = bees_at_plant(plant, cell ^ number, season);
                homes.extend(home_at_plant(plant, cell ^ number));
                homes
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut drawn = Drawn {
        detail,
        look,
        fineness,
        held: Vec::new(),
        homes,
        plants: plants.len(),
        triangles: 0,
        bytes: 0,
    };
    let (shading, low): (Vec<Plant>, Vec<Plant>) = plants
        .into_iter()
        .partition(|plant| casts_shadow(plant.kind.form(), detail));
    for (plants, casts_shadows) in [(shading, true), (low, false)] {
        let mesh = plants_mesh(survey.frame(), &plants, detail, season);
        if mesh.indices.is_empty() {
            continue;
        }
        if material.is_none() {
            let picture = leaves.take([TextureFormat::Rgba8Srgb]);
            let leaves = picture.and_then(|[picture]| render.create_texture(picture).ok());
            *material = render
                .create_material(MaterialDesc {
                    base_color_texture: leaves,
                    alpha_cutoff: LEAF_CUTOFF,
                    roughness: ROUGHNESS,
                    sway_m: SWAY_M,
                    clear_within_m: LEAF_CLEAR_M,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        let Some(material) = *material else {
            return drawn;
        };
        let triangles = mesh.triangle_count();
        let mesh = MeshData {
            positions: mesh.positions,
            normals: mesh.normals,
            uvs: mesh.uvs,
            colors: mesh.colors,
            indices: mesh.indices,
        };
        let bytes = mesh.packed_bytes(ROUGH_M);
        let Ok(mesh) = render.create_rough_mesh(mesh, ROUGH_M) else {
            continue;
        };
        match render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform {
                translation: survey.frame().origin,
                rotation: survey.frame().orientation().as_quat(),
                ..Transform::default()
            },
            casts_shadows,
            visible: true,
        }) {
            Ok(instance) => {
                drawn.held.push((mesh, instance));
                drawn.triangles += triangles;
                drawn.bytes += bytes;
            }
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
    drawn
}

/// Whether a plant's shadow is worth drawing: grass has none to speak of, and
/// farther off only the trees' are made out.
fn casts_shadow(form: PlantForm, detail: Detail) -> bool {
    match detail {
        Detail::Near => matches!(
            form,
            PlantForm::Tree | PlantForm::Shrub | PlantForm::Rosette
        ),
        Detail::Middle => form == PlantForm::Tree,
        Detail::Far => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_destruction::{Condition, ObjectKey};

    /// Land that rises gently to the north, all of it known, with a canyon
    /// every few hundred metres.
    struct Hills;

    impl Land for Hills {
        fn height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
            let north_m = (latitude_rad - 34.06_f64.to_radians()) * METRES_PER_RAD;
            let east_m = (longitude_rad + 118.53_f64.to_radians()) * METRES_PER_RAD * 0.83;
            Some(200.0 + 0.1 * north_m + 0.5 * (east_m.rem_euclid(300.0) - 150.0).abs())
        }

        fn fineness(&self, _: f64, _: f64) -> KnownFineness {
            (14, 16, 0)
        }

        fn built_in(&self, _: &GeoRect, _: &mut dyn FnMut(&[Building], &[Road])) {}
        fn paved_in(&self, _: &GeoRect, _: &mut dyn FnMut(&[PavedArea])) {}

        fn ground_in(&self, _: &GeoRect, _: &mut dyn FnMut(&TerrainTile)) {}
    }

    #[test]
    fn felled_trees_are_drawn_as_stumps_until_the_damage_is_mended() {
        let mut ports = ClientPorts::null();
        let mut flora = FloraLayer::new(Climate::sample());
        flora.set_season(WorldTime::from_unix_seconds(1.712e9), Some(Growth::SPRING));
        let eye = Geodetic::from_degrees(34.06, -118.53, 280.0).to_ecef();
        let mut settle = |flora: &mut FloraLayer| {
            for _ in 0..500 {
                flora.update(&mut ports, &mut TileInbox::new(), eye, &Hills);
                if flora.waiting == 0 {
                    break;
                }
            }
            flora.stats()
        };
        let whole = settle(&mut flora);
        assert!(whole.plants > 0, "{whole:?}");

        // Bring down every tree there could be.
        let cells: BTreeSet<TileId> = flora
            .drawn
            .keys()
            .filter_map(|id| id.ancestor_at(CELL_LEVEL))
            .collect();
        let mut book = DamageBook::new();
        for cell in cells {
            for number in 0..2_000 {
                let mut condition = Condition::default();
                let _ = condition.hit(1.0);
                book.set(cell, ObjectKey::new(ObjectKind::Tree, number), condition);
            }
        }
        flora.show_damage((&book, 1));
        let felled = settle(&mut flora);
        assert_eq!(felled.plants, whole.plants);
        assert!(
            felled.triangles < whole.triangles,
            "{felled:?} after {whole:?}"
        );

        flora.show_damage((&DamageBook::new(), 2));
        assert_eq!(settle(&mut flora), whole);
    }
}
