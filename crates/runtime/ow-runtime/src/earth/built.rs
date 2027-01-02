//! Streaming the built layer: buildings, roads, trees and place names.

mod own;
mod planting;

use super::footing::shade_material;
use crate::Cleared;
use crate::ClientPorts;
use crate::earth::falling::Falling;
use crate::earth::flames::{Burns, Fire};
use crate::earth::guide::{ShopSign, flat_distance_m};
use crate::earth::holidays::{Facade, Trunk};
use crate::earth::seek::PlaceSort;
use crate::earth::small::Host;
use crate::earth::split_mesh::{
    Cutting, Packing, ReadyPiece, ReadySurfaces, in_pieces, in_pieces_about, rough_m,
};
use crate::earth::sprinklers::HouseFront;
use crate::earth::tiles::{
    Built, LayerStats, Maker, Need, ProblemLog, TileContent, TileInbox, TileLayer,
};
use crate::errands::{self, BroughtMesh, Pictures};
use crate::landmarks::make_room;
use crate::opening::{Opening, Skin, open_in};
use crate::paving::{Flat, is_road_at, laid_at_m};
use crate::play::sound::{HouseWork, is_heard};
use crate::play::{inside_footprint, road_marks};
use crate::steps::{self, Act, Rest, Step};
use ow_built::*;
use ow_destruction::{Condition, DamageBook, LAMP_GLASS, ObjectKey, ObjectKind};
use ow_economy::{ShopKind, shop_name};
use ow_geo::{GeoRect, Geodetic, LocalFrame, MEAN_RADIUS_M, Quarter, TileId};
use ow_math::{DVec3, Transform, Vec3, hypot};
use ow_port_render::{
    Grain, InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshHandle, MeshPacker,
    MeshSender, Relief, RenderError, RenderPort, Rooms, Slabs, TextureData, TextureFormat,
    TextureHandle,
};
use ow_port_task::TaskId;
use ow_props::Prop;
use ow_wire::{ByteReader, ByteWriter, WireError};
use ow_world::{QualitySettings, View};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;
use std::sync::Arc;

/// The name of the layer that holds buildings, roads, trees and names.
pub const BUILT_LAYER: &str = "built";
/// Walls and roofs are matt.
const BUILDING_ROUGHNESS: f32 = 0.9;
/// Road surfaces are a little smoother than walls.
const ROAD_ROUGHNESS: f32 = 0.85;
/// The same when they are as wet as they get, how much of their colour is left then, and
/// in how many steps they get there.
const WET_ROAD_ROUGHNESS: f32 = 0.4;
const WET_ROAD_SHARE: f32 = 0.6;
const WET_STEPS: f64 = 24.0;
/// Leaves are matt.
const TREE_ROUGHNESS: f32 = 1.0;
/// How far a strong wind moves the top of a tall tree, in metres.
const TREE_SWAY_M: f32 = 0.7;
/// How near the camera a leaf may be and still be drawn, in metres.
pub(super) const LEAF_CLEAR_M: f32 = 2.1;
/// Below what alpha the picture of leaves has a gap.
pub(super) const LEAF_CUTOFF: f32 = 0.5;
/// Roads are treated as this fraction of their distance nearer than they
/// are, so that they stay on top of ground drawn with less detail than the
/// heights they were laid on.
const ROAD_DEPTH_BIAS_FRACTION: f32 = 0.003;
/// The grain of asphalt and concrete: how much darker or lighter it makes
/// them, as a share, and how far from the eye it starts to be left out and is
/// gone, in metres.
const ROAD_GRAIN: Grain = Grain {
    metres_per_uv: [1.0, 1.0],
    depth: 0.2,
    fades_m: [15.0, 60.0],
    slabs: Some(Slabs {
        from_u: PAVED_FROM_U,
        long_m: SLAB_M,
        boards_m: BOARD_M,
    }),
    bluffs: None,
    shallows: None,
};
/// The lit ground under street lamps is on top of the roads.
const POOL_DEPTH_BIAS_FRACTION: f32 = 0.0045;
/// So is the shade at the foot of walls, and the light of the lamps falls on it.
const SHADE_DEPTH_BIAS_FRACTION: f32 = 0.004;
/// The depth of walls and roofs: windows lie in them, and bricks, boards and tiles stand out.
const WALL_RELIEF: Relief = Relief {
    deep_m: ow_built::RELIEF_M,
    level: ow_built::WALL_STANDS,
    moves_m: [22.0, 32.0],
    fades_m: [45.0, 70.0],
    rooms: Some(Rooms {
        cells: [
            ow_built::PICTURE_CELLS[0] as f32,
            ow_built::PICTURE_CELLS[1] as f32,
        ],
        deep_m: 4.2,
        fades_m: [45.0, 75.0],
        varies: 0.16,
    }),
};
/// The share of the tier's tile memory the built layer may use; the terrain
/// has its own full share.
const MEMORY_SHARE: f64 = 0.5;
/// Painted posts are a little smooth.
const POST_ROUGHNESS: f32 = 0.6;
/// How brightly the brightest window shines at night, in candela per square
/// metre.
const WINDOW_CD_M2: [f32; 3] = [11.0, 11.0, 11.0];
/// How much of its own colour a lit billboard shows, whatever the light: red, green, blue and
/// how opaque it is.
const LIT_BOARD: [f32; 4] = [0.6, 0.58, 0.52, 1.0];
/// How much nearer the eye the light of a sign is taken to be than it is.
const SIGN_DEPTH_BIAS_FRACTION: f32 = 0.001;
/// How brightly a street lamp's glass shines, in candela per square metre,
/// as red, green and blue: a warm white.
const LAMP_CD_M2: [f32; 3] = [900.0, 640.0, 330.0];
/// How brightly the ground under a street lamp would shine if its light were not as thin as it is, in candela per
/// square metre, as red, green and blue.
const POOL_CD_M2: [f32; 3] = [9.0, 6.2, 3.2];
/// How far above the top of its doorway a shop's name is shown, in metres: clear of its awning,
/// which has the name on it too.
const SIGN_ABOVE_DOOR_M: f64 = 1.5;
/// The coarsest level of tiles whose buildings and trees are drawn with more
/// to them from near: coarser ones leave out what is small anyway.
const NEAR_FROM_LEVEL: u8 = 15;
/// How soon the other look of a tile is made among the jobs that wait, larger
/// first: after the tiles that are not there at all.
const LOOK_PRIORITY: f32 = 0.0;
/// The same for a tile where something has broken or a door has opened, which somebody stands at:
/// before any tile that is not there yet.
const CHANGED_PRIORITY: f32 = 1.0e8;
/// How far from the eye the edge of a tile is to be drawn so, and how far it
/// must be again to be drawn plainly, in metres.
const NEAR_M: f64 = 180.0;
const NOT_NEAR_M: f64 = 260.0;
/// How far from the eye the goods of a shop are drawn, those in its windows and those inside,
/// in metres from behind its door, and how many times farther they are kept.
const GOODS_M: [(Part, f64); 2] = [(Part::Displays, 90.0), (Part::Stock, 32.0)];
const GOODS_KEPT: f64 = 1.3;
/// How near they are models of what is sold, for each of [`GOODS_M`]; farther off they are plain
/// boxes. A shop full of models weighs a few megabytes.
const WARES_M: [f64; 2] = [16.0, 11.0];
/// How near the eye what stands along a street is always drawn with all there is to it, in
/// metres; within how far it is when a tile is drawn again for that; and beyond how far it has
/// to be drawn plainly again.
const MODELS_M: [f64; 3] = [55.0, 80.0, 110.0];
/// How far in from its door the lamp of a shop's room hangs, and how far
/// under the ceiling, in metres.
const ROOM_LAMP_IN_M: f64 = 2.4;
/// How far out from the door of a shop the light of its windows comes from, and how far over
/// its floor, in metres.
const BEFORE_WINDOWS_M: (f64, f64) = (1.5, 1.7);
const ROOM_LAMP_UNDER_CEILING_M: f64 = 0.45;
/// Farther than this from its lamp nobody is taken to be in a room, in
/// metres.
const ROOM_ACROSS_M: f64 = 60.0;
/// How much farther off the lamps of another storey than the eye's count as, in metres, when the
/// nearest are lit.
const OTHER_STOREY_M: f64 = 12.0;

/// The kinds of surface in a built tile, each with its own material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Buildings,
    Roads,
    Trees,
    /// What grows along the fronts of houses, only there while near.
    Hedges,
    /// The soft shade at the foot of walls, only there while near.
    Shade,
    /// What the windows of shops show, only there while near.
    Displays,
    /// What stands along the walls of shops inside, only there while at the door.
    Stock,
    /// Walls, fences and hedges, and the poles and wires that carry power.
    Barriers,
    /// The posts of the street lights, with their lamps dark.
    Posts,
    /// The benches, bins and so on nearest the eye, drawn with all there is to them.
    Models,
    /// What of those gives light after dark: the letters of signs, the glass of lanterns.
    Signs,
    /// The pictures on billboards, lit.
    Boards,
    /// The lamps of the street lights, lit.
    Lamps,
    /// The ground the street lights light.
    Pools,
}

impl Part {
    /// Whether it is only there to be seen while the street lights are on.
    fn needs_power(self) -> bool {
        matches!(self, Part::Signs | Part::Boards | Part::Lamps | Part::Pools)
    }
}

/// One part of a built tile held by the renderer.
#[derive(Debug, Clone, Copy)]
struct DrawnPart {
    part: Part,
    mesh: MeshHandle,
    instance: InstanceHandle,
    /// The same mesh with its windows lit, which takes the other's place
    /// while the lights are on.
    lit: Option<InstanceHandle>,
    /// The memory it takes, in bytes.
    bytes: u64,
}

impl DrawnPart {
    /// Shows or hides it, by whether its tile is to be seen and whether the
    /// lights are on.
    fn show(&self, render: &mut dyn RenderPort, visible: bool, lights_on: bool) {
        let plain = if self.lit.is_some() {
            !lights_on
        } else {
            lights_on || !self.part.needs_power()
        };
        let _ = render.set_instance_visible(self.instance, visible && plain);
        if let Some(lit) = self.lit {
            let _ = render.set_instance_visible(lit, visible && lights_on);
        }
    }

    fn release(&self, render: &mut dyn RenderPort) {
        for instance in std::iter::once(self.instance).chain(self.lit) {
            let _ = render.despawn_instance(instance);
        }
        let _ = render.destroy_mesh(self.mesh);
    }
}

/// Which shops' goods are drawn, by the places of their buildings in the tile's list, and the
/// walls and windows that were broken then.
#[derive(Debug, Clone, Default, PartialEq)]
struct ShownGoods {
    shops: Vec<u32>,
    /// Those near enough for models of what they sell.
    near: Vec<u32>,
    breached: Breached,
}

/// The buildings of a tile as they stand.
pub(crate) struct Walls<'a> {
    pub(crate) buildings: &'a [Building],
    pub(crate) places: &'a [Place],
    breached: &'a Breached,
}

impl Walls<'_> {
    /// The wall sections knocked out of the building at a place in the list, one bit each.
    pub(crate) fn lost(&self, index: u32) -> u64 {
        self.breached.lost(index)
    }

    /// The buildings with any wall section knocked out, with those sections.
    pub(crate) fn walls_lost(&self) -> &[(u32, u64)] {
        &self.breached.walls
    }
}

/// One built tile held by the renderer.
pub(crate) struct DrawnBuilt {
    /// Where its power comes from.
    quarter: Quarter,
    parts: Vec<DrawnPart>,
    /// What players have changed of it.
    changed: Changed,
    /// The tile's trees, kept so that they can be drawn again when one
    /// comes down or is put back.
    trees: Arc<Vec<Tree>>,
    /// The same as the map has them, where some of them are young.
    mapped_trees: Option<Arc<Vec<Tree>>>,
    /// Which count of the grove they are as.
    grown: u64,
    /// The trees not drawn as they grew, by their place in the tile's
    /// list, with how each is drawn.
    felled: Vec<(u32, TreeLook)>,
    /// The day of the year its trees and gardens are drawn on, and the last one on which they
    /// were found to look as they are drawn.
    day: f64,
    day_checked: f64,
    /// The tile's buildings and the places in them, kept so that they
    /// can be drawn again when a wall is knocked out or put back.
    buildings: Arc<Vec<Building>>,
    places: Arc<Vec<Place>>,
    /// What stands along the tile's streets and on its roofs, kept for the
    /// landing places among it.
    standing: Arc<Vec<ow_built::Standing>>,
    areas: Arc<Vec<PavedArea>>,
    /// What stands on its floating docks.
    afloat: Arc<[DockThing]>,
    /// The cranes over its building sites.
    cranes: Vec<SiteCrane>,
    /// Whether the buildings and the trees are drawn as they look from
    /// among them.
    near: bool,
    /// The size of its file, in bytes.
    file_bytes: u64,
    /// The buildings whose shops' goods are drawn, for each of [`GOODS_M`].
    goods: [ShownGoods; 2],
    /// The tile's street lights.
    lights: Arc<Vec<StreetLight>>,
    /// What else stands along the streets.
    fittings: Arc<Vec<Fitting>>,
    /// The numbers of those drawn with all there is to them, in order.
    modelled: Vec<u32>,
    /// The signs with the names of its streets.
    street_names: Arc<RoadSigns>,
    /// The tile with nothing but its barriers, poles and wires.
    lines: BuiltTile,
    /// The numbers of all of these that are down.
    lights_down: Vec<u32>,
    /// The numbers of the street lights whose lamps are broken.
    lamps_out: Vec<u32>,
    /// The buildings with wall sections knocked out, by their place in
    /// the tile's list, with the sections as one bit each.
    breached: Breached,
    /// The same as they are to be drawn next, when that has changed since.
    wanted: Option<Breached>,
    /// What is gone from its rooms: see [`lost_in_rooms`].
    rooms_lost: Vec<(u32, u64)>,
    /// Whether its trees are to be drawn again.
    replant: bool,
    /// What is left of the buildings that have come down.
    ruins: Ruins,
    labels: Vec<Label>,
    /// Where its streets cross, for what stops are called.
    crossroads: Vec<ow_built::Crossroads>,
    /// The tile's roads, kept for the map; emptied for tiles coarser than
    /// the finest, which repeat the same roads with less detail.
    roads: Arc<Vec<Road>>,
    /// The least rectangle that holds every point of those roads, when
    /// there are any.
    roads_extent: Option<GeoRect>,
    /// The same of each of them alone, in their order.
    road_extents: Vec<Option<GeoRect>>,
    /// The holes in the streets.
    potholes: Vec<Pothole>,
    /// The least rectangle that holds every corner of its buildings, when there are any.
    buildings_extent: Option<GeoRect>,
    /// The same for each of them.
    building_extents: Vec<Option<GeoRect>>,
    /// The names of the tile's shops, over their doors.
    signs: Vec<ShopSign>,
    /// Those of its shops that are being fitted out to open soon: a place in the doorway of each,
    /// in Earth-centred metres.
    fitted_out: Vec<DVec3>,
    /// The awnings over its shops, its balconies, and the parasols over its tables.
    awnings: Awnings,
    /// The rooms of its shops.
    rooms: Vec<Room>,
    /// Those of the houses whose doors stand open.
    home_rooms: Vec<Room>,
    /// The machines that hum in its shops, its halls and those houses.
    machines: Vec<Machine>,
    /// The fronts of its houses.
    fronts: Vec<HouseFront>,
    /// The walls their front doors are in.
    facades: Vec<Facade>,
    /// Where its houses put their bins out.
    bins: Vec<KerbBins>,
    /// Its escalators.
    escalators: Vec<Escalator>,
}

/// The pictures every built tile shows some of.
struct Drawings {
    walls: Pictures,
    leaves: Pictures,
    boards: Pictures,
    /// Those of walls while the renderer is given one in a frame: what is left, the next last,
    /// and what it has. They are by far the largest.
    walls_left: Vec<TextureData>,
    walls_given: Vec<TextureHandle>,
}

impl Default for Drawings {
    fn default() -> Self {
        Self {
            walls: Pictures::of(errands::WALLS),
            leaves: Pictures::of(errands::LEAVES),
            boards: Pictures::of(errands::CLADDING),
            walls_left: Vec::new(),
            walls_given: Vec::new(),
        }
    }
}

/// How built tiles are built. The materials are shared by every tile
/// and made on first use.
#[derive(Default)]
pub(crate) struct BuiltContent {
    buildings: Option<MaterialHandle>,
    /// The same with the windows lit, and the pictures of both.
    lit_buildings: Option<MaterialHandle>,
    facade: Option<[TextureHandle; 3]>,
    /// The pictures before the renderer has them.
    pictures: Drawings,
    /// The picture of leaves.
    leaves: Option<TextureHandle>,
    /// The picture of what covers fences and walls, and the material with it.
    cladding: Option<TextureHandle>,
    barriers: Option<MaterialHandle>,
    roads: Option<MaterialHandle>,
    trees: Option<MaterialHandle>,
    posts: Option<MaterialHandle>,
    lamps: Option<MaterialHandle>,
    pools: Option<MaterialHandle>,
    shade: Option<MaterialHandle>,
    boards: Option<MaterialHandle>,
    signs: Option<MaterialHandle>,
    /// Whether the street lights are on, but for the quarters that have no power.
    lit: bool,
    dark: BTreeSet<Quarter>,
    /// How wet the streets look, 0 to 1.
    wet: f32,
    /// The day of the year, as trees and gardens show it.
    day: f64,
    /// What the server has said is not as built; tiles are built to it.
    damage: DamageBook,
    /// The large buildings that have come down in whole or in part, by their finest tile and
    /// their place in it, as far as those tiles have been seen.
    large_ruins: BTreeMap<(TileId, u32), Building>,
    /// The blocks that something drawn on its own stands in place of.
    cleared: Vec<Cleared>,
    /// What players have changed of the map.
    changes: Arc<Changes>,
}

/// The base colour and the roughness of streets that are so wet, 0 to 1.
fn road_look(wet: f32) -> ([f32; 4], f32) {
    let bright = 1.0 + (WET_ROAD_SHARE - 1.0) * wet;
    let roughness = ROAD_ROUGHNESS + (WET_ROAD_ROUGHNESS - ROAD_ROUGHNESS) * wet;
    ([bright, bright, bright, 1.0], roughness)
}

/// How far into a flat top someone's feet may be and still stand on it, in
/// metres.
const FOOTING_M: f64 = 0.5;

/// The highest flat top, such as a pier's deck, under feet at `feet_m`
/// metres above the ellipsoid.
fn flat_top_under(
    buildings: &[Building],
    latitude_rad: f64,
    longitude_rad: f64,
    feet_m: f64,
) -> Option<f64> {
    let at = (longitude_rad.to_degrees(), latitude_rad.to_degrees());
    buildings
        .iter()
        .filter(|building| matches!(building.roof, Roof::Flat | Roof::Deck))
        .map(|building| (f64::from(building.base_m + building.height_m), building))
        .filter(|(top_m, _)| *top_m <= feet_m + FOOTING_M)
        .filter(|(_, building)| {
            let corners: Vec<(f64, f64)> = building
                .footprint
                .iter()
                .map(|corner| (corner.longitude_deg, corner.latitude_deg))
                .collect();
            inside_footprint(&corners, at)
        })
        .map(|(top_m, _)| top_m)
        .max_by(f64::total_cmp)
}

/// How far a sloping roof goes out past its walls, how thick it is there, and in what steps along
/// a line one is looked for, in metres. A line too long for that many steps takes longer ones.
const OVERHANGS_M: f64 = 0.45;
/// More than anything hangs out over a street from the building it is part of, in metres.
const HANGS_OUT_M: f64 = 20.0;
const EAVES_THICK_M: f64 = 0.3;
const ROOF_STEP_M: f64 = 0.15;
const MOST_ROOF_STEPS: f64 = 200.0;

/// A sloping roof as what is looked past it takes it to be: it goes up from all its walls alike
/// as far as it rises.
struct Slopes<'a> {
    corners: &'a [(f64, f64)],
    rise_m: f64,
    /// How much it rises for each metre from its walls.
    slope: f64,
    /// The least and the most east and north that anything of it is.
    from: (f64, f64),
    to: (f64, f64),
}

impl<'a> Slopes<'a> {
    fn of(corners: &'a [(f64, f64)], rise_m: f64) -> Self {
        let next = corners.iter().cycle().skip(1);
        let longest_m = corners
            .iter()
            .zip(next)
            .map(|(a, b)| ow_math::hypot(b.0 - a.0, b.1 - a.1))
            .fold(0.1, f64::max);
        let area_m2 = ow_math::polygon::signed_area_m2(corners).abs();
        // Half as wide as the building is where it is a plain rectangle.
        let half_m = (area_m2 / longest_m / 2.0).max(0.5);
        Self {
            corners,
            rise_m,
            slope: rise_m / half_m,
            from: corners.iter().fold((f64::MAX, f64::MAX), |least, at| {
                (
                    least.0.min(at.0 - OVERHANGS_M),
                    least.1.min(at.1 - OVERHANGS_M),
                )
            }),
            to: corners.iter().fold((f64::MIN, f64::MIN), |most, at| {
                (
                    most.0.max(at.0 + OVERHANGS_M),
                    most.1.max(at.1 + OVERHANGS_M),
                )
            }),
        }
    }

    /// Whether a place so many metres over the top of the walls is in the roof.
    fn holds(&self, at: (f64, f64), over_m: f64) -> bool {
        if over_m > self.rise_m || over_m < -self.slope * OVERHANGS_M - EAVES_THICK_M {
            return false;
        }
        // Most steps of a long look are beside the house.
        if !(self.from.0..=self.to.0).contains(&at.0) || !(self.from.1..=self.to.1).contains(&at.1)
        {
            return false;
        }
        let next = self.corners.iter().cycle().skip(1);
        let edge_m = self
            .corners
            .iter()
            .zip(next)
            .map(|(a, b)| {
                let (a, b) = ((a.0 - at.0, a.1 - at.1), (b.0 - at.0, b.1 - at.1));
                let way = (b.0 - a.0, b.1 - a.1);
                let length_2 = (way.0 * way.0 + way.1 * way.1).max(1e-9);
                let t = (-(a.0 * way.0 + a.1 * way.1) / length_2).clamp(0.0, 1.0);
                ow_math::hypot(a.0 + way.0 * t, a.1 + way.1 * t)
            })
            .fold(f64::MAX, f64::min);
        if inside_footprint(self.corners, at) {
            (0.0..=(edge_m * self.slope).min(self.rise_m)).contains(&over_m)
        } else {
            let top_m = -edge_m * self.slope;
            edge_m < OVERHANGS_M && (top_m - EAVES_THICK_M..=top_m).contains(&over_m)
        }
    }

    /// Which share of the way that goes so far east, north and up it is met, for one that begins
    /// so many metres over the top of the walls, if it is and the way does not begin in it.
    fn met(&self, (east, north, up): (f64, f64, f64), from_m: f64) -> Option<f64> {
        let length_m = (east * east + north * north + up * up).sqrt();
        let steps = (length_m / ROOF_STEP_M).ceil().clamp(1.0, MOST_ROOF_STEPS);
        let is_in = |step: u32| {
            let share = f64::from(step) / steps;
            self.holds((east * share, north * share), from_m + up * share)
        };
        if is_in(0) {
            return None;
        }
        let step = (1..=steps as u32).find(|step| is_in(*step))?;
        Some(f64::from(step - 1) / steps)
    }
}

/// A straight line over the map, to pass over quickly what lies beside it. The box round a long
/// one that goes slanting over the streets holds hundreds of houses, and the line meets ten.
struct Line {
    /// Somewhere on it, in radians east and north.
    from: (f64, f64),
    /// How much farther east or north on the map goes how much over to its left.
    across: (f64, f64),
    /// How far beside it a roof may hang over, in the same measure.
    spare: f64,
}

impl Line {
    fn between(from: Geodetic, to: Geodetic) -> Self {
        // East counts for less than north the farther one is from the equator.
        let narrow = from.latitude_rad.cos();
        let east = (to.longitude_rad - from.longitude_rad) * narrow;
        let north = to.latitude_rad - from.latitude_rad;
        // Twice what is needed, for the ground is not quite a ball.
        let spare_rad = 2.0 * OVERHANGS_M / ow_geo::MEAN_RADIUS_M;
        Self {
            from: (from.longitude_rad, from.latitude_rad),
            across: (-north * narrow, east),
            spare: ow_math::hypot(east, north) * spare_rad,
        }
    }

    /// Whether anything in a rectangle may be on it: not when all of it lies to one side.
    fn may_meet(&self, rect: &GeoRect) -> bool {
        let over = |east: f64, north: f64| {
            (east - self.from.0) * self.across.0 + (north - self.from.1) * self.across.1
        };
        let corners = [
            over(rect.west_rad, rect.south_rad),
            over(rect.east_rad, rect.south_rad),
            over(rect.west_rad, rect.north_rad),
            over(rect.east_rad, rect.north_rad),
        ];
        !(corners.iter().all(|over| *over > self.spare)
            || corners.iter().all(|over| *over < -self.spare))
    }
}

