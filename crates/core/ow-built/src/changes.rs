//! What somebody changes of the map: things of it taken away, and put somewhere else.
//!
//! The tiles stay as they are. Whoever reads one has it changed afterwards
//! ([`BuiltTile::change`]), so that a world with the changes and one without read the same
//! files. What is left keeps its number, and what is added comes after everything the tile has.

use crate::court::seams_of;
use crate::dock_things::floating_deck_m;
use crate::fittings::{Fitting, FittingKind, add_fitting_models, add_fittings};
use crate::letting::{Lets, Letting};
use crate::lights::{STREET_LIGHTS_FROM_LEVEL, StreetLight, street_lights_meshes};
use crate::mesh::{BuiltMesh, buildings_mesh, trees_mesh};
use crate::rebuilding::Rebuilt;
use crate::span::{BridgePart, parts_in};
use crate::species::TreeSpecies;
use crate::style::Style;
use crate::tile::{
    Barrier, BarrierKind, Building, BuiltTile, GeoPoint, METRES_PER_DEGREE, Place, Purpose, Road,
    Roof, Tree,
};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::polygon::signed_area_m2;
use ow_math::{DVec3, Vec3};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::fmt;
use std::sync::Arc;

/// The number of the first thing along the streets that was added to a tile: past those the map
/// knows of, and before the poles.
const FIRST_ADDED: u32 = 3 << 20;
/// The same of the street lights.
const FIRST_ADDED_LIGHT: u32 = FIRST_ADDED + (1 << 19);
/// How many numbers there are for each added thing: some of a kind look unlike others by their
/// number, and one is chosen that looks as the thing did where it stood.
const LOOKS: u32 = 64;
/// How far from where it is said to be something of the map may be, in metres. Tiles keep places
/// to a centimetre, and each level in steps of its own.
const SAME_WITHIN_M: f64 = 0.15;
/// The same of a building in a coarser tile, which has fewer corners and so another middle: the
/// nearest that is not farther is taken for it.
const SAME_AFAR_WITHIN_M: f64 = 0.7;
/// How far from its first corner towards its middle a building is known by, in metres: houses in
/// a row may begin at the same corner.
const FROM_CORNER_M: f64 = 0.3;
/// How far a thing along a street may be from the tile that it is worked out from, in metres.
const BESIDE_TILE_M: f64 = 40.0;
/// How far a building or a fence of a tile may reach out of it, in metres.
const REACHES_OUT_M: f64 = 1_000.0;
/// Where a thing is thought to stand while it is drawn by itself. Any place does.
const SHOWN_AT: GeoPoint = GeoPoint {
    longitude_deg: -118.5,
    latitude_deg: 34.0,
};
/// The most corners of a building that is put down.
pub const MOST_CORNERS: usize = 400;
/// The most shops and halls in one.
pub const MOST_INSIDE: usize = 32;
/// How far one may reach from its middle, in metres.
pub const OUTLINE_REACHES_M: f64 = 500.0;
/// How many levels over the finest every building is still drawn, and how large or high one is
/// that is seen from farther, in square metres and metres.
const ALL_WITHIN_LEVELS: u8 = 1;
const SEEN_FROM_AFAR: (f64, f32) = (600.0, 25.0);

/// What sort of thing of the map somebody takes away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TakenKind {
    /// A building, known by [`Building::known_at`].
    Building,
    /// A tree, known by its foot.
    Tree,
    /// A street light, known by its foot.
    Light,
    /// A wall, a fence or a hedge, from one end to the other, known by [`Barrier::known_at`].
    Fence,
    /// Something along a street, known by where it stands.
    Fitting(FittingKind),
}

impl TakenKind {
    /// Whether one can be taken away: what is drawn and stands by itself.
    pub fn can_be_taken(self) -> bool {
        !matches!(
            self,
            Self::Fitting(
                FittingKind::TramStop
                    | FittingKind::TrainStop
                    | FittingKind::CrossingGate
                    | FittingKind::Helipad
            )
        )
    }

    /// What people call one, in a few words of plain English.
    pub fn name(self) -> &'static str {
        match self {
            Self::Building => "building",
            Self::Tree => "tree",
            Self::Light => "street light",
            Self::Fence => "fence",
            Self::Fitting(kind) => kind.name(),
        }
    }

    /// The word for it: its name with hyphens.
    pub fn word(self) -> String {
        self.name().replace(' ', "-")
    }

    /// Every kind that can be taken away.
    pub fn every() -> impl Iterator<Item = Self> {
        [Self::Building, Self::Tree, Self::Light, Self::Fence]
            .into_iter()
            .chain(FittingKind::all().map(Self::Fitting))
            .filter(|kind| kind.can_be_taken())
    }

    /// The kind of a word.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::every().find(|kind| kind.word() == word)
    }
}

