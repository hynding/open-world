//! The world the simulation stands on: terrain and buildings near the
//! players, held as data and as static colliders.
//!
//! The client streams tiles to draw them; the server streams its own, much
//! smaller, set to collide with. It keeps the finest tiles around each
//! player and gives each to the physics adapter as a triangle mesh when the
//! adapter can take one. Heights are answered from the tile data itself, so
//! the ground is known even on an adapter with no collisions.

use super::near_tiles::NearTiles;
use super::road_marks;
use super::server::{Afloat, Post, mail_on_foot, posts_afloat, posts_beside, posts_of};
use crate::again::Again;
use crate::earth::{put_cleared, read_cleared, street_things, wares_of};
use crate::errands;
use crate::opening::{Opening, mixed};
use crate::steps::{self, Step};
use ow_built::*;
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, Transform};
use ow_port_geodata::{GeodataError, GeodataPort, TileAddress, TileRequestId};
use ow_port_physics::{
    BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape, ShapeMaker, ShapePacker,
};
use ow_port_task::{TaskId, TaskOutput, TaskPort};
use ow_port_telemetry::{Severity, TelemetryPort};
use ow_terrain::{Below, Footing, Fountain, TerrainTile, build_basin_mesh, build_mesh};
use ow_wire::{ByteReader, ByteWriter};
use ow_world::TilesetIndex;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

/// How far the tide goes before the docks follow it, in metres.
const TIDE_STEP_M: f64 = 0.03;
/// The state every tileset has.
const BASE_STATE: &str = "base";
/// How many ticks a tile is kept after the last player needed it.
const KEEP_TICKS: u64 = 600;
/// How far what stands in one place for good reaches from its foot, in metres: the arm of the
/// largest crane, and what swings from it.
const ROOTED_REACHES_M: f64 = 60.0;
/// How many problems one layer may write to the log.
const MAX_LOGGED: u32 = 6;
/// How often an index that cannot be read is asked for before the world does
/// without the layer. The waits between come to half a minute.
const INDEX_TRIES: u32 = 6;
/// How soon a tile that did not come is asked for again among those that wait,
/// larger first.
const AGAIN_PRIORITY: f32 = 1.0e8;
/// How far above someone the deck of a bridge may be for them to be on it,
/// in metres.
const STEP_ONTO_DECK_M: f64 = 1.5;
/// How far from the middle of its road the deck of the widest bridge
/// reaches, in metres.
const WIDEST_HALF_DECK_M: f64 = 10.0;
/// The earth's radius, to measure a few metres by, in metres.
const EARTH_RADIUS_M: f64 = 6_371_009.0;
/// How soon the ground is made among the jobs that wait, larger first:
/// before anything that is only looked at.
const MAKING_PRIORITY: f32 = 1.0e9;
/// The friction of the ground and of walls.
const WORLD_FRICTION: f32 = 0.9;

/// How many tiles of a layer come into the world in one tick, so that a tick
/// in which many arrive is not a long one.
const MOST_IN_TICK: usize = 1;
/// The least time from one working over of a tile to the next, in seconds: where many walls come
/// down one after another, as in an earthquake, those of a moment are seen to together. It is
/// twice as long each time for as long as that goes on, and at most the second of these.
const DOORS_APART_S: (f64, f64) = (0.4, 1.6);

/// The triangles of a tile, from a centre in Earth-centred metres.
pub(crate) type Solid = (ow_math::DVec3, Vec<[f32; 3]>, Vec<u32>);

/// One step of working something out from a tile.
pub(crate) type Work<T> = fn(&T, &mut <T as Collidable>::Worked);

/// What is done to a tile once it is read.
struct Preparing<T> {
    act: Box<dyn Fn(&mut T) + Send + Sync>,
    /// Writes down what that goes by, for somebody elsewhere to do the same.
    write: Box<dyn Fn(&mut ByteWriter) + Send + Sync>,
}

impl<T> Preparing<T> {
    /// Nothing.
    fn none() -> Self {
        Self {
            act: Box::new(|_| ()),
            write: Box::new(|_| ()),
        }
    }
}

/// One kind of tile the simulation collides with.
pub(crate) trait Collidable: Sized + Send + 'static {
    /// What else is worked out from a tile while it is made.
    type Worked: Default + Send + 'static;
    /// How that is worked out: each a step of its own, one after the other.
    const WORKING: &'static [Work<Self>];

    /// The errand that works out what there is to run into in such a tile.
    const SOLID: &'static str;

    fn decode(bytes: &[u8]) -> Result<Self, String>;
    /// Makes a tile ready as its layer would, from what [`Preparing::write`] wrote.
    fn prepare(&mut self, reader: &mut ByteReader<'_>) -> Option<()>;
    /// The triangles to collide with, relative to a centre, or `None` when
    /// the tile holds nothing solid.
    fn solid(&self) -> Option<Solid>;
}

impl Collidable for TerrainTile {
    type Worked = ();
    const WORKING: &'static [Work<Self>] = &[];
    const SOLID: &'static str = errands::SOLID_GROUND;

    fn decode(bytes: &[u8]) -> Result<Self, String> {
        TerrainTile::decode(bytes).map_err(|error| error.to_string())
    }

    fn prepare(&mut self, _reader: &mut ByteReader<'_>) -> Option<()> {
        Some(())
    }

    fn solid(&self) -> Option<Solid> {
        let mut mesh = build_mesh(self, 0.0, 1.0);
        if let Some(basins) = build_basin_mesh(self) {
            let base = mesh.positions.len() as u32;
            let off = (basins.center - mesh.center).as_vec3();
            let shifted = |[x, y, z]: [f32; 3]| [x + off.x, y + off.y, z + off.z];
            let positions = basins.solid.positions.into_iter().map(shifted);
            mesh.positions.extend(positions);
            let indices = basins.solid.indices.into_iter().map(|index| base + index);
            mesh.indices.extend(indices);
            let base = mesh.positions.len() as u32;
            let positions = basins.rock.positions.into_iter().map(shifted);
            mesh.positions.extend(positions);
            let indices = basins.rock.indices.into_iter().map(|index| base + index);
            mesh.indices.extend(indices);
        }
        Some((mesh.center, mesh.positions, mesh.indices))
    }
}

/// What is worked out from a built tile once, beside the tick, for those who
/// look at it as soon as it is there.
#[derive(Default)]
pub(crate) struct BuiltWork {
    /// What is in the way along its streets, while that is asked for.
    room: StreetRoom,
    /// What stands on a trunk or a post, but for the trees.
    pub(super) posts: Vec<Post>,
    /// What stands on its floating docks.
    pub(super) afloat: Vec<Afloat>,
    /// The street lights that cars can be charged at.
    pub(super) chargers: Vec<StreetLight>,
    /// The room there is to park.
    pub(super) parking: Option<Arc<ParkingRoom>>,
    /// The arms across the ways into its car parks, with the trees of the map.
    gates: Vec<CarParkGate>,
    /// Where its buses stop.
    pub(super) bus_stops: Vec<GeoPoint>,
    /// The bins that stand at its kerbs on the day they are emptied.
    pub(super) bins: Vec<KerbBins>,
    /// The front doors of its houses.
    pub(super) doors: Vec<HouseDoor>,
    /// The front doors of the flats on the ground floors of its larger buildings.
    pub(super) flats: Vec<HouseDoor>,
    /// The windows of its shops.
    pub(super) windows: Vec<ShopWindow>,
    /// Around each of its buildings: a place in Earth-centred metres and how far the walls are
    /// from there at most, in metres.
    pub(super) reaches: Vec<Option<(DVec3, f64)>>,
    /// Two corners of the square that all its roads and buildings are in.
    spans: Option<[GeoPoint; 2]>,
    /// The lifts of its tall buildings.
    pub(super) lifts: Vec<Lift>,
    /// The buildings people walk into to do something there.
    pub(super) halls: Vec<HallDoor>,
    /// The ways from the front doors of its houses to the street, each after the place of its
    /// house among the buildings.
    pub(super) paths: Vec<(u32, GeoPoint, GeoPoint)>,
    /// Where whoever brings the mail on foot stops, one road after another.
    pub(super) mail: Vec<MailStop>,
    /// The forecourts of its gas stations.
    pub(super) forecourts: Vec<Forecourt>,
    /// The holes in its streets.
    pub(super) potholes: Vec<Pothole>,
    /// The iron covers in its streets, and between which of them a drain can be walked.
    pub(super) manholes: (Vec<Manhole>, Vec<(usize, usize)>),
    /// The cranes over its building sites.
    pub(super) cranes: Vec<SiteCrane>,
    /// Its bridges, the slabs that lead onto them and its flights of steps.
    raised: RaisedWays,
}

impl BuiltWork {
    /// The arms across the ways into the car parks of the tile this was worked out from. Where
    /// trees have been planted since, they are looked for again: none stands in a tree.
    pub(super) fn gates_of(&self, tile: &BuiltTile) -> Cow<'_, [CarParkGate]> {
        if tile.is_growing() {
            Cow::Owned(car_park_gates(tile))
        } else {
            Cow::Borrowed(&self.gates)
        }
    }
}

impl Collidable for BuiltTile {
    type Worked = BuiltWork;
    const SOLID: &'static str = errands::SOLID_TOWN;
    const WORKING: &'static [Work<Self>] = &[
        |tile, work| work.room.prepare(tile),
        |tile, work| {
            // They are kept with what is known of its streets.
            street_lights_in(tile, &work.room);
        },
        |tile, work| {
            let lights = street_lights_in(tile, &work.room);
            let things = street_things(tile, &road_marks(tile), &work.room);
            work.posts = posts_of(&lights, &things);
            work.forecourts = forecourts(tile, &things);
            work.chargers = lights.into_iter().filter(|light| light.charges).collect();
            let is_stop = |thing: &&Fitting| {
                matches!(thing.kind, FittingKind::BusStop | FittingKind::BusShelter)
            };
            let stops = things.iter().filter(is_stop);
            work.bus_stops = stops.map(|thing| thing.point).collect();
        },
        |tile, work| {
            work.posts.extend(posts_beside(tile));
            work.afloat = posts_afloat(tile);
        },
        |tile, work| work.parking = Some(Arc::new(ParkingRoom::within(tile, &work.room))),
        |tile, work| work.gates = car_park_gates_in(tile, &work.room),
        |tile, work| work.doors = house_doors(tile),
        |tile, work| work.flats = flat_doors(tile),
        |tile, work| {
            work.bins = kerb_bins_in(tile, &work.doors, &work.room);
            // Nobody asks for it again.
            work.room = StreetRoom::default();
        },
        |tile, work| work.mail = mail_on_foot(tile, &work.doors, &work.bins),
        |tile, work| work.paths = front_paths_of_houses(tile),
        |tile, work| work.potholes = potholes(tile),
        |tile, work| work.cranes = standing_cranes(tile),
        |tile, work| {
            let covers = manholes(tile);
            let links = drains_between(tile, &covers);
            work.manholes = (covers, links);
        },
        |tile, work| work.windows = shop_windows(tile),
        |tile, work| work.lifts = lifts(tile),
        |tile, work| work.halls = halls(tile, &|_| 0),
        |tile, work| {
            work.reaches = tile.buildings.iter().map(reach_of).collect();
            work.spans = spans_of(tile);
            work.raised = RaisedWays::of(tile);
        },
    ];

    fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut tile = BuiltTile::decode(bytes).map_err(|error| error.to_string())?;
        begin_sites(&mut tile);
        lay_car_ramps(&mut tile);
        let _ = lay_supplies(&mut tile);
        Ok(tile)
    }

    fn prepare(&mut self, reader: &mut ByteReader<'_>) -> Option<()> {
        let cleared = read_cleared(reader).ok()?;
        crate::landmarks::make_room(self, &cleared);
        self.change(&Changes::read(reader).ok()?);
        Some(())
    }

    fn solid(&self) -> Option<Solid> {
        solid_with(self, &[])
    }
}