/// How far from `from` towards `to` the first wall or roof of a building
/// is, in metres, when the line meets one. Of a deck only its slab counts:
/// it is open underneath.
fn wall_between<'a>(
    buildings: impl IntoIterator<Item = &'a Building>,
    from: Geodetic,
    to: Geodetic,
) -> Option<f64> {
    let flat = Flat::around(from);
    let (east, north) = flat.of(GeoPoint {
        longitude_deg: to.longitude_rad.to_degrees(),
        latitude_deg: to.latitude_rad.to_degrees(),
    });
    let up = to.height_m - from.height_m;
    let mut nearest: Option<f64> = None;
    let mut meet = |share: f64| {
        if (0.0..=1.0).contains(&share) && nearest.is_none_or(|nearest| share < nearest) {
            nearest = Some(share);
        }
    };
    for building in buildings {
        let is_deck = building.roof == Roof::Deck;
        let base_m = f64::from(building.base_m);
        let top_m = base_m + f64::from(building.height_m);
        let rise_m = match building.roof {
            Roof::Flat | Roof::Deck => 0.0,
            Roof::Gabled | Roof::Hipped | Roof::Pyramid => f64::from(building.roof_height_m),
        };
        if from.height_m.min(to.height_m) > top_m + rise_m
            || is_deck && from.height_m.max(to.height_m) < base_m
        {
            continue;
        }
        let over_m = if rise_m > 0.0 { OVERHANGS_M } else { 0.0 };
        // Nothing of it is on the line when it all lies to one side. Most
        // buildings do, so nothing is kept of them, and the look ends at the
        // first corners that show the building is not aside.
        let mut aside = [true; 4];
        for at in &building.footprint {
            let (e, n) = flat.of(*at);
            aside[0] &= e < east.min(0.0) - over_m;
            aside[1] &= e > east.max(0.0) + over_m;
            aside[2] &= n < north.min(0.0) - over_m;
            aside[3] &= n > north.max(0.0) + over_m;
            if aside == [false; 4] {
                break;
            }
        }
        if aside.contains(&true) {
            continue;
        }
        let corners: Vec<(f64, f64)> = building.footprint.iter().map(|at| flat.of(*at)).collect();
        let next = corners.iter().cycle().skip(1);
        let mut meet_wall = |a: (f64, f64), b: (f64, f64), heights_m: RangeInclusive<f64>| {
            let (along_e, along_n) = (b.0 - a.0, b.1 - a.1);
            let across = east * along_n - north * along_e;
            if across == 0.0 {
                return;
            }
            let share = (a.0 * along_n - a.1 * along_e) / across;
            let on_wall = (a.0 * north - a.1 * east) / across;
            if (0.0..=1.0).contains(&on_wall) && heights_m.contains(&(from.height_m + up * share)) {
                meet(share);
            }
        };
        for (wall, (a, b)) in corners.iter().zip(next).enumerate() {
            let over_base_m = if building.courts.is_empty() {
                building.height_m.into()
            } else {
                building.wall_top_m(wall)
            };
            meet_wall(*a, *b, base_m..=base_m + over_base_m);
        }
        // It goes on over the ways into its courts.
        let over_ways: Vec<([(f64, f64); 4], f64)> = building
            .over_ways()
            .map(|(corners, over_m)| (corners.map(|at| flat.of(at)), base_m + f64::from(over_m)))
            .collect();
        for ([a, b, c, d], low_m) in &over_ways {
            meet_wall(*a, *d, *low_m..=top_m);
            meet_wall(*c, *b, *low_m..=top_m);
        }
        if up != 0.0 {
            // Under a deck there is room, and its planks are a ceiling.
            // So there is under a house on stilts.
            let ceiling_m = (is_deck || building.stilts.is_some()).then_some(base_m);
            for level_m in std::iter::once(top_m).chain(ceiling_m) {
                let share = (level_m - from.height_m) / up;
                if inside_footprint(&corners, (east * share, north * share)) {
                    meet(share);
                }
            }
            for (corners, low_m) in &over_ways {
                for level_m in [*low_m, top_m] {
                    let share = (level_m - from.height_m) / up;
                    if inside_footprint(corners, (east * share, north * share)) {
                        meet(share);
                    }
                }
            }
        }
        if rise_m > 0.0 {
            let slopes = Slopes::of(&corners, rise_m);
            if let Some(share) = slopes.met((east, north, up), from.height_m - top_m) {
                meet(share);
            }
        }
    }
    nearest.map(|share| share * (east * east + north * north + up * up).sqrt())
}

/// A tree more burnt than this, 0 to 1, when it lost the last of its
/// strength was burnt down, not knocked down.
const BURNT_DOWN_ABOVE: f32 = 0.5;

/// The limbs that a tree which stands has lost, one bit for each.
fn limbs_lost(condition: &Condition) -> u8 {
    let limbs = 0..TREE_LIMBS as u32;
    limbs.fold(0, |lost, limb| {
        lost | u8::from(condition.wall_is_lost(limb)) << limb
    })
}

/// Whether a tree that is drawn so stands and is green.
fn is_green(look: TreeLook) -> bool {
    matches!(look, TreeLook::Standing | TreeLook::Torn(_))
}

/// The trees of a tile that are not drawn as they grew, in the order of
/// their places in the tile's list, with how each is drawn: on fire,
/// burnt to a black trunk, or felled to a stump.
fn felled_in(damage: &DamageBook, id: TileId) -> Vec<(u32, TreeLook)> {
    damage.tile(id).map_or_else(Vec::new, |tile| {
        tile.iter()
            .filter(|(key, _)| key.kind == ObjectKind::Tree)
            .filter_map(|(key, condition)| {
                let look = if condition.burning {
                    TreeLook::Burning
                } else if !condition.is_destroyed() {
                    let limbs = limbs_lost(&condition);
                    return (limbs != 0).then_some((key.index, TreeLook::Torn(limbs)));
                } else if condition.burnt > BURNT_DOWN_ABOVE {
                    TreeLook::Charred
                } else {
                    TreeLook::Stump
                };
                Some((key.index, look))
            })
            .collect()
    })
}

/// The numbers of the street lights of a tile that are down, in order.
fn lights_down_in(damage: &DamageBook, id: TileId) -> Vec<u32> {
    damage.tile(id).map_or_else(Vec::new, |tile| {
        tile.iter()
            .filter(|(key, condition)| key.kind == ObjectKind::Prop && condition.is_destroyed())
            .map(|(key, _)| key.index)
            .filter(|number| !is_a_pile(*number) && room_thing(*number).is_none())
            .collect()
    })
}

/// The numbers of the street lights of a tile whose lamps are broken, in
/// order.
fn lamps_out_in(damage: &DamageBook, id: TileId) -> Vec<u32> {
    damage.tile(id).map_or_else(Vec::new, |tile| {
        tile.iter()
            .filter(|(key, condition)| {
                key.kind == ObjectKind::Prop
                    && room_thing(key.index).is_none()
                    && condition.wall_is_lost(LAMP_GLASS)
            })
            .map(|(key, _)| key.index)
            .collect()
    })
}

/// The meshes of a tile's street lights as they stand, each with the part
/// it is, less those that are down and the lamps that are out. What else stands along the
/// streets is with the posts, but for the things of the numbers `modelled`, which are drawn with
/// all there is to them.
fn lights_of(
    id: TileId,
    (lights, fittings): (&[StreetLight], &[Fitting]),
    (down, out): (&[u32], &[u32]),
    modelled: &[u32],
) -> [(Part, BuiltMesh); 5] {
    let mut meshes = lamps_of(id, lights, (down, out));
    add_boxes(&mut meshes.posts, fittings, down, modelled);
    let mut models = BuiltMesh::new(&BuiltTile::empty(id));
    let mut signs = BuiltMesh::new(&BuiltTile::empty(id));
    add_models((&mut models, &mut signs), fittings, down, modelled);
    [
        (Part::Posts, meshes.posts),
        (Part::Models, models),
        (Part::Signs, signs),
        (Part::Lamps, meshes.lamps),
        (Part::Pools, meshes.pools),
    ]
}

/// The street lights of those, less the ones that are down and the lamps that are out.
fn lamps_of(
    id: TileId,
    lights: &[StreetLight],
    (down, out): (&[u32], &[u32]),
) -> StreetLightMeshes {
    street_lights_meshes(
        &BuiltTile::empty(id),
        lights,
        &|number| !down.contains(&number),
        &|number| !out.contains(&number),
    )
}

/// Adds what else stands there and is not among the numbers `modelled`.
fn add_boxes(posts: &mut BuiltMesh, fittings: &[Fitting], down: &[u32], modelled: &[u32]) {
    add_fittings(posts, fittings, &|number| {
        !down.contains(&number) && modelled.binary_search(&number).is_err()
    });
}

/// Adds what is among them, with all there is to it, and what of it gives light after dark.
fn add_models(
    (models, signs): (&mut BuiltMesh, &mut BuiltMesh),
    fittings: &[Fitting],
    down: &[u32],
    modelled: &[u32],
) {
    let seen = |number: u32| !down.contains(&number) && modelled.binary_search(&number).is_ok();
    add_fitting_models(models, fittings, &seen);
    add_fitting_lights(signs, fittings, &seen);
}

/// The buildings of a tile that have holes in them or a door open, in the order of their places in
/// the tile's list.
#[derive(Debug, Clone, Default, PartialEq)]
struct Breached {
    /// The wall sections knocked out and what else their records say, as one bit each, and then
    /// the piles of piers that are gone.
    walls: Vec<(u32, u64)>,
    /// The numbers of the windows of houses and offices that are broken.
    panes: Vec<(u32, Vec<u32>)>,
    /// In a tile that shows less than there is, the large buildings that have come down in whole
    /// or in part, as they are in the finest tiles, by their places in this one's list.
    large: Vec<(u32, Building)>,
}

/// What is left of the buildings of a tile that have come down.
#[derive(Default)]
struct Ruins {
    /// The buildings that stand, and what does of those with wings down, when any has come down.
    standing: Option<Vec<Building>>,
    /// The large buildings with wings down, and which those are, one bit each.
    torn: Vec<(u32, Wings, u32)>,
}

impl Ruins {
    fn of(buildings: &[Building], breached: &Breached) -> Self {
        let all = || (0_u32..).zip(buildings);
        let torn: Vec<(u32, Wings, u32)> = all()
            .filter_map(|(index, building)| {
                let (wings, down) = wings_down(building, breached.lost(index))?;
                Some((index, wings, down))
            })
            .collect();
        let has_come = breached.has_ruins() || !torn.is_empty();
        let standing = has_come.then(|| {
            all()
                .flat_map(|(index, building)| standing_parts(building, breached.lost(index)))
                .collect()
        });
        Self { standing, torn }
    }
}

/// What a list in the order of its numbers holds for one.
fn of_number<T>(all: &[(u32, T)], number: u32) -> Option<&T> {
    let found = all
        .binary_search_by_key(&number, |(index, _)| *index)
        .ok()?;
    all.get(found).map(|(_, held)| held)
}

impl Breached {
    /// The wall sections knocked out of the building at a place in the tile's list, one bit
    /// each.
    fn lost(&self, index: u32) -> u64 {
        of_number(&self.walls, index).copied().unwrap_or(0)
    }

    /// Whether any building lies in a heap.
    fn has_ruins(&self) -> bool {
        self.walls.iter().any(|(_, record)| is_fallen(*record))
    }

    /// The broken windows of the building at a place in the tile's list.
    fn broken(&self, index: u32) -> &[u32] {
        of_number(&self.panes, index).map_or(&[], Vec::as_slice)
    }
}

/// How far apart the first corners of two pictures of one building are at most, in degrees.
const SAME_WITHIN_DEG: f64 = 0.000_3;

/// Whether two tiles show the same building, one of them with fewer corners: it stands on the
/// same height near the same place.
fn is_same(one: &Building, other: &Building) -> bool {
    let first = |it: &Building| it.footprint.first().copied();
    one.base_m == other.base_m
        && first(one).zip(first(other)).is_some_and(|(a, b)| {
            (a.longitude_deg - b.longitude_deg).abs() < SAME_WITHIN_DEG
                && (a.latitude_deg - b.latitude_deg).abs() < SAME_WITHIN_DEG
        })
}

/// What of a tile's buildings is broken or open.
fn breached_in(damage: &DamageBook, id: TileId) -> Breached {
    let mut found = Breached::default();
    for (key, condition) in damage.tile(id).into_iter().flat_map(|tile| tile.iter()) {
        if let Some((building, number)) = key.as_window() {
            match found.panes.last_mut() {
                Some((last, panes)) if *last == building => panes.push(number),
                _ => found.panes.push((building, vec![number])),
            }
        } else if key.kind == ObjectKind::Building && condition.record() != 0 {
            found.walls.push((key.index, condition.record()));
        }
    }
    let down = damage
        .tile(id)
        .into_iter()
        .flat_map(|tile| tile.iter())
        .filter(|(key, condition)| key.kind == ObjectKind::Prop && condition.is_destroyed())
        .map(|(key, _)| key.index);
    found.walls.extend(lost_piles(down));
    found
}

/// What is gone from the rooms of a tile, in the order of the numbers of its things: what has
/// been taken off the stands of shops, and what has been knocked over there and in halls. It is
/// kept apart from what of the buildings is broken, which is made again only when that changes.
fn lost_in_rooms(damage: &DamageBook, id: TileId) -> Vec<(u32, u64)> {
    let all = damage.tile(id).into_iter().flat_map(|tile| tile.iter());
    let of_rooms =
        all.filter(|(key, _)| key.kind == ObjectKind::Prop && room_thing(key.index).is_some());
    of_rooms
        .map(|(key, condition)| (key.index, condition.record()))
        .filter(|(_, record)| *record != 0)
        .collect()
}

/// Gives a mesh of streets texture coordinates in metres east and north of
/// its middle, for the grain of the surface. Pavements keep their own, which
/// go along them.
fn laid_flat(mut mesh: BuiltMesh) -> BuiltMesh {
    let frame = LocalFrame::at_ecef(mesh.center);
    let east = frame.direction_to_world(DVec3::X).as_vec3();
    let north = frame.direction_to_world(-DVec3::Z).as_vec3();
    mesh.uvs = mesh
        .positions
        .iter()
        .enumerate()
        .map(|(vertex, position)| {
            if let Some(own) = mesh.uvs.get(vertex).filter(|own| own[0] >= PAVED_FROM_U) {
                return *own;
            }
            let position = Vec3::from_array(*position);
            [position.dot(east), position.dot(north)]
        })
        .collect();
    mesh
}

/// How far a place is from the nearest edge of a tile, over the ground, in
/// metres. 0 within it.
fn away_m(id: TileId, from: Geodetic) -> f64 {
    let bounds = id.bounds();
    let past = |at: f64, low: f64, high: f64| (low - at).max(at - high).max(0.0);
    let north_m = past(from.latitude_rad, bounds.south_rad, bounds.north_rad) * MEAN_RADIUS_M;
    let east_m = past(from.longitude_rad, bounds.west_rad, bounds.east_rad)
        * MEAN_RADIUS_M
        * from.latitude_rad.cos();
    hypot(north_m, east_m)
}

/// A room people walk into from the street.
#[derive(Debug, Clone, PartialEq)]
struct Room {
    /// The building it takes up the ground floor of, by its place in the
    /// tile's list.
    building: u32,
    /// The height of its floor, in metres above the ellipsoid.
    floor_m: f64,
    /// The height of its ceiling, in the same.
    ceiling_m: f64,
    /// The height of the underside of its ceiling, in the same: over that is the next floor.
    under_m: f64,
    /// Where its lamp is, or one of them, in Earth-centred metres.
    lamp: DVec3,
    /// Where the light that falls out of its windows comes from, in the same.
    before: DVec3,
    /// Whether it only says where the door of a hall is, whose rooms are told of apart.
    is_a_door: bool,
    /// Whether it is a bar, whose light is low.
    is_a_bar: bool,
    /// The walls round it that are none of the building's outer walls.
    walls: Arc<[InnerWall]>,
}

impl Room {
    /// The room of a building behind a door of it.
    fn behind(door: &Door, building: u32) -> Self {
        Self {
            building,
            floor_m: f64::from(door.floor_m),
            ceiling_m: f64::from(door.floor_m) + ROOM_HEIGHT_M,
            under_m: f64::from(door.floor_m) + ROOM_HEIGHT_M,
            lamp: from_door(
                door,
                ROOM_LAMP_IN_M,
                ROOM_HEIGHT_M - ROOM_LAMP_UNDER_CEILING_M,
            ),
            before: from_door(door, -BEFORE_WINDOWS_M.0, BEFORE_WINDOWS_M.1),
            is_a_door: false,
            is_a_bar: false,
            walls: Arc::new([]),
        }
    }

    /// How far along the way from a place in the room to another, in Earth-centred metres, a wall
    /// inside the building is, 0 to 1, if one is in the way.
    fn wall_met(&self, from: DVec3, to: DVec3) -> Option<f64> {
        let met = self.walls.iter().filter_map(|wall| wall.met(from, to));
        met.min_by(f64::total_cmp)
    }

    /// How far along the way from a place in the room to another the ceiling is, 0 to 1, if that
    /// is higher.
    fn ceiling_met(&self, from: &Geodetic, to: &Geodetic) -> Option<f64> {
        // The eye keeps so far under it that it is not cut off, in metres.
        const CLEAR_M: f64 = 0.2;
        let up_m = to.height_m - from.height_m;
        let most_m = self.under_m - CLEAR_M;
        (up_m > 0.0 && to.height_m > most_m).then(|| ((most_m - from.height_m) / up_m).max(0.0))
    }

    /// Whether a place is in the room, given the tile's buildings.
    fn has(&self, buildings: &[Building], place: &Geodetic) -> bool {
        if !(self.floor_m..self.ceiling_m).contains(&place.height_m) {
            return false;
        }
        let Some(building) = buildings.get(self.building as usize) else {
            return false;
        };
        let at = (
            place.longitude_rad.to_degrees(),
            place.latitude_rad.to_degrees(),
        );
        // From the place itself, which keeps the sums small.
        let outline: Vec<(f64, f64)> = building
            .footprint
            .iter()
            .map(|corner| (corner.longitude_deg - at.0, corner.latitude_deg - at.1))
            .collect();
        inside_footprint(&outline, (0.0, 0.0))
    }
}

/// The place so far in from a door and so far over its floor, in metres, in Earth-centred
/// metres.
fn from_door(door: &Door, in_m: f64, up_m: f64) -> DVec3 {
    let frame = LocalFrame::at(Geodetic::from_degrees(
        door.point.latitude_deg,
        door.point.longitude_deg,
        f64::from(door.floor_m),
    ));
    frame.to_world(DVec3::new(
        door.inward_rad.sin() * in_m,
        up_m,
        -door.inward_rad.cos() * in_m,
    ))
}

/// A tile with only what its buildings are drawn from.
fn tile_of(
    id: TileId,
    buildings: Vec<Building>,
    places: &[Place],
    roads: &[Road],
    standing: &[ow_built::Standing],
    areas: &[PavedArea],
) -> BuiltTile {
    let mut tile = BuiltTile::empty(id);
    // Nets, goals and swings stand on the sports grounds and playgrounds.
    tile.areas = areas.to_vec();
    // The doors of those without a place look on the roads.
    tile.roads = roads.to_vec();
    // The landing places lie on their roofs.
    tile.standing = standing.to_vec();
    tile.buildings = buildings;
    tile.places = places.to_vec();
    tile
}

/// How far from the walls of a building what hangs on it or is said over its door is, in metres
/// at most.
const BY_RUIN_M: f64 = 2.0;

/// How far before its door a house has to have nothing built for a front yard, in metres,
/// and how far off a building is looked at for that, in degrees.
const YARD_M: [f64; 3] = [2.5, 5.0, 8.0];
const LOOKED_AT_DEG: f64 = 0.000_6;

/// The mesh of a tile's buildings, with the holes that have been knocked
/// in their walls and the front doors that stand open.
fn buildings_of(tile: &BuiltTile, breached: &Breached, near: bool) -> BuiltMesh {
    let lost = |index| breached.lost(index);
    let mut mesh = BuiltMesh::new(tile);
    for part in 0..BUILDING_PARTS {
        let broken = |index| breached.broken(index);
        add_buildings_part(&mut mesh, tile, part, &lost, &broken, near);
    }
    if near {
        add_entrances(&mut mesh, tile, &lost);
        let porches = mesh.indices.len();
        add_porches(&mut mesh, tile, &lost);
        clear_ruins(&mut mesh, porches, tile, &lost);
    }
    mesh
}

/// The pictures on a tile's billboards that are lit after dark, less those that have come
/// down with what they stood on.
fn boards_of(tile: &BuiltTile, breached: &Breached) -> BuiltMesh {
    let mut mesh = lit_billboards(tile);
    clear_ruins(&mut mesh, 0, tile, &|index| breached.lost(index));
    mesh
}

/// The buildings of a tile, with those that have come down as they are in the finest one.
fn with_ruins(buildings: &[Building], breached: &Breached) -> Vec<Building> {
    let mut all = buildings.to_vec();
    for (index, building) in &breached.large {
        if let Some(own) = all.get_mut(*index as usize) {
            own.clone_from(building);
        }
    }
    all
}

/// How far beyond its walls what belongs to an open house reaches, in metres.
const ABOUT_A_HOME_M: f64 = 1.0;

/// Where the houses of a tile are whose front doors stand open, in Earth-centred metres, and how
/// far about there each reaches, in metres.
fn open_homes(tile: &BuiltTile, breached: &Breached) -> Vec<(DVec3, f64)> {
    let is_open = |(_, lost): &&(u32, u64)| door_steps(*lost).is_some();
    let open = breached.walls.iter().filter(is_open);
    open.filter_map(|(index, _)| {
        let house = tile.buildings.get(*index as usize)?;
        let middle_m = f64::from(house.base_m) + f64::from(house.height_m) / 2.0;
        let corners = house.footprint.iter();
        let corners: Vec<DVec3> = corners
            .map(|corner| {
                Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, middle_m)
                    .to_ecef()
            })
            .collect();
        let sum = corners.iter().fold(DVec3::ZERO, |sum, at| sum + *at);
        let middle = sum / corners.len().max(1) as f64;
        let wide_m = corners.iter().map(|at| at.distance(middle));
        let wide_m = wide_m.fold(0.0, f64::max);
        let high_m = f64::from(house.height_m) / 2.0;
        Some((middle, hypot(wide_m, high_m) + ABOUT_A_HOME_M))
    })
    .collect()
}

/// The rooms of a tile's houses whose front doors stand open and of its halls, once for each of
/// their lamps.
fn home_rooms(tile: &BuiltTile, breached: &Breached) -> Vec<Room> {
    let is_open = |(_, lost): &(u32, u64)| door_steps(*lost).is_some();
    let has_halls = tile.places.iter().any(|place| place.hall().is_some());
    if !has_halls && !breached.walls.iter().any(is_open) {
        return Vec::new();
    }
    let rooms = ow_built::home_rooms(tile, &|index| breached.lost(index));
    let mut found = Vec::new();
    for (index, room) in rooms.iter().enumerate() {
        // Whoever is on the stairs between two storeys is indoors too.
        let above = rooms
            .get(index + 1)
            .filter(|above| above.building == room.building && above.floor_m > room.floor_m);
        let ceiling_m = above.map_or(room.ceiling_m, |above| above.floor_m);
        let walls: Arc<[InnerWall]> = room.walls.as_slice().into();
        found.extend(room.lamps.iter().map(|lamp| Room {
            building: room.building,
            floor_m: room.floor_m,
            ceiling_m,
            under_m: room.ceiling_m,
            lamp: *lamp,
            before: *lamp,
            is_a_door: false,
            is_a_bar: false,
            walls: walls.clone(),
        }));
    }
    found
}

/// The machines that hum in a tile's shops, its halls and the houses that are open.
fn machines_of(tile: &BuiltTile, breached: &Breached) -> Vec<Machine> {
    ow_built::machines(tile, &|index| breached.lost(index), &|place| {
        wares_of(place.kind)
    })
}

/// Whether there is room for a front yard before a house, and not another's wall.
fn has_a_yard(front: &HouseFront, buildings: &[Building]) -> bool {
    let frame = LocalFrame::at(front.door);
    let (sin, cos) = front.faces_rad.sin_cos();
    let ahead = YARD_M.map(|out_m| {
        let at = Geodetic::from_ecef(frame.to_world(DVec3::new(sin * out_m, 0.0, -cos * out_m)));
        (at.longitude_deg(), at.latitude_deg())
    });
    !buildings.iter().any(|building| {
        let is_near = building.footprint.first().is_some_and(|corner| {
            (corner.latitude_deg - front.door.latitude_deg()).abs() < LOOKED_AT_DEG
                && (corner.longitude_deg - front.door.longitude_deg()).abs() < LOOKED_AT_DEG
        });
        is_near && {
            let corners: Vec<(f64, f64)> = building
                .footprint
                .iter()
                .map(|corner| (corner.longitude_deg, corner.latitude_deg))
                .collect();
            ahead.iter().any(|at| inside_footprint(&corners, *at))
        }
    })
}

/// Pictures that could not be had are the renderer's to report.
fn drawn<T>(pictures: Option<T>) -> Result<T, RenderError> {
    pictures.ok_or_else(|| RenderError::InvalidData("a picture could not be drawn".to_owned()))
}

/// How the tree at a place in a tile's list is drawn.
fn look_of(felled: &[(u32, TreeLook)], index: u32) -> TreeLook {
    felled
        .binary_search_by_key(&index, |(index, _)| *index)
        .ok()
        .and_then(|found| felled.get(found))
        .map_or(TreeLook::Standing, |(_, look)| *look)
}

/// The mesh of a tile's trees, with the ones that are not as they grew
/// drawn as they are, and without leaves inside of the tile's buildings.
fn trees_of(
    id: TileId,
    (trees, buildings): (&[Tree], &[Building]),
    felled: &[(u32, TreeLook)],
    (near, day): (bool, f64),
) -> BuiltMesh {
    let mut tile = BuiltTile::empty(id);
    tile.trees = trees.to_vec();
    let look = |index| look_of(felled, index);
    if near {
        tile.buildings = buildings.to_vec();
        trees_look_as(&tile, &look, day)
    } else {
        trees_mesh_as(&tile, &look, day)
    }
}

impl BuiltContent {
    /// What is not as built in a tile now.
    fn damaged(&self, id: TileId) -> Damaged {
        Damaged {
            day: self.day,
            felled: felled_in(&self.damage, id),
            breached: breached_in(&self.damage, id),
            lights_down: lights_down_in(&self.damage, id),
            lamps_out: lamps_out_in(&self.damage, id),
        }
    }

    /// What of the buildings of a tile that is held is broken or open. Large ones that have come
    /// down in a finer tile have in this one as well.
    fn breached(&self, id: TileId, buildings: &[Building]) -> Breached {
        let mut found = breached_in(&self.damage, id);
        for ((tile, index), ruin) in &self.large_ruins {
            if tile.level <= id.level || tile.ancestor_at(id.level) != Some(id) {
                continue;
            }
            let object = ObjectKey::new(ObjectKind::Building, *index);
            let record = self.damage.condition(*tile, object).record();
            let here = (0_u32..).zip(buildings).find(|(_, one)| is_same(one, ruin));
            if let Some((here, _)) = here.filter(|_| record != 0) {
                found.walls.push((here, record));
                found.large.push((here, ruin.clone()));
            }
        }
        found.walls.sort_unstable_by_key(|(index, _)| *index);
        found
    }

    /// Keeps the large buildings of a tile that have come down in whole or in part, for the
    /// tiles that show the same with less to them, and forgets those that have been built again.
    fn note_ruins(&mut self, id: TileId, buildings: &[Building]) {
        let Some(damage) = self.damage.tile(id) else {
            self.large_ruins.retain(|(tile, _), _| *tile != id);
            return;
        };
        let mut down: BTreeMap<(TileId, u32), Building> = BTreeMap::new();
        for (key, condition) in damage.iter() {
            let building = buildings.get(key.index as usize);
            let building = building.filter(|_| key.kind == ObjectKind::Building);
            let record = condition.record();
            if let Some(building) = building.filter(|building| {
                is_fallen(record) && is_large(building) || has_wings_down(building, record)
            }) {
                down.insert((id, key.index), building.clone());
            }
        }
        self.large_ruins.retain(|(tile, _), _| *tile != id);
        self.large_ruins.append(&mut down);
    }