/// Something of the map that is taken away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Taken {
    /// What it is.
    pub kind: TakenKind,
    /// Where it is.
    pub at: GeoPoint,
}

/// How far apart two places are over the ground, in metres.
fn apart_m(a: GeoPoint, b: GeoPoint) -> f64 {
    let north = (a.latitude_deg - b.latitude_deg) * METRES_PER_DEGREE;
    let slim = a.latitude_deg.to_radians().cos();
    let east = (a.longitude_deg - b.longitude_deg) * METRES_PER_DEGREE * slim;
    north.hypot(east)
}

impl Taken {
    /// Whether something of this kind at a place is the one that is taken.
    pub fn is(&self, kind: TakenKind, at: GeoPoint) -> bool {
        // Most are far away, which one look at the latitude tells.
        self.kind == kind
            && (self.at.latitude_deg - at.latitude_deg).abs() < 1e-5
            && apart_m(self.at, at) < SAME_WITHIN_M
    }
}

/// A shop or a hall in a building that is put down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inside {
    /// The wall its door is in, as in [`Place`].
    pub edge: u16,
    /// How far along that wall the door is, 0 to 1.
    pub along: f32,
    /// How high its floor is over the foot of the building, in metres.
    pub floor_m: f32,
    /// What kind of place it is.
    pub kind: u8,
    /// The number its name and contents are made from.
    pub seed: u32,
}

/// A building to be put down somewhere, by itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    /// The outline of its walls, in metres east and north of its middle, before it is turned.
    pub outline_m: Vec<(f64, f64)>,
    /// How high the ground is at each corner, in metres over its foot.
    pub ground_m: Vec<f32>,
    /// The height of its walls, in metres.
    pub height_m: f32,
    /// The shape of its roof.
    pub roof: Roof,
    /// How far that rises above the walls, in metres.
    pub roof_height_m: f32,
    /// The colour of the walls, as sRGB.
    pub wall_color: [u8; 3],
    /// The colour of the roof, as sRGB.
    pub roof_color: [u8; 3],
    /// What it is for.
    pub purpose: Purpose,
    /// The style it is built in.
    pub style: Style,
    /// The shops and halls in it.
    pub inside: Vec<Inside>,
}

/// The middle of an outline: the mean of its corners, which says what tile it is in.
fn middle_of(outline: &[GeoPoint]) -> Option<GeoPoint> {
    let first = *outline.first()?;
    let many = outline.len() as f64;
    // From the first corner, as degrees are large beside what they differ by.
    let sum = outline.iter().fold((0.0, 0.0), |sum, at| {
        (
            sum.0 + at.longitude_deg - first.longitude_deg,
            sum.1 + at.latitude_deg - first.latitude_deg,
        )
    });
    Some(GeoPoint::new(
        first.longitude_deg + sum.0 / many,
        first.latitude_deg + sum.1 / many,
    ))
}

impl Building {
    /// The place that says which building it is, when it is taken away: beside its first corner.
    /// `None` for one that cannot be taken, or has been.
    pub fn known_at(&self) -> Option<GeoPoint> {
        let corner = *self.footprint.first().filter(|_| self.roof != Roof::Deck)?;
        let middle = middle_of(&self.footprint)?;
        let share = (FROM_CORNER_M / apart_m(corner, middle).max(1e-6)).min(1.0);
        Some(GeoPoint::new(
            corner.longitude_deg + (middle.longitude_deg - corner.longitude_deg) * share,
            corner.latitude_deg + (middle.latitude_deg - corner.latitude_deg) * share,
        ))
    }
}

impl Barrier {
    /// The place that says which fence it is, when it is taken away: the mean of its points.
    /// `None` for one that cannot be taken, or has been: a wall that holds up the ground stays.
    pub fn known_at(&self) -> Option<GeoPoint> {
        if !self.kind.gives_way() || self.height_m <= 0.0 {
            return None;
        }
        let points: Vec<GeoPoint> = self.points.iter().map(|point| point.point).collect();
        middle_of(&points)
    }
}

/// The place some metres east and north of another.
fn beside(at: GeoPoint, (east_m, north_m): (f64, f64)) -> GeoPoint {
    let slim = at.latitude_deg.to_radians().cos().max(0.01);
    GeoPoint::new(
        at.longitude_deg + east_m / (METRES_PER_DEGREE * slim),
        at.latitude_deg + north_m / METRES_PER_DEGREE,
    )
}

/// Turned clockwise, as seen from above.
fn turned((east, north): (f64, f64), clockwise_rad: f64) -> (f64, f64) {
    let (sin, cos) = clockwise_rad.sin_cos();
    (east * cos + north * sin, north * cos - east * sin)
}