/// Two corners of the square that all the roads and buildings of a tile are in. None without any.
fn spans_of(tile: &BuiltTile) -> Option<[GeoPoint; 2]> {
    let roads = tile.roads.iter().flat_map(|road| &road.points);
    let walls = tile.buildings.iter().flat_map(|it| &it.footprint).copied();
    let mut points = roads.map(|at| at.point).chain(walls);
    let first = points.next()?;
    Some(points.fold([first, first], |[least, most], at| {
        let (east, north) = (at.longitude_deg, at.latitude_deg);
        [
            GeoPoint::new(least.longitude_deg.min(east), least.latitude_deg.min(north)),
            GeoPoint::new(most.longitude_deg.max(east), most.latitude_deg.max(north)),
        ]
    }))
}

/// What there is to run into in a tile whose buildings in `open` have their front
/// doors standing open or windows broken.
fn solid_with(tile: &BuiltTile, open: &[Opened]) -> Option<Solid> {
    let of = |index: u32| open.iter().find(|opened| opened.building == index);
    let record = |index: u32| match room_thing(index) {
        Some((building, _)) => {
            let is_gone = of(building).is_some_and(|opened| opened.gone.contains(&index));
            u64::from(is_gone) << FALLEN
        }
        None => of(index).map_or(0, |opened| opened.record),
    };
    let mut mesh = solid_as(tile, &record, &|index| {
        of(index).map_or(&[], |opened| opened.panes.as_slice())
    });
    // Nobody runs through a table of jeans.
    add_solid_islands(&mut mesh, tile, &record, &|place| wares_of(place.kind));
    // Each is measured from the same middle of the tile.
    for more in [bridges_mesh(tile), barriers_mesh(tile)] {
        let first = u32::try_from(mesh.positions.len()).ok()?;
        mesh.positions.extend(more.positions);
        let corners = more.indices.iter();
        mesh.indices.extend(corners.map(|index| index + first));
    }
    (!mesh.is_empty()).then_some((mesh.center, mesh.positions, mesh.indices))
}

/// The most triangles of a tile that are made ready to run into at once where a door has opened: a
/// page takes some milliseconds for them, and for a whole street a tenth of a second.
const PIECE_TRIANGLES: usize = 700;

/// The part of some triangles that begins with number `from` of their corners, at most
/// [`PIECE_TRIANGLES`], with its own corners. Those of one building follow each other, so that few
/// are cut from what they touch, and a part has few corners it does not use.
fn piece_of(vertices: &[[f32; 3]], indices: &[u32], from: usize) -> Option<Shape> {
    let until = indices.len().min(from + PIECE_TRIANGLES * 3);
    let part = indices.get(from..until)?;
    let (first, last) = (*part.iter().min()?, *part.iter().max()?);
    Some(Shape::TriangleMesh {
        vertices: vertices.get(first as usize..=last as usize)?.to_vec(),
        indices: part.iter().map(|index| index - first).collect(),
    })
}

/// Works out what there is to run into in a tile with some of its doors open, in steps.
fn rework(tile: BuiltTile, open: Open, make_ready: ShapeMaker) -> Step<Reworked> {
    match solid_with(&tile, &open) {
        Some(solid) => make_pieces(open, solid, 0, Vec::new(), make_ready),
        None => Step::Done((open, None)),
    }
}

/// Makes the pieces of a tile ready from number `from` of its triangles' corners on, a step each.
fn make_pieces(
    open: Open,
    (center, vertices, indices): Solid,
    from: usize,
    mut ready: Vec<Shape>,
    make_ready: ShapeMaker,
) -> Step<Reworked> {
    Step::more(move || match piece_of(&vertices, &indices, from) {
        Some(piece) => {
            ready.push(make_ready(piece));
            let next = from + PIECE_TRIANGLES * 3;
            make_pieces(open, (center, vertices, indices), next, ready, make_ready)
        }
        None => Step::Done((open, Some((center, ready)))),
    })
}

/// Gives the physics adapter something that stands where it is, about
/// `center` in Earth-centred metres.
fn stand(
    center: ow_math::DVec3,
    shapes: impl IntoIterator<Item = Shape>,
    physics: &mut dyn PhysicsPort,
) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(
            BodyKind::Static,
            Transform::from_translation(center),
        ))
        .ok()?;
    for shape in shapes {
        let mut collider = ColliderDesc::new(shape);
        collider.friction = WORLD_FRICTION;
        if physics.add_collider(body, collider).is_err() {
            let _ = physics.remove_body(body);
            return None;
        }
    }
    Some(body)
}

/// A tile read, with what there is to collide with in it worked out: the
/// middle of the tile in Earth-centred metres and the shape about it.
struct Made<T: Collidable> {
    tile: T,
    worked: T::Worked,
    solid: Option<(ow_math::DVec3, Shape)>,
}

/// A shape to run into, from a centre in Earth-centred metres.
type Ready = (DVec3, Shape);
/// Works one out.
type MakeSolid = Box<dyn FnOnce() -> Ready + Send>;

/// How a tile comes by what there is to run into in it.
enum Solidly {
    /// The physics adapter has no use for it.
    NotAtAll,
    /// It is worked out with this.
    Made(ShapeMaker),
    /// Somebody else has done it. There may be nothing solid in the tile.
    Come(Option<Ready>),
}

/// Works out what there is to run into in a tile, from what [`solid_input`] wrote.
pub(crate) fn solid_errand<T: Collidable>(
    input: &[u8],
    (make_ready, packer): &errands::Shapes,
) -> Option<Vec<u8>> {
    let mut reader = ByteReader::new(input);
    let mut tile = T::decode(reader.own_bytes().ok()?).ok()?;
    tile.prepare(&mut reader)?;
    let mut writer = ByteWriter::new();
    if let Some((center, vertices, indices)) = tile.solid() {
        let ready = make_ready(Shape::TriangleMesh { vertices, indices });
        errands::put_point(&mut writer, center);
        writer.bytes(&(packer.pack)(&ready)?);
    }
    // Nothing at all would say that it failed.
    writer.u8(0);
    Some(writer.into_bytes())
}

/// What [`solid_errand`] goes by.
fn solid_input<T>(bytes: &[u8], preparing: &Preparing<T>) -> Vec<u8> {
    let mut writer = ByteWriter::new();
    writer.bytes(bytes);
    (preparing.write)(&mut writer);
    writer.into_bytes()
}

/// Reads what [`solid_errand`] brought, or gives `None` if it failed.
fn solid_brought(brought: &[u8], packer: &ShapePacker) -> Option<Option<Ready>> {
    if brought.len() == 1 {
        return Some(None);
    }
    let mut reader = ByteReader::new(brought);
    let center = errands::point(&mut reader).ok()?;
    let shape = (packer.unpack)(reader.own_bytes().ok()?)?;
    Some(Some((center, shape)))
}

/// Reads a tile and says how to do all that takes time about it. It touches
/// nothing of the world, so it can be done beside the tick.
fn make<T: Collidable>(
    bytes: &[u8],
    prepare: &dyn Fn(&mut T),
    solid: Solidly,
) -> Step<Result<Made<T>, String>> {
    let mut tile = match T::decode(bytes) {
        Ok(tile) => tile,
        Err(why) => return Step::Done(Err(why)),
    };
    prepare(&mut tile);
    Step::more(move || {
        let solid = match solid {
            Solidly::NotAtAll => None,
            Solidly::Come(solid) => solid.map(|ready| Box::new(move || ready) as MakeSolid),
            Solidly::Made(make_ready) => tile.solid().map(|(center, vertices, indices)| {
                let shape = Shape::TriangleMesh { vertices, indices };
                Box::new(move || (center, make_ready(shape))) as MakeSolid
            }),
        };
        Step::more(move || {
            let solid = solid.map(|make| make());
            let made = Made {
                tile,
                worked: T::Worked::default(),
                solid,
            };
            work_out(made, T::WORKING)
        })
    })
}

/// Works out what is left of a tile, a step for each of `acts`.
fn work_out<T: Collidable>(
    mut made: Made<T>,
    acts: &'static [Work<T>],
) -> Step<Result<Made<T>, String>> {
    match acts.split_first() {
        None => Step::Done(Ok(made)),
        Some((act, rest)) => Step::more(move || {
            act(&made.tile, &mut made.worked);
            work_out(made, rest)
        }),
    }
}

/// Where tiles are made.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MakeTiles {
    /// In the tick they arrive in, all of them, so that the same tiles make
    /// the same run.
    AtOnce,
    /// Beside the tick where the task port can, and otherwise a few a tick.
    AsTheyCome,
}

/// Whether the tile so many rows north and columns east of `tile` begins within so many metres of
/// a place in `tile`.
fn reaches(at: Geodetic, tile: &TileId, (north, east): (i32, i32), within_m: f64) -> bool {
    let bounds = tile.bounds();
    let off_rad = |steps: i32, here: f64, (least, most): (f64, f64)| match steps {
        0 => 0.0,
        ..0 => here - least,
        _ => most - here,
    };
    let up_rad = off_rad(north, at.latitude_rad, (bounds.south_rad, bounds.north_rad));
    let along_rad = off_rad(east, at.longitude_rad, (bounds.west_rad, bounds.east_rad));
    let along_rad = along_rad * at.latitude_rad.cos();
    up_rad.hypot(along_rad) * EARTH_RADIUS_M < within_m
}

enum Slot<T: Collidable> {
    Requested,
    /// The source has no such tile or it could not be read. It is asked for
    /// again after a while, and the world does without it meanwhile.
    Missing(Again),
    Ready {
        tile: T,
        worked: T::Worked,
        body: Option<BodyId>,
    },
}

struct Layer<T: Collidable> {
    name: &'static str,
    state: String,
    index_request: Option<TileRequestId>,
    /// How asking for the index has gone, when it did not come.
    index_again: Again,
    index: Option<TilesetIndex>,
    /// True when the layer has no index at all, so there is nothing to wait for.
    absent: bool,
    tiles: BTreeMap<TileId, (Slot<T>, u64)>,
    pending: BTreeMap<TileRequestId, TileId>,
    /// The tiles whose bytes have come and are not being made yet.
    arrived: VecDeque<(TileId, Vec<u8>)>,
    /// The errands that work out what there is to run into in tiles, whose bytes wait here.
    sent: BTreeMap<TaskId, (TileId, Vec<u8>)>,
    /// The jobs that are making tiles.
    making: BTreeMap<TaskId, TileId>,
    /// Tiles that have been made and are not in the world yet.
    made: VecDeque<(TileId, Result<Made<T>, String>)>,
    /// The tiles that are in the world and are being read again. One whose bytes did not come
    /// waits its time to be asked for once more.
    renewing: BTreeMap<TileId, Option<Again>>,
    /// The tiles that have come into the world in this tick.
    placed: Vec<TileId>,
    logged: u32,
}