    /// The pictures of walls: their colour, the light of their windows, and how rough
    /// each place is.
    fn facade(&mut self, render: &mut dyn RenderPort) -> Result<[TextureHandle; 3], RenderError> {
        loop {
            if let Some(handles) = self.facade {
                return Ok(handles);
            }
            self.give_wall_picture(render)?;
        }
    }

    /// Gives the renderer the next of the pictures of walls: what they are made of, how they
    /// are lit and how rough they are.
    fn give_wall_picture(&mut self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        const FORMATS: [TextureFormat; 3] = [
            TextureFormat::Rgba8Srgb,
            TextureFormat::Rgba8Srgb,
            TextureFormat::Rgba8Linear,
        ];
        let Drawings {
            walls,
            walls_left,
            walls_given,
            ..
        } = &mut self.pictures;
        if walls_left.is_empty() {
            walls_given.clear();
            *walls_left = drawn(walls.take(FORMATS))?.into_iter().rev().collect();
        }
        if let Some(next) = walls_left.pop() {
            walls_given.push(render.create_texture(next)?);
        }
        self.facade = walls_given.as_slice().try_into().ok();
        Ok(())
    }

    /// The picture of leaves, with gaps between them.
    fn leaf_picture(&mut self, render: &mut dyn RenderPort) -> Result<TextureHandle, RenderError> {
        if let Some(handle) = self.leaves {
            return Ok(handle);
        }
        let [picture] = drawn(self.pictures.leaves.take([TextureFormat::Rgba8Srgb]))?;
        let handle = render.create_texture(picture)?;
        self.leaves = Some(handle);
        Ok(handle)
    }

    /// The picture of boards, plaster and clipped leaves.
    fn cladding(&mut self, render: &mut dyn RenderPort) -> Result<TextureHandle, RenderError> {
        if let Some(handle) = self.cladding {
            return Ok(handle);
        }
        let [picture] = drawn(self.pictures.boards.take([TextureFormat::Rgba8Srgb]))?;
        let handle = render.create_texture(picture)?;
        self.cladding = Some(handle);
        Ok(handle)
    }

    /// The material of buildings whose windows are lit.
    fn lit_material(&mut self, render: &mut dyn RenderPort) -> Result<MaterialHandle, RenderError> {
        if let Some(handle) = self.lit_buildings {
            return Ok(handle);
        }
        let [color, light, rough] = self.facade(render)?;
        let handle = render.create_material(MaterialDesc {
            base_color_texture: Some(color),
            roughness: BUILDING_ROUGHNESS,
            roughness_texture: Some(rough),
            relief: Some(WALL_RELIEF),
            emissive: WINDOW_CD_M2,
            emissive_texture: Some(light),
            ..MaterialDesc::default()
        })?;
        self.lit_buildings = Some(handle);
        Ok(handle)
    }

    /// Whether the lamps and windows of a quarter shine.
    fn is_lit(&self, quarter: Quarter) -> bool {
        self.lit && !self.dark.contains(&quarter)
    }

    fn material(
        &mut self,
        render: &mut dyn RenderPort,
        part: Part,
    ) -> Result<MaterialHandle, RenderError> {
        let walls = match part {
            Part::Buildings | Part::Displays | Part::Stock => Some(self.facade(render)?),
            _ => None,
        };
        let leaves = match part {
            Part::Trees | Part::Hedges => Some(self.leaf_picture(render)?),
            _ => None,
        };
        let cladding = match part {
            Part::Barriers => Some(self.cladding(render)?),
            _ => None,
        };
        let picture = |number: usize| walls.and_then(|walls| walls.get(number).copied());
        let road = road_look(self.wet);
        let (slot, desc) = match part {
            Part::Buildings | Part::Displays | Part::Stock => (
                &mut self.buildings,
                MaterialDesc {
                    base_color_texture: picture(0),
                    roughness: BUILDING_ROUGHNESS,
                    roughness_texture: picture(2),
                    relief: Some(WALL_RELIEF),
                    ..MaterialDesc::default()
                },
            ),
            Part::Roads => (
                &mut self.roads,
                MaterialDesc {
                    base_color: road.0,
                    roughness: road.1,
                    grain: Some(ROAD_GRAIN),
                    depth_bias_fraction: ROAD_DEPTH_BIAS_FRACTION,
                    ..MaterialDesc::default()
                },
            ),
            Part::Trees | Part::Hedges => (
                &mut self.trees,
                MaterialDesc {
                    base_color_texture: leaves,
                    alpha_cutoff: LEAF_CUTOFF,
                    roughness: TREE_ROUGHNESS,
                    sway_m: TREE_SWAY_M,
                    clear_within_m: LEAF_CLEAR_M,
                    // Fronds are seen from below as well.
                    double_sided: true,
                    ..MaterialDesc::default()
                },
            ),
            Part::Barriers => (
                &mut self.barriers,
                MaterialDesc {
                    base_color_texture: cladding,
                    roughness: POST_ROUGHNESS,
                    ..MaterialDesc::default()
                },
            ),
            Part::Posts | Part::Models => (
                &mut self.posts,
                MaterialDesc {
                    roughness: POST_ROUGHNESS,
                    ..MaterialDesc::default()
                },
            ),
            Part::Boards => (
                &mut self.boards,
                MaterialDesc {
                    base_color: LIT_BOARD,
                    unlit: true,
                    ..MaterialDesc::default()
                },
            ),
            Part::Signs => (
                &mut self.signs,
                MaterialDesc {
                    unlit: true,
                    depth_bias_fraction: SIGN_DEPTH_BIAS_FRACTION,
                    ..MaterialDesc::default()
                },
            ),
            Part::Lamps => (
                &mut self.lamps,
                MaterialDesc {
                    emissive: LAMP_CD_M2,
                    ..MaterialDesc::default()
                },
            ),
            Part::Shade => (&mut self.shade, shade_material(SHADE_DEPTH_BIAS_FRACTION)),
            Part::Pools => (
                &mut self.pools,
                MaterialDesc {
                    base_color: [0.0, 0.0, 0.0, 1.0],
                    emissive: POOL_CD_M2,
                    roughness: 1.0,
                    alpha_blend: true,
                    depth_bias_fraction: POOL_DEPTH_BIAS_FRACTION,
                    ..MaterialDesc::default()
                },
            ),
        };
        if let Some(handle) = *slot {
            return Ok(handle);
        }
        let handle = render.create_material(desc)?;
        *slot = Some(handle);
        Ok(handle)
    }

    fn add_part(
        &mut self,
        render: &mut dyn RenderPort,
        part: Part,
        piece: ReadyPiece,
        drawn: &mut DrawnBuilt,
    ) -> Result<(), RenderError> {
        let lit_material = match part {
            Part::Buildings => Some(self.lit_material(render)?),
            _ => None,
        };
        let material = self.material(render, part)?;
        let ReadyPiece { center, mesh } = piece;
        let bytes = mesh.bytes();
        let handle = render.create_ready_mesh(mesh)?;
        let mut place = |material: MaterialHandle| {
            render.spawn_instance(InstanceDesc {
                mesh: handle,
                material,
                transform: Transform::from_translation(center),
                casts_shadows: matches!(
                    part,
                    Part::Buildings
                        | Part::Barriers
                        | Part::Trees
                        | Part::Hedges
                        | Part::Posts
                        | Part::Models
                ),
                visible: false,
            })
        };
        let instance = match place(material) {
            Ok(instance) => instance,
            Err(error) => {
                let _ = render.destroy_mesh(handle);
                return Err(error);
            }
        };
        // Without the second one the building only stays dark at night.
        let lit = lit_material.and_then(|material| place(material).ok());
        drawn.parts.push(DrawnPart {
            part,
            mesh: handle,
            instance,
            lit,
            bytes,
        });
        Ok(())
    }

    /// Makes one part of a tile again from `mesh`, which is made ready here and now. The tile
    /// keeps its old part if the new one cannot be made.
    fn redraw_part(
        &mut self,
        render: &mut dyn RenderPort,
        which: Part,
        mesh: BuiltMesh,
        drawn: &mut DrawnBuilt,
        shown: bool,
    ) -> Result<(), RenderError> {
        self.redraw_here(render, which, in_pieces(mesh), drawn, shown)
    }

    /// The same from the pieces of a mesh.
    fn redraw_here(
        &mut self,
        render: &mut dyn RenderPort,
        which: Part,
        pieces: Vec<BuiltMesh>,
        drawn: &mut DrawnBuilt,
        shown: bool,
    ) -> Result<(), RenderError> {
        let packing = Packing::of(render.mesh_packer(), drawn.lines.id.level);
        let pieces = pieces.into_iter().filter_map(|piece| packing.ready(piece));
        self.redraw_pieces(render, which, pieces.collect(), drawn, shown)
    }

    /// The same from pieces that are ready.
    fn redraw_pieces(
        &mut self,
        render: &mut dyn RenderPort,
        which: Part,
        pieces: Vec<ReadyPiece>,
        drawn: &mut DrawnBuilt,
        shown: bool,
    ) -> Result<(), RenderError> {
        let (old, kept): (Vec<DrawnPart>, Vec<DrawnPart>) = std::mem::take(&mut drawn.parts)
            .into_iter()
            .partition(|drawn| drawn.part == which);
        drawn.parts = kept;
        let made = pieces
            .into_iter()
            .try_for_each(|piece| self.add_part(render, which, piece, drawn));
        if let Err(error) = made {
            let is_new = |drawn: &DrawnPart| drawn.part == which;
            for part in drawn.parts.iter().filter(|part| is_new(part)) {
                part.release(render);
            }
            drawn.parts.retain(|part| !is_new(part));
            drawn.parts.extend(old);
            return Err(error);
        }
        for part in old {
            part.release(render);
        }
        if shown {
            for part in drawn.parts.iter().filter(|drawn| drawn.part == which) {
                part.show(render, true, self.is_lit(drawn.quarter));
            }
        }
        Ok(())
    }

    /// Draws a tile's street lights, fences and poles again after one has come down or been
    /// put back.
    fn redraw_lights(
        &mut self,
        render: &mut dyn RenderPort,
        id: TileId,
        drawn: &mut DrawnBuilt,
        shown: bool,
    ) -> Result<(), RenderError> {
        let down = lights_down_in(&self.damage, id);
        let out = lamps_out_in(&self.damage, id);
        if down == drawn.lights_down && out == drawn.lamps_out {
            return Ok(());
        }
        let what = (drawn.lights.as_slice(), drawn.fittings.as_slice());
        for (part, mesh) in lights_of(id, what, (&down, &out), &drawn.modelled) {
            self.redraw_part(render, part, mesh, drawn, shown)?;
        }
        if down
            .iter()
            .chain(&drawn.lights_down)
            .any(|number| is_of_a_line(*number))
        {
            let mesh = barriers_mesh_as(&drawn.lines, &|number| !down.contains(&number));
            self.redraw_part(render, Part::Barriers, mesh, drawn, shown)?;
        }
        drawn.lights_down = down;
        drawn.lamps_out = out;
        Ok(())
    }

    /// Draws a tile's trees again after one has come down or been put
    /// back. The tile keeps its old trees if the new ones cannot be made.
    fn redraw_trees(
        &mut self,
        render: &mut dyn RenderPort,
        id: TileId,
        drawn: &mut DrawnBuilt,
        shown: bool,
    ) -> Result<(), RenderError> {
        let felled = felled_in(&self.damage, id);
        if felled == drawn.felled {
            return Ok(());
        }
        let mesh = trees_of(
            id,
            (&drawn.trees, &drawn.buildings),
            &felled,
            (drawn.near, drawn.day),
        );
        self.redraw_part(render, Part::Trees, mesh, drawn, shown)?;
        drawn.felled = felled;
        Ok(())
    }

    /// Draws a tile's buildings and trees with a look that has been made for
    /// them, unless what is damaged has changed since. What cannot be made
    /// stays as it is until it is drawn again. Returns the parts of buildings that come down
    /// with it.
    fn place_look(
        &mut self,
        render: &mut dyn RenderPort,
        drawn: &mut DrawnBuilt,
        shown: bool,
        look: MadeLook,
    ) -> Result<Vec<ComingDown>, RenderError> {
        if look.was != drawn.breached {
            return Ok(Vec::new());
        }
        if look.is_replanted {
            if look.day != drawn.day || look.felled != drawn.felled {
                return Ok(Vec::new());
            }
            drawn.near = look.near;
        }
        for (part, pieces) in look.ready {
            self.redraw_pieces(render, part, pieces, drawn, shown)?;
        }
        let Some(fresh) = look.fresh else {
            return Ok(Vec::new());
        };
        drawn.home_rooms = fresh.home_rooms;
        drawn.machines = fresh.machines;
        drawn.ruins = fresh.ruins;
        drawn.breached = look.breached;
        drawn.wanted = drawn.wanted.take().filter(|it| *it != drawn.breached);
        Ok(if shown { fresh.coming } else { Vec::new() })
    }

    /// Draws what stands along a tile's streets as it has been made.
    fn place_models(
        &mut self,
        render: &mut dyn RenderPort,
        drawn: &mut DrawnBuilt,
        shown: bool,
        made: MadeModels,
    ) -> Result<(), RenderError> {
        drawn.modelled = made.modelled;
        for (part, pieces) in made.ready {
            self.redraw_pieces(render, part, pieces, drawn, shown)?;
        }
        Ok(())
    }

    /// Draws a tile's buildings again after a wall has been knocked out
    /// or put back. The tile keeps its old buildings if the new ones
    /// cannot be made.
    fn redraw_buildings(
        &mut self,
        render: &mut dyn RenderPort,
        id: TileId,
        drawn: &mut DrawnBuilt,
        shown: bool,
    ) -> Result<(), RenderError> {
        let breached = self.breached(id, &drawn.buildings);
        if breached == drawn.breached {
            return Ok(());
        }
        let mut tile = tile_of(
            id,
            with_ruins(&drawn.buildings, &breached),
            &drawn.places,
            &drawn.roads,
            &drawn.standing,
            &drawn.areas,
        );
        // What stands about houses that are being built is drawn with the buildings.
        tile.changed.rebuilt.sites = drawn.changed.rebuilt.sites.clone();
        drawn.home_rooms = home_rooms(&tile, &breached);
        drawn.machines = machines_of(&tile, &breached);
        if drawn.near {
            let shade = cornice_shade_mesh(&tile, &|index| breached.lost(index));
            self.redraw_part(render, Part::Shade, shade, drawn, shown)?;
        }
        let mesh = buildings_of(&tile, &breached, drawn.near);
        let pieces = in_pieces_about(mesh, &open_homes(&tile, &breached));
        self.redraw_here(render, Part::Buildings, pieces, drawn, shown)?;
        if breached.has_ruins() || drawn.breached.has_ruins() {
            let boards = boards_of(&tile, &breached);
            self.redraw_part(render, Part::Boards, boards, drawn, shown)?;
        }
        drawn.ruins = Ruins::of(&tile.buildings, &breached);
        drawn.breached = breached;
        Ok(())
    }
}

/// The buildings and the trees of a tile as they look from among them or from
/// further off, with what was damaged when they were made.
struct MadeLook {
    near: bool,
    /// The day of the year it is made for.
    day: f64,
    felled: Vec<(u32, TreeLook)>,
    /// What was broken of the tile as it was drawn, and what is in this look.
    was: Breached,
    breached: Breached,
    /// The trees and the hedges, when they look otherwise than before.
    plants: Option<(BuiltMesh, BuiltMesh)>,
    is_replanted: bool,
    shade: BuiltMesh,
    buildings: BuiltMesh,
    /// All its surfaces in the end, in pieces that are ready for the renderer.
    ready: ReadySurfaces<Part>,
    street_names: Arc<RoadSigns>,
    /// What else there is to it when something has broken since, or been mended.
    fresh: Option<Fresh>,
}

/// What changes about a tile when something breaks in it, besides the look of its buildings.
#[derive(Default)]
struct Fresh {
    boards: Option<BuiltMesh>,
    home_rooms: Vec<Room>,
    machines: Vec<Machine>,
    ruins: Ruins,
    coming: Vec<ComingDown>,
}

impl DrawnBuilt {
    /// How to make one look of the tile, as it is damaged now.
    fn look(&self, id: TileId, near: bool, packer: MeshPacker) -> Rest<MadeLook> {
        let (trees, buildings) = (Arc::clone(&self.trees), Arc::clone(&self.buildings));
        let (places, roads) = (Arc::clone(&self.places), Arc::clone(&self.roads));
        let (standing, areas) = (Arc::clone(&self.standing), Arc::clone(&self.areas));
        let street_names = Arc::clone(&self.street_names);
        let (felled, was, day) = (self.felled.clone(), self.breached.clone(), self.day);
        let has_changed = self.wanted.is_some();
        let breached = self.wanted.clone().unwrap_or_else(|| was.clone());
        let is_replanted = near != self.near;
        let standing_by = Arc::clone(&buildings);
        let sites = self.changed.rebuilt.sites.clone();
        let make = move |trees: Option<BuiltMesh>, felled| {
            let buildings = with_ruins(&buildings, &breached);
            let mut tile = tile_of(id, buildings, &places, &roads, &standing, &areas);
            tile.changed.rebuilt.sites = sites;
            let look = MadeLook {
                near,
                day,
                felled,
                was,
                breached,
                plants: trees.map(|trees| (trees, BuiltMesh::new(&tile))),
                shade: BuiltMesh::new(&tile),
                buildings: BuiltMesh::new(&tile),
                is_replanted,
                ready: Vec::new(),
                street_names,
                fresh: has_changed.then(Fresh::default),
            };
            look.build(tile, 0, packer)
        };
        Box::new(move || {
            if !is_replanted {
                return make(None, felled);
            }
            let grown = planting::grow(id, (trees, standing_by), felled.clone(), (near, day));
            grown.then(move |trees| make(Some(trees), felled))
        })
    }
}

impl DrawnBuilt {
    /// The memory it takes as it is drawn now, in bytes.
    fn bytes(&self) -> u64 {
        self.file_bytes + self.parts.iter().map(|part| part.bytes).sum::<u64>()
    }

    /// The buildings that have not come down.
    fn standing_buildings(&self) -> &[Building] {
        self.ruins.standing.as_deref().unwrap_or(&self.buildings)
    }

    /// Those of them that may touch an area and a line in it, and perhaps others.
    fn standing_near(&self, area: GeoRect, line: &Line) -> impl Iterator<Item = &Building> {
        let has_ruins = self.ruins.standing.is_some();
        let extents = self.building_extents.iter();
        // What has come down is made anew, in an order of its own.
        let extents = extents.copied().chain(std::iter::repeat(None));
        (self.standing_buildings().iter().zip(extents))
            .filter(move |(_, extent)| {
                has_ruins
                    || extent
                        .is_none_or(|extent| extent.intersects(&area) && line.may_meet(&extent))
            })
            .map(|(building, _)| building)
    }

    /// Whether the building at a place in the tile's list stands.
    fn stands(&self, building: u32) -> bool {
        !is_fallen(self.breached.lost(building))
    }

    /// Whether what is round the lamp of a room stands.
    fn room_stands(&self, room: &Room) -> bool {
        let is_torn = |(index, wings, down): &(u32, Wings, u32)| {
            *index == room.building && {
                let lamp = Geodetic::from_ecef(room.lamp);
                let at = GeoPoint::new(lamp.longitude_deg(), lamp.latitude_deg());
                wings.near(at, BY_RUIN_M) & down != 0
            }
        };
        self.stands(room.building) && !self.ruins.torn.iter().any(is_torn)
    }

    /// Whether a place is by a building that has come down, or by a part of one that has.
    fn is_by_a_ruin(&self, place: Geodetic) -> bool {
        if self.ruins.standing.is_none() {
            return false;
        }
        let at = GeoPoint::new(place.longitude_deg(), place.latitude_deg());
        let mut torn = self.ruins.torn.iter();
        if torn.any(|(_, wings, down)| wings.near(at, BY_RUIN_M) & down != 0) {
            return true;
        }
        let ruins = self.breached.walls.iter();
        ruins
            .filter(|(_, record)| is_fallen(*record))
            .any(|(index, _)| {
                let building = self.buildings.get(*index as usize);
                building.is_some_and(|building| clear_of(building, at, BY_RUIN_M).is_some())
            })
    }

    /// What stands along the tile's streets that is to be drawn with all there is to it for an
    /// eye, by number and in order, if others are now. The set is larger than it has to be, so
    /// that it holds for some way on.
    fn models_for(&self, eye: Geodetic) -> Option<Vec<u32>> {
        let [always_m, chosen_m, never_m] = MODELS_M;
        let north_m = MEAN_RADIUS_M.to_radians();
        let east_m = north_m * eye.latitude_rad.cos();
        let (longitude_deg, latitude_deg) = (eye.longitude_deg(), eye.latitude_deg());
        let away_m = |thing: &Fitting| {
            hypot(
                (thing.point.longitude_deg - longitude_deg) * east_m,
                (thing.point.latitude_deg - latitude_deg) * north_m,
            )
        };
        let with_model = || {
            let things = self.fittings.iter();
            things.filter(|thing| thing.kind.model().is_some())
        };
        let is_wrong = |thing: &Fitting| {
            if self.modelled.binary_search(&thing.number).is_ok() {
                away_m(thing) > never_m
            } else {
                away_m(thing) < always_m
            }
        };
        if !with_model().any(is_wrong) {
            return None;
        }
        let mut chosen: Vec<u32> = with_model()
            .filter(|thing| away_m(thing) < chosen_m)
            .map(|thing| thing.number)
            .collect();
        chosen.sort_unstable();
        Some(chosen)
    }

    /// How to draw the tile's posts again with some things drawn with all there is to them.
    fn models_look(&self, id: TileId, modelled: Vec<u32>, packer: MeshPacker) -> Rest<MadeModels> {
        let (lights, fittings) = (Arc::clone(&self.lights), Arc::clone(&self.fittings));
        let (down, out) = (self.lights_down.clone(), self.lamps_out.clone());
        Box::new(move || {
            // The lamps stay as they are.
            let mut posts = lamps_of(id, &lights, (&down, &out)).posts;
            add_boxes(&mut posts, &fittings, &down, &modelled);
            let seen = |thing: &&Fitting| modelled.binary_search(&thing.number).is_ok();
            let things: Vec<Fitting> = fittings.iter().filter(seen).cloned().collect();
            let making = MakingModels {
                id,
                modelled,
                down,
                posts,
                models: BuiltMesh::new(&BuiltTile::empty(id)),
                signs: BuiltMesh::new(&BuiltTile::empty(id)),
            };
            making.add(things, packer)
        })
    }
}

/// How many things along a street are drawn with all there is to them in one step: a few
/// milliseconds of a page.
const MODELS_AT_A_TIME: usize = 6;

/// [`MadeModels`] before it is ready for the renderer.
struct MakingModels {
    id: TileId,
    modelled: Vec<u32>,
    down: Vec<u32>,
    posts: BuiltMesh,
    models: BuiltMesh,
    signs: BuiltMesh,
}

impl MakingModels {
    /// Adds the models of the `things`, some in each step.
    fn add(mut self, mut things: Vec<Fitting>, packer: MeshPacker) -> Step<MadeModels> {
        Step::more(move || {
            if things.is_empty() {
                return self.pack(packer);
            }
            let rest = things.split_off(things.len().min(MODELS_AT_A_TIME));
            let meshes = (&mut self.models, &mut self.signs);
            add_models(meshes, &things, &self.down, &self.modelled);
            self.add(rest, packer)
        })
    }

    fn pack(self, packer: MeshPacker) -> Step<MadeModels> {
        let cut = [
            (Part::Posts, self.posts),
            (Part::Models, self.models),
            (Part::Signs, self.signs),
        ]
        .map(|(part, mesh)| (part, Cutting::of(mesh, Vec::new())));
        let (modelled, down) = (self.modelled, self.down);
        Packing::of(packer, self.id.level).ready_all(cut.into(), |ready| {
            Step::Done(MadeModels {
                modelled,
                down,
                ready,
            })
        })
    }
}

/// What stands along the streets of a tile, some of it drawn with all there is to it.
struct MadeModels {
    modelled: Vec<u32>,
    /// What was down when it was made.
    down: Vec<u32>,
    /// The surfaces that change with it.
    ready: ReadySurfaces<Part>,
}

impl DrawnBuilt {
    /// The shops of the tile whose goods are to be drawn for an eye, in Earth-centred metres,
    /// where those of `now` are.
    fn shops_for(
        &self,
        eye: DVec3,
        (within_m, near_m): (f64, f64),
        now: &ShownGoods,
    ) -> ShownGoods {
        let within = |within_m: f64, now: &[u32]| {
            let mut shops: Vec<u32> = self
                .rooms
                .iter()
                .filter(|room| self.room_stands(room))
                .filter(|room| {
                    let is_drawn = now.binary_search(&room.building).is_ok();
                    let kept = if is_drawn { GOODS_KEPT } else { 1.0 };
                    room.lamp.distance(eye) < within_m * kept
                })
                .map(|room| room.building)
                .collect();
            shops.sort_unstable();
            shops.dedup();
            shops
        };
        let shops = within(within_m, &now.shops);
        let near = within(near_m, &now.near);
        let is_shop = |index: &u32| shops.binary_search(index).is_ok();
        let of_shops = self.breached.walls.iter();
        let of_shops = of_shops.filter(|(index, _)| is_shop(index));
        // The numbers of what is in rooms come after those of all buildings.
        let in_shops = self.rooms_lost.iter().filter(|(number, _)| {
            room_thing(*number).is_some_and(|(building, _)| is_shop(&building))
        });
        let breached = of_shops.chain(in_shops);
        ShownGoods {
            breached: Breached {
                walls: breached.copied().collect(),
                panes: Vec::new(),
                large: Vec::new(),
            },
            shops,
            near,
        }
    }

    /// How to make the goods of some shops.
    fn goods_for(
        &self,
        id: TileId,
        part: Part,
        shown: &ShownGoods,
        packer: MeshPacker,
    ) -> Rest<Vec<ReadyPiece>> {
        let (buildings, shown) = (Arc::clone(&self.buildings), shown.clone());
        let places: Vec<Place> = self
            .places
            .iter()
            .filter(|place| shown.shops.binary_search(&place.building).is_ok())
            .cloned()
            .collect();
        Box::new(move || {
            // The shops of a building come together, in the order of the first of each.
            let mut left: Vec<(u32, Vec<Place>)> = Vec::new();
            for place in &places {
                match left
                    .iter_mut()
                    .find(|(building, _)| *building == place.building)
                {
                    Some((_, places)) => places.push(*place),
                    None => left.push((place.building, vec![*place])),
                }
            }
            let tile = tile_of(id, buildings.to_vec(), &[], &[], &[], &[]);
            let making = MakingGoods {
                mesh: BuiltMesh::new(&tile),
                tile,
                part,
                shown,
            };
            let left: Vec<Vec<Place>> = left.into_iter().map(|(_, places)| places).collect();
            making.fill(left.into_iter(), move |mesh| {
                let cut = vec![(part, Cutting::of(mesh, Vec::new()))];
                Packing::of(packer, id.level).ready_all(cut, |ready| {
                    Step::Done(ready.into_iter().flat_map(|(_, pieces)| pieces).collect())
                })
            })
        })
    }
}