impl Shell {
    /// A building of a tile by itself, with where its middle is. `None` for one that has been
    /// taken away or cannot be: a deck holds up what stands on it.
    pub fn of(tile: &[Building], places: &[Place], index: u32) -> Option<(Self, GeoPoint)> {
        // What has been taken up stands on its own walls wherever it is put down.
        let building = &tile.get(index as usize)?.grounded();
        if building.roof == Roof::Deck || !(3..=MOST_CORNERS).contains(&building.footprint.len()) {
            return None;
        }
        let middle = middle_of(&building.footprint)?;
        let slim = middle.latitude_deg.to_radians().cos();
        let metres = |at: &GeoPoint| {
            (
                (at.longitude_deg - middle.longitude_deg) * METRES_PER_DEGREE * slim,
                (at.latitude_deg - middle.latitude_deg) * METRES_PER_DEGREE,
            )
        };
        let inside = places.iter().filter(|place| place.building == index);
        let shell = Self {
            outline_m: building.footprint.iter().map(metres).collect(),
            ground_m: building.ground_m.clone(),
            height_m: building.height_m,
            roof: building.roof,
            roof_height_m: building.roof_height_m,
            wall_color: building.wall_color,
            roof_color: building.roof_color,
            purpose: building.purpose,
            style: building.style,
            inside: (inside.take(MOST_INSIDE))
                .map(|place| Inside {
                    edge: place.edge,
                    along: place.along,
                    floor_m: place.floor_m - building.base_m,
                    kind: place.kind,
                    seed: place.seed,
                })
                .collect(),
        };
        Some((shell, middle))
    }

    /// Where its corners are with its middle at a place, turned so far clockwise.
    pub fn corners(&self, at: GeoPoint, clockwise_rad: f64) -> Vec<GeoPoint> {
        let corners = self.outline_m.iter();
        corners
            .map(|corner| beside(at, turned(*corner, clockwise_rad)))
            .collect()
    }

    /// The same building on the ground at a place, with how high its foot is there. `ground_m`
    /// gives the height of the ground, in metres above the ellipsoid. `None` until that is known
    /// all round it.
    pub fn on_ground(
        &self,
        at: GeoPoint,
        clockwise_rad: f64,
        ground_m: &dyn Fn(GeoPoint) -> Option<f64>,
    ) -> Option<(Self, f64)> {
        let corners = self.corners(at, clockwise_rad);
        let heights: Option<Vec<f64>> = corners.iter().map(|at| ground_m(*at)).collect();
        let heights = heights?;
        let foot_m = heights.iter().copied().fold(f64::INFINITY, f64::min);
        let over_foot = |height_m: f64| (height_m - foot_m) as f32;
        let floor_of = |inside: &Inside| {
            let (from, to) = (
                corners.get(usize::from(inside.edge))?,
                corners.get((usize::from(inside.edge) + 1) % corners.len())?,
            );
            let share = f64::from(inside.along);
            let door = GeoPoint::new(
                from.longitude_deg + (to.longitude_deg - from.longitude_deg) * share,
                from.latitude_deg + (to.latitude_deg - from.latitude_deg) * share,
            );
            // The ground at the door, and between there and the middle, where its room is.
            [0.0, 0.25, 0.5]
                .into_iter()
                .filter_map(|share| {
                    ground_m(GeoPoint::new(
                        door.longitude_deg + (at.longitude_deg - door.longitude_deg) * share,
                        door.latitude_deg + (at.latitude_deg - door.latitude_deg) * share,
                    ))
                })
                .max_by(f64::total_cmp)
        };
        let is_level = heights.iter().all(|m| *m - foot_m < 0.05);
        let inside = self.inside.iter().map(|inside| Inside {
            floor_m: floor_of(inside).map_or(inside.floor_m, over_foot),
            ..*inside
        });
        let shell = Self {
            ground_m: if is_level {
                Vec::new()
            } else {
                heights.iter().map(|m| over_foot(*m)).collect()
            },
            inside: inside.collect(),
            ..self.clone()
        };
        Some((shell, foot_m))
    }

    /// It as a building of a tile.
    fn building(&self, added: &Added) -> Building {
        let mut ground_m = self.ground_m.clone();
        if ground_m.len() != self.outline_m.len() {
            ground_m.clear();
        }
        let mut building = Building {
            footprint: self.corners(added.at, added.facing_rad),
            base_m: added.base_m as f32,
            height_m: self.height_m,
            roof: self.roof,
            roof_height_m: self.roof_height_m,
            wall_color: self.wall_color,
            roof_color: self.roof_color,
            purpose: self.purpose,
            style: self.style,
            ground_m,
            courts: seams_of(&self.outline_m),
            stilts: None,
        };
        if !building.has_sound_courts() {
            building.courts.clear();
        }
        building
    }