impl<T: Collidable> Layer<T> {
    fn new(name: &'static str, state: &str) -> Self {
        Self {
            name,
            state: state.to_owned(),
            index_request: None,
            index_again: Again::default(),
            index: None,
            absent: false,
            tiles: BTreeMap::new(),
            pending: BTreeMap::new(),
            arrived: VecDeque::new(),
            sent: BTreeMap::new(),
            making: BTreeMap::new(),
            made: VecDeque::new(),
            renewing: BTreeMap::new(),
            placed: Vec::new(),
            logged: 0,
        }
    }

    fn log(&mut self, telemetry: &mut dyn TelemetryPort, severity: Severity, message: &str) {
        if self.logged < MAX_LOGGED {
            self.logged += 1;
            telemetry.log(
                severity,
                "play_ground",
                &format!("{}: {message}", self.name),
            );
        }
    }

    /// The finest tile the index lists that contains a place.
    fn finest(&self, latitude_rad: f64, longitude_rad: f64) -> Option<TileId> {
        let index = self.index.as_ref()?;
        let finest = index.max_level()?;
        let coarsest = index.min_level()?;
        (coarsest..=finest)
            .rev()
            .map(|level| TileId::containing(level, latitude_rad, longitude_rad))
            .find(|id| index.contains(*id))
    }

    /// Asks for the layer's index, and takes it from `arrived` when it is
    /// there. Both layers read the same answers, so the caller polls once.
    fn load_index(
        &mut self,
        geodata: &mut dyn GeodataPort,
        arrived: &[ow_port_geodata::IndexResponse],
        telemetry: &mut dyn TelemetryPort,
        step_s: f64,
    ) {
        if self.index.is_some() || self.absent {
            return;
        }
        let Some(request) = self.index_request else {
            if self.index_again.failures() > 0 && !self.index_again.is_due(step_s) {
                return;
            }
            self.index_request = Some(geodata.request_index(self.name, &self.state));
            return;
        };
        for response in arrived {
            if response.id != request {
                continue;
            }
            // That there is none is an answer. Anything else is tried again.
            let is_answer = matches!(response.result, Err(GeodataError::NoSuchTile));
            let parsed = response
                .result
                .clone()
                .map_err(|error| error.to_string())
                .and_then(|bytes| String::from_utf8(bytes).map_err(|error| error.to_string()))
                .and_then(|text| TilesetIndex::parse(&text).map_err(|error| error.to_string()));
            match parsed {
                Ok(index) => self.index = Some(index),
                Err(_) if !is_answer && self.index_again.failures() + 1 < INDEX_TRIES => {
                    self.index_again.failed();
                    self.index_request = None;
                }
                Err(_) if self.state != BASE_STATE => {
                    // This state has no such layer; the base world stands in.
                    self.index_again = Again::default();
                    self.state = BASE_STATE.to_owned();
                    self.index_request = None;
                }
                Err(error) => {
                    self.absent = true;
                    self.log(
                        telemetry,
                        Severity::Info,
                        &format!("no tiles to collide with ({error})"),
                    );
                }
            }
        }
    }

    /// Marks the tiles around a place as needed now and asks for the ones
    /// not held.
    fn need(
        &mut self,
        at: Geodetic,
        within_m: Option<f64>,
        tick: u64,
        geodata: &mut dyn GeodataPort,
    ) {
        let Some(center) = self.finest(at.latitude_rad, at.longitude_rad) else {
            return;
        };
        let size = TileId::size_rad(center.level);
        for row in -1..=1 {
            for column in -1..=1 {
                if within_m.is_some_and(|m| !reaches(at, &center, (row, column), m)) {
                    continue;
                }
                let latitude = at.latitude_rad + f64::from(row) * size;
                let longitude = at.longitude_rad + f64::from(column) * size;
                let Some(id) = self.finest(latitude, longitude) else {
                    continue;
                };
                if let Some(held) = self.tiles.get_mut(&id) {
                    held.1 = tick;
                    continue;
                }
                // The tile under the player matters most.
                let priority = if row == 0 && column == 0 {
                    1.0e9
                } else {
                    1.0e8
                };
                self.request(id, priority, geodata);
                self.tiles.insert(id, (Slot::Requested, tick));
            }
        }
    }

    fn request(&mut self, id: TileId, priority: f32, geodata: &mut dyn GeodataPort) {
        let address = TileAddress {
            layer: self.name.to_owned(),
            state: self.state.clone(),
            level: id.level,
            x: id.x,
            y: id.y,
        };
        self.pending.insert(geodata.request(address, priority), id);
    }

    /// Asks once more for the tiles that did not come, when each has waited its
    /// time.
    fn try_again(&mut self, step_s: f64, geodata: &mut dyn GeodataPort) {
        let due: Vec<TileId> = self
            .tiles
            .iter_mut()
            .filter_map(|(id, (slot, _))| match slot {
                Slot::Missing(again) => again.is_due(step_s).then_some(*id),
                _ => None,
            })
            .collect();
        for id in due {
            self.request(id, AGAIN_PRIORITY, geodata);
        }
        let mut due = Vec::new();
        for (id, waits) in &mut self.renewing {
            if waits.as_mut().is_some_and(|again| again.is_due(step_s)) {
                *waits = None;
                due.push(*id);
            }
        }
        for id in due {
            self.request(id, AGAIN_PRIORITY, geodata);
        }
    }

    /// Has a tile that is in the world read once more. It stays as it is until that is done.
    fn renew(&mut self, id: TileId, geodata: &mut dyn GeodataPort) {
        if let std::collections::btree_map::Entry::Vacant(waits) = self.renewing.entry(id) {
            waits.insert(None);
            self.request(id, AGAIN_PRIORITY, geodata);
        }
    }

    /// Takes the answers that are this layer's.
    fn receive(
        &mut self,
        arrived: &mut Vec<ow_port_geodata::TileResponse>,
        telemetry: &mut dyn TelemetryPort,
    ) {
        for response in std::mem::take(arrived) {
            let Some(id) = self.pending.remove(&response.id) else {
                arrived.push(response);
                continue;
            };
            match response.result {
                Ok(bytes) => self.arrived.push_back((id, bytes)),
                Err(error) => self.miss(id, &error.to_string(), telemetry),
            }
        }
    }

    /// Has the tiles that have arrived made, and puts those that are ready
    /// into the world.
    fn make_arrived(
        &mut self,
        how: MakeTiles,
        finished: &mut Vec<(TaskId, TaskOutput)>,
        ports: &mut GroundPorts<'_>,
        preparing: Preparing<T>,
    ) {
        let preparing = Arc::new(preparing);
        let shape_maker = ports
            .physics
            .capabilities()
            .triangle_meshes
            .then(|| ports.physics.shape_maker());
        let solidly = || shape_maker.clone().map_or(Solidly::NotAtAll, Solidly::Made);
        let packer = ports.physics.shape_packer().filter(|_| {
            shape_maker.is_some() && how == MakeTiles::AsTheyCome && ports.task.runs_errands_apart()
        });
        for (job, output) in std::mem::take(finished) {
            if let Some((id, bytes)) = self.sent.remove(&job) {
                let (preparing, solidly) = (Arc::clone(&preparing), solidly());
                let brought = errands::answer(output);
                let rest = Box::new(move || {
                    let come = packer.and_then(|packer| solid_brought(&brought, &packer));
                    let solidly = come.map_or(solidly, Solidly::Come);
                    Step::more(move || make::<T>(&bytes, preparing.act.as_ref(), solidly))
                });
                let job = steps::spawn(ports.task, MAKING_PRIORITY, rest);
                self.making.insert(job, id);
                continue;
            }
            let Some(id) = self.making.remove(&job) else {
                finished.push((job, output));
                continue;
            };
            let made = steps::outcome(output)
                .unwrap_or_else(|| Err("the job that was making it failed".to_owned()));
            self.made.push_back((id, made));
        }
        let beside = how == MakeTiles::AsTheyCome && !ports.task.capabilities().runs_inline;
        // Even a tile made elsewhere has others look at it once it is there,
        // so tiles come into the world one by one unless all is to be done at
        // once.
        let most = match how {
            MakeTiles::AtOnce => usize::MAX,
            MakeTiles::AsTheyCome => MOST_IN_TICK,
        };
        for _ in 0..if beside { usize::MAX } else { most } {
            let Some((id, bytes)) = self.arrived.pop_front() else {
                break;
            };
            if packer.is_some() {
                let input = solid_input(&bytes, &preparing);
                let job = errands::send_solid(ports.task, T::SOLID, input);
                self.sent.insert(job, (id, bytes));
            } else if beside {
                let (preparing, solidly) = (Arc::clone(&preparing), solidly());
                let rest = Box::new(move || make::<T>(&bytes, preparing.act.as_ref(), solidly));
                let job = steps::spawn(ports.task, MAKING_PRIORITY, rest);
                self.making.insert(job, id);
            } else {
                let made = make(&bytes, preparing.act.as_ref(), solidly()).finish();
                self.made.push_back((id, made));
            }
        }
        for _ in 0..most {
            let Some((id, made)) = self.made.pop_front() else {
                break;
            };
            self.place(id, made, ports);
        }
    }

    /// Notes that a tile will not come.
    fn miss(&mut self, id: TileId, why: &str, telemetry: &mut dyn TelemetryPort) {
        self.log(
            telemetry,
            Severity::Warning,
            &format!("tile {}/{}/{} not usable: {why}", id.level, id.x, id.y),
        );
        if let Some(held) = self.tiles.get_mut(&id) {
            if matches!(held.0, Slot::Ready { .. }) {
                // What there is of it stays.
                let mut again = Again::default();
                again.failed();
                self.renewing.insert(id, Some(again));
                return;
            }
            let mut again = match held.0 {
                Slot::Missing(again) => again,
                _ => Again::default(),
            };
            again.failed();
            held.0 = Slot::Missing(again);
        }
    }

    /// Puts a tile that has been made into the world, if it is still wanted, in place of what
    /// was there of it.
    fn place(&mut self, id: TileId, made: Result<Made<T>, String>, ports: &mut GroundPorts<'_>) {
        let Made {
            tile,
            worked,
            solid,
        } = match made {
            Ok(made) => made,
            Err(why) => return self.miss(id, &why, ports.telemetry),
        };
        let Some(held) = self.tiles.get_mut(&id) else {
            // Nobody wants it any more.
            return;
        };
        let physics = &mut *ports.physics;
        let body = solid.and_then(|(center, shape)| stand(center, [shape], physics));
        let before = std::mem::replace(&mut held.0, Slot::Ready { tile, worked, body });
        if let Slot::Ready {
            body: Some(body), ..
        } = before
        {
            let _ = physics.remove_body(body);
        }
        self.renewing.remove(&id);
        self.placed.push(id);
    }