/// The goods of the shops of a tile while they are being made.
struct MakingGoods {
    /// The tile with the shops of one building at a time.
    tile: BuiltTile,
    part: Part,
    shown: ShownGoods,
    mesh: BuiltMesh,
}

impl MakingGoods {
    /// Adds the goods of the shops of each building in `left`, a step for each, and goes on
    /// with `next`.
    fn fill<T: 'static>(
        mut self,
        mut left: std::vec::IntoIter<Vec<Place>>,
        next: impl FnOnce(BuiltMesh) -> Step<T> + Send + 'static,
    ) -> Step<T> {
        Step::more(move || {
            let Some(places) = left.next() else {
                return next(self.mesh);
            };
            self.tile.places = places;
            if self.part == Part::Stock {
                return self.stock(Stocking::default(), left, next);
            }
            self.add_displays();
            self.fill(left, next)
        })
    }

    /// Adds the goods of the shop that the tile has now, a stand in each step, and then what
    /// stands in its halls.
    fn stock<T: 'static>(
        mut self,
        mut so_far: Stocking,
        left: std::vec::IntoIter<Vec<Place>>,
        next: impl FnOnce(BuiltMesh) -> Step<T> + Send + 'static,
    ) -> Step<T> {
        let shown = &self.shown;
        let lost = |index| shown.breached.lost(index);
        let sells = |place: &Place| shown.sells(place);
        let (mesh, tile) = (&mut self.mesh, &self.tile);
        if add_next_stand(mesh, tile, &lost, &sells, &mut so_far) {
            return Step::more(move || self.stock(so_far, left, next));
        }
        for place in tile.places.iter().filter(|place| place.hall().is_some()) {
            if let Some(inside) = hall_looks(tile, place.building, &lost) {
                mesh.append(inside);
            }
        }
        self.fill(left, next)
    }

    /// Adds what the shops that the tile has now show in their windows and say on them.
    fn add_displays(&mut self) {
        let (mesh, tile, shown) = (&mut self.mesh, &self.tile, &self.shown);
        let lost = |index| shown.breached.lost(index);
        add_displays(mesh, tile, &lost, &|place| shown.sells(place));
        add_shop_names(mesh, tile, &lost, &name_of);
        add_shop_notices(mesh, tile, &lost);
    }
}

impl ShownGoods {
    /// What a shop sells, and whether somebody is so near that it is drawn with all there is
    /// to it.
    fn sells(&self, place: &Place) -> (Wares, bool) {
        let is_near = self.near.binary_search(&place.building).is_ok();
        (wares_of(place.kind), is_near)
    }
}

/// What stands along the streets of a tile, whose roads end at `marks`: what is put there and
/// what its shops put out before their doors. `room` is what is known of the tile's streets.
pub(crate) fn street_things(
    tile: &BuiltTile,
    marks: &[RoadMark],
    room: &StreetRoom,
) -> Vec<Fitting> {
    let mut things = fittings_in(tile, marks, room);
    let serves = |kind| {
        matches!(
            ShopKind::from_index(kind),
            Some(ShopKind::Food | ShopKind::Cafe)
        )
    };
    let tables = street_tables_in(tile, &things, &serves, room);
    things.extend(tables);
    let put_out = shop_door_things(tile, &things, &wares_of, room);
    things.extend(put_out);
    tile.change_things(&mut things);
    things
}

/// What a shop sells, by the number tiles store for its kind.
pub(crate) fn wares_of(kind: u8) -> Wares {
    match ShopKind::from_index(kind) {
        Some(ShopKind::Food) => Wares::Kitchen,
        Some(ShopKind::Cafe) => Wares::Bakery,
        Some(ShopKind::Grocery | ShopKind::Fuel) => Wares::Groceries,
        Some(ShopKind::Clothing) => Wares::Clothes,
        Some(ShopKind::Sport) => Wares::Sport,
        Some(ShopKind::Hardware) => Wares::Tools,
        Some(ShopKind::Bar) => Wares::Drinks,
        Some(ShopKind::General | ShopKind::YardSale) | None => Wares::General,
    }
}

/// What is written on posts along the streets of a tile.
#[derive(Debug, Default)]
struct RoadSigns {
    names: Vec<StreetSign>,
    speeds: Vec<SpeedSign>,
}

/// What is only drawn on the buildings of a tile from near by, a step each.
const NEAR_BY: [fn(&mut MadeLook, &BuiltTile); 5 + ENTRANCE_PARTS] = [
    |look, tile| look.add_entrances::<0>(tile),
    |look, tile| look.add_entrances::<1>(tile),
    |look, tile| look.add_entrances::<2>(tile),
    |look, tile| {
        let lost = |index| look.breached.lost(index);
        let from = look.buildings.indices.len();
        add_porches(&mut look.buildings, tile, &lost);
        clear_ruins(&mut look.buildings, from, tile, &lost);
    },
    |look, _| {
        add_street_signs(&mut look.buildings, &look.street_names.names);
        add_speed_signs(&mut look.buildings, &look.street_names.speeds);
    },
    |look, tile| {
        if let Some((_, hedges)) = &mut look.plants {
            *hedges = hedges_mesh(tile, look.day);
        }
    },
    |look, tile| look.shade = cornice_shade_mesh(tile, &|index| look.breached.lost(index)),
    |look, tile| {
        let lost = |index| look.breached.lost(index);
        let from = look.buildings.indices.len();
        add_house_numbers(&mut look.buildings, tile, &lost);
        clear_ruins(&mut look.buildings, from, tile, &lost);
    },
];

impl MadeLook {
    /// Adds part `PART` of what is on the walls of the buildings.
    fn add_entrances<const PART: usize>(&mut self, tile: &BuiltTile) {
        const { assert!(PART < ENTRANCE_PARTS) };
        let lost = |index| self.breached.lost(index);
        add_entrances_part(&mut self.buildings, tile, PART, &lost);
    }

    /// Adds the buildings from part `part` on, a step each, and what is
    /// drawn on them only from near by.
    fn build(mut self, tile: BuiltTile, part: usize, packer: MeshPacker) -> Step<Self> {
        if part >= BUILDING_PARTS + NEAR_BY.len() || (part >= BUILDING_PARTS && !self.near) {
            return Step::more(move || {
                self.freshen(&tile);
                Step::more(move || {
                    let nothing = || BuiltMesh::new(&tile);
                    let whole = |mesh| Cutting::of(mesh, Vec::new());
                    let mut cut = Vec::new();
                    if let Some((trees, hedges)) = self.plants.take() {
                        cut.push((Part::Trees, whole(trees)));
                        cut.push((Part::Hedges, whole(hedges)));
                    }
                    let shade = std::mem::replace(&mut self.shade, nothing());
                    cut.push((Part::Shade, whole(shade)));
                    let buildings = std::mem::replace(&mut self.buildings, nothing());
                    let homes = open_homes(&tile, &self.breached);
                    cut.push((Part::Buildings, Cutting::of(buildings, homes)));
                    let boards = self.fresh.as_mut().and_then(|fresh| fresh.boards.take());
                    cut.extend(boards.map(|boards| (Part::Boards, whole(boards))));
                    Packing::of(packer, tile.id.level).ready_all(cut, move |ready| {
                        self.ready = ready;
                        Step::Done(self)
                    })
                })
            });
        }
        Step::more(move || {
            if let Some(add) = part
                .checked_sub(BUILDING_PARTS)
                .and_then(|at| NEAR_BY.get(at))
            {
                add(&mut self, &tile);
            } else {
                let breached = &self.breached;
                let lost = |index| breached.lost(index);
                let (mesh, broken) = (&mut self.buildings, |index| breached.broken(index));
                add_buildings_part(mesh, &tile, part, &lost, &broken, self.near);
            }
            self.build(tile, part + 1, packer)
        })
    }
}

/// The most parts of buildings that are seen to come down in a tile at once: what else falls with
/// them is a heap at once, under the dust.
const MOST_COMING: usize = 8;

impl MadeLook {
    /// Works out what else changes with what has broken.
    fn freshen(&mut self, tile: &BuiltTile) {
        let Some(fresh) = &mut self.fresh else {
            return;
        };
        let (was, now) = (&self.was, &self.breached);
        fresh.home_rooms = home_rooms(tile, now);
        fresh.machines = machines_of(tile, now);
        fresh.ruins = Ruins::of(&tile.buildings, now);
        if fresh.ruins.standing.is_some() || was.has_ruins() {
            fresh.boards = Some(boards_of(tile, now));
        }
        for (index, record) in &now.walls {
            if fresh.coming.len() < MOST_COMING {
                let coming = coming_down(tile, *index, was.lost(*index), *record);
                fresh.coming.extend(coming);
            }
        }
        fresh.coming.truncate(MOST_COMING);
    }
}

/// Everything there is to a built tile before the renderer has it.
pub(crate) struct MadeBuilt {
    /// The tile as it will be held, with no parts yet.
    drawn: DrawnBuilt,
    /// The meshes of its parts, until they are ready for the renderer.
    meshes: Vec<(Part, BuiltMesh)>,
    /// The same once they are.
    ready: ReadySurfaces<Part>,
    /// Of a tile that is made anew: how it looks from near by, and what stands along its streets
    /// with all there is to it, where it was drawn so.
    look: Option<MadeLook>,
    models: Option<MadeModels>,
    low_m: f64,
    high_m: f64,
}

impl MadeBuilt {
    /// Goes on to make it look as it did before it was made anew: from near by or not, and with
    /// all there is to these of the things along its streets.
    fn looking_as_before(
        mut self,
        id: TileId,
        (near, modelled): (bool, Vec<u32>),
        packer: MeshPacker,
    ) -> Step<Result<Self, String>> {
        if !modelled.is_empty() {
            let models = self.drawn.models_look(id, modelled, packer);
            return Step::More(models).then(move |models| {
                self.models = Some(models);
                self.looking_as_before(id, (near, Vec::new()), packer)
            });
        }
        if !near {
            return Step::Done(Ok(self));
        }
        Step::More(self.drawn.look(id, true, packer)).then(move |look| {
            self.look = Some(look);
            Step::Done(Ok(self))
        })
    }
}

/// The points of a road.
fn points_of(road: &Road) -> impl Iterator<Item = GeoPoint> + '_ {
    road.points.iter().map(|point| point.point)
}

/// The corners of a building.
fn corners_of(building: &Building) -> impl Iterator<Item = GeoPoint> + '_ {
    building.footprint.iter().copied()
}

/// The least rectangle that holds some places.
fn extent_of(places: impl Iterator<Item = GeoPoint>) -> Option<GeoRect> {
    places
        .map(|place| {
            let latitude_rad = place.latitude_deg.to_radians();
            let longitude_rad = place.longitude_deg.to_radians();
            GeoRect {
                west_rad: longitude_rad,
                south_rad: latitude_rad,
                east_rad: longitude_rad,
                north_rad: latitude_rad,
            }
        })
        .reduce(|all, one| GeoRect {
            west_rad: all.west_rad.min(one.west_rad),
            south_rad: all.south_rad.min(one.south_rad),
            east_rad: all.east_rad.max(one.east_rad),
            north_rad: all.north_rad.max(one.north_rad),
        })
}

/// What was not as built in a tile when making it began.
struct Damaged {
    /// The day of the year.
    day: f64,
    felled: Vec<(u32, TreeLook)>,
    breached: Breached,
    lights_down: Vec<u32>,
    /// The numbers of the street lights whose lamps are broken.
    lamps_out: Vec<u32>,
}

/// A built tile that is being made.
struct Making {
    id: TileId,
    tile: BuiltTile,
    damaged: Damaged,
    /// What is in the way along its streets.
    room: StreetRoom,
    lights: Vec<StreetLight>,
    marks: Vec<RoadMark>,
    things: Vec<Fitting>,
    street_names: RoadSigns,
    buildings: BuiltMesh,
    meshes: Vec<(Part, BuiltMesh)>,
    doors: Vec<HouseDoor>,
    found: Found,
    /// The awnings over its shops, until all else that hangs over a street is known.
    hung: Vec<Awning>,
    /// The size of the tile's file, in bytes.
    file_bytes: u64,
}

/// What there is about the shops and houses of a built tile that is no mesh.
#[derive(Default)]
struct Found {
    signs: Vec<ShopSign>,
    fitted_out: Vec<DVec3>,
    awnings: Awnings,
    rooms: Vec<Room>,
    home_rooms: Vec<Room>,
    machines: Vec<Machine>,
    fronts: Vec<HouseFront>,
    facades: Vec<Facade>,
    bins: Vec<KerbBins>,
    escalators: Vec<Escalator>,
    potholes: Vec<Pothole>,
}

impl Making {
    /// Adds one part of the buildings.
    fn build<const PART: usize>(&mut self) {
        const { assert!(PART < BUILDING_PARTS) };
        let breached = &self.damaged.breached;
        let lost = |index| breached.lost(index);
        let broken = |index| breached.broken(index);
        // Those among them are looked at again once the tile is there.
        add_buildings_part(&mut self.buildings, &self.tile, PART, &lost, &broken, false);
    }
}

/// What takes time about a built tile, in the order it is done. Each should
/// take a few milliseconds at most, since a page cannot stop one halfway. First
/// what stands in its streets is found, which its meshes are made of.
const LOOKING: &[Act<Making>] = &[
    |making| making.room.prepare(&making.tile),
    |making| {
        making.lights = street_lights_in(&making.tile, &making.room);
        making.marks = road_marks(&making.tile);
    },
    |making| {
        making.things = street_things(&making.tile, &making.marks, &making.room);
    },
    |making| {
        making.street_names = RoadSigns {
            names: street_signs_in(&making.tile, &making.room),
            speeds: speed_signs_in(&making.tile, &making.lights, &making.room),
        };
    },
];

/// Then its meshes are made, here or by an errand.
const DRAWING: [Act<Making>; 6 + BUILDING_PARTS] = [
    Making::build::<0>,
    Making::build::<1>,
    Making::build::<2>,
    Making::build::<3>,
    Making::build::<4>,
    Making::build::<5>,
    Making::build::<6>,
    Making::build::<7>,
    |making| {
        let mesh = laid_flat(streets_mesh(&making.tile, &making.marks));
        making.meshes.push((Part::Roads, mesh));
    },
    |making| {
        let lights_down = &making.damaged.lights_down;
        let mesh = barriers_mesh_as(&making.tile, &|number| !lights_down.contains(&number));
        making.meshes.push((Part::Barriers, mesh));
    },
    |making| {
        let felled = &making.damaged.felled;
        let mesh = trees_mesh_as(
            &making.tile,
            &|index| look_of(felled, index),
            making.damaged.day,
        );
        making.meshes.push((Part::Trees, mesh));
    },
    |making| {
        let broken = (
            making.damaged.lights_down.as_slice(),
            making.damaged.lamps_out.as_slice(),
        );
        let lamps = lamps_of(making.id, &making.lights, broken);
        making.meshes.extend([
            (Part::Posts, lamps.posts),
            (Part::Lamps, lamps.lamps),
            (Part::Pools, lamps.pools),
        ]);
    },
    |making| {
        let mut meshes = making.meshes.iter_mut();
        if let Some((_, posts)) = meshes.find(|(part, _)| *part == Part::Posts) {
            // Nothing is drawn with all there is to it before the eye is there.
            add_boxes(posts, &making.things, &making.damaged.lights_down, &[]);
        }
    },
    |making| {
        let boards = boards_of(&making.tile, &making.damaged.breached);
        making.meshes.push((Part::Boards, boards));
    },
];

/// Last comes what there is about its shops and houses.
const FINDING: &[Act<Making>] = &[
    |making| {
        let (tile, found) = (&making.tile, &mut making.found);
        found.signs = signs_of(tile);
        found.fitted_out = fitted_out(tile);
        let places = tile.places.iter();
        found.rooms = places
            .filter_map(|place| {
                Some(Room {
                    is_a_door: place.hall().is_some(),
                    is_a_bar: ShopKind::from_index(place.kind) == Some(ShopKind::Bar),
                    ..Room::behind(&door_of(tile, place)?, place.building)
                })
            })
            .collect();
        found.escalators = escalators(tile);
    },
    |making| {
        making.hung = shop_awnings(&making.tile);
    },
    |making| {
        let mut awnings = std::mem::take(&mut making.hung);
        awnings.extend(balconies(&making.tile));
        awnings.extend(parasols(&making.things));
        making.found.awnings = Awnings::new(awnings);
    },
    |making| making.doors = house_doors(&making.tile),
    |making| making.found.machines = machines_of(&making.tile, &making.damaged.breached),
    |making| {
        let (tile, doors) = (&making.tile, making.doors.as_slice());
        making.found.home_rooms = home_rooms(tile, &making.damaged.breached);
        making.found.fronts = fronts_of(tile, doors);
    },
    |making| {
        let (buildings, doors) = (&making.tile.buildings, making.doors.iter());
        let facades = doors.filter_map(|door| Facade::of(door, buildings));
        making.found.facades = facades.collect();
    },
    |making| {
        making.found.bins = kerb_bins_in(&making.tile, &making.doors, &making.room);
    },
    |making| making.found.potholes = potholes(&making.tile),
];

/// What a shop or a hall is called.
fn name_of(place: &Place) -> Option<String> {
    if let Some(hall) = place.hall() {
        return Some(hall.name(place.seed));
    }
    let kind = ShopKind::from_index(place.kind)?;
    Some(shop_name(kind, u64::from(place.seed)))
}

/// How high over its step somebody in a doorway works, in metres.
const WORKS_UP_M: f64 = 1.3;

/// The shops of a tile that are being fitted out to open soon: a place in the doorway of each,
/// in Earth-centred metres.
fn fitted_out(tile: &BuiltTile) -> Vec<DVec3> {
    let soon = |place: &&Place| place.letting.stage == Stage::OpeningSoon;
    let doors = tile.places.iter().filter(soon);
    doors
        .filter_map(|place| door_of(tile, place))
        .map(|door| {
            let (latitude, longitude) = (door.point.latitude_deg, door.point.longitude_deg);
            let height_m = f64::from(door.floor_m) + WORKS_UP_M;
            Geodetic::from_degrees(latitude, longitude, height_m).to_ecef()
        })
        .collect()
}

/// The names over the doors of a tile's shops and halls.
fn signs_of(tile: &BuiltTile) -> Vec<ShopSign> {
    // A shop is called what the server calls it: the name comes from
    // the same kind and the same number.
    tile.places
        .iter()
        .filter_map(|place| {
            let name = match place.letting.stage {
                Stage::Vacant => return None,
                Stage::OpeningSoon => format!("{}, opening soon", name_of(place)?),
                _ => name_of(place)?,
            };
            let sort = match place.hall() {
                Some(hall) => Some(PlaceSort::of_hall(hall)),
                None => ShopKind::from_index(place.kind).map(PlaceSort::of_shop),
            };
            let door = door_of(tile, place)?;
            Some(ShopSign {
                name,
                sort,
                at: Geodetic::from_degrees(
                    door.point.latitude_deg,
                    door.point.longitude_deg,
                    f64::from(door.floor_m) + DOOR_HEIGHT_M + SIGN_ABOVE_DOOR_M,
                ),
            })
        })
        .collect()
}

/// The fronts of those of a tile's houses that have a yard before their door.
fn fronts_of(tile: &BuiltTile, doors: &[HouseDoor]) -> Vec<HouseFront> {
    doors
        .iter()
        .map(|door| HouseFront {
            door: Geodetic::from_degrees(
                door.point.latitude_deg,
                door.point.longitude_deg,
                door.step_m,
            ),
            faces_rad: door.outward_rad,
        })
        .filter(|front| has_a_yard(front, &tile.buildings))
        .collect()
}

/// Reads a built tile and says how to make everything of it that takes any
/// time. Where an errand has been sent for its meshes, those are left out.
fn make(
    id: TileId,
    bytes: &[u8],
    laid_over: (&[Cleared], &Changes),
    damaged: Damaged,
    errand_sent: bool,
) -> Result<Step<Result<MadeBuilt, String>>, String> {
    let making = begin(id, bytes, laid_over, damaged)?;
    let drawn_here = if errand_sent { &DRAWING[..0] } else { &DRAWING };
    let acts = LOOKING.iter().chain(drawn_here).chain(FINDING).copied();
    Ok(steps::go_through(making, acts, |making| {
        Ok(made_of(making))
    }))
}

/// Reads a built tile, with nothing made of it yet.
fn begin(
    id: TileId,
    bytes: &[u8],
    (cleared, changes): (&[Cleared], &Changes),
    damaged: Damaged,
) -> Result<Making, String> {
    let mut tile = BuiltTile::decode(bytes).map_err(|error| error.to_string())?;
    if tile.id != id {
        return Err("the tile's own address does not match its file".to_owned());
    }
    begin_sites(&mut tile);
    lay_car_ramps(&mut tile);
    let _ = lay_supplies(&mut tile);
    make_room(&mut tile, cleared);
    tile.change(changes);
    let buildings = BuiltMesh::new(&tile);
    Ok(Making {
        id,
        tile,
        damaged,
        room: StreetRoom::default(),
        lights: Vec::new(),
        marks: Vec::new(),
        things: Vec::new(),
        street_names: RoadSigns::default(),
        buildings,
        meshes: Vec::new(),
        doors: Vec::new(),
        found: Found::default(),
        hung: Vec::new(),
        file_bytes: bytes.len() as u64,
    })
}

/// Writes which blocks a tile is to be without.
pub(crate) fn put_cleared(writer: &mut ByteWriter, cleared: &[Cleared]) {
    writer.varint(cleared.len() as u64);
    for block in cleared {
        writer.f64(block.at.longitude_deg);
        writer.f64(block.at.latitude_deg);
        writer.f64(block.most_m2);
        writer.f64(block.fences_m);
    }
}

/// Reads what [`put_cleared`] wrote.
pub(crate) fn read_cleared(reader: &mut ByteReader<'_>) -> Result<Vec<Cleared>, WireError> {
    let mut cleared = Vec::new();
    for _ in 0..reader.count(32)? {
        let (longitude_deg, latitude_deg) = (reader.f64()?, reader.f64()?);
        cleared.push(Cleared {
            at: GeoPoint::new(longitude_deg, latitude_deg),
            most_m2: reader.f64()?,
            fences_m: reader.f64()?,
        });
    }
    Ok(cleared)
}

/// What [`town_errand`] goes by.
fn town_input(
    id: TileId,
    bytes: &[u8],
    (cleared, changes): (&[Cleared], &Changes),
    damaged: &Damaged,
    readies: bool,
) -> Vec<u8> {
    let mut writer = ByteWriter::new();
    errands::put_tile_id(&mut writer, id);
    writer.bool(readies);
    put_cleared(&mut writer, cleared);
    changes.write(&mut writer);
    writer.f64(damaged.day);
    writer.varint(damaged.felled.len() as u64);
    for (tree, look) in &damaged.felled {
        writer.u32(*tree);
        writer.u8(tree_look_code(*look));
    }
    writer.varint(damaged.breached.walls.len() as u64);
    for (building, walls) in &damaged.breached.walls {
        writer.u32(*building);
        writer.u64(*walls);
    }
    writer.varint(damaged.breached.panes.len() as u64);
    for (building, panes) in &damaged.breached.panes {
        writer.u32(*building);
        writer.varint(panes.len() as u64);
        for pane in panes {
            writer.u32(*pane);
        }
    }
    for numbers in [&damaged.lights_down, &damaged.lamps_out] {
        writer.varint(numbers.len() as u64);
        for number in numbers {
            writer.u32(*number);
        }
    }
    writer.bytes(bytes);
    writer.into_bytes()
}

/// How a tree can look, by the number it is sent as.
const TREE_LOOKS: [TreeLook; 4] = [
    TreeLook::Standing,
    TreeLook::Burning,
    TreeLook::Charred,
    TreeLook::Stump,
];

/// The number a look is sent as. Those with torn limbs come after all others.
fn tree_look_code(look: TreeLook) -> u8 {
    match look {
        TreeLook::Torn(limbs) => TREE_LOOKS.len() as u8 + limbs,
        _ => TREE_LOOKS.iter().position(|one| *one == look).unwrap_or(0) as u8,
    }
}

/// The parts of a tile that are there from the start, by the number each is
/// sent as.
const PARTS_SENT: [Part; 8] = [
    Part::Buildings,
    Part::Roads,
    Part::Barriers,
    Part::Trees,
    Part::Posts,
    Part::Lamps,
    Part::Pools,
    Part::Boards,
];

/// Reads what [`town_input`] wrote, as far as the bytes of the tile.
fn town_asked(reader: &mut ByteReader<'_>) -> Result<(Vec<Cleared>, Changes, Damaged), BadChanges> {
    let cleared = read_cleared(reader)?;
    let changes = Changes::read(reader)?;
    let day = reader.f64()?;
    let mut felled = Vec::new();
    for _ in 0..reader.count(5)? {
        let (tree, look) = (reader.u32()?, usize::from(reader.u8()?));
        let torn = || TreeLook::Torn(look.saturating_sub(TREE_LOOKS.len()) as u8);
        let look = TREE_LOOKS.get(look).copied().unwrap_or_else(torn);
        felled.push((tree, look));
    }
    let mut breached = Breached::default();
    for _ in 0..reader.count(12)? {
        breached.walls.push((reader.u32()?, reader.u64()?));
    }
    for _ in 0..reader.count(5)? {
        let building = reader.u32()?;
        let panes = (0..reader.count(4)?).map(|_| reader.u32());
        breached
            .panes
            .push((building, panes.collect::<Result<_, _>>()?));
    }
    let mut numbers =
        || -> Result<Vec<u32>, WireError> { (0..reader.count(4)?).map(|_| reader.u32()).collect() };
    let (lights_down, lamps_out) = (numbers()?, numbers()?);
    let damaged = Damaged {
        day,
        felled,
        breached,
        lights_down,
        lamps_out,
    };
    Ok((cleared, changes, damaged))
}

/// Makes the meshes of a built tile, as the errand that its maker leaves them
/// to.
pub(crate) fn town_errand(input: &[u8], meshes: Option<&errands::Meshes>) -> Option<Vec<u8>> {
    let mut reader = ByteReader::new(input);
    let id = errands::tile_id(&mut reader)?;
    let readies = reader.bool().ok()?;
    let meshes = meshes.filter(|_| readies);
    let (cleared, changes, damaged) = town_asked(&mut reader).ok()?;
    let mut making = begin(id, reader.own_bytes().ok()?, (&cleared, &changes), damaged).ok()?;
    for act in LOOKING.iter().chain(&DRAWING) {
        act(&mut making);
    }
    let mut writer = ByteWriter::new();
    for (part, mesh) in meshes_of(making.buildings, making.meshes) {
        let ready = meshes.map(|meshes| (meshes, rough_m(id.level)));
        writer.u8(PARTS_SENT.iter().position(|one| *one == part)? as u8);
        let (center, mesh) = errands::plain(mesh);
        errands::put_for_renderer(&mut writer, (center, mesh), ready);
    }
    Some(writer.into_bytes())
}