    /// Whether it is drawn in the tiles of a level.
    fn is_seen_at(&self, level: u8) -> bool {
        level + ALL_WITHIN_LEVELS >= STREET_LIGHTS_FROM_LEVEL
            || self.height_m >= SEEN_FROM_AFAR.1
            || signed_area_m2(&self.outline_m).abs() >= SEEN_FROM_AFAR.0
    }
}

/// What is put down among the things of the map.
#[derive(Debug, Clone, PartialEq)]
pub enum MapThing {
    /// A building.
    Building(Arc<Shell>),
    /// A tree.
    Tree {
        /// Its species.
        species: TreeSpecies,
        /// How high it is, in metres.
        height_m: f32,
        /// How wide its crown is from the trunk, in metres.
        crown_m: f32,
    },
    /// A street light.
    Light {
        /// How high its lamp is, in metres.
        height_m: f32,
        /// Whether cars can be charged at it.
        charges: bool,
    },
    /// Something that stands along a street.
    Fitting {
        /// What it is.
        kind: FittingKind,
        /// The number of one it looks like ([`FittingKind::look`]).
        like: u32,
    },
}

impl MapThing {
    /// What sort of thing it is.
    pub fn kind(&self) -> TakenKind {
        match self {
            Self::Building(_) => TakenKind::Building,
            Self::Tree { .. } => TakenKind::Tree,
            Self::Light { .. } => TakenKind::Light,
            Self::Fitting { kind, .. } => TakenKind::Fitting(*kind),
        }
    }

    /// What people call it, in a few words of plain English.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Tree { species, .. } => species.name(),
            _ => self.kind().name(),
        }
    }

    /// What it looks like by itself, in summer: positions in metres to the right of its foot, up
    /// and back from the way it faces, about a centre that says nothing.
    pub fn mesh(&self) -> BuiltMesh {
        let foot = Geodetic::from_degrees(SHOWN_AT.latitude_deg, SHOWN_AT.longitude_deg, 0.0);
        let id = TileId::containing(
            STREET_LIGHTS_FROM_LEVEL,
            foot.latitude_rad,
            foot.longitude_rad,
        );
        let mut tile = BuiltTile::empty(id);
        tile.change(&Changes {
            added: vec![Added {
                thing: self.clone(),
                at: SHOWN_AT,
                base_m: 0.0,
                facing_rad: 0.0,
            }],
            ..Changes::default()
        });
        let mut mesh = match self {
            Self::Building(_) => buildings_mesh(&tile),
            Self::Tree { .. } => trees_mesh(&tile),
            Self::Light { .. } => {
                let lights: Vec<StreetLight> = tile.changed.lights().collect();
                let meshes = street_lights_meshes(&tile, &lights, &|_| true, &|_| true);
                let mut mesh = meshes.posts;
                mesh.append(meshes.lamps);
                mesh
            }
            Self::Fitting { kind, .. } => {
                let mut things = Vec::new();
                tile.change_things(&mut things);
                let mut mesh = BuiltMesh::new(&tile);
                if kind.model().is_some() {
                    add_fitting_models(&mut mesh, &things, &|_| true);
                } else {
                    add_fittings(&mut mesh, &things, &|_| true);
                }
                mesh
            }
        };
        let frame = LocalFrame::at(foot);
        let center = mesh.center;
        for at in &mut mesh.positions {
            let world = center + Vec3::from_array(*at).as_dvec3();
            *at = frame.to_local(world).as_vec3().to_array();
        }
        for normal in &mut mesh.normals {
            let world = Vec3::from_array(*normal).as_dvec3();
            *normal = frame.direction_to_local(world).as_vec3().to_array();
        }
        mesh.center = DVec3::ZERO;
        mesh
    }
}

/// Something that is put down in a tile.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    /// What it is.
    pub thing: MapThing,
    /// Where its foot is, or the middle of a building.
    pub at: GeoPoint,
    /// How high its foot is, in metres above the ellipsoid.
    pub base_m: f64,
    /// The compass direction it faces, in radians: for a building how far it is turned.
    pub facing_rad: f64,
}

/// What is changed of the map.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Changes {
    /// What is taken away.
    pub taken: Vec<Taken>,
    /// What is put down.
    pub added: Vec<Added>,
    /// Who has the shops of the map and which houses are rebuilt, if that goes on; otherwise
    /// they are as the map has them.
    pub lets: Option<Arc<Lets>>,
    /// The parts of bridges that are down.
    pub down: Vec<BridgePart>,
}