    fn forget_old(
        &mut self,
        tick: u64,
        geodata: &mut dyn GeodataPort,
        physics: &mut dyn PhysicsPort,
    ) {
        let old: Vec<TileId> = self
            .tiles
            .iter()
            .filter(|(_, held)| held.1 + KEEP_TICKS < tick)
            .map(|(id, _)| *id)
            .collect();
        for id in old {
            let held = self.tiles.remove(&id).map(|(slot, _)| slot);
            let is_on_its_way =
                self.renewing.remove(&id).is_some() || !matches!(held, Some(Slot::Ready { .. }));
            if let Some(Slot::Ready {
                body: Some(body), ..
            }) = held
            {
                let _ = physics.remove_body(body);
            }
            if is_on_its_way {
                let requests: Vec<TileRequestId> = self
                    .pending
                    .iter()
                    .filter(|(_, pending)| **pending == id)
                    .map(|(request, _)| *request)
                    .collect();
                for request in requests {
                    self.pending.remove(&request);
                    geodata.cancel(request);
                }
                self.arrived.retain(|(arrived, _)| *arrived != id);
                self.sent.retain(|_, (sent, _)| *sent != id);
                self.making.retain(|_, making| *making != id);
                self.made.retain(|(made, _)| *made != id);
            }
        }
    }

    /// The tile holding a place, when it has arrived. `Err(true)` means it
    /// is still on its way, `Err(false)` that there is none.
    fn at(&self, latitude_rad: f64, longitude_rad: f64) -> Result<&T, bool> {
        self.held_at(latitude_rad, longitude_rad)
            .map(|(_, tile, _)| tile)
    }

    /// The same tile, with its address and what was worked out from it.
    fn held_at(
        &self,
        latitude_rad: f64,
        longitude_rad: f64,
    ) -> Result<(TileId, &T, &T::Worked), bool> {
        if self.index.is_none() {
            return Err(!self.absent);
        }
        let Some(id) = self.finest(latitude_rad, longitude_rad) else {
            return Err(false);
        };
        match self.tiles.get(&id) {
            Some((Slot::Ready { tile, worked, .. }, _)) => Ok((id, tile, worked)),
            Some((Slot::Missing(_), _)) => Err(false),
            Some((Slot::Requested, _)) | None => Err(true),
        }
    }

    fn body_count(&self) -> usize {
        self.tiles
            .values()
            .filter(|held| matches!(held.0, Slot::Ready { body: Some(_), .. }))
            .count()
    }
}

/// The adapters the ground is streamed with.
pub struct GroundPorts<'a> {
    /// Where the tiles come from.
    pub geodata: &'a mut dyn GeodataPort,
    /// What their colliders are given to.
    pub physics: &'a mut dyn PhysicsPort,
    /// Where they are made, unless it is to be done at once.
    pub task: &'a mut dyn TaskPort,
    /// Where problems are written.
    pub telemetry: &'a mut dyn TelemetryPort,
}

/// The terrain and buildings near the players.
pub struct GroundTiles {
    terrain: Layer<TerrainTile>,
    built: Layer<BuiltTile>,
    /// The blocks that something else stands in place of.
    cleared: Arc<[crate::Cleared]>,
    /// What players have changed of the map.
    changes: Arc<Changes>,
    /// Whether that has changed since the tiles were looked through for it.
    has_new_changes: bool,
    /// The tiles that have been read again since that was asked.
    renewed: Vec<TileId>,
    doors: OpenDoors,
    /// The records of the large buildings that have wings down.
    torn: BTreeMap<(TileId, u32), u64>,
    /// The docks and moored boats of each tile that has some, and where the sea was that they
    /// float on, in metres above the ellipsoid.
    docks: BTreeMap<TileId, (Option<BodyId>, f64, Vec<u32>)>,
    /// The numbers of the boats that have been taken off their berths, in order.
    boats_gone: BTreeMap<TileId, Vec<u32>>,
    /// Where the tide has the sea, in metres above the ellipsoid.
    sea_m: f64,
    /// Where something stands for good that needs the ground under it.
    standing: Vec<Geodetic>,
    openings: Openings,
    tick: u64,
}

/// The holes that have opened in the ground, each with a number of its own.
#[derive(Default)]
struct Openings {
    wanted: Vec<(u64, Opening)>,
    /// Those that the solid ground of each tile has.
    stand: BTreeMap<TileId, Vec<u64>>,
    /// The jobs that are working tiles over, and with which of them.
    making: BTreeMap<TaskId, (TileId, Vec<u64>)>,
}

/// The solid ground of a tile with some holes in it, with what there is to stand on in them.
fn solid_opened(tile: &TerrainTile, holes: &[Opening]) -> Option<Solid> {
    let (center, mut vertices, mut indices) = tile.solid()?;
    for hole in holes {
        if let Some(cut) = hole.cut(center, &vertices, &indices) {
            let added = mixed(&cut, &vertices);
            vertices.extend(added);
            indices = cut.indices;
        }
        let base = vertices.len() as u32;
        let off = (hole.middle() - center).as_vec3();
        let (floor, faces) = hole.solid();
        vertices.extend(
            floor
                .into_iter()
                .map(|[x, y, z]| [x + off.x, y + off.y, z + off.z]),
        );
        indices.extend(faces.into_iter().map(|index| base + index));
    }
    Some((center, vertices, indices))
}

/// What of a building lets people and things through.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Opened {
    /// Its number in its tile.
    pub(super) building: u32,
    /// What its damage record says of its front door, of the windows of its shop, and of the
    /// walls that have come down with what was over them.
    pub(super) record: u64,
    /// The numbers of its other windows that are broken.
    pub(super) panes: Vec<u32>,
    /// The numbers of what has been knocked over in its rooms, see [`room_thing`].
    pub(super) gone: Vec<u32>,
}

/// The buildings of a tile that let something through.
pub(super) type Open = Vec<Opened>;
/// What there is to run into in a tile as it is now, with those open: in pieces about a middle.
type Reworked = (Open, Option<(ow_math::DVec3, Vec<Shape>)>);

/// The front doors that stand open, so that people can walk in.
#[derive(Default)]
struct OpenDoors {
    wanted: BTreeMap<TileId, Open>,
    /// The buildings whose windows are broken, in the same way.
    broken: BTreeMap<TileId, Open>,
    /// What the physics adapter has.
    stand: BTreeMap<TileId, Open>,
    /// The jobs that are working tiles over.
    making: BTreeMap<TaskId, TileId>,
    /// The time, and for the tiles that were worked over lately when that was and how long they
    /// are left alone after it, in seconds.
    clock_s: f64,
    done_s: BTreeMap<TileId, (f64, f64)>,
}

impl OpenDoors {
    /// What is to be open in a tile: front doors and broken windows.
    fn asked(&self, id: &TileId) -> Open {
        let mut all: BTreeMap<u32, Opened> = BTreeMap::new();
        for open in [&self.wanted, &self.broken] {
            for opened in open.get(id).into_iter().flatten() {
                let both = all.entry(opened.building).or_default();
                both.building = opened.building;
                both.record |= opened.record;
                both.panes.extend(&opened.panes);
                both.gone.extend(&opened.gone);
            }
        }
        all.into_values().collect()
    }
}

/// How far from the middle of a tile towards its corners its ground is looked for, as a share
/// of its size.
const TOWARD_CORNERS: f64 = 0.45;

impl GroundTiles {
    /// An empty ground for a world state; nothing is asked for until
    /// [`GroundTiles::update`] is given somewhere to look.
    pub fn new(terrain_layer: &'static str, built_layer: &'static str, state: &str) -> Self {
        Self {
            terrain: Layer::new(terrain_layer, state),
            built: Layer::new(built_layer, state),
            cleared: Arc::new([]),
            changes: Arc::default(),
            has_new_changes: false,
            renewed: Vec::new(),
            doors: OpenDoors::default(),
            torn: BTreeMap::new(),
            docks: BTreeMap::new(),
            boats_gone: BTreeMap::new(),
            sea_m: 0.0,
            openings: Openings::default(),
            standing: Vec::new(),
            tick: 0,
        }
    }

    /// Has the ground be there from now on under what stands at these places for good, and as
    /// far round each as it reaches. It asks for less than somebody who goes about does.
    pub fn stand_at(&mut self, places: Vec<Geodetic>) {
        self.standing = places;
    }

    /// Leaves these blocks out of the tiles still to come.
    pub fn leave_out(&mut self, cleared: &[crate::Cleared]) {
        self.cleared = cleared.into();
    }

    /// Has the map be changed like this from now on. The tiles that are here and are otherwise
    /// are read again.
    pub fn change(&mut self, changes: Changes) {
        if changes != *self.changes {
            self.changes = Arc::new(changes);
            self.has_new_changes = true;
        }
    }

    /// The tiles that have been read again, and may hold other things than before, since this
    /// was last asked.
    pub(super) fn take_renewed(&mut self) -> Vec<TileId> {
        std::mem::take(&mut self.renewed)
    }

    #[cfg(test)]
    /// Whether the town has all that players have changed of it.
    pub(super) fn has_every_change(&self) -> bool {
        !self.has_new_changes && self.built.renewing.is_empty()
    }

    /// Has the tiles read again that are not as the changes have them: all are looked at when
    /// those are new, and else those that have just come, which may have been made before.
    fn renew_changed(&mut self, before: &[TileId], geodata: &mut dyn GeodataPort) {
        let placed = std::mem::take(&mut self.built.placed);
        for id in &placed {
            if before.contains(id) {
                // Its doors are shut again, and what was being made of it is of the tile before.
                self.doors.stand.remove(id);
                self.doors.making.retain(|_, making| making != id);
                self.renewed.push(*id);
            }
        }
        let is_looked_at = |id: &TileId| self.has_new_changes || placed.contains(id);
        let tiles = self.built.tiles.iter().filter(|(id, _)| is_looked_at(id));
        let otherwise = tiles.filter_map(|(id, (slot, _))| match slot {
            Slot::Ready { tile, .. } => tile.would_change(&self.changes).then_some(*id),
            _ => None,
        });
        let otherwise: Vec<TileId> = otherwise.collect();
        // One that is being read again already is looked at once it has come.
        for id in otherwise {
            self.built.renew(id, geodata);
        }
        self.has_new_changes = false;
    }

    /// Says where the tide has the sea, in metres above the ellipsoid, for the docks to float
    /// on it.
    pub(super) fn set_sea(&mut self, sea_m: f64) {
        self.sea_m = sea_m;
    }

    /// How high the sea is that the docks float on, in metres above the ellipsoid.
    pub(super) fn sea_m(&self) -> f64 {
        self.sea_m
    }

    /// What stands on the floating docks of each tile that has some, where the sea has it now.
    pub(super) fn posts_afloat(&self) -> Vec<(TileId, Vec<Post>)> {
        let tiles = self.built_worked().filter(|(_, it)| !it.afloat.is_empty());
        let lifted = |(mut post, _): Afloat| {
            post.1.1 += self.sea_m as f32;
            post
        };
        tiles
            .map(|(tile, it)| (tile.id, it.afloat.iter().copied().map(lifted).collect()))
            .collect()
    }

    /// Has these boats, and no others, be gone from their berths.
    pub(super) fn set_boats_gone(&mut self, gone: BTreeMap<TileId, Vec<u32>>) {
        self.boats_gone = gone;
    }