/// All the meshes of a tile, the buildings first, in pieces where they are large.
fn meshes_of(buildings: BuiltMesh, others: Vec<(Part, BuiltMesh)>) -> Vec<(Part, BuiltMesh)> {
    std::iter::once((Part::Buildings, buildings))
        .chain(others)
        .flat_map(|(part, mesh)| in_pieces(mesh).into_iter().map(move |piece| (part, piece)))
        .collect()
}

/// The meshes that [`town_errand`] brought: as they were built, and ready for the renderer.
type TownMeshes = (Vec<(Part, BuiltMesh)>, ReadySurfaces<Part>);

/// Reads the meshes that [`town_errand`] brought: those that are to be made ready, and those
/// that are.
fn town_brought(brought: &[u8], sender: Option<MeshSender>) -> Result<TownMeshes, String> {
    let mut reader = ByteReader::new(brought);
    let (mut meshes, mut ready) = (Vec::new(), Vec::new());
    while !reader.is_finished() {
        let failed = |error: WireError| format!("its meshes did not come: {error}");
        let number = usize::from(reader.u8().map_err(failed)?);
        let part = *PARTS_SENT
            .get(number)
            .ok_or("a mesh came of nothing known")?;
        let (center, mesh) = errands::for_renderer(&mut reader, sender)
            .map_err(|error| format!("its meshes did not come: {error}"))?;
        match mesh {
            BroughtMesh::Plain(mesh) => meshes.push((part, errands::built((center, mesh)))),
            BroughtMesh::Ready(mesh) => ready.push((part, vec![ReadyPiece { center, mesh }])),
        }
    }
    if meshes.is_empty() && ready.is_empty() {
        return Err("its meshes did not come".to_owned());
    }
    Ok((meshes, ready))
}

/// The tile as it will be held, once its meshes are made.
fn made_of(making: Making) -> MadeBuilt {
    let Making {
        id,
        tile,
        damaged:
            Damaged {
                day,
                felled,
                breached,
                lights_down,
                lamps_out,
            },
        street_names,
        lights,
        things,
        buildings,
        meshes,
        found,
        file_bytes,
        ..
    } = making;
    let meshes = std::iter::once((Part::Buildings, buildings))
        .chain(meshes)
        .collect();
    let (low, high) = tile.height_range_m().unwrap_or((0.0, 0.0));
    let Found {
        signs,
        fitted_out,
        awnings,
        rooms,
        home_rooms,
        machines,
        fronts,
        facades,
        bins,
        escalators,
        potholes,
    } = found;
    MadeBuilt {
        drawn: DrawnBuilt {
            quarter: Quarter::of(tile.id),
            parts: Vec::new(),
            afloat: dock_things(&tile).into(),
            cranes: standing_cranes(&tile),
            changed: tile.changed,
            ruins: Ruins::of(&tile.buildings, &breached),
            wanted: None,
            rooms_lost: Vec::new(),
            replant: false,
            trees: Arc::new(tile.trees),
            mapped_trees: None,
            grown: 0,
            felled,
            day,
            day_checked: day,
            buildings_extent: extent_of(tile.buildings.iter().flat_map(corners_of)),
            building_extents: (tile.buildings.iter())
                .map(|building| extent_of(corners_of(building)))
                .collect(),
            buildings: Arc::new(tile.buildings),
            places: Arc::new(tile.places),
            standing: Arc::new(tile.standing),
            areas: Arc::new(tile.areas),
            breached,
            lights: Arc::new(lights),
            fittings: Arc::new(things),
            modelled: Vec::new(),
            street_names: Arc::new(street_names),
            lines: BuiltTile {
                barriers: tile.barriers,
                poles: tile.poles,
                wires: tile.wires,
                ..BuiltTile::empty(id)
            },
            lights_down,
            lamps_out,
            labels: tile.labels,
            crossroads: tile.crossroads,
            roads_extent: extent_of(tile.roads.iter().flat_map(points_of)),
            potholes,
            road_extents: (tile.roads.iter())
                .map(|road| extent_of(points_of(road)))
                .collect(),
            roads: Arc::new(tile.roads),
            signs,
            fitted_out,
            awnings,
            rooms,
            home_rooms,
            machines,
            fronts,
            facades,
            bins,
            escalators,
            near: false,
            file_bytes,
            goods: Default::default(),
        },
        meshes,
        ready: Vec::new(),
        look: None,
        models: None,
        low_m: f64::from(low),
        high_m: f64::from(high),
    }
}

impl TileContent for BuiltContent {
    type Made = MadeBuilt;
    type Drawn = DrawnBuilt;
    // Streets and walls take about a third of a millisecond a kilobyte.
    const BYTES_IN_FRAME: usize = 16 * 1024;

    fn maker(
        &self,
        ports: &ClientPorts,
        id: TileId,
        errand_sent: bool,
        held: Option<&DrawnBuilt>,
    ) -> Maker<MadeBuilt> {
        let (cleared, changes) = (self.cleared.clone(), Arc::clone(&self.changes));
        let damaged = self.damaged(id);
        let was = held.map(|held| (held.near, held.modelled.clone()));
        let packer = ports.render.mesh_packer();
        Box::new(move |bytes| {
            make(id, bytes, (&cleared, &changes), damaged, errand_sent)
                .unwrap_or_else(|why| Step::Done(Err(why)))
                .then(move |made| match (made, was) {
                    (Ok(made), Some(was)) => made.looking_as_before(id, was, packer),
                    (made, _) => Step::Done(made),
                })
        })
    }

    fn errand(&self, id: TileId, bytes: &[u8], readies: bool) -> (&'static str, Vec<u8>) {
        let world = (&*self.cleared, &*self.changes);
        let input = town_input(id, bytes, world, &self.damaged(id), readies);
        (errands::TOWN, input)
    }

    fn join(
        made: &mut MadeBuilt,
        brought: &[u8],
        sender: Option<MeshSender>,
    ) -> Result<(), String> {
        (made.meshes, made.ready) = town_brought(brought, sender)?;
        Ok(())
    }

    fn pack(
        id: TileId,
        mut made: MadeBuilt,
        openings: Vec<Opening>,
        packer: MeshPacker,
    ) -> Step<MadeBuilt> {
        let mut meshes = std::mem::take(&mut made.meshes);
        let laid = meshes
            .iter_mut()
            .filter(|(part, _)| matches!(part, Part::Roads | Part::Pools));
        for (_, mesh) in laid {
            let skin = Skin {
                center: mesh.center,
                positions: &mut mesh.positions,
                normals: &mut mesh.normals,
                colors: &mut mesh.colors,
                uvs: &mut mesh.uvs,
                indices: &mut mesh.indices,
            };
            open_in(&openings, skin);
        }
        let meshes = meshes.into_iter();
        let cut = meshes
            .map(|(part, mesh)| (part, Cutting::of(mesh, Vec::new())))
            .collect();
        Packing::of(packer, id.level).ready_all(cut, move |ready| {
            // After those that came ready.
            made.ready.extend(ready);
            Step::Done(made)
        })
    }

    fn is_ready(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) -> bool {
        // All three are asked for at once.
        let all = [
            &mut self.pictures.walls,
            &mut self.pictures.leaves,
            &mut self.pictures.boards,
        ];
        let are_here = (all
            .map(|pictures| pictures.are_here(ports, inbox))
            .into_iter())
        .all(|is_here| is_here);
        if !are_here || self.facade.is_some() || ports.task.capabilities().runs_inline {
            return are_here;
        }
        // The first tile with buildings needs them, and says so if there is something wrong.
        self.give_wall_picture(ports.render.as_mut()).is_err()
    }

    fn place(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        made: MadeBuilt,
        _problems: &mut ProblemLog,
    ) -> Result<Built<DrawnBuilt>, String> {
        let render = ports.render.as_mut();
        let MadeBuilt {
            mut drawn,
            meshes: _,
            ready,
            look,
            models,
            low_m,
            high_m,
        } = made;
        let pieces = (ready.into_iter())
            .flat_map(|(part, pieces)| pieces.into_iter().map(move |piece| (part, piece)));
        for (part, piece) in pieces {
            if let Err(error) = self.add_part(render, part, piece, &mut drawn) {
                self.release(render, &drawn);
                return Err(error.to_string());
            }
        }
        if let Some(look) = look {
            let _ = self.place_look(render, &mut drawn, false, look);
        }
        if let Some(models) = models {
            let _ = self.place_models(render, &mut drawn, false, models);
        }
        self.note_ruins(id, &drawn.buildings);
        drawn.rooms_lost = lost_in_rooms(&self.damage, id);
        // Something may have come down, or been put back, while the tile was
        // being made. These do nothing when it has not.
        let _ = self.redraw_trees(render, id, &mut drawn, false);
        let _ = self.redraw_buildings(render, id, &mut drawn, false);
        let _ = self.redraw_lights(render, id, &mut drawn, false);
        Ok(Built {
            bytes: drawn.bytes(),
            drawn,
            low_m,
            high_m,
        })
    }

    fn take_over(&mut self, old: &mut DrawnBuilt, new: &mut DrawnBuilt) {
        let is_there = |shop: &u32| {
            *shop < new.changed.had.0
                && (new.buildings.get(*shop as usize)).is_some_and(|it| !it.footprint.is_empty())
        };
        // The goods of the shops that are still there: they stay in their windows.
        for (which, (part, _)) in GOODS_M.iter().enumerate() {
            let Some(goods) = old.goods.get_mut(which) else {
                continue;
            };
            // Where others trade now, they have other goods.
            let trade_there = |places: &[Place]| -> Vec<Place> {
                let kept = |place: &&Place| goods.shops.contains(&place.building);
                places.iter().filter(kept).copied().collect()
            };
            let is_as_before = trade_there(&old.places) == trade_there(&new.places);
            if !is_as_before || !goods.shops.iter().all(is_there) {
                continue;
            }
            let goods = std::mem::take(goods);
            let its = old.parts.extract_if(.., |held| held.part == *part);
            new.parts.extend(its);
            if let Some(held) = new.goods.get_mut(which) {
                *held = goods;
            }
        }
    }

    fn set_visible(&mut self, render: &mut dyn RenderPort, drawn: &DrawnBuilt, visible: bool) {
        for part in &drawn.parts {
            part.show(render, visible, self.is_lit(drawn.quarter));
        }
    }

    fn release(&mut self, render: &mut dyn RenderPort, drawn: &DrawnBuilt) {
        // Each handle was created by this layer and is released once, so a
        // failure here could only mean the renderer already dropped it.
        for part in &drawn.parts {
            part.release(render);
        }
    }
}

/// How many buildings have the paving before them found in one step.
const PAVED_AT_ONCE: usize = 48;

/// Finds the paving before the buildings of a tile from one of them on, some in each step.
fn pave_frontages(
    tile: BuiltTile,
    frontages: Frontages,
    from: usize,
    mut paved: Vec<PavedWay>,
) -> Step<Vec<PavedWay>> {
    if from >= tile.buildings.len() {
        return Step::Done(paved);
    }
    Step::more(move || {
        let to = from + PAVED_AT_ONCE;
        frontages.pave(&tile, from..to, &mut paved);
        pave_frontages(tile, frontages, to, paved)
    })
}

/// What stands near a place, as the tiles being drawn have it.
#[derive(Default)]
pub(crate) struct Standing<'a> {
    pub(crate) buildings: Vec<&'a Building>,
    pub(crate) roads: Vec<&'a Road>,
    /// The middles of the crowns of the trees that stand, and of those on
    /// fire, in Earth-centred metres.
    pub(crate) trees: Vec<DVec3>,
    pub(crate) fires: Vec<DVec3>,
}

/// How far off the middle of a road may be that a place is still on, in radians: some
/// 25 metres.
const PAVED_NEAR_RAD: f64 = 4e-6;

/// Streams the built layer of a tileset: buildings, roads and trees as
/// meshes, and place names for the interface.
///
/// The layer is optional. A tileset without one is drawn as bare terrain.
pub struct BuiltLayer {
    tiles: TileLayer<BuiltContent>,
    /// The tile whose other look is being made, and the job that makes it.
    looking: Option<(TileId, TaskId)>,
    /// The goods that are being made: of which tile, which of [`GOODS_M`] and of which shops,
    /// and the job that makes them.
    stocking: Option<(TileId, usize, ShownGoods, TaskId)>,
    /// The tile whose street furniture is being drawn again, and the job that makes it.
    modelling: Option<(TileId, TaskId)>,
    /// The tile whose trees are being drawn again, and the job that makes them.
    planting: Option<(TileId, TaskId)>,
    /// The parts of buildings that are on their way down.
    falling: Falling,
    /// Whether the changes of the map are others since the tiles were looked through for them.
    has_new_changes: bool,
    /// How often each tile has been made anew because the changes were others.
    renewals: BTreeMap<TileId, u32>,
    /// Whether the lamps are lit after dark, and in which quarters they have no power.
    shines: bool,
    dark: BTreeSet<Quarter>,
}

impl BuiltLayer {
    /// A layer that has asked for nothing yet. A tileset with no built
    /// layer for `state` is drawn with its `base` one.
    pub fn new(state: &str, settings: QualitySettings) -> Self {
        Self {
            tiles: TileLayer::new(
                BUILT_LAYER,
                state,
                Some(crate::earth::BASE_STATE),
                Need::Optional,
                Self::share(settings),
                BuiltContent::default(),
            ),
            looking: None,
            stocking: None,
            modelling: None,
            planting: None,
            falling: Falling::default(),
            has_new_changes: false,
            renewals: BTreeMap::new(),
            shines: false,
            dark: BTreeSet::new(),
        }
    }

    /// Has the parts of buildings that are coming down go on doing so for `seconds`.
    pub(crate) fn let_fall(&mut self, render: &mut dyn RenderPort, seconds: f64) {
        self.falling.step(render, seconds);
    }

    /// How many parts of buildings are on their way down.
    pub(crate) fn falling(&self) -> usize {
        self.falling.count()
    }

    fn share(settings: QualitySettings) -> QualitySettings {
        Self::with_lent(settings, 0)
    }

    /// The layer's own settings, with so many bytes of memory that the terrain does without.
    fn with_lent(settings: QualitySettings, lent_bytes: u64) -> QualitySettings {
        QualitySettings {
            tile_memory_bytes: (settings.tile_memory_bytes as f64 * MEMORY_SHARE) as u64
                + lent_bytes,
            ..settings
        }
    }

    /// Has the roads be open where these say, and nowhere else.
    pub(crate) fn set_openings(&mut self, openings: &[Opening]) {
        self.tiles.set_openings(openings);
    }

    /// Leaves out blocks that something drawn on its own stands in place
    /// of, from the tiles built from now on.
    pub fn leave_out(&mut self, cleared: &[Cleared]) {
        self.tiles
            .rework_content(|content| content.cleared = cleared.to_vec());
    }

    /// Has the map be changed like this from now on. The tiles that are held and are otherwise
    /// are made anew, one after another, and are drawn as they are until then.
    pub fn change(&mut self, changes: Changes) {
        let mut is_new = false;
        self.tiles.rework_content(|content| {
            is_new = changes != *content.changes;
            if is_new {
                content.changes = Arc::new(changes);
            }
        });
        self.has_new_changes |= is_new;
    }

    /// Whether every tile that is held is as the changes of the map have it.
    pub(crate) fn has_every_change(&self) -> bool {
        !self.has_new_changes && !self.tiles.is_renewing()
    }

    /// Looks which tiles are to be made anew: when the changes are new, and when a tile has
    /// come that may have been begun before they were.
    fn renew_changed(&mut self) {
        let placed = self.tiles.take_placed();
        for (id, _) in placed.iter().filter(|(_, was_held)| *was_held) {
            *self.renewals.entry(*id).or_insert(0) += 1;
            // What is being made of it is of the tile as it was.
            self.looking.take_if(|(of, _)| of == id);
            self.stocking.take_if(|(of, ..)| of == id);
            self.modelling.take_if(|(of, _)| of == id);
            self.planting.take_if(|(of, _)| of == id);
        }
        if !self.has_new_changes && placed.is_empty() {
            return;
        }
        self.has_new_changes = false;
        let mut changes = Arc::default();
        self.tiles
            .rework_content(|content| changes = Arc::clone(&content.changes));
        let otherwise = self.tiles.held().filter(|(id, drawn, _)| {
            let listed = Listed {
                id: *id,
                buildings: &drawn.buildings,
                trees: &drawn.trees,
                barriers: &drawn.lines.barriers,
                places: &drawn.places,
            };
            drawn.changed.would_change(&listed, &changes)
        });
        let mut stale: Vec<(bool, TileId)> = otherwise.map(|(id, _, shown)| (shown, id)).collect();
        // Those that are seen first, and of those the finest.
        stale.sort_by_key(|(shown, id)| (!shown, std::cmp::Reverse(id.level)));
        self.tiles.renew(stale.into_iter().map(|(_, id)| id));
    }

    /// Has `pace` times as many tiles taken in with a frame as the settings say.
    pub(crate) fn set_pace(&mut self, pace: usize) {
        self.tiles.set_pace(pace);
    }

    /// Gives the layer so many bytes of memory more than its share, which the terrain does
    /// without. `settings` are those of the tier.
    pub(crate) fn lend(&mut self, settings: QualitySettings, bytes: u64) {
        self.tiles.set_settings(Self::with_lent(settings, bytes));
    }

    /// Changes the quality settings.
    pub fn set_settings(&mut self, settings: QualitySettings) {
        self.tiles.set_settings(Self::share(settings));
    }

    /// What the layer holds, as of the last update.
    pub fn stats(&self) -> LayerStats {
        self.tiles.stats()
    }

    /// What the kinds of surface of the tiles that are drawn take together, in bytes, the
    /// largest first.
    pub(crate) fn weights(&self) -> Vec<(String, u64)> {
        let mut weights: Vec<(String, u64)> = Vec::new();
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        for (id, part) in shown.flat_map(|(id, drawn, _)| drawn.parts.iter().map(move |p| (id, p)))
        {
            let name = format!("{:?}{}", part.part, id.level);
            match weights.iter_mut().find(|(other, _)| *other == name) {
                Some((_, bytes)) => *bytes += part.bytes,
                None => weights.push((name, part.bytes)),
            }
        }
        weights.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
        weights
    }

    /// The state being drawn: the one asked for, or `base` when the tileset
    /// has no built layer for it.
    pub fn state(&self) -> &str {
        self.tiles.state()
    }

    /// The credit that must be shown for the data, once the index has
    /// arrived.
    pub fn attribution(&self) -> Option<&str> {
        self.tiles.index().map(|index| index.attribution.as_str())
    }

    /// True once nothing more will change for the current view.
    pub fn is_settled(&self) -> bool {
        self.tiles.is_settled() && self.has_every_change()
    }

    /// Whether the source of the tiles could not be reached when last asked.
    pub fn is_cut_off(&self) -> bool {
        self.tiles.is_cut_off()
    }

    /// Whether the finest there is of what is built at a place has been made.
    pub(crate) fn has_finest_at(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        self.tiles.has_finest_at(latitude_rad, longitude_rad)
    }

    /// Draws the world as `damage` says it is: every tree that is down, on fire
    /// or burnt drawn as it is and every knocked-out wall section as a hole,
    /// in the tiles held now and in those built later.
    /// Returns how many tiles were drawn again.
    pub fn show_damage(&mut self, render: &mut dyn RenderPort, damage: &DamageBook) -> usize {
        // Kept for the tiles still to come as well as those held now.
        self.tiles.rework_content(|content| {
            if content.damage != *damage {
                content.damage = damage.clone();
            }
        });
        self.tiles
            .rework(|content, id, drawn, _| content.note_ruins(id, &drawn.buildings));
        let mut redrawn = 0;
        self.tiles.rework(|content, id, drawn, shown| {
            let before = drawn.lights_down.clone();
            // Trees take long as well: see `plant_again`.
            let has_felled = felled_in(&content.damage, id) != drawn.felled;
            drawn.replant |= has_felled;
            let _ = content.redraw_lights(render, id, drawn, shown);
            // Buildings take long, so a job makes them: see `detail_near`.
            drawn.rooms_lost = lost_in_rooms(&content.damage, id);
            let breached = content.breached(id, &drawn.buildings);
            drawn.wanted = (breached != drawn.breached).then_some(breached);
            if drawn.wanted.is_some() || has_felled || drawn.lights_down != before {
                redrawn += 1;
            }
        });
        redrawn
    }

    /// Has the trees be as large as a grove says, and those stand that were planted. `count` goes
    /// up with each that is new, from 1. One tile is looked at again at a time. Returns whether one
    /// is to be drawn again.
    pub fn show_grove(&mut self, (grove, count): (&Grove, u64)) -> bool {
        let mut redrawn = None;
        self.tiles.rework(|_, id, drawn, _| {
            if redrawn.is_some() || drawn.grown == count {
                return;
            }
            drawn.grown = count;
            let has_any = !grove.of(id).is_empty();
            if !has_any && drawn.mapped_trees.is_none() {
                return;
            }
            let mapped = (drawn.mapped_trees.take()).unwrap_or_else(|| Arc::clone(&drawn.trees));
            let now = trees_with(&mapped, grove, id);
            drawn.mapped_trees = has_any.then_some(mapped);
            if now == *drawn.trees {
                return;
            }
            redrawn = Some(id);
            drawn.trees = Arc::new(now);
            drawn.replant = true;
        });
        // What is being made of it has the trees of before.
        self.looking.take_if(|(of, _)| redrawn == Some(*of));
        redrawn.is_some()
    }

    /// Has trees and gardens look as they do on a day of the year. One tile is drawn again at a
    /// time, and none whose trees look the same.
    pub fn show_day(&mut self, render: &mut dyn RenderPort, day_of_year: f64) {
        self.tiles
            .rework_content(|content| content.day = day_of_year);
        let mut is_done = false;
        self.tiles.rework(|content, id, drawn, shown| {
            if is_done || drawn.day_checked == day_of_year {
                return;
            }
            drawn.day_checked = day_of_year;
            let species: BTreeSet<TreeSpecies> =
                drawn.trees.iter().map(|tree| tree.species).collect();
            let trees_differ = species
                .iter()
                .any(|species| !species.looks_alike(drawn.day, day_of_year));
            let gardens_differ = drawn.near && !gardens_look_alike(drawn.day, day_of_year);
            if !trees_differ && !gardens_differ {
                return;
            }
            is_done = true;
            drawn.day = day_of_year;
            if drawn.near {
                let tile = tile_of(
                    id,
                    drawn.buildings.to_vec(),
                    &drawn.places,
                    &drawn.roads,
                    &drawn.standing,
                    &drawn.areas,
                );
                let hedges = hedges_mesh(&tile, day_of_year);
                let _ = content.redraw_part(render, Part::Hedges, hedges, drawn, shown);
            }
            drawn.replant |= trees_differ;
        });
    }

    /// Draws the buildings and trees round `eye`, in Earth-centred metres,
    /// with their doors and their leaves, and those further off without, and all of them with
    /// what has broken since. One tile is drawn again at a time, those in which something broke
    /// first and then the nearest, and its new look is made by a job. Finished jobs come out of
    /// `inbox`. Says whether a tile was drawn again.
    pub fn detail_near(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        eye: DVec3,
    ) -> bool {
        if self.looking.is_none() {
            self.looking = self.next_look(ports, eye);
        }
        let Some((wanted, job)) = self.looking else {
            return false;
        };
        inbox.collect_jobs(ports);
        let Some(((), output)) = inbox.take_job(|id| (id == job).then_some(())) else {
            return false;
        };
        self.looking = None;
        let mut look = steps::outcome(output);
        let mut placed = None;
        let mut material = None;
        self.tiles.rework(|content, id, drawn, shown| {
            if id == wanted
                && let Some(look) = look.take()
            {
                let render = ports.render.as_mut();
                placed = content.place_look(render, drawn, shown, look).ok();
                let found = if content.is_lit(drawn.quarter) {
                    content.lit_material(render)
                } else {
                    content.material(render, Part::Buildings)
                };
                material = found.ok();
            }
        });
        let done = placed.is_some();
        if let Some((coming, material)) = placed.zip(material) {
            for part in coming {
                self.falling
                    .begin(ports.render.as_mut(), part, material, eye);
            }
        }
        done
    }

    /// Draws the goods of the shops near `eye`, in Earth-centred metres, in their windows and
    /// inside, and no others: all the shops of a tile would be most of what is drawn. Those of
    /// one tile are made at a time.
    pub fn stock_near(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox, eye: DVec3) {
        if self.stocking.is_none() {
            self.stocking = self.next_stock(ports, eye);
        }
        let Some((wanted, which, _, job)) = self.stocking else {
            return;
        };
        inbox.collect_jobs(ports);
        let Some(((), output)) = inbox.take_job(|id| (id == job).then_some(())) else {
            return;
        };
        let Some((_, _, goods, _)) = self.stocking.take() else {
            return;
        };
        let mut made = steps::outcome(output).zip(Some(goods));
        self.tiles.rework(|content, id, drawn, shown| {
            let Some((part, _)) = GOODS_M.get(which).filter(|_| id == wanted) else {
                return;
            };
            if let Some((pieces, goods)) = made.take() {
                let _ = content.redraw_pieces(ports.render.as_mut(), *part, pieces, drawn, shown);
                if let Some(drawn) = drawn.goods.get_mut(which) {
                    *drawn = goods;
                }
            }
        });
    }

    /// Draws the benches, bins, hydrants and so on near `eye`, in Earth-centred metres, with all
    /// there is to them, and those further off as plain boxes. One tile is drawn again at a time.
    pub fn models_near(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox, eye: DVec3) {
        if self.modelling.is_none() {
            let place = Geodetic::from_ecef(eye);
            let packer = ports.render.mesh_packer();
            let found = self.tiles.held().find_map(|(id, drawn, shown)| {
                let modelled = if shown && away_m(id, place) < MODELS_M[2] {
                    drawn.models_for(place)?
                } else if drawn.modelled.is_empty() {
                    return None;
                } else {
                    Vec::new()
                };
                Some((id, drawn.models_look(id, modelled, packer)))
            });
            self.modelling = found
                .map(|(id, make)| (id, steps::spawn(ports.task.as_mut(), LOOK_PRIORITY, make)));
        }
        let Some((wanted, job)) = self.modelling else {
            return;
        };
        inbox.collect_jobs(ports);
        let Some(((), output)) = inbox.take_job(|id| (id == job).then_some(())) else {
            return;
        };
        self.modelling = None;
        let mut made: Option<MadeModels> = steps::outcome(output);
        self.tiles.rework(|content, id, drawn, shown| {
            if id != wanted {
                return;
            }
            // What has come down since is drawn again the next time round.
            let Some(made) = made.take().filter(|made| made.down == drawn.lights_down) else {
                return;
            };
            let _ = content.place_models(ports.render.as_mut(), drawn, shown, made);
        });
    }