/// What a tile has to be known by, for whoever keeps no more of it.
#[derive(Debug, Clone, Copy)]
pub struct Listed<'a> {
    /// Its address.
    pub id: TileId,
    /// Its buildings.
    pub buildings: &'a [Building],
    /// Its trees.
    pub trees: &'a [Tree],
    /// Its walls, fences and hedges.
    pub barriers: &'a [Barrier],
    /// Its shops and halls.
    pub places: &'a [Place],
}

impl Listed<'_> {
    /// Which of the buildings it is that is taken away.
    fn building_taken(&self, taken: &Taken) -> Option<usize> {
        let within_m = if self.id.level >= STREET_LIGHTS_FROM_LEVEL {
            SAME_WITHIN_M
        } else {
            SAME_AFAR_WITHIN_M
        };
        (self.buildings.iter().enumerate())
            .filter(|(_, it)| {
                // Most are far away, which one look at a corner tells.
                let corner = it.footprint.first();
                corner.is_some_and(|at| (at.latitude_deg - taken.at.latitude_deg).abs() < 2e-5)
            })
            .filter_map(|(index, it)| Some((index, apart_m(it.known_at()?, taken.at))))
            .filter(|(_, away_m)| *away_m < within_m)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }
}

impl BuiltTile {
    /// What it has to be known by.
    pub fn listed(&self) -> Listed<'_> {
        Listed {
            id: self.id,
            buildings: &self.buildings,
            trees: &self.trees,
            barriers: &self.barriers,
            places: &self.places,
        }
    }
}

/// What has been changed of one tile, for what is only worked out from it later.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Changed {
    /// The changes that are about this tile.
    pub by: Changes,
    /// How many buildings and trees it had before, after which the added ones come.
    pub had: (u32, u32),
    /// What has become of its houses over the years.
    pub rebuilt: Rebuilt,
    /// How many roads it had before parts of bridges were taken out, and those of them that had
    /// one taken out, by their number, as they were.
    pub(crate) cut: (usize, Vec<(usize, Road)>),
    /// The parts of bridges that are down in it or reach into it.
    pub(crate) down: Vec<BridgePart>,
    /// Its trees as the map has them, where some of them are young ([`BuiltTile::grow`]).
    pub mapped_trees: Option<Vec<Tree>>,
}

/// Something that is no list of changes, or one of another make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadChanges;

impl fmt::Display for BadChanges {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the changes of the map do not read")
    }
}

impl std::error::Error for BadChanges {}

impl From<WireError> for BadChanges {
    fn from(_: WireError) -> Self {
        Self
    }
}