    /// Floats the docks of the tiles that are here on the sea: those of a tile that has just
    /// come, and all when the tide has gone up or down by more than a step.
    fn float_docks(&mut self, physics: &mut dyn PhysicsPort) {
        let tiles = &self.built.tiles;
        let ready = |id: &TileId| match tiles.get(id) {
            Some((Slot::Ready { tile, .. }, _)) => Some(tile),
            _ => None,
        };
        self.docks.retain(|id, (body, _, _)| {
            let is_here = ready(id).is_some();
            if let Some(body) = body.take_if(|_| !is_here) {
                let _ = physics.remove_body(body);
            }
            is_here
        });
        if !physics.capabilities().triangle_meshes {
            return;
        }
        for id in tiles.keys() {
            let Some(tile) = ready(id).filter(|tile| has_docks(tile)) else {
                continue;
            };
            let gone = self.boats_gone.get(id).map_or(&[][..], Vec::as_slice);
            let held = self.docks.get(id);
            if held.is_some_and(|(_, was_m, were)| {
                (was_m - self.sea_m).abs() < TIDE_STEP_M && were == gone
            }) {
                continue;
            }
            let mesh = docks_solid(tile, self.sea_m, gone);
            let shape = Shape::TriangleMesh {
                vertices: mesh.positions,
                indices: mesh.indices,
            };
            let body = stand(mesh.center, [shape], physics);
            let now = (body, self.sea_m, gone.to_vec());
            if let Some((Some(old), _, _)) = self.docks.insert(*id, now) {
                let _ = physics.remove_body(old);
            }
        }
    }

    /// Has the front doors of these houses, and no others, stand open.
    pub(super) fn stand_open(&mut self, wanted: BTreeMap<TileId, Open>) {
        self.doors.wanted = wanted;
    }