    /// Begins making the goods of a tile that has the wrong ones.
    fn next_stock(
        &self,
        ports: &mut ClientPorts,
        eye: DVec3,
    ) -> Option<(TileId, usize, ShownGoods, TaskId)> {
        let place = Geodetic::from_ecef(eye);
        let packer = ports.render.mesh_packer();
        let (id, which, goods, make) = self
            .tiles
            .held()
            .filter(|(id, _, _)| id.level >= NEAR_FROM_LEVEL)
            .find_map(|(id, drawn, shown)| {
                let looks = GOODS_M.iter().zip(WARES_M).zip(&drawn.goods);
                looks
                    .enumerate()
                    .find_map(|(which, (((part, within_m), near_m), now))| {
                        let is_near = shown && away_m(id, place) < within_m * GOODS_KEPT;
                        if !is_near && now.shops.is_empty() {
                            return None;
                        }
                        let goods = if is_near {
                            drawn.shops_for(eye, (*within_m, near_m), now)
                        } else {
                            ShownGoods::default()
                        };
                        let make =
                            (goods != *now).then(|| drawn.goods_for(id, *part, &goods, packer))?;
                        Some((id, which, goods, make))
                    })
            })?;
        let job = steps::spawn(ports.task.as_mut(), LOOK_PRIORITY, make);
        Some((id, which, goods, job))
    }

    /// Begins making the look of the nearest tile that has the wrong one.
    fn next_look(&self, ports: &mut ClientPorts, eye: DVec3) -> Option<(TileId, TaskId)> {
        let eye = Geodetic::from_ecef(eye);
        let (id, drawn, near, _) = self
            .tiles
            .held()
            .filter_map(|(id, drawn, shown)| {
                let away_m = away_m(id, eye);
                let is_near = shown && away_m < if drawn.near { NOT_NEAR_M } else { NEAR_M };
                let near = is_near && id.level >= NEAR_FROM_LEVEL;
                let is_wrong = near != drawn.near || drawn.wanted.is_some();
                is_wrong.then_some((id, drawn, near, away_m))
            })
            .min_by(|a, b| {
                let has_broken = |it: &DrawnBuilt| it.wanted.is_none();
                has_broken(a.1)
                    .cmp(&has_broken(b.1))
                    .then(a.3.total_cmp(&b.3))
            })?;
        let make = drawn.look(id, near, ports.render.mesh_packer());
        let priority = if drawn.wanted.is_some() {
            CHANGED_PRIORITY
        } else {
            LOOK_PRIORITY
        };
        let job = steps::spawn(ports.task.as_mut(), priority, make);
        Some((id, job))
    }

    /// Has the streets look as wet as `wetness` says, 0 to 1: the wetter, the darker they
    /// are and the more they shine.
    pub fn wet_streets(&mut self, render: &mut dyn RenderPort, wetness: f64) {
        let wet = ((wetness.clamp(0.0, 1.0) * WET_STEPS).round() / WET_STEPS) as f32;
        self.tiles.rework_content(|content| {
            if content.wet == wet {
                return;
            }
            content.wet = wet;
            if let Some(roads) = content.roads {
                let (color, roughness) = road_look(wet);
                let _ = render.set_material_look(roads, color, roughness);
            }
        });
    }

    /// Turns the street lights and the windows on or off, in the tiles held now and in
    /// those built later. Those of the quarters in `dark` stay off.
    pub fn light_streets(
        &mut self,
        render: &mut dyn RenderPort,
        on: bool,
        dark: &BTreeSet<Quarter>,
    ) {
        let mut changed = false;
        self.shines = on;
        self.dark.clone_from(dark);
        self.tiles.rework_content(|content| {
            changed = content.lit != on || content.dark != *dark;
            content.lit = on;
            content.dark.clone_from(dark);
        });
        if !changed {
            return;
        }
        self.tiles.rework(|content, _, drawn, shown| {
            for part in &drawn.parts {
                if part.part.needs_power() || part.lit.is_some() {
                    part.show(render, shown, content.is_lit(drawn.quarter));
                }
            }
        });
    }

    /// Whether `eye`, in Earth-centred metres, is in the room of a shop or
    /// of a house whose door stands open.
    pub fn indoors(&self, eye: DVec3) -> bool {
        let place = Geodetic::from_ecef(eye);
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .any(|(_, drawn, _)| {
                let mut rooms = drawn.rooms.iter().chain(&drawn.home_rooms);
                rooms.any(|room| {
                    room.lamp.distance(eye) < ROOM_ACROSS_M
                        && drawn.room_stands(room)
                        && room.has(&drawn.buildings, &place)
                })
            })
    }