impl Changes {
    /// All of these together, in their order.
    pub fn of_all<'a>(several: impl Iterator<Item = &'a Self>) -> Self {
        let mut all = Self::default();
        for changes in several {
            all.taken.extend(&changes.taken);
            all.added.extend(changes.added.iter().cloned());
            all.lets = changes.lets.clone().or(all.lets);
            all.down.extend(changes.down.iter().cloned());
        }
        all
    }

    /// Whether nothing is changed.
    pub fn is_empty(&self) -> bool {
        self.taken.is_empty()
            && self.added.is_empty()
            && self.lets.is_none()
            && self.down.is_empty()
    }

    /// Those that are about a tile as it was read.
    fn about(&self, tile: &Listed<'_>) -> Self {
        if self.is_empty() {
            return Self::default();
        }
        let near: Vec<&Taken> = (self.taken.iter())
            .filter(|taken| is_within(tile.id, taken.at, REACHES_OUT_M))
            .collect();
        // Where all of a kind are is only worked out if one of the kind may be here.
        let has_kind = |kind: TakenKind| near.iter().any(|taken| taken.kind == kind);
        let fences: Vec<GeoPoint> = (tile.barriers.iter())
            .filter(|_| has_kind(TakenKind::Fence))
            .filter_map(Barrier::known_at)
            .collect();
        let has = |taken: &&&Taken| match taken.kind {
            TakenKind::Building => tile.building_taken(taken).is_some(),
            TakenKind::Fence => fences.iter().any(|at| taken.is(taken.kind, *at)),
            TakenKind::Tree => {
                (tile.trees.iter()).any(|tree| !tree.is_gone() && taken.is(taken.kind, tree.point))
            }
            TakenKind::Light | TakenKind::Fitting(_) => {
                tile.id.level >= STREET_LIGHTS_FROM_LEVEL
                    && is_within(tile.id, taken.at, BESIDE_TILE_M)
            }
        };
        Self {
            taken: near.iter().filter(has).copied().copied().collect(),
            added: self.added_to(tile.id).cloned().collect(),
            // Each place knows itself what has become of it.
            lets: None,
            down: parts_in(&self.down, tile.id).cloned().collect(),
        }
    }

    /// What is put down in the tile with an address.
    pub fn added_to(&self, id: TileId) -> impl Iterator<Item = &Added> {
        self.added.iter().filter(move |added| {
            let at = added.at;
            let (latitude, longitude) =
                (at.latitude_deg.to_radians(), at.longitude_deg.to_radians());
            let is_seen = match &added.thing {
                MapThing::Building(shell) => shell.is_seen_at(id.level),
                _ => id.level >= STREET_LIGHTS_FROM_LEVEL,
            };
            is_seen && TileId::containing(id.level, latitude, longitude) == id
        })
    }

    /// Writes them down, for whoever reads tiles elsewhere.
    pub fn write(&self, w: &mut ByteWriter) {
        w.bool(self.lets.is_some());
        if let Some(lets) = &self.lets {
            lets.write(w);
        }
        w.varint(self.down.len() as u64);
        for part in &self.down {
            part.write(w);
        }
        let point = |w: &mut ByteWriter, at: GeoPoint| {
            w.f64(at.longitude_deg);
            w.f64(at.latitude_deg);
        };
        let kind = |w: &mut ByteWriter, kind: TakenKind| w.string(&kind.word());
        w.varint(self.taken.len() as u64);
        for taken in &self.taken {
            kind(w, taken.kind);
            point(w, taken.at);
        }
        w.varint(self.added.len() as u64);
        for added in &self.added {
            kind(w, added.thing.kind());
            point(w, added.at);
            w.f64(added.base_m);
            w.f64(added.facing_rad);
            match &added.thing {
                MapThing::Tree {
                    species,
                    height_m,
                    crown_m,
                } => {
                    w.string(species.name());
                    w.f32(*height_m);
                    w.f32(*crown_m);
                }
                MapThing::Light { height_m, charges } => {
                    w.f32(*height_m);
                    w.bool(*charges);
                }
                MapThing::Fitting { like, .. } => w.u32(*like),
                MapThing::Building(shell) => {
                    w.varint(shell.outline_m.len() as u64);
                    for (east, north) in &shell.outline_m {
                        w.f64(*east);
                        w.f64(*north);
                    }
                    w.varint(shell.ground_m.len() as u64);
                    for height_m in &shell.ground_m {
                        w.f32(*height_m);
                    }
                    w.f32(shell.height_m);
                    w.string(shell.roof.word());
                    w.f32(shell.roof_height_m);
                    for channel in shell.wall_color.into_iter().chain(shell.roof_color) {
                        w.u8(channel);
                    }
                    w.string(shell.purpose.word());
                    w.string(shell.style.name());
                    w.varint(shell.inside.len() as u64);
                    for inside in &shell.inside {
                        w.u16(inside.edge);
                        w.f32(inside.along);
                        w.f32(inside.floor_m);
                        w.u8(inside.kind);
                        w.u32(inside.seed);
                    }
                }
            }
        }
    }

    /// Reads what [`Changes::write`] wrote.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, BadChanges> {
        let kind = |r: &mut ByteReader<'_>| TakenKind::from_word(r.string()?).ok_or(BadChanges);
        let point = |r: &mut ByteReader<'_>| -> Result<GeoPoint, BadChanges> {
            Ok(GeoPoint::new(r.f64()?, r.f64()?))
        };
        let mut changes = Self::default();
        if r.bool()? {
            changes.lets = Some(Arc::new(Lets::read(r)?));
        }
        for _ in 0..r.count(50)? {
            changes.down.push(BridgePart::read(r)?);
        }
        for _ in 0..r.count(17)? {
            changes.taken.push(Taken {
                kind: kind(r)?,
                at: point(r)?,
            });
        }
        for _ in 0..r.count(37)? {
            let kind = kind(r)?;
            let (at, base_m, facing_rad) = (point(r)?, r.f64()?, r.f64()?);
            let thing = match kind {
                TakenKind::Tree => {
                    let name = r.string()?;
                    let species = TreeSpecies::ALL.into_iter().find(|it| it.name() == name);
                    MapThing::Tree {
                        species: species.ok_or(BadChanges)?,
                        height_m: r.f32()?,
                        crown_m: r.f32()?,
                    }
                }
                TakenKind::Light => MapThing::Light {
                    height_m: r.f32()?,
                    charges: r.bool()?,
                },
                TakenKind::Fitting(kind) => MapThing::Fitting {
                    kind,
                    like: r.u32()?,
                },
                TakenKind::Building => MapThing::Building(Arc::new(read_shell(r)?)),
                TakenKind::Fence => return Err(BadChanges),
            };
            changes.added.push(Added {
                thing,
                at,
                base_m,
                facing_rad,
            });
        }
        Ok(changes)
    }
}