    /// The buildings that have been worked over with something open.
    pub(super) fn standing_open(&self) -> impl Iterator<Item = &Opened> + '_ {
        self.doors.stand.values().flatten()
    }

    /// Has the broken windows of these buildings, and of no others, let things
    /// through. `torn` has the large ones that have wings down, with their records.
    pub(super) fn let_through(
        &mut self,
        broken: BTreeMap<TileId, Open>,
        torn: BTreeMap<(TileId, u32), u64>,
    ) {
        self.torn = torn;
        self.doors.broken = broken;
    }

    /// The large buildings that have wings down, with their records.
    pub(super) fn torn(&self) -> &BTreeMap<(TileId, u32), u64> {
        &self.torn
    }

    /// Whether what stood so many metres round a place in a building has come down, in part or
    /// with all of it.
    pub(super) fn is_down_at(
        &self,
        (tile, building): (TileId, u32),
        at: GeoPoint,
        by_m: f64,
    ) -> bool {
        if self.has_fallen(tile, building) {
            return true;
        }
        let Some(record) = self.torn.get(&(tile, building)) else {
            return false;
        };
        let Some((Slot::Ready { tile: held, .. }, _)) = self.built.tiles.get(&tile) else {
            return false;
        };
        let building = held.buildings.get(building as usize);
        building.is_some_and(|building| ow_built::is_down_at(building, *record, at, by_m))
    }

    /// Whether a building lies in a heap.
    pub(super) fn has_fallen(&self, tile: TileId, building: u32) -> bool {
        let gone = self.doors.broken.get(&tile);
        gone.is_some_and(|gone| {
            gone.iter()
                .any(|one| one.building == building && is_fallen(one.record))
        })
    }

    /// The buildings that lie in a heap, by their tiles.
    pub(super) fn fallen(&self) -> impl Iterator<Item = (TileId, u32)> + '_ {
        self.doors.broken.iter().flat_map(|(tile, gone)| {
            let heaps = gone.iter().filter(|one| is_fallen(one.record));
            heaps.map(|one| (*tile, one.building))
        })
    }

    /// Whether the front door of a house stands open, for whoever would walk
    /// in.
    pub(super) fn stands_open(&self, tile: TileId, building: u32) -> bool {
        let open = self.doors.stand.get(&tile);
        open.is_some_and(|open| {
            open.iter()
                .any(|opened| opened.building == building && door_steps(opened.record).is_some())
        })
    }

    /// The record a building was worked over with if its front door stands open.
    pub(super) fn open_record(&self, tile: TileId, building: u32) -> Option<u64> {
        let open = self.doors.stand.get(&tile)?;
        let opened = open.iter().find(|opened| opened.building == building)?;
        door_steps(opened.record).map(|_| opened.record)
    }

    /// Works the tiles over in which a door is to be opened or shut. Each
    /// stays as it was until that is done.
    fn step_doors(
        &mut self,
        how: MakeTiles,
        finished: &mut Vec<(TaskId, TaskOutput)>,
        ports: &mut GroundPorts<'_>,
    ) {
        let mut made: Vec<(TileId, Reworked)> = Vec::new();
        for (job, output) in std::mem::take(finished) {
            match self.doors.making.remove(&job) {
                Some(id) => made.extend(steps::outcome(output).map(|it| (id, it))),
                None => finished.push((job, output)),
            }
        }
        let (tiles, doors) = (&mut self.built.tiles, &mut self.doors);
        doors.stand.retain(|id, _| {
            tiles
                .get(id)
                .is_some_and(|held| matches!(held.0, Slot::Ready { .. }))
        });
        let clock_s = doors.clock_s;
        (doors.done_s).retain(|_, (at_s, apart_s)| clock_s - *at_s < *apart_s * 2.0);
        if ports.physics.capabilities().triangle_meshes {
            let make_ready = ports.physics.shape_maker();
            let beside = how == MakeTiles::AsTheyCome && !ports.task.capabilities().runs_inline;
            for (id, (slot, _)) in tiles.iter() {
                let Slot::Ready { tile, .. } = slot else {
                    continue;
                };
                let none = Open::new();
                let wanted = doors.asked(id);
                let done_s = doors.done_s.get(id).copied();
                let is_too_soon = how == MakeTiles::AsTheyCome
                    && done_s.is_some_and(|(at_s, apart_s)| doors.clock_s - at_s < apart_s);
                if is_too_soon
                    || wanted == *doors.stand.get(id).unwrap_or(&none)
                    || doors.making.values().any(|making| making == id)
                    || made.iter().any(|(ready, _)| ready == id)
                {
                    continue;
                }
                let (tile, make_ready) = (tile.clone(), make_ready.clone());
                let work = move || rework(tile, wanted, make_ready);
                if beside {
                    let job = steps::spawn(ports.task, MAKING_PRIORITY, Box::new(work));
                    doors.making.insert(job, *id);
                } else {
                    made.push((*id, work().finish()));
                }
            }
        } else {
            // Nothing is solid, so every door is as good as open.
            let asked = doors.wanted.keys().chain(doors.broken.keys());
            doors.stand = asked.map(|id| (*id, doors.asked(id))).collect();
        }
        for (id, (open, solid)) in made {
            let Some((Slot::Ready { body, .. }, _)) = tiles.get_mut(&id) else {
                continue;
            };
            let old = std::mem::replace(
                body,
                solid.and_then(|(center, shapes)| stand(center, shapes, ports.physics)),
            );
            if let Some(old) = old {
                let _ = ports.physics.remove_body(old);
            }
            doors.stand.insert(id, open);
            let (least_s, most_s) = DOORS_APART_S;
            let before = doors.done_s.get(&id);
            let apart_s = before.map_or(least_s, |(_, apart_s)| (apart_s * 2.0).min(most_s));
            doors.done_s.insert(id, (doors.clock_s, apart_s));
        }
    }

    /// Has the ground be open where these holes are, each with a number of its own, and shut
    /// everywhere else.
    pub(super) fn open_at(&mut self, holes: Vec<(u64, Opening)>) {
        self.openings.wanted = holes;
    }

    /// Whether the ground is open where the hole of a number is.
    pub(super) fn is_opened(&self, number: u64) -> bool {
        self.openings
            .stand
            .values()
            .flatten()
            .any(|own| *own == number)
    }

    /// The finest tile of terrain that has a hole all to itself, once it has arrived.
    pub(super) fn has_whole(&self, hole: &Opening) -> bool {
        let middle = Geodetic::from_ecef(hole.middle());
        self.terrain
            .at(middle.latitude_rad, middle.longitude_rad)
            .is_ok_and(|tile| hole.is_all_in(tile.id()))
    }

    /// Works the tiles over in which a hole has opened or was filled in. Each stays as it was
    /// until that is done.
    fn step_openings(
        &mut self,
        how: MakeTiles,
        finished: &mut Vec<(TaskId, TaskOutput)>,
        ports: &mut GroundPorts<'_>,
    ) {
        let (tiles, openings) = (&mut self.terrain.tiles, &mut self.openings);
        if openings.wanted.is_empty() && openings.stand.is_empty() && openings.making.is_empty() {
            return;
        }
        type Worked = Option<(DVec3, Shape)>;
        let mut made: Vec<(TileId, Vec<u64>, Worked)> = Vec::new();
        for (job, output) in std::mem::take(finished) {
            match openings.making.remove(&job) {
                Some((id, numbers)) => {
                    let worked = steps::outcome::<Worked>(output);
                    made.extend(worked.map(|solid| (id, numbers, solid)));
                }
                None => finished.push((job, output)),
            }
        }
        openings.stand.retain(|id, _| {
            tiles
                .get(id)
                .is_some_and(|held| matches!(held.0, Slot::Ready { .. }))
        });
        let has_meshes = ports.physics.capabilities().triangle_meshes;
        let beside = how == MakeTiles::AsTheyCome && !ports.task.capabilities().runs_inline;
        for (id, (slot, _)) in tiles.iter() {
            let Slot::Ready { tile, .. } = slot else {
                continue;
            };
            let near = openings.wanted.iter().filter(|(_, hole)| hole.is_in(*id));
            let (numbers, holes): (Vec<u64>, Vec<Opening>) = near.cloned().unzip();
            if numbers == *openings.stand.get(id).unwrap_or(&Vec::new())
                || openings.making.values().any(|(making, _)| making == id)
                || made.iter().any(|(ready, ..)| ready == id)
            {
                continue;
            }
            if !has_meshes {
                made.push((*id, numbers, None));
                continue;
            }
            let (tile, make_ready) = (tile.clone(), ports.physics.shape_maker());
            let work = move || -> Step<Worked> {
                Step::Done(
                    solid_opened(&tile, &holes).map(|(center, vertices, indices)| {
                        (
                            center,
                            make_ready(Shape::TriangleMesh { vertices, indices }),
                        )
                    }),
                )
            };
            if beside {
                let job = steps::spawn(ports.task, MAKING_PRIORITY, Box::new(work));
                openings.making.insert(job, (*id, numbers));
            } else {
                made.push((*id, numbers, work().finish()));
            }
        }
        for (id, numbers, solid) in made {
            let Some((Slot::Ready { body, .. }, _)) = tiles.get_mut(&id) else {
                continue;
            };
            if has_meshes {
                let new = solid.and_then(|(center, shape)| stand(center, [shape], ports.physics));
                if let Some(old) = std::mem::replace(body, new) {
                    let _ = ports.physics.remove_body(old);
                }
            }
            if numbers.is_empty() {
                openings.stand.remove(&id);
            } else {
                openings.stand.insert(id, numbers);
            }
        }
    }

    /// How deep the floor of a hole that has opened is under the ground at a place, in metres.
    fn hole_deep_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        if self.openings.stand.is_empty() {
            return None;
        }
        let at = Geodetic::new(latitude_rad, longitude_rad, 0.0);
        self.openings
            .wanted
            .iter()
            .filter(|(number, _)| self.is_opened(*number))
            .find_map(|(_, hole)| hole.deep_m(at))
    }

    /// Streams the tiles around each of `places` and drops the ones no
    /// longer near anybody. Call once a tick of `step_s` seconds. Gives back the jobs that have
    /// finished and are not the ground's.
    pub fn update(
        &mut self,
        places: &[Geodetic],
        how: MakeTiles,
        step_s: f64,
        mut ports: GroundPorts<'_>,
    ) -> Vec<(TaskId, TaskOutput)> {
        self.tick += 1;
        let indexes = ports.geodata.poll_indexes();
        self.terrain
            .load_index(ports.geodata, &indexes, ports.telemetry, step_s);
        self.built
            .load_index(ports.geodata, &indexes, ports.telemetry, step_s);
        for place in places {
            self.terrain.need(*place, None, self.tick, ports.geodata);
            self.built.need(*place, None, self.tick, ports.geodata);
        }
        for place in &self.standing {
            let within_m = Some(ROOTED_REACHES_M);
            self.terrain
                .need(*place, within_m, self.tick, ports.geodata);
            self.built.need(*place, within_m, self.tick, ports.geodata);
        }
        self.terrain.try_again(step_s, ports.geodata);
        self.built.try_again(step_s, ports.geodata);
        let mut arrived = ports.geodata.poll();
        self.terrain.receive(&mut arrived, ports.telemetry);
        self.built.receive(&mut arrived, ports.telemetry);
        let mut finished = ports.task.poll();
        self.terrain
            .make_arrived(how, &mut finished, &mut ports, Preparing::none());
        self.terrain.placed.clear();
        let (cleared, changes) = (Arc::clone(&self.cleared), Arc::clone(&self.changes));
        let (too_cleared, too_changes) = (Arc::clone(&cleared), Arc::clone(&changes));
        let renewing: Vec<TileId> = self.built.renewing.keys().copied().collect();
        self.built.make_arrived(
            how,
            &mut finished,
            &mut ports,
            Preparing {
                act: Box::new(move |tile: &mut BuiltTile| {
                    crate::landmarks::make_room(tile, &cleared);
                    tile.change(&changes);
                }),
                write: Box::new(move |writer| {
                    put_cleared(writer, &too_cleared);
                    too_changes.write(writer);
                }),
            },
        );
        self.renew_changed(&renewing, ports.geodata);
        self.doors.clock_s += step_s;
        self.step_doors(how, &mut finished, &mut ports);
        self.step_openings(how, &mut finished, &mut ports);
        self.terrain
            .forget_old(self.tick, ports.geodata, ports.physics);
        self.built
            .forget_old(self.tick, ports.geodata, ports.physics);
        self.float_docks(ports.physics);
        finished
    }

    /// The finest tile of terrain at a place, once it has arrived, and where in it that
    /// is, as shares of its sides from its south-west corner.
    fn in_tile(&self, latitude_rad: f64, longitude_rad: f64) -> Option<(&TerrainTile, f64, f64)> {
        let tile = self.terrain.at(latitude_rad, longitude_rad).ok()?;
        let bounds = tile.id().bounds();
        let u = (longitude_rad - bounds.west_rad) / bounds.width_rad();
        let v = (latitude_rad - bounds.south_rad) / bounds.height_rad();
        Some((tile, u, v))
    }

    /// Whether a body is a tile of the town: its buildings, bridges, walls and docks.
    pub(super) fn is_town(&self, body: BodyId) -> bool {
        let is_dock = self.docks.values().any(|(own, _, _)| *own == Some(body));
        is_dock
            || self.built.tiles.values().any(
                |(slot, _)| matches!(slot, Slot::Ready { body: Some(own), .. } if *own == body),
            )
    }

    /// Whether a body is the ground or a tile of the town: what does not move.
    pub(super) fn is_fixed(&self, body: BodyId) -> bool {
        let is_ground =
            self.terrain.tiles.values().any(
                |(slot, _)| matches!(slot, Slot::Ready { body: Some(own), .. } if *own == body),
            );
        is_ground || self.is_town(body)
    }

    /// The height of the terrain at a place in metres above the ellipsoid,
    /// or `None` while the finest tile there has not arrived. In a pool or a pond it is
    /// the height of its floor, as in a hole that has opened, and where the end of a tunnel is
    /// open above that of the roadway.
    pub fn height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        let (tile, u, v) = self.in_tile(latitude_rad, longitude_rad)?;
        let basin = tile.basin_at(u, v).map(|footing| footing.floor_m);
        let ground_m = basin.unwrap_or_else(|| tile.height_under_m(u, v, f64::INFINITY));
        let deep_m = self.hole_deep_m(latitude_rad, longitude_rad);
        Some(ground_m - deep_m.unwrap_or(0.0))
    }

    /// The same height, but in a tunnel that of the roadway, for whoever is `near_m`
    /// metres high.
    pub fn floor_m(&self, latitude_rad: f64, longitude_rad: f64, near_m: f64) -> Option<f64> {
        let (tile, u, v) = self.in_tile(latitude_rad, longitude_rad)?;
        match tile.bore_at(u, v) {
            Some(_) => Some(tile.height_under_m(u, v, near_m)),
            None => self.height_m(latitude_rad, longitude_rad),
        }
    }

    /// Whether a tunnel runs at a place, whether it is open above there or not.
    pub(crate) fn has_tunnel(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        self.in_tile(latitude_rad, longitude_rad)
            .is_some_and(|(tile, u, v)| tile.bore_at(u, v).is_some())
    }

    /// The height of the floor of a cave that a place is in, in metres above the ellipsoid, if
    /// it has a floor of its own there.
    pub(crate) fn cave_floor_m(&self, at: Geodetic) -> Option<f64> {
        let (tile, u, v) = self.in_tile(at.latitude_rad, at.longitude_rad)?;
        let cave = tile.cave_at(u, v)?;
        let is_in = cave.ceiling_m.is_some_and(|top_m| at.height_m < top_m);
        let is_its_own = (cave.floor_m - tile.sample_height_m(u, v)).abs() > 1e-6;
        (is_in && is_its_own).then_some(cave.floor_m)
    }

    /// The same height, but over a pool or a pond that of the ground it was dug in.
    pub(crate) fn undug_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        let (tile, u, v) = self.in_tile(latitude_rad, longitude_rad)?;
        Some(tile.sample_height_m(u, v))
    }

    /// The height of the ground as it is drawn, in metres above the ellipsoid: what lies flat on
    /// it lies on this. On a slope that bends it is some centimetres from
    /// [`GroundTiles::height_m`].
    pub(crate) fn drawn_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        let (tile, u, v) = self.in_tile(latitude_rad, longitude_rad)?;
        let smooth_m = self.height_m(latitude_rad, longitude_rad)?;
        Some(smooth_m + tile.mesh_height_m(u, v) - tile.sample_height_m(u, v))
    }

    /// What lies below the surface at a place, if a geologic map has something there.
    pub(crate) fn below(&self, latitude_rad: f64, longitude_rad: f64) -> Option<Below> {
        let (tile, u, v) = self.in_tile(latitude_rad, longitude_rad)?;
        tile.below_at(u, v)
    }

    /// The tiles of terrain that have arrived, in the order of their addresses.
    pub(crate) fn terrain_tiles(&self) -> impl Iterator<Item = &TerrainTile> {
        self.terrain
            .tiles
            .values()
            .filter_map(|held| match &held.0 {
                Slot::Ready { tile, .. } => Some(tile),
                _ => None,
            })
    }

    /// What there is to stand on at a place that is in a pool or a pond or on its rim.
    pub fn basin_at(&self, latitude_rad: f64, longitude_rad: f64) -> Option<Footing> {
        let (tile, u, v) = self.in_tile(latitude_rad, longitude_rad)?;
        tile.basin_at(u, v)
    }

    /// The fountain whose water has an edge within `within_m` metres of a place beside it.
    pub fn fountain_beside(&self, at: Geodetic, within_m: f64) -> Option<Fountain> {
        let (tile, u, v) = self.in_tile(at.latitude_rad, at.longitude_rad)?;
        tile.fountain_beside(u, v, within_m)
    }

    /// The height of what there is to stand on at a place, in metres above
    /// the ellipsoid, for whoever is `near_m` metres high: the deck of a
    /// bridge if they are on it, or else the terrain. `None` while the
    /// finest tile of terrain there has not arrived.
    pub fn surface_m(&self, latitude_rad: f64, longitude_rad: f64, near_m: f64) -> Option<f64> {
        let terrain_m = self.floor_m(latitude_rad, longitude_rad, near_m)?;
        let below_m = near_m + STEP_ONTO_DECK_M;
        let at = GeoPoint::new(longitude_rad.to_degrees(), latitude_rad.to_degrees());
        // A deck may reach over the edge of the tile its road is in.
        let aside = WIDEST_HALF_DECK_M / EARTH_RADIUS_M;
        let narrow = latitude_rad.cos().max(0.01);
        let mut looked: [Option<TileId>; 4] = [None; 4];
        let mut highest_m = terrain_m;
        let corners = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)];
        for (number, (north, east)) in corners.into_iter().enumerate() {
            let latitude = latitude_rad + north * aside;
            let longitude = longitude_rad + east * aside / narrow;
            let Ok((id, tile, worked)) = self.built.held_at(latitude, longitude) else {
                continue;
            };
            if !looked.contains(&Some(id)) {
                looked[number] = Some(id);
                if let Some(raised_m) = worked.raised.height_m(tile, at, below_m) {
                    highest_m = highest_m.max(raised_m);
                }
            }
        }
        Some(highest_m)
    }

    /// The height of what somebody of the town walks on at a place, in metres above the
    /// ellipsoid, if they are `near_m` metres high: the deck of a pier or of a car park if they
    /// are on one, or else what [`Self::surface_m`] gives.
    pub(super) fn walked_on_m(
        &self,
        latitude_rad: f64,
        longitude_rad: f64,
        near_m: f64,
    ) -> Option<f64> {
        let surface_m = self.surface_m(latitude_rad, longitude_rad, near_m)?;
        // Nearly everybody is on the ground, and for them nothing has to be looked for.
        if near_m - surface_m < STEP_ONTO_DECK_M {
            return Some(surface_m);
        }
        let at = Geodetic::new(latitude_rad, longitude_rad, near_m);
        let point = (at.longitude_deg(), at.latitude_deg());
        let decks = self
            .built_tiles_near(at, 1.0)
            .flat_map(|tile| &tile.buildings)
            .filter(|building| building.roof == Roof::Deck);
        let deck_m = decks
            .map(|deck| (deck, f64::from(deck.base_m) + f64::from(deck.height_m)))
            .filter(|(_, top_m)| *top_m > surface_m && *top_m <= near_m + STEP_ONTO_DECK_M)
            .filter(|(deck, _)| {
                let corners = deck.footprint.iter();
                let corners: Vec<(f64, f64)> = corners
                    .map(|corner| (corner.longitude_deg, corner.latitude_deg))
                    .collect();
                super::inside_footprint(&corners, point)
            })
            .map(|(_, top_m)| top_m)
            .fold(surface_m, f64::max);
        Some(deck_m)
    }

    /// True when everything solid around a place has arrived: the terrain,
    /// and the buildings if the world has any there.
    pub fn is_ready_at(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        self.terrain.at(latitude_rad, longitude_rad).is_ok()
            && !matches!(self.built.at(latitude_rad, longitude_rad), Err(true))
    }

    /// Whether the buildings, roads and decks have arrived in the tile at a place and in those
    /// round it. A deck may reach over a place from the tile next to it.
    pub(super) fn has_town_around(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        let Some(center) = self.built.finest(latitude_rad, longitude_rad) else {
            return !matches!(self.built.at(latitude_rad, longitude_rad), Err(true));
        };
        let size = TileId::size_rad(center.level);
        let around = [-1.0, 0.0, 1.0];
        around.into_iter().all(|row| {
            around.into_iter().all(|column| {
                let (north, east) = (latitude_rad + row * size, longitude_rad + column * size);
                !matches!(self.built.at(north, east), Err(true))
            })
        })
    }

    /// Whether the ground has arrived under a tile of buildings: in its middle and towards
    /// each of its corners.
    pub(super) fn has_ground_under(&self, tile: TileId) -> bool {
        let bounds = tile.bounds();
        let middle = bounds.center();
        let (up, right) = (
            bounds.height_rad() * TOWARD_CORNERS,
            bounds.width_rad() * TOWARD_CORNERS,
        );
        [
            (0.0, 0.0),
            (-1.0, -1.0),
            (-1.0, 1.0),
            (1.0, -1.0),
            (1.0, 1.0),
        ]
        .into_iter()
        .all(|(north, east)| {
            let at = (
                middle.latitude_rad + north * up,
                middle.longitude_rad + east * right,
            );
            self.terrain.at(at.0, at.1).is_ok()
        })
    }

    /// The tiles of buildings and roads that have arrived, in the order
    /// of their addresses.
    pub fn built_tiles(&self) -> impl Iterator<Item = &BuiltTile> {
        self.built.tiles.values().filter_map(|held| match &held.0 {
            Slot::Ready { tile, .. } => Some(tile),
            _ => None,
        })
    }

    /// One of them by its address, if it has arrived.
    pub(super) fn built_tile(&self, id: TileId) -> Option<&BuiltTile> {
        match &self.built.tiles.get(&id)?.0 {
            Slot::Ready { tile, .. } => Some(tile),
            _ => None,
        }
    }

    /// Has the trees of the tiles that are here be as a grove says: of those in `dirty`, of
    /// those that have come since, or of all. What the grove has in place of a tree of the map
    /// goes by where that tree stands now. Returns the tiles in which trees are otherwise than
    /// before with their numbers, and whether the grove had to be put right.
    pub(super) fn grow(
        &mut self,
        grove: &mut Grove,
        (dirty, all): (&BTreeSet<TileId>, bool),
    ) -> Vec<(TileId, Vec<u32>, bool)> {
        let mut grown = Vec::new();
        for (id, held) in &mut self.built.tiles {
            let Slot::Ready { tile, .. } = &mut held.0 else {
                continue;
            };
            let has_come = !tile.is_growing() && !grove.of(*id).is_empty();
            if !(all || has_come || dirty.contains(id)) {
                continue;
            }
            let mut is_settled = false;
            if has_come {
                let mut young = grove.of(*id).to_vec();
                is_settled = settle(&mut young, tile.mapped_trees());
                if is_settled {
                    grove.set(*id, young);
                }
            }
            let numbers = tile.grow(grove);
            if is_settled || !numbers.is_empty() {
                grown.push((*id, numbers, is_settled));
            }
        }
        grown
    }

    /// The same tiles, each with what was worked out from it.
    pub(super) fn built_worked(&self) -> impl Iterator<Item = (&BuiltTile, &BuiltWork)> {
        self.built.tiles.values().filter_map(|held| match &held.0 {
            Slot::Ready { tile, worked, .. } => Some((tile, worked)),
            _ => None,
        })
    }

    /// What was worked out from the tiles that things within so many metres of a place may have
    /// come with.
    pub(super) fn worked_near(
        &self,
        at: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = &BuiltWork> {
        let near = NearTiles::new(at, within_m);
        let held = self
            .built
            .tiles
            .iter()
            .filter(move |(id, _)| near.has(**id));
        held.filter_map(|(_, held)| match &held.0 {
            Slot::Ready { worked, .. } => Some(worked),
            _ => None,
        })
    }

    /// The tiles with a building or the middle of a road that may be within so many metres of a
    /// place, in the order of their addresses. Players far apart have many tiles between
    /// them, and whoever asks about one place should not look through them all.
    pub(super) fn built_tiles_near(
        &self,
        at: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = &BuiltTile> + Clone {
        let nearby = Nearby::new(at, within_m);
        self.built.tiles.values().filter_map(move |held| {
            let Slot::Ready { tile, worked, .. } = &held.0 else {
                return None;
            };
            let is_near = worked.spans.is_none_or(|spans| nearby.may_meet(&spans));
            is_near.then_some(tile)
        })
    }

    /// The tiles that things within so many metres of a place may have come with, in the order
    /// of their addresses: trees and all that stands about as well as buildings and roads.
    pub(super) fn built_tiles_round(
        &self,
        at: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = &BuiltTile> {
        let near = NearTiles::new(at, within_m);
        let held = (self.built.tiles.iter()).filter(move |(id, _)| near.has(**id));
        held.filter_map(|(_, held)| match &held.0 {
            Slot::Ready { tile, .. } => Some(tile),
            _ => None,
        })
    }

    /// How many static bodies the ground has given the physics adapter.
    pub fn body_count(&self) -> usize {
        self.terrain.body_count() + self.built.body_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::check::Coast;
    use ow_null::{InlineTasks, NullCodec, NullPhysics, NullTelemetry};
    use ow_port_task::{Errand, Job, TaskCapabilities};

    const STEP_S: f64 = 1.0 / 60.0;

    /// Jobs that are done only when they are next asked for, last first.
    #[derive(Default)]
    struct LaterTasks {
        parallelism: u32,
        /// Who runs errands apart, if anybody does, and how many they have run.
        helper: Option<(errands::Tools<'static>, usize)>,
        next: u64,
        waiting: Vec<(TaskId, Job)>,
    }

    impl TaskPort for LaterTasks {
        fn capabilities(&self) -> TaskCapabilities {
            TaskCapabilities {
                adapter_name: "later".to_owned(),
                parallelism: self.parallelism,
                runs_inline: false,
            }
        }

        fn spawn(&mut self, _priority: f32, job: Job) -> TaskId {
            self.next += 1;
            self.waiting.push((TaskId(self.next), job));
            TaskId(self.next)
        }

        fn runs_errands_apart(&self) -> bool {
            self.helper.is_some()
        }

        fn spawn_errand(&mut self, priority: f32, errand: Errand) -> TaskId {
            let Some((tools, run)) = &mut self.helper else {
                return self.spawn(priority, Box::new(|| Box::new(Vec::<u8>::new())));
            };
            *run += 1;
            // Every third is lost on the way.
            let come = errands::run_errand(errand.name, &errand.input, tools);
            let come = come.filter(|_| *run % 3 != 0).unwrap_or_default();
            self.spawn(priority, Box::new(move || Box::new(come)))
        }

        fn poll(&mut self) -> Vec<(TaskId, TaskOutput)> {
            let done = std::mem::take(&mut self.waiting).into_iter().rev();
            done.map(|(id, job)| (id, job())).collect()
        }

        fn pending(&self) -> usize {
            self.waiting.len()
        }
    }

    /// The ground around the start of the made-up coast after some ticks,
    /// with how many built tiles there were after each.
    fn after(ticks: u32, how: MakeTiles, task: &mut dyn TaskPort) -> (GroundTiles, Vec<usize>) {
        let coast = Coast::with_town().unwrap();
        let mut geodata = coast.geodata();
        let mut physics = NullPhysics::taking_meshes();
        let mut telemetry = NullTelemetry::new();
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        let mut held = Vec::new();
        for _ in 0..ticks {
            let ports = GroundPorts {
                geodata: &mut geodata,
                physics: &mut physics,
                task,
                telemetry: &mut telemetry,
            };
            let left = ground.update(&[coast.place(0.0, 0.0)], how, STEP_S, ports);
            assert!(left.is_empty(), "every job was the ground's");
            held.push(ground.built_tiles().count());
        }
        (ground, held)
    }

    #[test]
    fn the_same_ground_comes_however_it_is_made_and_one_by_one_unless_at_once() {
        let (at_once, held) = after(60, MakeTiles::AtOnce, &mut InlineTasks::new());
        let all = held.last().copied().unwrap();
        assert!(all > 1);
        assert!(held.windows(2).any(|pair| pair[1] == pair[0] + all));
        let place = Coast::with_town().unwrap().place(0.0, 0.0);
        let later = |parallelism| LaterTasks {
            parallelism,
            ..LaterTasks::default()
        };
        let tools = errands::Tools {
            codec: &NullCodec,
            shapes: Some(plain_shapes()),
            meshes: None,
        };
        let mut helped = later(1);
        helped.helper = Some((tools, 0));
        let mut tasks: [Box<dyn TaskPort>; 4] = [
            Box::new(InlineTasks::new()),
            Box::new(later(2)),
            Box::new(later(1)),
            Box::new(helped),
        ];
        for task in &mut tasks {
            let (ground, held) = after(60, MakeTiles::AsTheyCome, task.as_mut());
            assert!(held.windows(2).all(|pair| pair[1] <= pair[0] + 1));
            assert!(ground.built_tiles().eq(at_once.built_tiles()));
            assert_eq!(ground.body_count(), at_once.body_count());
            assert!(ground.is_ready_at(place.latitude_rad, place.longitude_rad));
            let here = ground.built_tiles().map(|tile| tile.id).find(|tile| {
                let bounds = tile.bounds();
                bounds.contains(place.latitude_rad, place.longitude_rad)
            });
            let here = here.unwrap();
            assert!(ground.has_ground_under(here));
            assert!(ground.has_town_around(place.latitude_rad, place.longitude_rad));
            assert!(!GroundTiles::new("terrain", "built", "base").has_ground_under(here));
            assert_eq!(
                ground.height_m(place.latitude_rad, place.longitude_rad),
                at_once.height_m(place.latitude_rad, place.longitude_rad)
            );
        }
    }

    fn plain_shapes() -> errands::Shapes {
        let physics = NullPhysics::taking_meshes();
        (physics.shape_maker(), physics.shape_packer().unwrap())
    }

    /// A tile made here, and with what somebody else worked out about it.
    fn here_and_elsewhere<T: Collidable>(
        bytes: &[u8],
        preparing: &Preparing<T>,
    ) -> [Option<Ready>; 2] {
        let shapes = plain_shapes();
        let brought = solid_errand::<T>(&solid_input(bytes, preparing), &shapes).unwrap();
        let come = solid_brought(&brought, &shapes.1).unwrap();
        [Solidly::Made(shapes.0), Solidly::Come(come)].map(|solidly| {
            let made = make::<T>(bytes, preparing.act.as_ref(), solidly).finish();
            made.unwrap_or_else(|error| panic!("{error}")).solid
        })
    }

    #[test]
    fn what_is_solid_is_the_same_wherever_it_is_worked_out() {
        let coast = Coast::with_town().unwrap();
        let house = coast.house_tile().unwrap();
        let empty = BuiltTile::empty(house.id).encode();
        let nothing = Preparing::<BuiltTile> {
            write: Box::new(|writer| {
                put_cleared(writer, &[]);
                Changes::default().write(writer);
            }),
            ..Preparing::none()
        };
        let [here, elsewhere] = here_and_elsewhere(&house.encode(), &nothing);
        assert!(here.is_some() && here == elsewhere);
        assert_eq!(here_and_elsewhere(&empty, &nothing), [None, None]);
        // Without the house there is less of it, here as there.
        let corner = house.buildings[0].footprint[0];
        let across = house.buildings[0].footprint[2];
        let gone = [crate::Cleared {
            at: GeoPoint {
                longitude_deg: (corner.longitude_deg + across.longitude_deg) * 0.5,
                latitude_deg: (corner.latitude_deg + across.latitude_deg) * 0.5,
            },
            most_m2: f64::MAX,
            fences_m: 0.0,
        }];
        let without = Preparing::<BuiltTile> {
            act: Box::new(move |tile| crate::landmarks::make_room(tile, &gone)),
            write: Box::new(move |writer| {
                put_cleared(writer, &gone);
                Changes::default().write(writer);
            }),
        };
        let [less, elsewhere] = here_and_elsewhere(&house.encode(), &without);
        assert!(less == elsewhere && less != here);
    }

    #[test]
    fn a_street_is_cut_into_pieces_with_every_triangle_in_one() {
        let many = PIECE_TRIANGLES as u32 * 2 + 5;
        let vertices: Vec<[f32; 3]> = (0..many + 2).map(|n| [n as f32, 0.0, 1.0]).collect();
        let indices: Vec<u32> = (0..many).flat_map(|n| [n, n + 1, n + 2]).collect();
        let pieces: Vec<Shape> = (0..)
            .map_while(|n| piece_of(&vertices, &indices, n * PIECE_TRIANGLES * 3))
            .collect();
        assert_eq!(pieces.len(), 3);
        let mut found = Vec::new();
        for piece in pieces {
            let Shape::TriangleMesh { vertices, indices } = piece else {
                panic!("no mesh");
            };
            assert!(vertices.len() <= PIECE_TRIANGLES + 2);
            found.extend(indices.iter().map(|index| vertices[*index as usize]));
        }
        let all: Vec<[f32; 3]> = indices.iter().map(|n| vertices[*n as usize]).collect();
        assert_eq!(found, all);
        assert!(piece_of(&[], &[], 0).is_none());
    }

    #[test]
    fn what_stands_for_good_asks_for_no_more_than_it_reaches() {
        let coast = Coast::with_town().unwrap();
        let mut geodata = coast.geodata();
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        let place = coast.place(0.0, 0.0);
        pass(&mut ground, &mut geodata, place, 0.5);
        let tile = ground.built.finest(place.latitude_rad, place.longitude_rad);
        let bounds = tile.unwrap().bounds();
        let middle = Geodetic::new(
            (bounds.south_rad + bounds.north_rad) * 0.5,
            (bounds.west_rad + bounds.east_rad) * 0.5,
            0.0,
        );
        // By the east side, its neighbour there is within reach as well.
        let aside_rad = ROOTED_REACHES_M * 0.5 / EARTH_RADIUS_M / middle.latitude_rad.cos();
        let by_the_side = Geodetic::new(middle.latitude_rad, bounds.east_rad - aside_rad, 0.0);
        let mut asked = |places: &[Geodetic], standing: &[Geodetic]| {
            let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
            ground.stand_at(standing.to_vec());
            for _ in 0..30 {
                let ports = GroundPorts {
                    geodata: &mut geodata,
                    physics: &mut NullPhysics::new(),
                    task: &mut InlineTasks::new(),
                    telemetry: &mut NullTelemetry::new(),
                };
                ground.update(places, MakeTiles::AtOnce, STEP_S, ports);
            }
            ground.built.tiles.len()
        };
        assert!(asked(&[middle], &[]) > 2);
        assert_eq!(asked(&[], &[middle]), 1);
        assert_eq!(asked(&[], &[by_the_side]), 2);
    }

    #[test]
    fn a_tile_nobody_wants_by_the_time_it_is_made_does_not_come() {
        let coast = Coast::with_town().unwrap();
        let mut geodata = coast.geodata();
        let mut physics = NullPhysics::new();
        let mut telemetry = NullTelemetry::new();
        let mut task = LaterTasks::default();
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        let mut update = |ground: &mut GroundTiles, places: &[Geodetic], task: &mut LaterTasks| {
            let ports = GroundPorts {
                geodata: &mut geodata,
                physics: &mut physics,
                task,
                telemetry: &mut telemetry,
            };
            ground.update(places, MakeTiles::AsTheyCome, STEP_S, ports)
        };
        while task.pending() == 0 {
            update(&mut ground, &[coast.place(0.0, 0.0)], &mut task);
        }
        // They are kept a while in case someone comes back, and then not.
        let mut elsewhere = LaterTasks::default();
        for _ in 0..=KEEP_TICKS + 1 {
            update(&mut ground, &[], &mut elsewhere);
        }
        let left = update(&mut ground, &[], &mut task);
        assert!(!left.is_empty(), "their jobs are nobody's now");
        assert_eq!(ground.built_tiles().count(), 0);
    }

    /// The made-up coast updated for so many seconds.
    fn pass(
        ground: &mut GroundTiles,
        geodata: &mut ow_null::NullGeodata,
        place: Geodetic,
        seconds: f64,
    ) {
        for _ in 0..(seconds / STEP_S) as u32 {
            let ports = GroundPorts {
                geodata: &mut *geodata,
                physics: &mut NullPhysics::new(),
                task: &mut InlineTasks::new(),
                telemetry: &mut NullTelemetry::new(),
            };
            ground.update(&[place], MakeTiles::AtOnce, STEP_S, ports);
        }
    }

    #[test]
    fn ground_that_did_not_come_comes_once_the_source_is_back() {
        let coast = Coast::with_town().unwrap();
        let mut geodata = coast.geodata();
        let cut_off = geodata.cut_off_switch();
        let place = coast.place(0.0, 0.0);
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        let is_ready =
            |ground: &GroundTiles| ground.is_ready_at(place.latitude_rad, place.longitude_rad);
        let cut = |is_cut| cut_off.store(is_cut, std::sync::atomic::Ordering::Relaxed);
        cut(true);
        pass(&mut ground, &mut geodata, place, 5.0);
        assert!(!is_ready(&ground), "there is no index");
        cut(false);
        pass(&mut ground, &mut geodata, place, 5.0);
        assert!(is_ready(&ground));
        // Away long enough for the tiles to be dropped, and back while the
        // source is out of reach.
        let away = Geodetic::new(place.latitude_rad + 0.1, place.longitude_rad, 0.0);
        pass(&mut ground, &mut geodata, away, 11.0);
        assert!(!is_ready(&ground));
        cut(true);
        pass(&mut ground, &mut geodata, place, 5.0);
        assert!(!is_ready(&ground), "the tiles do not come");
        cut(false);
        pass(&mut ground, &mut geodata, place, 5.0);
        assert!(is_ready(&ground));
        assert!(ground.built_tiles().count() > 0);
    }

    #[test]
    fn a_damaged_tile_is_done_without_until_a_whole_one_comes() {
        let coast = Coast::with_town().unwrap();
        let whole = coast.geodata();
        let mut geodata = coast.geodata();
        let place = coast.place(0.0, 0.0);
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        pass(&mut ground, &mut geodata, place, 1.0);
        let id = ground
            .built
            .finest(place.latitude_rad, place.longitude_rad)
            .unwrap();
        let address = TileAddress {
            layer: "built".to_owned(),
            state: BASE_STATE.to_owned(),
            level: id.level,
            x: id.x,
            y: id.y,
        };
        geodata.insert_tile(address, b"half a file".to_vec());
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        pass(&mut ground, &mut geodata, place, 1.0);
        let has_town = |ground: &GroundTiles| ground.built_tiles().any(|tile| tile.id == id);
        assert!(!has_town(&ground));
        // Nobody has to wait for it, nor while it is asked for again.
        assert!(ground.is_ready_at(place.latitude_rad, place.longitude_rad));
        let mut geodata = whole;
        for _ in 0..200 {
            pass(&mut ground, &mut geodata, place, STEP_S * 1.5);
            assert!(ground.is_ready_at(place.latitude_rad, place.longitude_rad));
        }
        assert!(has_town(&ground));
    }

    #[test]
    fn who_is_on_a_deck_walks_on_it_and_who_is_under_it_on_the_ground() {
        let coast = Coast::with_a_deck(0.0).unwrap();
        let mut geodata = coast.geodata();
        let place = coast.place(0.0, 0.0);
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        pass(&mut ground, &mut geodata, place, 5.0);
        let on = |at: Geodetic, near_m: f64| {
            let walked_on = ground.walked_on_m(at.latitude_rad, at.longitude_rad, near_m);
            walked_on.unwrap()
        };
        let low_m = ground
            .surface_m(place.latitude_rad, place.longitude_rad, -50.0)
            .unwrap();
        let top_m = on(place, low_m + 100.0);
        assert!(top_m > low_m + 2.0, "{top_m} over {low_m}");
        assert_eq!(on(place, top_m), top_m);
        // A little under its top is still on it, and by the ground is not.
        assert_eq!(on(place, top_m - 0.5), top_m);
        assert_eq!(on(place, low_m), low_m);
        // Beside it there is nothing to walk on but the ground.
        let beside = coast.place(200.0, 0.0);
        assert!(on(beside, top_m) < top_m - 1.0);
    }

    #[test]
    fn the_town_is_as_players_have_changed_it_and_as_it_was_once_they_have_not() {
        use ow_built::{Added, MapThing, Shell, Taken, TakenKind};
        let coast = Coast::with_town().unwrap();
        let mut geodata = coast.geodata();
        let place = coast.place(0.0, 0.0);
        let mut ground = GroundTiles::new("terrain", "built", BASE_STATE);
        pass(&mut ground, &mut geodata, place, 5.0);
        let before: Vec<BuiltTile> = ground.built_tiles().cloned().collect();
        let tile = before.iter().find(|tile| !tile.buildings.is_empty());
        let tile = tile.unwrap();
        let (shell, middle) = Shell::of(&tile.buildings, &tile.places, 0).unwrap();
        let changes = Changes {
            taken: vec![Taken {
                kind: TakenKind::Building,
                at: tile.buildings[0].known_at().unwrap(),
            }],
            added: vec![Added {
                thing: MapThing::Building(Arc::new(shell)),
                at: middle,
                base_m: 30.0,
                facing_rad: 1.0,
            }],
            lets: None,
            ..Changes::default()
        };
        ground.change(changes.clone());
        assert!(!ground.has_every_change());
        pass(&mut ground, &mut geodata, place, 1.0);
        assert!(ground.has_every_change());
        assert_eq!(ground.take_renewed(), [tile.id]);
        let after = ground.built_tiles().find(|it| it.id == tile.id).unwrap();
        assert_eq!(after.buildings.len(), tile.buildings.len() + 1);
        assert!(after.buildings[0].footprint.is_empty());
        assert_eq!(after.buildings.last().unwrap().base_m, 30.0);
        // Once more the same is nothing new.
        ground.change(changes);
        pass(&mut ground, &mut geodata, place, 1.0);
        assert!(ground.take_renewed().is_empty());
        ground.change(Changes::default());
        pass(&mut ground, &mut geodata, place, 1.0);
        assert!(ground.built_tiles().eq(&before));
    }
}