    /// The lamps, lit or not, of the rooms of shops and open houses nearest
    /// `eye`, at most `most` of them and none farther than `within_m`
    /// metres, nearest first, as places in Earth-centred metres. Those of other storeys than
    /// the eye's count as further off. Each comes with whether it is that of a bar.
    pub fn rooms_near(&self, eye: DVec3, within_m: f64, most: usize) -> Vec<(DVec3, bool)> {
        let height_m = Geodetic::from_ecef(eye).height_m;
        let mut near: Vec<(f64, (DVec3, bool))> = self
            .tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| {
                let rooms = drawn.rooms.iter().chain(&drawn.home_rooms);
                rooms.filter(|room| !room.is_a_door && drawn.room_stands(room))
            })
            .filter(|room| room.lamp.distance(eye) < within_m)
            .map(|room| {
                let is_level = (room.floor_m..room.ceiling_m).contains(&height_m);
                let farther_m = if is_level { 0.0 } else { OTHER_STOREY_M };
                (
                    room.lamp.distance(eye) + farther_m,
                    (room.lamp, room.is_a_bar),
                )
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(most);
        near.into_iter().map(|(_, lamp)| lamp).collect()
    }

    /// Where the light that falls out of the windows of the shops nearest `eye` comes from, at
    /// most `most` of them and none farther than `within_m` metres, nearest first, as places in
    /// Earth-centred metres.
    /// None shines in the quarters in `dark`.
    pub(crate) fn shops_shine_near(
        &self,
        eye: DVec3,
        within_m: f64,
        most: usize,
        dark: &BTreeSet<Quarter>,
    ) -> Vec<DVec3> {
        let held = self.tiles.held().filter(|(_, _, shown)| *shown);
        let held = held.filter(|(_, drawn, _)| !dark.contains(&drawn.quarter));
        let mut near: Vec<(f64, DVec3)> = held
            .flat_map(|(_, drawn, _)| {
                let rooms = drawn.rooms.iter();
                rooms.filter(|room| drawn.room_stands(room))
            })
            .map(|room| (room.before.distance(eye), room.before))
            .filter(|(away_m, _)| *away_m < within_m)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(most);
        near.into_iter().map(|(_, at)| at).collect()
    }

    /// Whether the lamps of a quarter shine now.
    pub(crate) fn shines_in(&self, quarter: Quarter) -> bool {
        self.shines && !self.dark.contains(&quarter)
    }

    /// The fronts of the houses that are drawn.
    pub(crate) fn house_fronts(&self) -> impl Iterator<Item = HouseFront> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| {
                let fronts = drawn.fronts.iter().copied();
                fronts.filter(|front| !drawn.is_by_a_ruin(front.door))
            })
    }

    /// The walls with front doors of the houses within so many metres of `eye`.
    pub(crate) fn facades_near(&self, eye: DVec3, within_m: f64) -> Vec<Facade> {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown
            .flat_map(|(_, drawn, _)| drawn.facades.iter())
            .filter(|facade| facade.door.distance(eye) < within_m)
            .copied()
            .collect()
    }

    /// The escalators of the tiles that are drawn.
    pub(crate) fn escalators(&self) -> impl Iterator<Item = Escalator> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.escalators.iter().copied())
    }

    /// The street lamps nearest `eye` that are on, at most `most` of them
    /// and none farther than `within_m` metres, nearest first, as places in
    /// Earth-centred metres.
    pub fn lamps_near(&mut self, eye: DVec3, within_m: f64, most: usize) -> Vec<DVec3> {
        let (mut lit, mut dark) = (false, BTreeSet::new());
        self.tiles.rework_content(|content| {
            lit = content.lit;
            dark.clone_from(&content.dark);
        });
        if !lit || most == 0 {
            return Vec::new();
        }
        let mut near: Vec<(f64, DVec3)> = self
            .tiles
            .held()
            .filter(|(_, drawn, shown)| *shown && !dark.contains(&drawn.quarter))
            .flat_map(|(_, drawn, _)| {
                drawn.lights.iter().filter(|light| {
                    !drawn.lights_down.contains(&light.number)
                        && !drawn.lamps_out.contains(&light.number)
                })
            })
            .map(|light| {
                let lamp = light.lamp();
                (lamp.distance(eye), lamp)
            })
            .filter(|(away_m, _)| *away_m < within_m)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(most);
        near.into_iter().map(|(_, lamp)| lamp).collect()
    }

    /// The street lights that stand within `within_m` metres of `eye`, each by the top of its
    /// arm in Earth-centred metres, with the compass direction the arm points in radians.
    pub(crate) fn light_tops_near(&self, eye: DVec3, within_m: f64) -> Vec<(DVec3, f64)> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| {
                let stands = |light: &&StreetLight| !drawn.lights_down.contains(&light.number);
                drawn.lights.iter().filter(stands)
            })
            .map(|light| (light.top(), light.heading_rad))
            .filter(|(top, _)| top.distance(eye) < within_m)
            .collect()
    }

    /// The tops of the piles of docks within `within_m` metres of `eye`, in Earth-centred
    /// metres, with the sea `sea_m` metres above the ellipsoid.
    pub(crate) fn pile_tops_near(&self, eye: DVec3, within_m: f64, sea_m: f64) -> Vec<DVec3> {
        let around = GeoRect::around(Geodetic::from_ecef(eye), within_m);
        let mut tops = Vec::new();
        for id in self.shown_in(&around) {
            let mut tile = BuiltTile::empty(id);
            tile.areas = self.areas_of(id).map(<[_]>::to_vec).unwrap_or_default();
            tops.extend(dock_piles(&tile).into_iter().filter_map(|(at, over_m)| {
                let top = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, sea_m + over_m)
                    .to_ecef();
                (top.distance(eye) < within_m).then_some(top)
            }));
        }
        tops
    }

    /// The place names of the tiles being drawn.
    pub fn labels(&self) -> impl Iterator<Item = &Label> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.labels.iter())
    }

    /// The height of the highest flat top being drawn, such as a pier's
    /// deck, under feet at `feet_m`. Heights are in metres above the
    /// ellipsoid.
    pub fn flat_top_under(
        &self,
        latitude_rad: f64,
        longitude_rad: f64,
        feet_m: f64,
    ) -> Option<f64> {
        self.tiles
            .held()
            .filter(|(_, drawn, shown)| {
                let extent = drawn.buildings_extent;
                *shown && extent.is_some_and(|it| it.contains(latitude_rad, longitude_rad))
            })
            .filter_map(|(_, drawn, _)| {
                flat_top_under(
                    drawn.standing_buildings(),
                    latitude_rad,
                    longitude_rad,
                    feet_m,
                )
            })
            .max_by(f64::total_cmp)
    }

    /// Whether a garage for cars that is being drawn stands at a latitude and longitude, in
    /// radians.
    pub(crate) fn has_garage_at(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        let at = (longitude_rad.to_degrees(), latitude_rad.to_degrees());
        self.tiles.held().any(|(id, drawn, shown)| {
            shown
                && id.bounds().contains(latitude_rad, longitude_rad)
                && drawn.areas.iter().any(|area| {
                    let corners = area.outline.iter().map(|corner| corner.point);
                    area.kind == PavedKind::Garage
                        && inside_footprint(
                            &corners
                                .map(|point| (point.longitude_deg, point.latitude_deg))
                                .collect::<Vec<_>>(),
                            at,
                        )
                })
        })
    }

    /// Whether a floating dock that is being drawn is over the water at a latitude and
    /// longitude, in radians.
    pub(crate) fn has_dock_over(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        self.tiles.held().any(|(id, drawn, shown)| {
            shown
                && id.bounds().contains(latitude_rad, longitude_rad)
                && ow_built::is_under_dock(&drawn.areas, latitude_rad, longitude_rad)
        })
    }

    /// How far from one place towards another the first wall, roof or awning
    /// of the buildings being drawn is, in metres, when one is in the way.
    pub fn wall_between(&self, from: Geodetic, to: Geodetic) -> Option<f64> {
        let (start, end) = (from.to_ecef(), to.to_ecef());
        let between = GeoRect {
            west_rad: from.longitude_rad.min(to.longitude_rad),
            south_rad: from.latitude_rad.min(to.latitude_rad),
            east_rad: from.longitude_rad.max(to.longitude_rad),
            north_rad: from.latitude_rad.max(to.latitude_rad),
        };
        // As far as anything hangs over the walls it is on.
        let near = between.expanded(HANGS_OUT_M / ow_geo::WGS84_A_M / from.latitude_rad.cos());
        let line = Line::between(from, to);
        let reaches = |extent: &Option<GeoRect>| extent.is_some_and(|it| it.intersects(&near));
        self.tiles
            .held()
            .filter(|(_, drawn, shown)| *shown && reaches(&drawn.buildings_extent))
            .flat_map(|(_, drawn, _)| {
                let met = drawn.awnings.met(start, end).filter_map(|(share, it)| {
                    // What a look begins in is not in its way.
                    let is_met = share > 0.0 && !drawn.is_by_a_ruin(Geodetic::from_ecef(it.middle));
                    is_met.then_some(share)
                });
                let rooms = drawn.rooms.iter().chain(&drawn.home_rooms);
                let ceilings = rooms.filter_map(move |room| {
                    (!room.is_a_door
                        && room.lamp.distance(start) < ROOM_ACROSS_M
                        && drawn.room_stands(room)
                        && room.has(&drawn.buildings, &from))
                    .then(|| {
                        let met = [room.ceiling_met(&from, &to), room.wall_met(start, end)];
                        met.into_iter().flatten().min_by(f64::total_cmp)
                    })
                    .flatten()
                });
                let met = met.chain(ceilings);
                met.map(|share| share * start.distance(end)).chain(
                    drawn
                        .buildings_extent
                        .filter(|extent| extent.intersects(&between))
                        .and_then(|_| wall_between(drawn.standing_near(near, &line), from, to)),
                )
            })
            .min_by(f64::total_cmp)
    }

    /// The names of the shops in the tiles being drawn, over their doors.
    pub fn signs(&self) -> impl Iterator<Item = &ShopSign> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| {
                let signs = drawn.signs.iter();
                signs.filter(|sign| !drawn.is_by_a_ruin(sign.at))
            })
    }

    /// How often a tile has been made anew because the map was changed, for whoever keeps
    /// something that was made of it.
    pub(crate) fn renewals_of(&self, tile: TileId) -> u32 {
        self.renewals.get(&tile).copied().unwrap_or(0)
    }

    /// The same of the tiles together that touch an area.
    pub(crate) fn renewals_in(&self, area: &GeoRect) -> u32 {
        let touching = self.renewals.iter();
        let touching = touching.filter(|(id, _)| id.bounds().intersects(area));
        touching.map(|(_, times)| times).sum()
    }

    /// The level of the tile being drawn at a place.
    pub(crate) fn level_at(&self, latitude_rad: f64, longitude_rad: f64) -> Option<u8> {
        self.tiles.finest_shown_at(latitude_rad, longitude_rad)
    }

    /// Gives `take` the buildings and roads of the tiles being drawn that
    /// touch an area.
    pub(crate) fn built_in(&self, area: &GeoRect, take: &mut dyn FnMut(&[Building], &[Road])) {
        for (id, drawn, shown) in self.tiles.held() {
            if shown && id.bounds().intersects(area) {
                take(&drawn.buildings, &drawn.roads);
            }
        }
    }

    /// Gives `take` where each thing that stands outdoors away from the streets is, in the
    /// tiles held that touch an area, and how far it reaches from its middle, in metres.
    pub(crate) fn outdoor_things_in(&self, area: &GeoRect, take: &mut dyn FnMut(GeoPoint, f64)) {
        for (id, drawn, _) in self.tiles.held() {
            if !id.bounds().intersects(area) {
                continue;
            }
            for thing in drawn.fittings.iter() {
                if let FittingKind::Outdoor(kind) = thing.kind {
                    let (long_m, deep_m, _) = kind.size_m();
                    take(thing.point, hypot(long_m, deep_m) * 0.5);
                }
            }
        }
    }

    /// Gives `take` the car parks and aprons of the tiles held that touch an area.
    pub(crate) fn paved_in(&self, area: &GeoRect, take: &mut dyn FnMut(&[PavedArea])) {
        for (id, drawn, _) in self.tiles.held() {
            if id.bounds().intersects(area) {
                take(&drawn.areas);
            }
        }
    }

    /// The paved areas and what floats in the harbours of a tile that is held.
    pub(crate) fn areas_of(&self, tile: TileId) -> Option<&[PavedArea]> {
        let held = self.tiles.held().find(|(id, _, _)| *id == tile);
        held.map(|(_, drawn, _)| drawn.areas.as_slice())
    }

    /// The cranes over the building sites of a tile that is held.
    pub(crate) fn cranes_of(&self, tile: TileId) -> &[SiteCrane] {
        let held = self.tiles.held().find(|(id, _, _)| *id == tile);
        held.map_or(&[], |(_, drawn, _)| drawn.cranes.as_slice())
    }

    /// What stands on the floating docks of a tile that is held, and the numbers of what is down
    /// there.
    pub(crate) fn afloat_in(&self, tile: TileId) -> Option<(&Arc<[DockThing]>, &[u32])> {
        let (_, drawn, _) = self.tiles.held().find(|(id, _, _)| *id == tile)?;
        Some((&drawn.afloat, &drawn.lights_down))
    }

    /// The numbers of the boats of a tile that have been taken off their berths, in order.
    pub(crate) fn boats_gone(&self, tile: TileId) -> Vec<u32> {
        let held = self.tiles.held().find(|(id, _, _)| *id == tile);
        let down = held.map_or(&[][..], |(_, drawn, _)| drawn.lights_down.as_slice());
        let gone = down.iter().filter(|number| is_a_boat(**number));
        gone.copied().collect()
    }

    /// The tiles being drawn that touch an area.
    pub(crate) fn shown_in(&self, area: &GeoRect) -> Vec<TileId> {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown
            .map(|(id, _, _)| id)
            .filter(|id| id.bounds().intersects(area))
            .collect()
    }

    /// The tiles held next to one, of its own level.
    fn beside(&self, tile: TileId) -> impl Iterator<Item = (TileId, &DrawnBuilt)> {
        // A little wider, so that the tiles at its corners touch it as well.
        let around = tile.bounds().expanded(1e-7);
        self.tiles
            .held()
            .filter(move |(id, ..)| {
                *id != tile && id.level == tile.level && id.bounds().intersects(&around)
            })
            .map(|(id, drawn, _)| (id, drawn))
    }

    /// How many tiles are held next to one, of its own level.
    pub(crate) fn count_beside(&self, tile: TileId) -> usize {
        self.beside(tile).count()
    }

    /// The buildings of a tile that is held, the places in them, and which wall sections of the
    /// building at a place in the list are knocked out, one bit each.
    pub(crate) fn walls_in(&self, tile: TileId) -> Option<Walls<'_>> {
        let (_, drawn, _) = self.tiles.held().find(|(id, _, _)| *id == tile)?;
        Some(Walls {
            buildings: &drawn.buildings,
            places: &drawn.places,
            breached: &drawn.breached,
        })
    }

    /// How to find the drives and paths, or the other paving of one kind, of a tile that is
    /// held. `None` when it has none.
    pub(crate) fn ways_in(&self, tile: TileId, kind: WayKind) -> Option<Rest<Vec<PavedWay>>> {
        let drawn = self.tiles.get(tile)?;
        let is_by_a_house = matches!(kind, WayKind::ToADoor | WayKind::Frontage);
        if !is_by_a_house && drawn.areas.is_empty() {
            return None;
        }
        let (buildings, places) = (Arc::clone(&drawn.buildings), Arc::clone(&drawn.places));
        let (roads, standing) = (Arc::clone(&drawn.roads), Arc::clone(&drawn.standing));
        let (areas, trees) = (Arc::clone(&drawn.areas), Arc::clone(&drawn.trees));
        let beside = self.beside(tile).filter(|_| kind == WayKind::Frontage);
        let beside: Vec<Arc<Vec<Road>>> =
            beside.map(|(_, drawn)| Arc::clone(&drawn.roads)).collect();
        Some(Box::new(move || {
            let mut tile = tile_of(tile, buildings.to_vec(), &places, &roads, &standing, &areas);
            match kind {
                WayKind::ToADoor => Step::more(move || Step::Done(paved_ways(&tile))),
                WayKind::Frontage => {
                    let beside: Vec<&Road> = beside.iter().flat_map(|roads| roads.iter()).collect();
                    match Frontages::of(&tile, &beside) {
                        Some(frontages) => pave_frontages(tile, frontages, 0, Vec::new()),
                        None => Step::Done(Vec::new()),
                    }
                }
                _ => {
                    tile.trees = trees.to_vec();
                    Step::more(move || Step::Done(paved_areas(&tile, kind)))
                }
            }
        }))
    }

    /// The cemeteries of a tile that is held, if it has any.
    pub(crate) fn burials_of(&self, tile: TileId) -> Option<Burials> {
        let (id, drawn, _) = self.tiles.held().find(|(id, _, _)| *id == tile)?;
        let is_one = |area: &PavedArea| {
            matches!(area.kind, PavedKind::Cemetery | PavedKind::SoldiersCemetery)
        };
        if !drawn.areas.iter().any(is_one) {
            return None;
        }
        let mut tile = tile_of(
            id,
            drawn.buildings.to_vec(),
            &drawn.places,
            &drawn.roads,
            &drawn.standing,
            &drawn.areas,
        );
        tile.trees = drawn.trees.to_vec();
        Burials::of(&tile)
    }

    /// The trees that stand within some metres of an eye.
    pub(crate) fn trees_near(&self, eye: DVec3, within_m: f64) -> Vec<Host> {
        let mut near = Vec::new();
        for (_, drawn, _) in self.tiles.held().filter(|(_, _, shown)| *shown) {
            for (index, tree) in drawn.trees.iter().enumerate() {
                if tree.is_gone() {
                    continue;
                }
                let foot = Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    f64::from(tree.base_m),
                )
                .to_ecef();
                if foot.distance(eye) < within_m && is_green(look_of(&drawn.felled, index as u32)) {
                    near.push(Host { foot, tree: *tree });
                }
            }
        }
        near
    }

    /// The trees that stand within some metres of an eye, each by its tile and its place in the
    /// tile's list.
    pub(crate) fn standing_trees_near(
        &self,
        eye: DVec3,
        within_m: f64,
    ) -> Vec<((TileId, u32), Tree)> {
        let place = Geodetic::from_ecef(eye);
        let north_m = MEAN_RADIUS_M.to_radians();
        let east_m = north_m * place.latitude_rad.cos();
        let mut near = Vec::new();
        for (id, drawn, _) in self.tiles.held().filter(|(_, _, shown)| *shown) {
            if away_m(id, place) > within_m {
                continue;
            }
            for (index, tree) in (0_u32..).zip(drawn.trees.iter()) {
                let away = DVec3::new(
                    (tree.point.longitude_deg - place.longitude_deg()) * east_m,
                    (tree.point.latitude_deg - place.latitude_deg()) * north_m,
                    f64::from(tree.base_m) - place.height_m,
                );
                let stands = !tree.is_gone() && is_green(look_of(&drawn.felled, index));
                if away.length() < within_m && stands {
                    near.push(((id, index), *tree));
                }
            }
        }
        near
    }

    /// The trees with a crown that stand within some metres of an eye: the foot of each, and
    /// the radius of its trunk in metres with how much less that is for each metre up.
    pub(crate) fn crowned_trees_near(&self, eye: DVec3, within_m: f64) -> Vec<Trunk> {
        let mut near = Vec::new();
        for (_, drawn, _) in self.tiles.held().filter(|(_, _, shown)| *shown) {
            for (index, tree) in drawn.trees.iter().enumerate() {
                if tree.is_gone() {
                    continue;
                }
                let foot = Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    f64::from(tree.base_m),
                );
                let stands = foot.to_ecef().distance(eye) < within_m
                    && is_green(look_of(&drawn.felled, index as u32));
                let trunk = trunk_of(tree).zip(trunk_tapers(tree));
                if let Some(((trunk_m, _), tapers)) = trunk.filter(|_| stands) {
                    near.push((foot, (trunk_m, tapers)));
                }
            }
        }
        near
    }

    /// The garden grills that stand in the tiles held near an eye, in metres, by where they
    /// stand.
    pub(crate) fn grills_near(&self, eye: DVec3, within_m: f64) -> Vec<Geodetic> {
        let held = self.tiles.held().filter(|(_, _, shown)| *shown);
        held.flat_map(|(_, drawn, _)| {
            let grills = drawn.fittings.iter().filter(|thing| {
                thing.kind == FittingKind::Outdoor(ow_built::OutdoorKind::KettleGrill)
                    && !drawn.lights_down.contains(&thing.number)
            });
            grills.map(|thing| {
                Geodetic::from_degrees(
                    thing.point.latitude_deg,
                    thing.point.longitude_deg,
                    f64::from(thing.base_m),
                )
            })
        })
        .filter(|foot| foot.to_ecef().distance(eye) < within_m)
        .collect()
    }

    /// The trees on fire in the tiles being drawn.
    pub(crate) fn fires(&self) -> Vec<Fire> {
        self.tiles
            .held()
            .filter(|(_, drawn, shown)| *shown && !drawn.felled.is_empty())
            .flat_map(|(_, drawn, _)| {
                let burning = drawn
                    .felled
                    .iter()
                    .filter(|(_, look)| *look == TreeLook::Burning);
                burning.filter_map(|(index, _)| {
                    let tree = drawn.trees.get(*index as usize)?;
                    Some(Fire {
                        burns: Burns::Tree,
                        crown: Geodetic::from_degrees(
                            tree.point.latitude_deg,
                            tree.point.longitude_deg,
                            f64::from(tree.base_m + tree.height_m * 0.7),
                        )
                        .to_ecef(),
                        radius_m: tree.crown_radius_m,
                    })
                })
            })
            .collect()
    }

    /// What stands within some metres of the middle of `flat`, or has its
    /// first corner or a point of its line there.
    pub(crate) fn standing_near(&self, flat: &Flat, within_m: f64) -> Standing<'_> {
        let is_near = |point: GeoPoint| {
            let (east, north) = flat.of(point);
            east.abs() < within_m && north.abs() < within_m
        };
        let mut standing = Standing::default();
        for (_, drawn, _) in self.tiles.held().filter(|(_, _, shown)| *shown) {
            standing.buildings.extend(
                drawn
                    .buildings
                    .iter()
                    .filter(|building| building.footprint.first().is_some_and(|at| is_near(*at))),
            );
            standing.roads.extend(
                drawn
                    .roads
                    .iter()
                    .filter(|road| road.points.iter().any(|at| is_near(at.point))),
            );
            for (index, tree) in drawn.trees.iter().enumerate() {
                if tree.is_gone() || !is_near(tree.point) {
                    continue;
                }
                let crown = Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    f64::from(tree.base_m + tree.height_m * 0.7),
                )
                .to_ecef();
                match look_of(&drawn.felled, index as u32) {
                    TreeLook::Standing | TreeLook::Torn(_) => standing.trees.push(crown),
                    TreeLook::Burning => standing.fires.push(crown),
                    _ => {}
                }
            }
        }
        standing
    }

    /// The bells in the towers of churches nearer to a place in Earth-centred metres than
    /// `within_m`: where each hangs.
    pub(crate) fn bells_near(&self, at: DVec3, within_m: f64) -> Vec<DVec3> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| ow_built::bells(&drawn.buildings))
            .map(|bell| bell.to_ecef())
            .filter(|bell| bell.distance(at) < within_m)
            .collect()
    }

    /// The shops nearer to a place in Earth-centred metres than `within_m` that are being fitted
    /// out to open soon: a place in the doorway of each.
    pub(crate) fn fitted_out_near(&self, at: DVec3, within_m: f64) -> Vec<DVec3> {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown
            .flat_map(|(_, drawn, _)| drawn.fitted_out.iter().copied())
            .filter(|shop| shop.distance(at) < within_m)
            .collect()
    }

    /// The houses nearer to a place in Earth-centred metres than `within_m` that are being taken
    /// down or built.
    pub(crate) fn works_near(&self, at: DVec3, within_m: f64) -> Vec<HouseWork> {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown
            .flat_map(|(_, drawn, _)| drawn.changed.rebuilt.sites.iter())
            .map(|site| HouseWork {
                stage: site.stage,
                posts: (site.posts().iter())
                    .map(|post| {
                        let (latitude, longitude) =
                            (post.point.latitude_deg, post.point.longitude_deg);
                        Geodetic::from_degrees(latitude, longitude, post.height_m).to_ecef()
                    })
                    .collect(),
            })
            .filter(|work| work.posts.iter().any(|post| post.distance(at) < within_m))
            .collect()
    }

    /// What stands outdoors within so many metres of a place in Earth-centred metres and is
    /// heard, as [`is_heard`] says: what each is and its middle, in Earth-centred metres.
    pub(crate) fn sounding_near(&self, at: DVec3, within_m: f64) -> Vec<(Prop, DVec3)> {
        let mut near = Vec::new();
        for (_, drawn, _) in self.tiles.held().filter(|(_, _, shown)| *shown) {
            for fitting in drawn.fittings.iter() {
                let FittingKind::Outdoor(kind) = fitting.kind else {
                    continue;
                };
                let prop = kind.model();
                if !is_heard(prop) || drawn.lights_down.contains(&fitting.number) {
                    continue;
                }
                let up_m = f64::from(fitting.base_m) + f64::from(prop.size_m().y) * 0.5;
                let (latitude, longitude) =
                    (fitting.point.latitude_deg, fitting.point.longitude_deg);
                let place = Geodetic::from_degrees(latitude, longitude, up_m).to_ecef();
                if place.distance(at) < within_m {
                    near.push((prop, place));
                }
            }
        }
        near
    }

    /// Where the streets of the tiles being drawn cross.
    pub fn crossroads(&self) -> impl Iterator<Item = &ow_built::Crossroads> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.crossroads.iter())
    }

    /// Where buses stop in the tiles being drawn, at height 0.
    pub fn bus_stops(&self) -> impl Iterator<Item = Geodetic> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.standing.iter())
            .filter(|thing| thing.kind == ow_built::FittingKind::BusStop)
            .map(|thing| {
                Geodetic::from_degrees(thing.point.latitude_deg, thing.point.longitude_deg, 0.0)
            })
    }

    /// The roads of the tiles being drawn, for a map.
    pub fn roads(&self) -> impl Iterator<Item = &Road> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.roads.iter())
    }

    /// The roads of the tiles being drawn that may reach a place.
    fn roads_at(&self, place: Geodetic) -> impl Iterator<Item = &Road> {
        let area = GeoRect {
            west_rad: place.longitude_rad - PAVED_NEAR_RAD,
            south_rad: place.latitude_rad - PAVED_NEAR_RAD,
            east_rad: place.longitude_rad + PAVED_NEAR_RAD,
            north_rad: place.latitude_rad + PAVED_NEAR_RAD,
        };
        let meets = move |extent: &Option<GeoRect>| extent.is_some_and(|it| it.intersects(&area));
        self.tiles
            .held()
            .filter(move |(_, drawn, shown)| *shown && meets(&drawn.roads_extent))
            .flat_map(|(_, drawn, _)| drawn.roads.iter().zip(&drawn.road_extents))
            .filter(move |(_, extent)| meets(extent))
            .map(|(road, _)| road)
    }

    /// Whether a place, in Earth-centred metres, is on a road, a path or a pavement of
    /// the tiles being drawn.
    pub(crate) fn is_paved(&self, at: DVec3) -> bool {
        let place = Geodetic::from_ecef(at);
        is_road_at(self.roads_at(place), &Flat::around(place))
    }

    /// How high over the ground what is laid along the roads there is drawn at a place, in
    /// metres: 0 where nothing is.
    pub(crate) fn laid_at_m(&self, at: DVec3) -> f64 {
        let place = Geodetic::from_ecef(at);
        laid_at_m(self.roads_at(place), &Flat::around(place))
    }

    /// The roads of those tiles being drawn that have a road within an area,
    /// and perhaps some just outside it.
    pub fn roads_around(&self, area: GeoRect) -> impl Iterator<Item = &Road> {
        self.tiles
            .held()
            .filter(move |(_, drawn, shown)| {
                *shown
                    && drawn
                        .roads_extent
                        .is_some_and(|extent| extent.intersects(&area))
            })
            .flat_map(|(_, drawn, _)| drawn.roads.iter())
    }

    /// The holes in those roads.
    pub fn potholes_around(&self, area: GeoRect) -> impl Iterator<Item = &Pothole> {
        self.tiles
            .held()
            .filter(move |(_, drawn, shown)| {
                let extent = drawn.roads_extent;
                *shown && extent.is_some_and(|extent| extent.intersects(&area))
            })
            .flat_map(|(_, drawn, _)| drawn.potholes.iter())
    }

    /// The stop signs and the give way signs that stand near a place, as far as they are drawn:
    /// where each is, the compass direction it faces, in radians, and whether it says to give
    /// way.
    pub fn signs_before_junctions(
        &self,
        near: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = (Geodetic, f64, bool)> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| {
                let stands = |sign: &&Fitting| {
                    matches!(sign.kind, FittingKind::StopSign | FittingKind::GiveWaySign)
                        && !drawn.lights_down.contains(&sign.number)
                };
                drawn.fittings.iter().filter(stands)
            })
            .map(|sign| {
                let (latitude, longitude) = (sign.point.latitude_deg, sign.point.longitude_deg);
                let height_m = f64::from(sign.base_m);
                let place = Geodetic::from_degrees(latitude, longitude, height_m);
                let gives_way = sign.kind == FittingKind::GiveWaySign;
                (place, sign.heading_rad, gives_way)
            })
            .filter(move |(place, _, _)| flat_distance_m(*place, near) < within_m)
    }

    /// The machines within so many metres of a place in Earth-centred metres that hum or tick, on
    /// the street and in the rooms that are drawn: what each is and its middle, in
    /// Earth-centred metres.
    pub(crate) fn machines_near(&self, at: DVec3, within_m: f64) -> Vec<(Prop, DVec3)> {
        let mut near: Vec<(Prop, DVec3)> = Vec::new();
        for (_, drawn, _) in self.tiles.held().filter(|(_, _, shown)| *shown) {
            near.extend(drawn.machines.iter().map(|it| (it.prop, it.at)));
            for fitting in drawn.fittings.iter() {
                let prop = match fitting.kind {
                    FittingKind::VendingMachine => Prop::VendingMachine,
                    FittingKind::UtilityBox => Prop::UtilityBox,
                    FittingKind::StreetClock => Prop::StreetClock,
                    _ => continue,
                };
                if drawn.lights_down.contains(&fitting.number) {
                    continue;
                }
                let up_m = f64::from(prop.size_m().y) * 0.5;
                let (latitude, longitude) =
                    (fitting.point.latitude_deg, fitting.point.longitude_deg);
                let height_m = f64::from(fitting.base_m) + up_m;
                let place = Geodetic::from_degrees(latitude, longitude, height_m);
                near.push((prop, place.to_ecef()));
            }
            near.retain(|(_, place)| place.distance(at) < within_m);
        }
        near
    }

    /// The benches, litter bins and picnic tables within so many metres of a place in
    /// Earth-centred metres, as far as they are drawn: where each stands and the compass
    /// direction it faces, in radians.
    pub(crate) fn picnickers_near(&self, at: DVec3, within_m: f64) -> Vec<(Geodetic, f64)> {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown
            .flat_map(|(_, drawn, _)| {
                let stands = |fitting: &&Fitting| {
                    matches!(
                        fitting.kind,
                        FittingKind::Bench | FittingKind::Bin | FittingKind::PicnicTable
                    ) && !drawn.lights_down.contains(&fitting.number)
                };
                drawn.fittings.iter().filter(stands)
            })
            .map(|fitting| {
                let (latitude, longitude) =
                    (fitting.point.latitude_deg, fitting.point.longitude_deg);
                let height_m = f64::from(fitting.base_m);
                let place = Geodetic::from_degrees(latitude, longitude, height_m);
                (place, fitting.heading_rad)
            })
            .filter(|(place, _)| place.to_ecef().distance(at) < within_m)
            .collect()
    }

    /// The bins of houses at the kerb within so many metres of a place in Earth-centred
    /// metres, in the tiles that `are_out` says have theirs out, as far as they are drawn.
    pub(crate) fn kerb_bins_near(
        &self,
        at: DVec3,
        within_m: f64,
        are_out: impl Fn(TileId) -> bool,
    ) -> Vec<KerbBins> {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown
            .filter(|(id, _, _)| are_out(*id))
            .flat_map(|(_, drawn, _)| {
                let bins = drawn.bins.iter();
                bins.filter(|bins| drawn.stands(bins.building))
            })
            .filter(|bins| {
                let (latitude, longitude) = (bins.point.latitude_deg, bins.point.longitude_deg);
                let height_m = f64::from(bins.base_m);
                let place = Geodetic::from_degrees(latitude, longitude, height_m);
                place.to_ecef().distance(at) < within_m
            })
            .copied()
            .collect()
    }

    /// How many tiles are drawn that have bins of houses.
    pub(crate) fn tiles_with_bins(&self) -> usize {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown.filter(|(_, drawn, _)| !drawn.bins.is_empty()).count()
    }

    /// How many tiles are drawn.
    pub(crate) fn tiles_shown(&self) -> usize {
        self.tiles.held().filter(|(_, _, shown)| *shown).count()
    }

    /// The tops of the flagpoles that stand near a place, as far as they are drawn.
    pub(crate) fn flagpoles_near(&self, near: Geodetic, within_m: f64) -> Vec<Geodetic> {
        let shown = self.tiles.held().filter(|(_, _, shown)| *shown);
        shown
            .flat_map(|(_, drawn, _)| {
                let stands = |pole: &&Fitting| {
                    pole.kind == FittingKind::FlagPole && !drawn.lights_down.contains(&pole.number)
                };
                drawn.fittings.iter().filter(stands)
            })
            .map(|pole| {
                let (latitude, longitude) = (pole.point.latitude_deg, pole.point.longitude_deg);
                let top_m = f64::from(pole.base_m) + FLAGPOLE_M;
                Geodetic::from_degrees(latitude, longitude, top_m)
            })
            .filter(|top| flat_distance_m(*top, near) < within_m)
            .collect()
    }

    /// Runs one frame of streaming for `view`, taking this layer's answers
    /// from `inbox`.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        view: &View,
        error_scale: f64,
    ) {
        // Those near by, or damaged, were drawn again since.
        self.tiles.weigh(DrawnBuilt::bytes);
        // The shared materials live as long as the layer; the
        // renderer frees them with everything else when it shuts down.
        self.tiles.update(ports, inbox, view, error_scale);
        self.renew_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, TreeSpecies};
    use ow_destruction::{Condition, ObjectKey};
    use ow_port_render::ReadyMesh;

    #[test]
    fn wet_streets_are_darker_and_shine_more() {
        let ((dry, dry_rough), (wet, wet_rough)) = (road_look(0.0), road_look(1.0));
        assert_eq!((dry, dry_rough), ([1.0; 4], ROAD_ROUGHNESS));
        assert!(wet[0] < 0.7 && wet[3] >= 1.0 && wet_rough < dry_rough * 0.6);
    }

    #[test]
    fn the_first_wall_or_roof_on_a_line_is_found() {
        let flat = Flat::around(Geodetic::from_degrees(34.0, -118.5, 0.0));
        // Places in metres east and north of a corner of a house ten metres
        // square and six high, whose foot is at 20 m.
        let at = |east: f64, north: f64, height_m: f64| {
            let metres = 6_378_137.0_f64.to_radians();
            Geodetic::from_degrees(
                34.0 + north / metres,
                -118.5 + east / (metres * 34.0_f64.to_radians().cos()),
                height_m,
            )
        };
        let corner = |east: f64, north: f64| {
            let place = at(east, north, 0.0);
            GeoPoint::new(
                place.longitude_rad.to_degrees(),
                place.latitude_rad.to_degrees(),
            )
        };
        assert!((flat.of(corner(3.0, 4.0)).0 - 3.0).abs() < 1e-3);
        let mut house = Building {
            footprint: vec![
                corner(0.0, 0.0),
                corner(10.0, 0.0),
                corner(10.0, 10.0),
                corner(0.0, 10.0),
            ],
            base_m: 20.0,
            height_m: 6.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200; 3],
            roof_color: [100; 3],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        let along =
            |house: &Building, from, to| wall_between(std::slice::from_ref(house), from, to);
        // From the street into it, and from inside it out.
        let wall = along(&house, at(5.0, -2.0, 22.0), at(5.0, 4.0, 22.0));
        assert!(wall.is_some_and(|m| (m - 2.0).abs() < 0.01), "{wall:?}");
        let wall = along(&house, at(5.0, 3.0, 22.0), at(5.0, -5.0, 22.0));
        assert!(wall.is_some_and(|m| (m - 3.0).abs() < 0.01), "{wall:?}");
        // Down onto the roof from above it.
        let roof = along(&house, at(5.0, 5.0, 28.0), at(5.0, 5.0, 24.0));
        assert!(roof.is_some_and(|m| (m - 2.0).abs() < 0.01), "{roof:?}");
        // Over it, beside it and short of it.
        assert_eq!(
            along(&house, at(5.0, -2.0, 27.0), at(5.0, 20.0, 29.0)),
            None
        );
        assert_eq!(
            along(&house, at(-1.0, -2.0, 22.0), at(-1.0, 20.0, 22.0)),
            None
        );
        assert_eq!(
            along(&house, at(5.0, -9.0, 22.0), at(5.0, -1.0, 22.0)),
            None
        );
        // What a line may meet is told from the box round a house, which is never passed over
        // when the line meets a wall of it.
        let square = (at(0.0, 0.0, 0.0), at(10.0, 10.0, 0.0));
        let extent = GeoRect {
            west_rad: square.0.longitude_rad,
            south_rad: square.0.latitude_rad,
            east_rad: square.1.longitude_rad,
            north_rad: square.1.latitude_rad,
        };
        let (mut passed_over, mut met) = (0, 0);
        for step in 0..2_000 {
            let turn = f64::from(step) * 2.4;
            let out_m = f64::from(step % 50);
            let from = at(5.0 + turn.sin() * out_m, 5.0 + turn.cos() * out_m, 22.0);
            let on = turn * 1.7;
            let to = at(5.0 + on.sin() * 40.0, 5.0 + on.cos() * 40.0, 22.0);
            let may_meet = Line::between(from, to).may_meet(&extent);
            let meets = along(&house, from, to).is_some();
            assert!(may_meet || !meets, "{step}");
            passed_over += u32::from(!may_meet);
            met += u32::from(meets);
        }
        assert!(passed_over > 300 && met > 300, "{passed_over} {met}");
        // A roof that slopes stands over the walls, highest in the middle, and out past them.
        (house.roof, house.roof_height_m) = (Roof::Gabled, 2.5);
        let roof = along(&house, at(5.0, -2.0, 27.0), at(5.0, 5.0, 27.0));
        assert!(roof.is_some_and(|m| (3.7..4.1).contains(&m)), "{roof:?}");
        let over = along(&house, at(5.0, -2.0, 28.6), at(5.0, 20.0, 28.6));
        assert_eq!(over, None);
        let eaves = along(&house, at(5.0, -0.3, 23.0), at(5.0, -0.3, 28.0));
        assert!(eaves.is_some_and(|m| (2.3..2.9).contains(&m)), "{eaves:?}");
        let past_them = along(&house, at(5.0, -0.6, 23.0), at(5.0, -0.6, 28.0));
        assert_eq!(past_them, None);
        // Under a pier's deck there is no wall, but its planks are a ceiling.
        (house.roof, house.roof_height_m) = (Roof::Deck, 0.0);
        assert_eq!(along(&house, at(5.0, -2.0, 19.0), at(5.0, 4.0, 19.0)), None);
        let planks = along(&house, at(5.0, 5.0, 18.5), at(5.0, 5.0, 21.0));
        assert!(planks.is_some_and(|m| (m - 1.5).abs() < 0.01), "{planks:?}");
        let edge = along(&house, at(5.0, -2.0, 22.0), at(5.0, 4.0, 22.0));
        assert!(edge.is_some_and(|m| (m - 2.0).abs() < 0.01), "{edge:?}");
        // Under a house on stilts neither.
        house.roof = Roof::Flat;
        house.stilts = Some(ow_built::Stilts {
            under_m: vec![0.0, 0.0, 4.0, 4.0],
            deck: None,
        });
        let over = along(&house, at(5.0, 8.0, 18.5), at(5.0, 8.0, 21.0));
        assert!(over.is_some_and(|m| (m - 1.5).abs() < 0.01), "{over:?}");
        house.stilts = None;
        // A court from 3 to 7 m both ways, with a way in from the south from 4 to 6 m along that
        // is 2.5 m high.
        let bay = [
            (4.0, 0.0),
            (4.0, 3.0),
            (3.0, 3.0),
            (3.0, 7.0),
            (7.0, 7.0),
            (7.0, 3.0),
            (6.0, 3.0),
            (6.0, 0.0),
        ];
        house
            .footprint
            .splice(1..1, bay.map(|(east, north)| corner(east, north)));
        house.courts = vec![ow_built::Court {
            into: 1,
            out: 7,
            way_m: 2.5,
        }];
        let in_it = along(&house, at(5.0, -2.0, 21.0), at(5.0, 12.0, 21.0));
        assert!(in_it.is_some_and(|m| (m - 9.0).abs() < 0.01), "{in_it:?}");
        let over_it = along(&house, at(5.0, -2.0, 24.0), at(5.0, 12.0, 24.0));
        assert!(
            over_it.is_some_and(|m| (m - 2.0).abs() < 0.01),
            "{over_it:?}"
        );
        let ceiling = along(&house, at(5.0, 1.5, 21.0), at(5.0, 1.5, 24.0));
        assert!(
            ceiling.is_some_and(|m| (m - 1.5).abs() < 0.01),
            "{ceiling:?}"
        );
        let sky = along(&house, at(5.0, 5.0, 21.0), at(5.0, 5.0, 40.0));
        assert_eq!(sky, None);
    }

    /// Makes and places a tile, as the layer does.
    fn build(
        content: &mut BuiltContent,
        ports: &mut ClientPorts,
        id: TileId,
        bytes: &[u8],
        problems: &mut ProblemLog,
    ) -> Result<Built<DrawnBuilt>, String> {
        let made = content.maker(ports, id, false, None)(bytes).finish()?;
        let made = BuiltContent::pack(id, made, Vec::new(), ports.render.mesh_packer()).finish();
        content.place(ports, id, made, problems)
    }

    fn tile_with_trees() -> BuiltTile {
        let id = TileId::containing(16, 34.0_f64.to_radians(), (-118.5_f64).to_radians());
        let middle = id.bounds().center();
        let mut tile = BuiltTile::empty(id);
        for step in 0..3 {
            tile.trees.push(Tree {
                point: GeoPoint::new(
                    middle.longitude_rad.to_degrees() + f64::from(step) * 1e-4,
                    middle.latitude_rad.to_degrees(),
                ),
                base_m: 10.0,
                height_m: 8.0,
                crown_radius_m: 2.0,
                species: TreeSpecies::Broadleaf,
            });
        }
        tile
    }

    #[test]
    fn a_tile_is_the_same_when_another_draws_its_meshes() {
        let tile = tile_with_trees();
        let bytes = tile.encode();
        // One tree lies, and another has been cleared away.
        let damaged = || Damaged {
            day: 157.0,
            felled: vec![(0, TREE_LOOKS[1])],
            breached: Breached {
                walls: vec![(0, 5)],
                panes: vec![(0, vec![1, 2])],
                ..Breached::default()
            },
            lights_down: vec![3],
            lamps_out: vec![4],
        };
        let cleared = [Cleared {
            at: tile.trees[2].point,
            most_m2: 50.0,
            fences_m: 10.0,
        }];
        // One tree has gone, and another has come.
        let changes = Changes {
            taken: vec![ow_built::Taken {
                kind: ow_built::TakenKind::Tree,
                at: tile.trees[1].point,
            }],
            added: vec![ow_built::Added {
                thing: ow_built::MapThing::Tree {
                    species: TreeSpecies::ALL[1],
                    height_m: 7.0,
                    crown_m: 2.0,
                },
                at: tile.trees[2].point,
                base_m: 0.0,
                facing_rad: 0.0,
            }],
            lets: None,
            ..Changes::default()
        };
        let made = |errand_sent| {
            let made = make(
                tile.id,
                &bytes,
                (&cleared, &changes),
                damaged(),
                errand_sent,
            )
            .unwrap();
            made.finish().unwrap()
        };
        let mut apart = made(true);
        let input = town_input(tile.id, &bytes, (&cleared, &changes), &damaged(), false);
        let render = ow_null::NullRender::new();
        let meshes = (render.mesh_packer(), render.mesh_sender().unwrap());
        let brought = town_errand(&input, Some(&meshes)).unwrap();
        BuiltContent::join(&mut apart, &brought, None).unwrap();
        assert!(!apart.meshes.is_empty());
        assert!(apart.meshes == made(false).meshes);
        // The same again, made ready for the renderer there and here.
        let input = town_input(tile.id, &bytes, (&cleared, &changes), &damaged(), true);
        let ready = town_errand(&input, Some(&meshes)).unwrap();
        let [there, here] = [&ready, &brought].map(|brought| {
            let mut made = made(true);
            BuiltContent::join(&mut made, brought, Some(meshes.1)).unwrap();
            let is_ready = made.meshes.iter().all(|(_, mesh)| mesh.is_empty());
            let made = BuiltContent::pack(tile.id, made, Vec::new(), meshes.0).finish();
            let sizes: Vec<(Part, u64)> = (made.ready.iter())
                .flat_map(|(part, pieces)| pieces.iter().map(|one| (*part, one.mesh.bytes())))
                .collect();
            (is_ready, sizes)
        });
        assert!(there.0 && !here.0 && !here.1.is_empty());
        assert!(there.1 == here.1);
        // What broke on the way is no tile.
        assert!(town_errand(&input[..input.len() - 1], None).is_none());
        assert!(BuiltContent::join(&mut apart, &[], None).is_err());
        assert!(BuiltContent::join(&mut apart, &brought[..40], None).is_err());
    }

    #[test]
    fn a_deck_is_stood_on_and_a_roof_overhead_is_not() {
        let deck = Building {
            footprint: [(0.0, 0.0), (0.001, 0.0), (0.001, 0.001), (0.0, 0.001)]
                .map(|(east, north)| GeoPoint::new(-118.5 + east, 34.0 + north))
                .to_vec(),
            base_m: -2.0,
            height_m: 10.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [0; 3],
            roof_color: [0; 3],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        let under = |east: f64, feet_m: f64| {
            flat_top_under(
                std::slice::from_ref(&deck),
                34.0005_f64.to_radians(),
                (-118.5 + east).to_radians(),
                feet_m,
            )
        };
        assert_eq!(under(0.0005, 8.0), Some(8.0));
        assert_eq!(under(0.0005, 30.0), Some(8.0));
        // Below it, and beside it.
        assert_eq!(under(0.0005, 2.0), None);
        assert_eq!(under(0.002, 8.0), None);
    }

    #[test]
    fn a_house_keeps_its_door_when_a_wall_beside_it_falls_and_a_shop_has_a_lamp() {
        let id = TileId::containing(16, 34.0_f64.to_radians(), (-118.5_f64).to_radians());
        let middle = id.bounds().center();
        let at = |east: f64, north: f64| {
            GeoPoint::new(
                middle.longitude_rad.to_degrees() + east * 1.08e-5,
                middle.latitude_rad.to_degrees() + north * 0.9e-5,
            )
        };
        let house = |east: f64| Building {
            footprint: [(0.0, 0.0), (9.0, 0.0), (9.0, 9.0), (0.0, 9.0)]
                .map(|(x, y)| at(east + x, y))
                .to_vec(),
            base_m: 10.0,
            height_m: 6.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200; 3],
            roof_color: [90; 3],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        let mut tile = BuiltTile::empty(id);
        tile.buildings = vec![house(0.0), house(20.0), house(40.0)];
        // Under flats, whose walls bear no mural.
        tile.buildings[2].purpose = ow_built::Purpose::Flats;
        tile.places = vec![Place {
            building: 2,
            edge: 0,
            along: 0.5,
            floor_m: 10.0,
            kind: 0,
            seed: 5,
            letting: Default::default(),
        }];
        tile.roads = vec![Road {
            points: [-20.0, 60.0]
                .map(|east| ow_built::RoadPoint {
                    point: at(east, -8.0),
                    height_m: 10.0,
                })
                .to_vec(),
            width_m: 8.0,
            ..Road::default()
        }];
        let corners = |tile: &BuiltTile, breached: &Breached| {
            buildings_of(tile, breached, true).positions.len()
        };
        let walls = |lost: &[(u32, u64)]| Breached {
            walls: lost.to_vec(),
            ..Breached::default()
        };
        let mut bare = tile.clone();
        bare.roads.clear();
        let doors = |breached: &Breached| corners(&tile, breached) - corners(&bare, breached);
        // Two houses with a door each, then the one whose walls stand.
        assert!(doors(&walls(&[])) > 0);
        assert_eq!(doors(&walls(&[(0, 1)])) * 2, doors(&walls(&[])));

        let mut ports = ClientPorts::null();
        let mut problems = ProblemLog::new("test");
        let built = build(
            &mut BuiltContent::default(),
            &mut ports,
            id,
            &tile.encode(),
            &mut problems,
        );
        let Ok(built) = built else {
            panic!("the tile is sound");
        };
        let [room] = &built.drawn.rooms.clone()[..] else {
            panic!("one shop has one room");
        };
        let place = Geodetic::from_ecef(room.lamp);
        let has = |up_m: f64, east_deg: f64| {
            let height_m = place.height_m + up_m;
            let longitude_rad = place.longitude_rad + east_deg.to_radians();
            room.has(
                &tile.buildings,
                &Geodetic {
                    height_m,
                    longitude_rad,
                    ..place
                },
            )
        };
        assert!(has(0.0, 0.0) && has(-2.0, 0.0));
        assert!(!has(1.0, 0.0) && !has(-3.0, 0.0) && !has(0.0, 0.01));
        assert!((place.height_m - 12.55).abs() < 0.01, "{}", place.height_m);
        // Its windows shine on the pavement, outside its walls.
        let before = Geodetic::from_ecef(room.before);
        assert!(!room.has(&tile.buildings, &before));
        assert!((3.0..5.0).contains(&room.before.distance(room.lamp)));
        let outline: Vec<(f64, f64)> = tile.buildings[2]
            .footprint
            .iter()
            .map(|corner| {
                let from = (
                    place.longitude_rad.to_degrees(),
                    place.latitude_rad.to_degrees(),
                );
                (corner.longitude_deg - from.0, corner.latitude_deg - from.1)
            })
            .collect();
        assert!(inside_footprint(&outline, (0.0, 0.0)));

        // The shop's goods are there for an eye near it, and stay a little longer.
        let mut drawn = built.drawn;
        let none = ShownGoods::default();
        let off = |away_m: f64| room.lamp + DVec3::X * away_m;
        let near = drawn.shops_for(off(10.0), (32.0, 12.0), &none);
        assert_eq!(
            (near.shops.as_slice(), near.near.as_slice()),
            ([2].as_slice(), [2].as_slice())
        );
        assert!(
            drawn
                .shops_for(off(20.0), (32.0, 12.0), &near)
                .near
                .is_empty()
        );
        assert_eq!(drawn.shops_for(off(40.0), (32.0, 12.0), &none), none);
        assert_eq!(
            drawn.shops_for(off(40.0), (32.0, 12.0), &near).shops,
            near.shops
        );
        assert_eq!(drawn.shops_for(off(50.0), (32.0, 12.0), &near), none);
        for (part, _) in GOODS_M {
            assert!(
                !drawn.goods_for(id, part, &near, ReadyMesh::plain)()
                    .finish()
                    .is_empty()
            );
            assert!(
                drawn.goods_for(id, part, &none, ReadyMesh::plain)()
                    .finish()
                    .is_empty()
            );
        }
        // Only what breaks in the shop itself has them made anew.
        drawn.breached = walls(&[(0, 1)]);
        assert_eq!(drawn.shops_for(off(10.0), (32.0, 12.0), &near), near);
        drawn.breached = walls(&[(0, 1), (2, 1)]);
        assert_ne!(drawn.shops_for(off(10.0), (32.0, 12.0), &near), near);
    }

    #[test]
    fn a_tile_has_more_to_it_when_the_eye_is_near() {
        let tile = tile_with_trees();
        let id = tile.id;
        let mut ports = ClientPorts::null();
        let mut content = BuiltContent::default();
        let mut problems = ProblemLog::new("test");
        let Ok(built) = build(&mut content, &mut ports, id, &tile.encode(), &mut problems) else {
            panic!("the tile is sound");
        };
        let mut drawn = built.drawn;
        let render = ports.render.as_mut();
        let meshes = |drawn: &DrawnBuilt| -> Vec<MeshHandle> {
            drawn.parts.iter().map(|part| part.mesh).collect()
        };
        let plain = meshes(&drawn);
        assert!(!drawn.near);
        // A look made before a tree fell is not drawn.
        let late = drawn.look(id, true, ReadyMesh::plain)().finish();
        drawn.felled.push((0, TreeLook::Stump));
        assert!(content.place_look(render, &mut drawn, true, late).is_ok());
        assert!(!drawn.near && meshes(&drawn) == plain);
        let look = drawn.look(id, true, ReadyMesh::plain)().finish();
        assert!(content.place_look(render, &mut drawn, true, look).is_ok());
        assert!(drawn.near && meshes(&drawn) != plain);
        assert_eq!(meshes(&drawn).len(), plain.len());
        // The tile's own edge is what counts.
        let bounds = id.bounds();
        let at = |latitude_rad: f64| Geodetic::new(latitude_rad, bounds.west_rad, 0.0);
        assert_eq!(away_m(id, at(bounds.south_rad)), 0.0);
        let below = away_m(id, at(bounds.south_rad - 100.0 / MEAN_RADIUS_M));
        assert!((below - 100.0).abs() < 1e-6, "{below}");
    }

    #[test]
    fn what_stands_in_the_street_near_the_eye_has_all_there_is_to_it() {
        let mut tile = tile_with_trees();
        tile.roads.clear();
        tile.buildings.clear();
        let at = tile.trees[0].point;
        let north_of = |north_m: f64| {
            let mut point = at;
            point.latitude_deg += north_m / MEAN_RADIUS_M.to_radians();
            point
        };
        tile.trees.clear();
        // Of a kind that all look the same.
        tile.standing = [0.0, 70.0, 100.0, 200.0]
            .map(|north_m| ow_built::Standing {
                kind: FittingKind::BusShelter,
                point: north_of(north_m),
                base_m: 12.0,
                heading_rad: None,
            })
            .to_vec();
        let id = tile.id;
        let mut ports = ClientPorts::null();
        let mut content = BuiltContent::default();
        let mut problems = ProblemLog::new("test");
        let Ok(built) = build(&mut content, &mut ports, id, &tile.encode(), &mut problems) else {
            panic!("the tile is sound");
        };
        let mut drawn = built.drawn;
        assert_eq!(drawn.fittings.len(), 4);
        let eye = |north_m: f64| {
            let point = north_of(north_m);
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 14.0)
        };
        let numbers: Vec<u32> = drawn.fittings.iter().map(|one| one.number).collect();
        // The next one along is drawn so too, so that a few steps on nothing has to change.
        assert_eq!(drawn.models_for(eye(0.0)), Some(numbers[..2].to_vec()));
        drawn.modelled = numbers[..2].to_vec();
        assert_eq!(drawn.models_for(eye(20.0)), None);
        assert_eq!(drawn.models_for(eye(50.0)), Some(numbers[..3].to_vec()));
        assert_eq!(drawn.models_for(eye(600.0)), Some(Vec::new()));
        // Each is drawn once: with the posts, or by itself.
        let counted = |made: MadeModels| {
            let triangles = |pieces: Vec<ReadyPiece>| -> usize {
                let pieces = pieces.into_iter().map(|piece| piece.mesh.into_plain());
                pieces.map(|mesh| mesh.unwrap().0.triangle_count()).sum()
            };
            let surfaces = made.ready.into_iter();
            BTreeMap::from_iter(surfaces.map(|(part, it)| (format!("{part:?}"), triangles(it))))
        };
        let count = |made: &BTreeMap<String, usize>, which: Part| made[&format!("{which:?}")];
        let some =
            counted(drawn.models_look(id, numbers[..2].to_vec(), ReadyMesh::plain)().finish());
        let none = counted(drawn.models_look(id, Vec::new(), ReadyMesh::plain)().finish());
        assert_eq!(count(&none, Part::Models), 0);
        assert_eq!(count(&none, Part::Posts), 2 * count(&some, Part::Posts));
        assert!(count(&some, Part::Models) > 1_000);
        // A shelter has no lamp on it.
        assert_eq!(count(&some, Part::Signs), 0);
        // One that has come down is not drawn at all.
        drawn.lights_down = vec![numbers[0]];
        let fallen =
            counted(drawn.models_look(id, numbers[..2].to_vec(), ReadyMesh::plain)().finish());
        assert_eq!(count(&fallen, Part::Models) * 2, count(&some, Part::Models));
    }

    #[test]
    fn a_sign_is_lit_only_while_it_has_power_and_stands() {
        use ow_built::OutdoorKind;
        let mut tile = tile_with_trees();
        let point = tile.trees[0].point;
        tile.trees.clear();
        tile.standing = vec![ow_built::Standing {
            kind: FittingKind::Outdoor(OutdoorKind::MotelSign),
            point,
            base_m: 12.0,
            heading_rad: Some(0.4),
        }];
        let (id, mut ports) = (tile.id, ClientPorts::null());
        let (mut content, mut problems) = (BuiltContent::default(), ProblemLog::new("test"));
        let Ok(built) = build(&mut content, &mut ports, id, &tile.encode(), &mut problems) else {
            panic!("the tile is sound");
        };
        let fittings = built.drawn.fittings;
        let number = fittings[0].number;
        let lit = |down: &[u32]| {
            let parts = lights_of(id, (&[], &fittings), (down, &[]), &[number]);
            let signs = parts.into_iter().find(|(part, _)| *part == Part::Signs);
            signs.map_or(0, |(_, mesh)| mesh.triangle_count())
        };
        assert!(lit(&[]) > 50);
        assert_eq!(lit(&[number]), 0);
        assert!(Part::Signs.needs_power() && !Part::Models.needs_power());
    }

    #[test]
    fn a_tile_is_built_to_the_damage_and_drawn_again_when_it_changes() {
        let tile = tile_with_trees();
        let id = tile.id;
        let mut ports = ClientPorts::null();
        let mut content = BuiltContent::default();
        let mut problems = ProblemLog::new("test");
        let built = build(&mut content, &mut ports, id, &tile.encode(), &mut problems);
        let mut drawn = match built {
            Ok(built) => built.drawn,
            Err(error) => panic!("{error}"),
        };
        assert!(drawn.felled.is_empty() && drawn.trees.len() == 3);
        let trees_before: Vec<_> = drawn
            .parts
            .iter()
            .filter(|drawn| drawn.part == Part::Trees)
            .map(|drawn| drawn.mesh)
            .collect();
        assert_eq!(trees_before.len(), 1);

        // Nothing changed: nothing is made again.
        let render = ports.render.as_mut();
        assert!(content.redraw_trees(render, id, &mut drawn, true).is_ok());
        assert_eq!(
            drawn
                .parts
                .iter()
                .filter(|drawn| drawn.part == Part::Trees)
                .count(),
            1
        );

        // The middle tree comes down.
        let mut felled = Condition::AS_BUILT;
        felled.hit(1.0);
        content
            .damage
            .set(id, ObjectKey::new(ObjectKind::Tree, 1), felled);
        // A struck tree that still stands is drawn standing.
        let mut struck = Condition::AS_BUILT;
        struck.hit(0.4);
        content
            .damage
            .set(id, ObjectKey::new(ObjectKind::Tree, 2), struck);
        assert!(content.redraw_trees(render, id, &mut drawn, true).is_ok());
        assert_eq!(drawn.felled, vec![(1, TreeLook::Stump)]);
        let trees_after: Vec<_> = drawn
            .parts
            .iter()
            .filter(|drawn| drawn.part == Part::Trees)
            .map(|drawn| drawn.mesh)
            .collect();
        assert_eq!(trees_after.len(), 1);
        assert_ne!(trees_after, trees_before);

        // A tile built after the damage is built with the stump.
        let later = build(&mut content, &mut ports, id, &tile.encode(), &mut problems);
        assert_eq!(
            later.map(|built| built.drawn.felled).ok(),
            Some(vec![(1, TreeLook::Stump)])
        );

        // The first tree catches fire and then burns out.
        let mut alight = Condition::AS_BUILT;
        alight.burning = true;
        let first = ObjectKey::new(ObjectKind::Tree, 0);
        content.damage.set(id, first, alight);
        let render = ports.render.as_mut();
        assert!(content.redraw_trees(render, id, &mut drawn, true).is_ok());
        assert_eq!(
            drawn.felled,
            vec![(0, TreeLook::Burning), (1, TreeLook::Stump)]
        );
        alight.burnt = 1.0;
        alight.burning = false;
        alight.hit(1.0);
        content.damage.set(id, first, alight);
        assert!(content.redraw_trees(render, id, &mut drawn, true).is_ok());
        assert_eq!(
            drawn.felled,
            vec![(0, TreeLook::Charred), (1, TreeLook::Stump)]
        );
    }

    #[test]
    fn a_tree_felled_while_its_tile_is_being_made_is_drawn_felled() {
        let tile = tile_with_trees();
        let id = tile.id;
        let mut ports = ClientPorts::null();
        let mut content = BuiltContent::default();
        let made = content.maker(&ports, id, false, None)(&tile.encode())
            .finish()
            .unwrap();
        let mut felled = Condition::AS_BUILT;
        felled.hit(1.0);
        let tree = ObjectKey::new(ObjectKind::Tree, 1);
        content.damage.set(id, tree, felled);
        let mut problems = ProblemLog::new("test");
        let placed = content.place(&mut ports, id, made, &mut problems);
        assert_eq!(
            placed.map(|built| built.drawn.felled).ok(),
            Some(vec![(1, TreeLook::Stump)])
        );
    }

    #[test]
    fn a_stump_has_fewer_triangles_than_the_tree_it_was() {
        let tile = tile_with_trees();
        let whole = trees_of(tile.id, (&tile.trees, &[]), &[], (false, 200.0));
        let one_down = trees_of(
            tile.id,
            (&tile.trees, &[]),
            &[(1, TreeLook::Stump)],
            (false, 200.0),
        );
        assert!(one_down.triangle_count() < whole.triangle_count());
        assert!(!one_down.is_empty());
    }
    #[test]
    fn a_wall_knocked_out_is_drawn_as_a_hole_now_and_in_tiles_built_later() {
        let mut tile = tile_with_trees();
        let corner = |east: f64, north: f64| {
            ow_built::GeoPoint::new(-118.4986 + east / 92_300.0, 34.0086 + north / 111_000.0)
        };
        tile.buildings.push(Building {
            footprint: vec![
                corner(0.0, 0.0),
                corner(12.0, 0.0),
                corner(12.0, 10.0),
                corner(0.0, 10.0),
            ],
            base_m: 10.0,
            height_m: 5.0,
            roof: ow_built::Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200, 190, 170],
            roof_color: [120, 70, 60],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        });
        let id = tile.id;
        let mut ports = ClientPorts::null();
        let mut content = BuiltContent::default();
        let mut problems = ProblemLog::new("test");
        let mut drawn = match build(&mut content, &mut ports, id, &tile.encode(), &mut problems) {
            Ok(built) => built.drawn,
            Err(error) => panic!("{error}"),
        };
        assert!(drawn.breached == Breached::default() && drawn.buildings.len() == 1);
        let walls = |drawn: &DrawnBuilt| -> Vec<MeshHandle> {
            drawn
                .parts
                .iter()
                .filter(|drawn| drawn.part == Part::Buildings)
                .map(|drawn| drawn.mesh)
                .collect()
        };
        let before = walls(&drawn);
        let render = ports.render.as_mut();
        assert!(
            content
                .redraw_buildings(render, id, &mut drawn, true)
                .is_ok()
        );
        assert_eq!(walls(&drawn), before);

        let mut holed = Condition::AS_BUILT;
        holed.lose_wall(3);
        content
            .damage
            .set(id, ObjectKey::new(ObjectKind::Building, 0), holed);
        assert!(
            content
                .redraw_buildings(render, id, &mut drawn, true)
                .is_ok()
        );
        let expected = Breached {
            walls: vec![(0, 1 << 3)],
            ..Breached::default()
        };
        assert_eq!(drawn.breached, expected);
        assert_eq!(walls(&drawn).len(), 1);
        assert_ne!(walls(&drawn), before);
        // The trees were left alone.
        assert!(drawn.felled.is_empty());

        let later = build(&mut content, &mut ports, id, &tile.encode(), &mut problems);
        assert_eq!(later.map(|built| built.drawn.breached).ok(), Some(expected));

        // A broken window of a house has it drawn again too.
        let whole = walls(&drawn);
        let window = ObjectKey::window(0, 0).expect("a window");
        let render = ports.render.as_mut();
        content.damage.set(id, window, Condition::IN_PIECES);
        assert!(
            content
                .redraw_buildings(render, id, &mut drawn, true)
                .is_ok()
        );
        assert_eq!(drawn.breached.broken(0), [0]);
        assert_ne!(walls(&drawn), whole);
    }

    /// A building of several storeys that comes down a wing at a time.
    fn large_building() -> Building {
        let corner = |east: f64, north: f64| {
            GeoPoint::new(-118.4986 + east / 92_300.0, 34.0086 + north / 111_000.0)
        };
        Building {
            footprint: vec![
                corner(0.0, 0.0),
                corner(48.0, 0.0),
                corner(48.0, 28.0),
                corner(0.0, 28.0),
            ],
            base_m: 10.0,
            height_m: 26.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200, 190, 170],
            roof_color: [120, 70, 60],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        }
    }

    #[test]
    fn a_wing_that_falls_is_drawn_by_a_job_and_shows_from_far_off_too() {
        let mut tile = tile_with_trees();
        tile.buildings.push(large_building());
        let id = tile.id;
        let mut ports = ClientPorts::null();
        let mut content = BuiltContent::default();
        let mut problems = ProblemLog::new("test");
        let built = build(&mut content, &mut ports, id, &tile.encode(), &mut problems);
        let mut drawn = built.map(|built| built.drawn).unwrap();
        assert!(drawn.ruins.torn.is_empty() && drawn.standing_buildings().len() == 1);

        // A wing loses all its walls, and the record of the building says so.
        let wings = ow_built::wings_of(&tile.buildings[0]).unwrap();
        let record = u64::from(wings.all()[0].sections);
        let mut torn = Condition::AS_BUILT;
        for section in (0..32).filter(|section| record & 1 << section != 0) {
            torn.lose_wall(section);
        }
        let key = ObjectKey::new(ObjectKind::Building, 0);
        content.damage.set(id, key, torn);
        content.note_ruins(id, &drawn.buildings);
        let breached = content.breached(id, &drawn.buildings);
        assert_eq!(breached.walls, [(0, record)]);
        drawn.wanted = Some(breached.clone());

        let was = drawn.trees.len();
        let look = drawn.look(id, false, ReadyMesh::plain)().finish();
        let render = ports.render.as_mut();
        let coming = content.place_look(render, &mut drawn, true, look).unwrap();
        assert_eq!(coming.len(), 1);
        assert!(drawn.wanted.is_none() && drawn.breached == breached);
        assert_eq!((drawn.ruins.torn.len(), drawn.trees.len()), (1, was));
        assert_eq!(drawn.standing_buildings().len(), wings.all().len() - 1);

        // A look that was begun before something else broke is not drawn over it.
        let stale = drawn.look(id, false, ReadyMesh::plain)().finish();
        drawn.breached = Breached::default();
        let coming = content.place_look(render, &mut drawn, true, stale).unwrap();
        assert!(coming.is_empty() && drawn.breached == Breached::default());

        // The tile over it shows the same building with its own number.
        let above = id.ancestor_at(id.level - 1).unwrap();
        let mut small = large_building();
        small.footprint.reverse();
        small.footprint.rotate_right(1);
        let mut house = large_building();
        house.base_m = 4.0;
        let found = content.breached(above, &[house.clone(), small]);
        assert_eq!(found.walls, [(1, record)]);
        assert_eq!(found.large.len(), 1);

        // It is built again, and nothing of that is left.
        content.damage.set(id, key, Condition::AS_BUILT);
        content.note_ruins(id, &tile.buildings);
        assert!(content.large_ruins.is_empty());
        assert_eq!(content.breached(above, &[house]), Breached::default());
    }

    /// Three trees in a row in a tile of their own, and a layer that is to draw it for an eye right
    /// over the first.
    fn trees_from_above() -> (BuiltTile, BuiltLayer, ClientPorts, TileInbox, View) {
        use ow_port_geodata::TileAddress;
        use ow_world::{QualityTier, TilesetIndex};
        let (north, east) = (34.0_f64, -118.5_f64);
        let id = TileId::containing(15, north.to_radians(), east.to_radians());
        let middle = id.bounds().center();
        let mut tile = tile_with_trees();
        tile.id = id;
        for (step, tree) in tile.trees.iter_mut().enumerate() {
            tree.point = GeoPoint::new(
                middle.longitude_deg() + step as f64 * 1e-4,
                middle.latitude_deg(),
            );
        }
        let mut index = TilesetIndex::new(BUILT_LAYER, "base", 65, "test");
        index.add_range(id.level, id.x, id.y, id.x, id.y);
        let mut geodata = ow_null::NullGeodata::new();
        geodata.insert_index(BUILT_LAYER, "base", index.to_text().into_bytes());
        let address = TileAddress {
            layer: BUILT_LAYER.to_owned(),
            state: "base".to_owned(),
            level: id.level,
            x: id.x,
            y: id.y,
        };
        geodata.insert_tile(address, tile.encode());
        let mut ports = ClientPorts::null();
        ports.geodata = Box::new(geodata);
        let layer = BuiltLayer::new("base", QualityTier::High.settings(false));
        let at = Geodetic::new(middle.latitude_rad, middle.longitude_rad, 30.0);
        let frame = ow_geo::LocalFrame::at(at);
        let view = View {
            position: frame.origin,
            forward: frame.up * -1.0,
            up: frame.north,
            fov_y_rad: 1.0,
            aspect_ratio: 1.8,
            viewport_height_px: 720.0,
        };

        (tile, layer, ports, TileInbox::new(), view)
    }

    #[test]
    fn trees_are_drawn_again_by_a_job_and_look_as_those_made_at_once() {
        let (tile, mut layer, mut ports, mut inbox, view) = trees_from_above();
        let id = tile.id;
        let mut pass = |layer: &mut BuiltLayer| {
            for _ in 0..200 {
                inbox.collect(&mut ports, 0.1);
                layer.update(&mut ports, &mut inbox, &view, 1.0);
                layer.detail_near(&mut ports, &mut inbox, view.position);
                layer.plant_again(&mut ports, &mut inbox, view.position);
            }
        };
        let drawn = |layer: &BuiltLayer| {
            let held = layer.tiles.held().find(|(held, _, _)| *held == id);
            let (_, drawn, _) = held.unwrap();
            let trees = drawn.parts.iter().filter(|it| it.part == Part::Trees);
            let meshes: Vec<_> = trees.map(|it| it.mesh).collect();
            (drawn.felled.clone(), drawn.replant, meshes)
        };
        pass(&mut layer);
        let (felled, replant, before) = drawn(&layer);
        assert!(felled.is_empty() && !replant && before.len() == 1);

        let mut down = Condition::AS_BUILT;
        down.hit(1.0);
        let mut damage = DamageBook::new();
        damage.set(id, ObjectKey::new(ObjectKind::Tree, 1), down);
        let mut render = ow_null::NullRender::new();
        assert_eq!(layer.show_damage(&mut render, &damage), 1);
        // The old ones stay until the new ones are made.
        assert_eq!(drawn(&layer), (Vec::new(), true, before.clone()));
        pass(&mut layer);
        let (felled, replant, after) = drawn(&layer);
        assert_eq!(felled, [(1, TreeLook::Stump)]);
        assert!(!replant && after.len() == 1 && after != before);

        // Made in steps they are as they are when they are made at once.
        let trees: Arc<Vec<Tree>> = Arc::new(tile.trees.repeat(40));
        let houses = Arc::new(Vec::new());
        for near in [true, false] {
            let at_once = trees_of(id, (&trees, &houses), &felled, (near, 200.0));
            let from = (Arc::clone(&trees), Arc::clone(&houses));
            let in_steps = planting::grow(id, from, felled.clone(), (near, 200.0));
            assert!(in_steps.finish() == at_once);
        }
    }

    #[test]
    fn what_a_look_meets_is_taken_away_and_put_elsewhere_while_it_is_drawn() {
        use ow_built::{Added, Taken, TakenKind};
        let (tile, mut layer, mut ports, mut inbox, view) = trees_from_above();
        let id = tile.id;
        let at = Geodetic::from_ecef(view.position);
        let frame = ow_geo::LocalFrame::at(at);
        let mut pass = |layer: &mut BuiltLayer| {
            for _ in 0..200 {
                inbox.collect(&mut ports, 0.1);
                layer.update(&mut ports, &mut inbox, &view, 1.0);
            }
            assert!(layer.is_settled() && layer.has_finest_at(at.latitude_rad, at.longitude_rad));
        };
        pass(&mut layer);
        // From above on the first tree, and from beside it on the second.
        let down = frame.up * -1.0;
        let own = layer.own_along(frame.origin, down, (100.0, 0.0)).unwrap();
        assert!((own.far_m - 12.0).abs() < 0.5, "{}", own.far_m);
        assert_eq!(
            own.without.content,
            ow_mods::Content::Without(TakenKind::Tree)
        );
        assert!(
            layer
                .own_along(frame.origin, frame.up, (100.0, 0.0))
                .is_none()
        );
        let beside = frame.origin + frame.up * -14.0 + frame.east * 3.0;
        let second = layer.own_along(beside, frame.east, (100.0, 0.0)).unwrap();
        assert!(second.without.at_deg.1 > own.without.at_deg.1);

        let mut added: Added = crate::play::building::added_of(&own.put.unwrap()).unwrap();
        added.at = GeoPoint::new(added.at.longitude_deg - 2e-4, added.at.latitude_deg);
        layer.change(Changes {
            taken: vec![Taken {
                kind: TakenKind::Tree,
                at: tile.trees[0].point,
            }],
            added: vec![added.clone()],
            lets: None,
            ..Changes::default()
        });
        assert!(!layer.is_settled() && !layer.has_added(&added));
        pass(&mut layer);
        assert!(layer.has_added(&added));
        assert_eq!(layer.renewals_of(id), 1);
        assert!(layer.own_along(frame.origin, down, (100.0, 0.0)).is_none());
        // What was put down is not the map's.
        let over = frame.origin - frame.east * 18.5;
        assert!(layer.own_along(over, down, (100.0, 0.0)).is_none());
        layer.change(Changes::default());
        pass(&mut layer);
        assert!(layer.own_along(frame.origin, down, (100.0, 0.0)).is_some());
    }
}