fn read_shell(r: &mut ByteReader<'_>) -> Result<Shell, BadChanges> {
    let mut outline_m = Vec::new();
    for _ in 0..r.count(16)? {
        outline_m.push((r.f64()?, r.f64()?));
    }
    let mut ground_m = Vec::new();
    for _ in 0..r.count(4)? {
        ground_m.push(r.f32()?);
    }
    let height_m = r.f32()?;
    let roof = Roof::from_word(r.string()?).ok_or(BadChanges)?;
    let roof_height_m = r.f32()?;
    let wall_color = [r.u8()?, r.u8()?, r.u8()?];
    let roof_color = [r.u8()?, r.u8()?, r.u8()?];
    let purpose = Purpose::from_word(r.string()?).ok_or(BadChanges)?;
    let style = Style::named(r.string()?).ok_or(BadChanges)?;
    let mut inside = Vec::new();
    for _ in 0..r.count(15)? {
        inside.push(Inside {
            edge: r.u16()?,
            along: r.f32()?,
            floor_m: r.f32()?,
            kind: r.u8()?,
            seed: r.u32()?,
        });
    }
    Ok(Shell {
        outline_m,
        ground_m,
        height_m,
        roof,
        roof_height_m,
        wall_color,
        roof_color,
        purpose,
        style,
        inside,
    })
}

/// Whether a place is in a tile or so many metres from it.
fn is_within(id: TileId, at: GeoPoint, metres: f64) -> bool {
    let bounds = id.bounds();
    let slim = bounds.center().latitude_rad.cos().max(0.01);
    let margin_rad = (metres / (METRES_PER_DEGREE * slim)).to_radians();
    (bounds.expanded(margin_rad))
        .contains(at.latitude_deg.to_radians(), at.longitude_deg.to_radians())
}

impl Changed {
    /// Whether something that is worked out from the tile has been taken away.
    pub(crate) fn has_taken(&self, kind: TakenKind, at: GeoPoint) -> bool {
        self.by.taken.iter().any(|taken| taken.is(kind, at))
    }

    /// Whether something of a kind that stands this near a place, in metres, has been taken away.
    pub fn has_taken_near(&self, kind: TakenKind, at: GeoPoint, within_m: f64) -> bool {
        let mut taken = self.by.taken.iter();
        taken.any(|taken| taken.kind == kind && apart_m(taken.at, at) < within_m)
    }

    /// Whether reading the tile again, which has `listed` after what was changed of it, with these
    /// changes would give something else than it is.
    pub fn would_change(&self, listed: &Listed<'_>, changes: &Changes) -> bool {
        let is_known = |taken: &&Taken| self.by.taken.contains(taken);
        if changes.taken.iter().filter(is_known).count() != self.by.taken.len()
            || !self.by.added.iter().eq(changes.added_to(listed.id))
            || !self.by.down.iter().eq(parts_in(&changes.down, listed.id))
        {
            return true;
        }
        let new = changes.taken.iter().filter(|taken| !is_known(taken));
        let new = Changes {
            taken: new.copied().collect(),
            ..Changes::default()
        };
        // What was put down is not the map's, and is not taken away like that.
        let (buildings, trees) = (self.had.0 as usize, self.had.1 as usize);
        let lets = changes.lets.as_deref();
        let mut of_map = (listed.places.iter()).filter(|it| (it.building as usize) < buildings);
        if of_map.any(|place| place.is_let_otherwise(lets)) || self.rebuilt.is_otherwise(lets) {
            return true;
        }
        let of_map = Listed {
            buildings: listed
                .buildings
                .get(..buildings)
                .unwrap_or(listed.buildings),
            trees: listed.trees.get(..trees).unwrap_or(listed.trees),
            ..*listed
        };
        !new.about(&of_map).is_empty()
    }

    /// The street lights that have been put down here.
    pub(crate) fn lights(&self) -> impl Iterator<Item = StreetLight> {
        let lights = self.by.added.iter().filter_map(|added| match added.thing {
            MapThing::Light { height_m, charges } => Some((added, height_m, charges)),
            _ => None,
        });
        lights
            .zip(FIRST_ADDED_LIGHT..)
            .map(|((added, height_m, charges), number)| StreetLight {
                number,
                point: added.at,
                base_m: added.base_m as f32,
                height_m,
                heading_rad: added.facing_rad,
                climb: 0.0,
                rises: 0.0,
                crown_m: 0.0,
                charges,
            })
    }

    /// The things along streets that have been put down, each where it was put.
    pub(crate) fn added_things(&self) -> Vec<Fitting> {
        let added = self.by.added.iter().filter_map(|added| match added.thing {
            MapThing::Fitting { kind, like } => Some((added, kind, like)),
            _ => None,
        });
        let things = added.zip(0..).map(|((added, kind, like), slot)| {
            let from = FIRST_ADDED + slot * LOOKS;
            let look = kind.look(like);
            Fitting {
                number: (from..from + LOOKS)
                    .find(|number| kind.look(*number) == look)
                    .unwrap_or(from),
                kind,
                point: added.at,
                base_m: added.base_m as f32,
                heading_rad: added.facing_rad,
            }
        });
        things.collect()
    }

    /// Whether a thing with a number in the tile was put down and is none of the map's: a
    /// building and a tree by their place in the tile's list, the rest by the number they have
    /// along the streets.
    pub fn is_added_thing(number: u32) -> bool {
        (FIRST_ADDED..1 << 22).contains(&number)
    }
}

impl Tree {
    /// Whether it has been taken away. It keeps its place in the list and where it stood.
    pub fn is_gone(&self) -> bool {
        self.height_m <= 0.0
    }
}

impl BuiltTile {
    /// Takes away what is gone of the things along the streets of the tile, and adds those that
    /// have been put down, but for what floats: see [`dock_things`](crate::dock_things()).
    pub fn change_things(&self, things: &mut Vec<Fitting>) {
        let changed = &self.changed;
        if changed.by.is_empty() {
            return;
        }
        things.retain(|thing| !changed.has_taken(TakenKind::Fitting(thing.kind), thing.point));
        let added = changed.added_things().into_iter();
        things.extend(added.filter(|thing| floating_deck_m(self, thing.point).is_none()));
    }

    /// Changes the tile as `changes` have it, those that are about it. A building that is gone
    /// has no corners left, a tree and a fence no height, and nothing is made of them. To be
    /// done once, after all else that is changed when a tile is read.
    pub fn change(&mut self, changes: &Changes) {
        self.changed.rebuilt = self.rebuild_houses(changes.lets.as_deref());
        let by = changes.about(&self.listed());
        self.changed.had = (self.buildings.len() as u32, self.trees.len() as u32);
        if let Some(lets) = &changes.lets {
            for place in &mut self.places {
                place.let_by(lets);
            }
        }
        if by.is_empty() {
            return;
        }
        self.cut_bridges(&by.down);
        for taken in &by.taken {
            match taken.kind {
                TakenKind::Building => {
                    let index = self.listed().building_taken(taken);
                    let found =
                        index.and_then(|index| Some((index, self.buildings.get_mut(index)?)));
                    if let Some((index, building)) = found {
                        building.footprint.clear();
                        building.ground_m.clear();
                        self.places.retain(|place| place.building as usize != index);
                    }
                }
                TakenKind::Tree => {
                    let mut trees = self.trees.iter_mut();
                    if let Some(tree) = trees.find(|it| taken.is(taken.kind, it.point)) {
                        (tree.height_m, tree.crown_radius_m) = (0.0, 0.0);
                    }
                }
                TakenKind::Fence => {
                    let is_it = |it: &&mut Barrier| {
                        it.known_at().is_some_and(|at| taken.is(taken.kind, at))
                    };
                    if let Some(fence) = self.barriers.iter_mut().find(is_it) {
                        fence.height_m = 0.0;
                    }
                }
                TakenKind::Light | TakenKind::Fitting(_) => {}
            }
        }
        for added in &by.added {
            match &added.thing {
                MapThing::Building(shell) => {
                    let number = self.buildings.len() as u32;
                    self.buildings.push(shell.building(added));
                    // Doors are only cut in the finest tiles.
                    let finest = self.id.level >= STREET_LIGHTS_FROM_LEVEL;
                    let inside = shell.inside.iter().filter(|_| finest);
                    self.places.extend(inside.map(|inside| Place {
                        building: number,
                        edge: inside.edge,
                        along: inside.along,
                        floor_m: added.base_m as f32 + inside.floor_m,
                        kind: inside.kind,
                        seed: inside.seed,
                        letting: Letting::default(),
                    }));
                }
                MapThing::Tree {
                    species,
                    height_m,
                    crown_m,
                } => self.trees.push(Tree {
                    point: added.at,
                    base_m: added.base_m as f32,
                    height_m: *height_m,
                    crown_radius_m: *crown_m,
                    species: *species,
                }),
                MapThing::Light { .. } | MapThing::Fitting { .. } => {}
            }
        }
        self.changed.by = by;
    }

    /// Whether reading the tile again with these changes would give something else than it is.
    pub fn would_change(&self, changes: &Changes) -> bool {
        self.changed.would_change(&self.listed(), changes)
    }
}

impl BarrierKind {
    /// What people call one, in a few words of plain English.
    pub fn name(self) -> &'static str {
        match self {
            Self::Wall | Self::RetainingWall => "wall",
            Self::Fence => "fence",
            Self::Hedge => "hedge",
            Self::GuardRail => "guard rail",
        }
    }
}

#[cfg(test)]
mod tests;
