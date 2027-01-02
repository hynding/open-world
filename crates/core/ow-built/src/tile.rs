//! The built tile and its file format.

use crate::changes::Changed;
use crate::court::Court;
use crate::fittings::FittingKind;
use crate::hillside::Stilts;
use crate::letting::Letting;
use crate::outdoors::{FIRST_CODE, OutdoorKind};
use crate::species::TreeSpecies;
use crate::style::Style;
use ow_geo::TileId;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::fmt;

/// The version of the built tile file format this crate reads and writes.
pub const BUILT_TILE_FORMAT_VERSION: u32 = 28;
/// The bit of a building's style, as written, that says that its courts follow.
const WITH_COURTS: u8 = 128;
/// The bit that says that what it stands on does, after them.
const ON_STILTS: u8 = 64;
/// The oldest version of the format this crate still reads. Version 1 has
/// no places, versions before 3 do not say which roads are one-way or on
/// bridges, and versions before 4 have nothing the map knows to stand along
/// the streets, versions before 5 have no barriers, poles or wires, and
/// versions before 6 have no decks, versions before 7 no car parks, and
/// versions before 8 do not say which streets cross, and versions before 9
/// not what buildings are for, and versions before 10 not how high the
/// ground is at them, and versions before 11 no sports grounds, playgrounds or golf courses,
/// versions before 12 no docks or boats, versions before 13 no running
/// tracks or cemeteries, versions before 14 no flagpoles, and versions before 15 no bollards,
/// vending machines, information boards or picnic tables, and do not say how footpaths lean, and versions
/// before 16 do not say in which style buildings are, and versions before 17 only the general
/// shape of trees, and versions before 18 no public building that can be walked into, and versions before 19
/// do not say which railways trains run on, nor where they stop and cross streets, and versions before 20
/// not how streets fall from their middle to their gutters, nor which go round a roundabout, and versions
/// before 21 nothing that stands in yards, in parks and on building sites, and versions before 23
/// nothing of what stands on beaches and quays, nor more than a few statues and no carts, and versions before 24
/// no more kinds of things than one byte can number, and versions before 26 no fruit trees but
/// those of oranges, and versions before 46 no courts of buildings nor steps.
const OLDEST_READABLE_VERSION: u32 = 1;
/// The steps in which the height of the ground at a corner is kept, in metres.
const GROUND_STEP_M: f32 = 0.1;

const MAGIC: [u8; 4] = *b"OWBT";
/// How high what stands on a paved area or is moored there may reach over it, in metres.
const AREA_REACHES_M: f32 = 25.0;
/// Positions are stored in steps of this many degrees: about a centimetre.
const DEGREES_PER_STEP: f64 = 1e-7;
/// Heights are stored in steps of this many metres.
const METRES_PER_STEP: f64 = 0.01;
/// The most corners a footprint or points a road may have.
const MAX_POINTS: usize = 4_096;
/// The longest label, in bytes.
const MAX_LABEL_BYTES: usize = 200;

/// How long a degree of latitude is, in metres, near enough for telling
/// what a building covers.
pub(crate) const METRES_PER_DEGREE: f64 = 111_320.0;

/// A place on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    /// Degrees east of Greenwich.
    pub longitude_deg: f64,
    /// Degrees north of the equator.
    pub latitude_deg: f64,
}

impl GeoPoint {
    /// A point from degrees east and degrees north.
    pub const fn new(longitude_deg: f64, latitude_deg: f64) -> Self {
        Self {
            longitude_deg,
            latitude_deg,
        }
    }
}

/// The shape of a roof.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Roof {
    /// Level with the top of the walls.
    #[default]
    Flat,
    /// Two slopes meeting at a ridge along the building's length. Drawn for
    /// four-cornered footprints; others fall back to flat.
    Gabled,
    /// Four slopes with a shorter ridge. Drawn for four-cornered footprints.
    Hipped,
    /// Slopes meeting at a point over the middle.
    Pyramid,
    /// Level, and open underneath: the deck of a pier. The walls are only
    /// the deck's edge, and it stands on piles.
    Deck,
}

/// What a building is for, where the map says so and it is to be seen from outside.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Purpose {
    /// Nothing that is to be seen, or not known.
    #[default]
    Other,
    /// Making, mending or storing things.
    Workshop,
    /// Worship in a church. The map also has temples and halls, which it is not said of.
    Church,
    /// Growing plants under glass.
    Glasshouse,
    /// Teaching.
    School,
    /// Work at desks.
    Office,
    /// Homes over one another.
    Flats,
    /// A home for one household.
    House,
}

impl Purpose {
    /// Whether its walls have something of their own in place of the usual windows.
    pub(crate) fn has_own_walls(self) -> bool {
        matches!(self, Self::Workshop | Self::Church | Self::Glasshouse)
    }
}

/// One building.
#[derive(Debug, Clone, PartialEq)]
pub struct Building {
    /// The outline of the walls on the ground, without repeating the first
    /// corner at the end. Either direction is accepted.
    pub footprint: Vec<GeoPoint>,
    /// The height of the ground at the lowest corner, in metres above the
    /// ellipsoid. The walls start here.
    pub base_m: f32,
    /// The height of the walls above the base, in metres.
    pub height_m: f32,
    /// The shape of the roof.
    pub roof: Roof,
    /// How far the roof rises above the walls, in metres. Ignored when flat.
    /// For a deck, how far its piles go down from its underside instead.
    pub roof_height_m: f32,
    /// The colour of the walls, as sRGB red, green and blue.
    pub wall_color: [u8; 3],
    /// The colour of the roof, as sRGB red, green and blue.
    pub roof_color: [u8; 3],
    /// What it is for.
    pub purpose: Purpose,
    /// The way of building it looks like.
    pub style: Style,
    /// How high the ground is at each corner of the outline, in metres above the base. Empty
    /// where it is under all windows, or not known.
    pub ground_m: Vec<f32>,
    /// The courts it stands round, whose outline is then counter-clockwise. Courts that do not
    /// fit its walls are left out of a file.
    pub courts: Vec<Court>,
    /// What it stands on over the open hillside, if its walls do not reach the ground. Its base
    /// is then where its walls begin.
    pub stilts: Option<Stilts>,
}

impl Building {
    /// It as it would be with walls down to the ground, if it stands on stilts.
    pub(crate) fn grounded(&self) -> Self {
        let Some(stilts) = &self.stilts else {
            return self.clone();
        };
        let under_m = stilts.under_m.iter().copied().fold(0.0, f32::max);
        let ground_m = self.ground_m.iter().zip(&stilts.under_m);
        Self {
            base_m: self.base_m - under_m,
            height_m: self.height_m + under_m,
            ground_m: ground_m
                .map(|(over, under)| over + under_m - under)
                .collect(),
            stilts: None,
            ..self.clone()
        }
    }

    /// How high the ground is where it is highest, in metres above the base.
    pub(crate) fn highest_ground_m(&self) -> f64 {
        f64::from(self.ground_m.iter().copied().fold(0.0, f32::max))
    }

    /// A number of its own, by where its first corner is, which it has wherever its tile is
    /// read.
    pub fn number(&self) -> u64 {
        let whole = |degrees: f64| (degrees * 1e7).round() as i64 as u64;
        self.footprint.first().map_or(0, |at| {
            whole(at.latitude_deg).rotate_left(32) ^ whole(at.longitude_deg)
        })
    }
}

/// What kind of way a road is. The kind sets its colour; the width is
/// stored with each road.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RoadKind {
    /// A divided, limited-access road.
    Motorway,
    /// A main road through a town.
    Major,
    /// A road that collects traffic from side streets.
    Minor,
    /// A street with houses on it.
    #[default]
    Residential,
    /// An alley, driveway or car park aisle.
    Service,
    /// A way for people on foot or on bicycles.
    Path,
    /// A railway track.
    Rail,
    /// A runway or taxiway.
    Runway,
}

/// One point along a road's centre line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadPoint {
    /// Where the centre line is.
    pub point: GeoPoint,
    /// The height of the road surface here, in metres above the ellipsoid.
    pub height_m: f32,
}

/// Which trains run along a railway. Trams are apart from them: their tracks are one way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Trains {
    /// None by themselves: a siding, a yard, or a track of the trams.
    #[default]
    None,
    /// Trains with goods.
    Freight,
    /// Trains with people, and those with goods.
    Passengers,
}

/// One stretch of road.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Road {
    /// The centre line, in order.
    pub points: Vec<RoadPoint>,
    /// The width of the surface, in metres.
    pub width_m: f32,
    /// The kind of way.
    pub kind: RoadKind,
    /// Whether its cars all go the way the centre line runs.
    pub one_way: bool,
    /// The parts of it that are on bridges, each by the places of its first
    /// and its last point in the centre line, in order.
    pub bridges: Vec<(u16, u16)>,
    /// How much the surface rises to its left at each point of the centre line, as metres up
    /// for each metre across. Empty for one that is level from side to side, as all are but
    /// those on a slope.
    pub leans: Vec<f32>,
    /// Which trains run along it, on a railway.
    pub trains: Trains,
    /// How much the surface falls from its middle to each edge at each point of the centre
    /// line, for the rain to run off, as metres down for each metre across. Empty for a road
    /// that is flat, as all are but streets.
    pub crowns: Vec<f32>,
    /// The roundabout it is part of, if it is. Its cars go round the middle against the clock,
    /// so that it is on their left, and the centre line runs as they do.
    pub round: Option<Round>,
    /// How far along it the columns of its bridges are, in metres, once a part of one has come
    /// down ([`BridgePart`](crate::BridgePart)): they stay where they were. It is never in a
    /// file.
    pub columns: Option<Vec<f32>>,
    /// Whether it is a flight of steps, which people on foot alone use. Its surface is the
    /// plane through the edges of its treads.
    pub steps: bool,
}

/// A roundabout: the ring that cars go round on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Round {
    /// Its middle.
    pub center: GeoPoint,
    /// How far from there the centre line of the ring is, in metres.
    pub radius_m: f32,
}

/// The steps in which a lean is kept, and the most there is either way, as metres up for each
/// metre across.
const LEAN_STEP: f32 = 0.01;
/// The bit that says of a road that how it leans at each of its points follows.
const LEANS: u8 = 2;
/// The bits that say of a railway that trains run along it, and that some of them take people.
const TRAINS: u8 = 4;
const PASSENGERS: u8 = 8;
/// The bits that say of a road that how it falls to its edges at each of its points follows, and
/// that the roundabout it is part of does.
const CROWNS: u8 = 16;
const ROUND: u8 = 32;
/// The bit that says of a way that it goes up in steps.
const STEPS: u8 = 64;
/// The steps in which a crown is kept, and the most there is, as metres down for each metre
/// across.
const CROWN_STEP: f32 = 0.001;
const CROWNS_MOST: f32 = 0.1;
/// The steepest a road leans, as metres up for each metre across.
pub const LEANS_MOST: f32 = 1.0;

/// The narrowest a lane of a main road is, in metres.
const LANE_LEAST_M: f64 = 3.0;
/// The narrowest a lane of a motorway is, in metres.
const MOTORWAY_LANE_LEAST_M: f64 = 3.4;

impl Road {
    /// How high the surface is at a place on or beside one of its stretches, in metres above
    /// the ellipsoid: `share` of the way from point `stretch` to the next, and so many metres
    /// to the left of the line. 0 for a road without that point. It is the height of the plane
    /// through its edges: [`Self::crown_m`] says how much higher the road itself is.
    pub fn surface_m(&self, stretch: usize, share: f64, left_m: f64) -> f64 {
        let mix = |of: &dyn Fn(usize) -> Option<f32>| {
            let from = of(stretch).map_or(0.0, f64::from);
            from + (of(stretch + 1).map_or(from, f64::from) - from) * share
        };
        mix(&|at| self.points.get(at).map(|point| point.height_m))
            + mix(&|at| self.leans.get(at).copied()) * left_m
    }

    /// How much higher the road is there than the plane through its two edges, in metres, for
    /// the rain to run off to both sides.
    pub fn crown_m(&self, stretch: usize, share: f64, left_m: f64) -> f64 {
        let of = |at: usize| self.crowns.get(at).copied().map(f64::from);
        let from = of(stretch).unwrap_or(0.0);
        let falls = from + (of(stretch + 1).unwrap_or(from) - from) * share;
        falls * (f64::from(self.width_m) * 0.5 - left_m.abs()).max(0.0)
    }

    /// How far the road reaches from its centre line to each side, with what is paved beside
    /// it to park and to walk on, in metres.
    pub fn reaches_m(&self) -> f64 {
        let beside_m =
            crate::paint::pavement(self.kind).map_or(0.0, |(wide_m, begins_m)| wide_m + begins_m);
        f64::from(self.width_m) * 0.5 + beside_m
    }

    /// How many lanes the road has for each way its cars go. The map does
    /// not say: a main road has as many as fit, others have one.
    pub fn lanes_each_way(&self) -> usize {
        let share = if self.goes_one_way() { 1.0 } else { 0.5 };
        let one_way_m = f64::from(self.width_m) * share;
        match self.kind {
            RoadKind::Major => ((one_way_m / LANE_LEAST_M) as usize).max(1),
            RoadKind::Motorway => ((one_way_m / MOTORWAY_LANE_LEAST_M) as usize).max(1),
            _ => 1,
        }
    }

    /// Whether its cars all go one way: a motorway's always do.
    pub fn goes_one_way(&self) -> bool {
        self.one_way || self.kind == RoadKind::Motorway
    }

    /// Whether the stretch from one point of the centre line to the next is
    /// on a bridge, by the place of the first of the two.
    pub fn is_bridge(&self, from: usize) -> bool {
        self.bridges
            .iter()
            .any(|(first, last)| (usize::from(*first)..usize::from(*last)).contains(&from))
    }
}

/// The general shape of a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum TreeKind {
    /// A rounded crown.
    #[default]
    Broadleaf,
    /// A cone.
    Conifer,
    /// A tall bare trunk with a small crown on top.
    Palm,
}

/// One tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    /// Where the trunk stands.
    pub point: GeoPoint,
    /// The height of the ground there, in metres above the ellipsoid.
    pub base_m: f32,
    /// The height of the tree, in metres.
    pub height_m: f32,
    /// The radius of the crown, in metres.
    pub crown_radius_m: f32,
    /// What it is.
    pub species: TreeSpecies,
}

impl Tree {
    /// Its general shape.
    pub fn kind(&self) -> TreeKind {
        self.species.kind()
    }

    /// Whether it is old enough to bear fruit, by its height.
    pub fn is_of_age(&self) -> bool {
        f64::from(self.height_m) >= self.species.bears_from_m()
    }
}

/// What a label names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LabelKind {
    /// A city or town.
    City,
    /// A neighbourhood or district.
    #[default]
    Neighbourhood,
    /// A named building, pier, park or other single place.
    Landmark,
    /// A street.
    Road,
    /// A sea, bay, lake or river.
    Water,
    /// A summit.
    Peak,
}

/// One place name.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    /// Where the name belongs.
    pub point: GeoPoint,
    /// The height of the place, in metres above the ellipsoid.
    pub height_m: f32,
    /// The name.
    pub text: String,
    /// What the label names.
    pub kind: LabelKind,
    /// How important the place is: 0 is shown first and from furthest away.
    pub rank: u8,
}

/// Where two streets with different names cross.
#[derive(Debug, Clone, PartialEq)]
pub struct Crossroads {
    /// The middle of the crossing.
    pub point: GeoPoint,
    /// The height of the road there, in metres above the ellipsoid.
    pub height_m: f32,
    /// The name of each street and the way it runs there, in radians clockwise
    /// from north. The file keeps it to within a degree, without saying which
    /// of its two ways is meant.
    pub names: [(String, f64); 2],
}

/// How many steps the ways of streets are kept in, for half a turn.
const WAY_STEPS: f64 = 180.0;

/// A place that people go into: a shop, a cafe, a station. It is in one of
/// the tile's buildings and has a door in one of that building's walls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// Which of the tile's buildings it is in, counted from 0.
    pub building: u32,
    /// Which wall the door is in: the wall from this corner of the
    /// footprint, counted from 0, to the next.
    pub edge: u16,
    /// How far along that wall the middle of the door is, from 0 at the
    /// first corner to 1 at the next.
    pub along: f32,
    /// The height of the floor at the door, in metres above the ellipsoid.
    pub floor_m: f32,
    /// What kind of place it is. The meaning of the number belongs to
    /// whoever writes and reads the tiles; this crate only carries it.
    pub kind: u8,
    /// A number that is this place's alone, from which its name and
    /// contents are made.
    pub seed: u32,
    /// What has become of it since the map was made. Files do not hold it.
    pub letting: Letting,
}

/// Something small that the map says stands somewhere: a bench, a bus stop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Standing {
    /// What it is.
    pub kind: FittingKind,
    /// Where the map has it.
    pub point: GeoPoint,
    /// The height of the ground there, in metres above the ellipsoid.
    pub base_m: f32,
    /// The compass direction it faces, in radians clockwise from north, if it has been put just
    /// so. What has none looks at the street or the path it is beside, and is moved onto the
    /// pavement. Files keep it to the 256th part of a turn, and for
    /// [`FittingKind::Outdoor`] only.
    pub heading_rad: Option<f64>,
}

/// How many steps of a byte there are to a turn.
const STEPS_TO_A_TURN: f64 = 256.0;

/// A kind of barrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarrierKind {
    /// A wall of its own, with stone along the top.
    Wall,
    /// A wall that holds up the ground behind it.
    RetainingWall,
    /// Boards between posts.
    Fence,
    /// Bushes cut to a shape.
    Hedge,
    /// A steel rail on posts.
    GuardRail,
}

/// A wall, a fence or a hedge.
#[derive(Debug, Clone, PartialEq)]
pub struct Barrier {
    /// What it is.
    pub kind: BarrierKind,
    /// The line it runs along, with the height of the ground at each point.
    pub points: Vec<RoadPoint>,
    /// How high it stands above the ground, in metres. One that is left out
    /// has 0.
    pub height_m: f32,
}

/// A kind of ground that is laid out for something and is not a road.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PavedKind {
    /// Where cars park.
    CarPark,
    /// Where aircraft stand.
    Apron,
    /// A part of a runway. The first half of its corners is one side of it and the second half
    /// the other, back again.
    Runway,
    /// The part of a runway that begins with one of its ends, with corners like that.
    RunwayEnd,
    /// A part of a taxiway, with corners like that.
    Taxiway,
    /// Concrete under and round the roof of a gas station, with nothing painted on it.
    Forecourt,
    /// The lowest floor of a garage for cars, under the floors over it.
    Garage,
    /// A floor of a garage over the lowest. No tile is written with one: they are laid when a
    /// tile is read.
    CarDeck,
    /// Courts for tennis, or for games like it.
    Tennis,
    /// Courts for basketball, or halves of them.
    Basketball,
    /// Courts for handball, each with its wall.
    Handball,
    /// Squares painted for a ball game of children.
    FourSquare,
    /// Poles with a ball on a rope.
    Tetherball,
    /// Courts for volleyball on sand.
    Volleyball,
    /// A field for soccer.
    Soccer,
    /// A field for American football.
    Football,
    /// A field for baseball or softball.
    Baseball,
    /// A field of grass for any game.
    Field,
    /// Sand to ride horses on.
    Arena,
    /// Where children play.
    Playground,
    /// Concrete with ramps to skate on.
    SkatePark,
    /// Short grass that golf is played along.
    Fairway,
    /// The grass round a hole of a golf course.
    Green,
    /// Where a hole of golf begins.
    Tee,
    /// Sand on a golf course.
    Bunker,
    /// Grass that somebody mows, so that nothing grows wild there. A large one is in every tile
    /// it touches.
    Mown,
    /// A dock that floats, with the height of its deck at each corner, over the sea where that
    /// is less than 0.7 m and where it ends ashore above the ellipsoid: the first half of its
    /// corners is one side of it and the second half the other, back again. One that leads off another
    /// begins there.
    Dock,
    /// The water a boat is kept on beside a dock, by four corners with the height of the water:
    /// the first is beside the boat's stern and the second beside its bow.
    Berth,
    /// A running track, or a straight one to sprint along: the first half of its corners is its
    /// outer edge and the second half the inner one, back again.
    Track,
    /// Grass with graves. A large one is in every tile it touches.
    Cemetery,
    /// One where soldiers lie, under stones that are all alike.
    SoldiersCemetery,
    /// Grass between the two halves of a wide street, from kerb to kerb.
    Median,
    /// Slabs in the courtyard of a building.
    Courtyard,
}

impl PavedKind {
    /// Whether cars park on it.
    pub(crate) fn has_bays(self) -> bool {
        matches!(self, Self::CarPark | Self::Garage | Self::CarDeck)
    }

    /// Whether grass grows on it.
    pub fn is_grass(self) -> bool {
        matches!(
            self,
            Self::Soccer
                | Self::Football
                | Self::Baseball
                | Self::Field
                | Self::Fairway
                | Self::Green
                | Self::Tee
                | Self::Mown
                | Self::Cemetery
                | Self::SoldiersCemetery
                | Self::Median
        )
    }

    /// Whether it is a runway or a taxiway, which coarser tiles have as well.
    pub fn is_of_an_airfield(self) -> bool {
        matches!(self, Self::Runway | Self::RunwayEnd | Self::Taxiway)
    }
}

/// Paved ground that is not a road.
#[derive(Debug, Clone, PartialEq)]
pub struct PavedArea {
    /// What it is.
    pub kind: PavedKind,
    /// Its corners in order, the last not the first again, with the height of the ground at
    /// each.
    pub outline: Vec<RoadPoint>,
}

/// A kind of pole that carries wires.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PoleKind {
    /// A timber pole beside a street.
    Timber,
    /// A lattice tower of steel.
    Tower,
}

/// A pole that carries wires.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pole {
    /// What it is.
    pub kind: PoleKind,
    /// Where it stands.
    pub point: GeoPoint,
    /// The height of the ground there, in metres above the ellipsoid.
    pub base_m: f32,
    /// How high it stands above the ground, in metres.
    pub height_m: f32,
}

/// Why a built tile could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuiltTileError {
    /// The bytes are not a built tile; the inner error says how.
    Wire(WireError),
    /// The tile's own address is not a valid tile.
    BadAddress,
    /// A code for a roof, road, tree or label kind is not one this version knows.
    UnknownKind(u16),
    /// A footprint, road or label is longer than the format allows.
    TooLong,
    /// A place names a building or a wall the tile does not have.
    BadPlace,
    /// What is said of a road names one the tile does not have, or points
    /// the road does not have.
    BadRoad,
    /// What a building is for is said of one the tile does not have.
    BadPurpose,
    /// How high the ground is said to be at a building the tile does not have.
    BadSlope,
    /// A style that nobody knows, or one of a building the tile does not have.
    BadStyle,
    /// A court of a building the tile does not have, or one that does not fit its walls.
    BadCourt,
}

impl fmt::Display for BuiltTileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wire(error) => write!(f, "built tile is malformed: {error}"),
            Self::BadAddress => write!(f, "built tile has an invalid address"),
            Self::UnknownKind(code) => write!(f, "built tile uses unknown kind code {code}"),
            Self::TooLong => write!(f, "built tile holds an over-long item"),
            Self::BadRoad => write!(f, "built tile says more of a road it does not have"),
            Self::BadPurpose => write!(f, "built tile says what a building is for that it has not"),
            Self::BadSlope => write!(f, "built tile says how a building stands that it has not"),
            Self::BadStyle => write!(f, "built tile gives a building a style that is none"),
            Self::BadCourt => write!(f, "built tile has a court that no building stands round"),
            Self::BadPlace => write!(f, "built tile has a place with no wall to put its door in"),
        }
    }
}

impl std::error::Error for BuiltTileError {}

impl From<WireError> for BuiltTileError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

/// Everything built or growing whose anchor is inside one quadtree tile.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltTile {
    /// The tile's address.
    pub id: TileId,
    /// The buildings.
    pub buildings: Vec<Building>,
    /// The roads.
    pub roads: Vec<Road>,
    /// The trees.
    pub trees: Vec<Tree>,
    /// The place names.
    pub labels: Vec<Label>,
    /// The places people go into.
    pub places: Vec<Place>,
    /// What the map knows to stand along the streets and in the parks.
    pub standing: Vec<Standing>,
    /// Walls, fences and hedges.
    pub barriers: Vec<Barrier>,
    /// The poles that carry wires.
    pub poles: Vec<Pole>,
    /// Wires, each as the places it is held at, with the height of the wire
    /// itself there.
    pub wires: Vec<Vec<RoadPoint>>,
    /// Car parks and other paved ground.
    pub areas: Vec<PavedArea>,
    /// Where streets with different names cross.
    pub crossroads: Vec<Crossroads>,
    /// What has been changed of it since it was read. Files do not hold it.
    pub changed: Changed,
    /// The arms of the cranes over its building sites. Files do not hold them:
    /// [`crate::begin_sites`] puts them up.
    pub cranes: Vec<SiteCrane>,
}

/// The arm of a crane over a building site, which turns on top of a mast. The mast is one of the
/// tile's buildings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiteCrane {
    /// Where the mast stands.
    pub point: GeoPoint,
    /// How high its foot is, in metres above the ellipsoid.
    pub base_m: f32,
    /// How high over the foot the arm is, in metres.
    pub jib_m: f32,
    /// The compass direction the arm points in while nobody works it, in radians.
    pub heading_rad: f64,
}

macro_rules! coded {
    // The kinds of another list follow those of this one.
    ($kind:ty, more: $more:ident($others:ty) from $first:ident, {
        $($variant:ident = $code:literal),+ $(,)?
    }) => {
        impl $kind {
            fn code(self) -> u16 {
                match self {
                    $(Self::$variant => $code,)+
                    Self::$more(other) => $first + other.code(),
                }
            }
            fn from_code(code: u16) -> Result<Self, BuiltTileError> {
                match code {
                    $($code => Ok(Self::$variant),)+
                    other => other
                        .checked_sub($first)
                        .and_then(<$others>::from_code)
                        .map(Self::$more)
                        .ok_or(BuiltTileError::UnknownKind(other)),
                }
            }
        }
    };
    ($kind:ty { $($variant:ident = $code:literal),+ $(,)? }) => {
        impl $kind {
            pub(crate) fn code(self) -> u8 {
                match self { $(Self::$variant => $code),+ }
            }
            pub(crate) fn from_code(code: u8) -> Result<Self, BuiltTileError> {
                match code {
                    $($code => Ok(Self::$variant),)+
                    other => Err(BuiltTileError::UnknownKind(other.into())),
                }
            }
        }
    };
}

coded!(PavedKind {
    CarPark = 0,
    Apron = 1,
    Runway = 2,
    RunwayEnd = 3,
    Taxiway = 4,
    Forecourt = 5,
    Garage = 6,
    Tennis = 7,
    Basketball = 8,
    Handball = 9,
    FourSquare = 10,
    Tetherball = 11,
    Volleyball = 12,
    Soccer = 13,
    Football = 14,
    Baseball = 15,
    Field = 16,
    Arena = 17,
    Playground = 18,
    SkatePark = 19,
    Fairway = 20,
    Green = 21,
    Tee = 22,
    Bunker = 23,
    Mown = 24,
    Dock = 25,
    Berth = 26, Track = 27, Cemetery = 28, SoldiersCemetery = 29,
    Median = 30,
    CarDeck = 31,
    Courtyard = 32,
});

/// Gives the kinds of something a word each, for people to read and write.
macro_rules! worded {
    ($kind:ty { $($variant:ident = $word:literal),+ $(,)? }) => {
        impl $kind {
            /// The word for it.
            pub fn word(self) -> &'static str {
                match self { $(Self::$variant => $word),+ }
            }

            /// The one that a word stands for.
            pub fn from_word(word: &str) -> Option<Self> {
                match word {
                    $($word => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

worded!(Purpose {
    Other = "anything",
    Workshop = "work",
    Church = "church",
    Glasshouse = "plants",
    School = "school",
    Office = "offices",
    Flats = "flats",
    House = "home",
});
worded!(Roof {
    Flat = "flat",
    Gabled = "gabled",
    Hipped = "hipped",
    Pyramid = "pyramid",
    Deck = "deck",
});
coded!(Purpose {
    Other = 0,
    Workshop = 1,
    Church = 2,
    Glasshouse = 3,
    School = 4,
    Office = 5,
    Flats = 6,
    House = 7,
});
coded!(Roof { Flat = 0, Gabled = 1, Hipped = 2, Pyramid = 3, Deck = 4 });
coded!(RoadKind {
    Motorway = 0, Major = 1, Minor = 2, Residential = 3, Service = 4, Path = 5, Rail = 6,
    Runway = 7,
});
coded!(FittingKind, more: Outdoor(OutdoorKind) from FIRST_CODE, {
    Bench = 0, Bin = 1, Hydrant = 2, LetterBox = 3, Meter = 4, BusShelter = 5, StopSign = 6,
    BusStop = 7, Fountain = 8, BicycleStand = 9, TramStop = 10,
    Helipad = 11, Pump = 12, FlagPole = 13, Bollard = 14, VendingMachine = 15, InformationBoard = 16,
    PicnicTable = 17, CafeTable = 18, Planter = 19,
    NewsBoxes = 20,
    UtilityBox = 21,
    TwinBin = 22,
    StreetClock = 23,
    BookHouse = 24,
    TrainStop = 25,
    CrossingGate = 26,
    GiveWaySign = 27,
    SolarBin = 28,
    TicketMachine = 29,
    PhoneBooth = 30,
    RepairPost = 31,
    DogStation = 32,
});

impl FittingKind {
    /// Every kind there is.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..=u16::MAX).map_while(|code| Self::from_code(code).ok())
    }
}

coded!(BarrierKind { Wall = 0, RetainingWall = 1, Fence = 2, Hedge = 3, GuardRail = 4 });
coded!(PoleKind { Timber = 0, Tower = 1 });
// The first three are all that versions before 17 have.
coded!(TreeSpecies {
    Broadleaf = 0, Conifer = 1, Palm = 2, FanPalm = 3, DatePalm = 4, QueenPalm = 5, LaurelFig = 6,
    Magnolia = 7, Jacaranda = 8, CoralTree = 9, Bottlebrush = 10, FloweringGum = 11, BlueGum = 12,
    Sweetgum = 13, Camphor = 14, Sycamore = 15, CanaryPine = 16, Deodar = 17, YewPine = 18,
    MoretonFig = 19, OrchidTree = 20, Olive = 21, Cypress = 22, Citrus = 23, LiveOak = 24,
    Lemon = 25, Avocado = 26, Fig = 27, Peach = 28, Pomegranate = 29,
});
coded!(LabelKind { City = 0, Neighbourhood = 1, Landmark = 2, Road = 3, Water = 4, Peak = 5 });

/// Writes points as steps from the tile's south-west corner, each as its
/// difference from the one before.
struct PointCoder {
    west_deg: f64,
    south_deg: f64,
    previous: (i64, i64),
}

impl PointCoder {
    fn new(id: TileId) -> Self {
        let bounds = id.bounds();
        Self {
            west_deg: bounds.west_rad.to_degrees(),
            south_deg: bounds.south_rad.to_degrees(),
            previous: (0, 0),
        }
    }

    fn restart(&mut self) {
        self.previous = (0, 0);
    }

    fn write(&mut self, w: &mut ByteWriter, point: GeoPoint) {
        let east = ((point.longitude_deg - self.west_deg) / DEGREES_PER_STEP).round() as i64;
        let north = ((point.latitude_deg - self.south_deg) / DEGREES_PER_STEP).round() as i64;
        w.signed_varint(east - self.previous.0);
        w.signed_varint(north - self.previous.1);
        self.previous = (east, north);
    }

    fn read(&mut self, r: &mut ByteReader<'_>) -> Result<GeoPoint, WireError> {
        let east = self.previous.0.saturating_add(r.signed_varint()?);
        let north = self.previous.1.saturating_add(r.signed_varint()?);
        self.previous = (east, north);
        Ok(GeoPoint::new(
            self.west_deg + east as f64 * DEGREES_PER_STEP,
            self.south_deg + north as f64 * DEGREES_PER_STEP,
        ))
    }

    /// Writes a line of points with heights, each height as its step from the
    /// one before.
    fn write_line(&mut self, w: &mut ByteWriter, line: &[RoadPoint]) {
        let points = line.get(..MAX_POINTS).unwrap_or(line);
        w.varint(points.len() as u64);
        self.restart();
        let mut previous_height = 0_i64;
        for point in points {
            self.write(w, point.point);
            let height = (f64::from(point.height_m) / METRES_PER_STEP).round() as i64;
            w.signed_varint(height - previous_height);
            previous_height = height;
        }
    }

    fn read_line(&mut self, r: &mut ByteReader<'_>) -> Result<Vec<RoadPoint>, BuiltTileError> {
        let count = r.count(3)?;
        if count > MAX_POINTS {
            return Err(BuiltTileError::TooLong);
        }
        self.restart();
        let mut points = Vec::with_capacity(count);
        let mut height = 0_i64;
        for _ in 0..count {
            let point = self.read(r)?;
            height = height.saturating_add(r.signed_varint()?);
            points.push(RoadPoint {
                point,
                height_m: (height as f64 * METRES_PER_STEP) as f32,
            });
        }
        Ok(points)
    }
}

/// Writes a name, cut to the most bytes one may have.
fn write_name(w: &mut ByteWriter, name: &str) {
    let mut end = name.len().min(MAX_LABEL_BYTES);
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    w.string(name.get(..end).unwrap_or(""));
}

fn read_name(r: &mut ByteReader<'_>) -> Result<String, BuiltTileError> {
    let name = r.string()?;
    if name.len() > MAX_LABEL_BYTES {
        return Err(BuiltTileError::TooLong);
    }
    Ok(name.to_owned())
}

fn write_height(w: &mut ByteWriter, metres: f32) {
    let metres = if metres.is_finite() {
        f64::from(metres)
    } else {
        0.0
    };
    w.signed_varint((metres / METRES_PER_STEP).round() as i64);
}

fn read_height(r: &mut ByteReader<'_>) -> Result<f32, WireError> {
    Ok((r.signed_varint()? as f64 * METRES_PER_STEP) as f32)
}

fn write_color(w: &mut ByteWriter, color: [u8; 3]) {
    for channel in color {
        w.u8(channel);
    }
}

fn read_color(r: &mut ByteReader<'_>) -> Result<[u8; 3], WireError> {
    Ok([r.u8()?, r.u8()?, r.u8()?])
}

impl BuiltTile {
    /// A tile with nothing in it.
    pub fn empty(id: TileId) -> Self {
        Self {
            id,
            buildings: Vec::new(),
            roads: Vec::new(),
            trees: Vec::new(),
            labels: Vec::new(),
            places: Vec::new(),
            standing: Vec::new(),
            barriers: Vec::new(),
            poles: Vec::new(),
            wires: Vec::new(),
            areas: Vec::new(),
            crossroads: Vec::new(),
            changed: Changed::default(),
            cranes: Vec::new(),
        }
    }

    /// True when the tile holds nothing at all.
    pub fn is_empty(&self) -> bool {
        self.buildings.is_empty()
            && self.roads.is_empty()
            && self.trees.is_empty()
            && self.labels.is_empty()
            && self.places.is_empty()
            && self.standing.is_empty()
            && self.barriers.is_empty()
            && self.poles.is_empty()
            && self.wires.is_empty()
            && self.areas.is_empty()
    }

    /// The lowest and highest heights of anything in the tile, in metres
    /// above the ellipsoid, or `None` for an empty tile.
    pub fn height_range_m(&self) -> Option<(f32, f32)> {
        let mut range: Option<(f32, f32)> = None;
        let mut include = |low: f32, high: f32| {
            let (min, max) = range.unwrap_or((low, high));
            range = Some((min.min(low), max.max(high)));
        };
        for building in &self.buildings {
            let top = building.base_m + building.height_m;
            let more = building.roof_height_m.max(0.0);
            if building.roof == Roof::Deck {
                include(building.base_m - more, top);
            } else {
                include(building.base_m, top + more);
            }
        }
        for point in self.roads.iter().flat_map(|road| &road.points) {
            include(point.height_m, point.height_m);
        }
        for tree in &self.trees {
            include(tree.base_m, tree.base_m + tree.height_m);
        }
        for thing in &self.standing {
            include(thing.base_m, thing.base_m + thing.kind.size_m().2 as f32);
        }
        for barrier in &self.barriers {
            for point in &barrier.points {
                include(point.height_m, point.height_m + barrier.height_m);
            }
        }
        for pole in &self.poles {
            include(pole.base_m, pole.base_m + pole.height_m);
        }
        for corner in self.areas.iter().flat_map(|area| &area.outline) {
            include(corner.height_m, corner.height_m + AREA_REACHES_M);
        }
        for label in &self.labels {
            include(label.height_m, label.height_m);
        }
        range
    }

    /// Leaves out the smallest building that a place is inside, if it
    /// covers less than `most_m2` square metres, to make room for
    /// something better drawn. The building keeps its number, and so do
    /// those after it, but it has no corners left and nothing is made of
    /// it. Returns whether there was one.
    pub fn leave_out_building(&mut self, at: GeoPoint, most_m2: f64) -> bool {
        let north_m = METRES_PER_DEGREE;
        let east_m = METRES_PER_DEGREE * at.latitude_deg.to_radians().cos();
        let flat = |corner: &GeoPoint| {
            (
                (corner.longitude_deg - at.longitude_deg) * east_m,
                (corner.latitude_deg - at.latitude_deg) * north_m,
            )
        };
        let found = self
            .buildings
            .iter_mut()
            .filter_map(|building| {
                // Most are somewhere else, which needs no list to see.
                let start = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                let around = building.footprint.iter().map(flat);
                let around = around.fold(start, |all, at| {
                    (
                        all.0.min(at.0),
                        all.1.min(at.1),
                        all.2.max(at.0),
                        all.3.max(at.1),
                    )
                });
                if around.0 > 0.0 || around.1 > 0.0 || around.2 < 0.0 || around.3 < 0.0 {
                    return None;
                }
                let corners: Vec<(f64, f64)> = building.footprint.iter().map(flat).collect();
                let area = ow_math::polygon::signed_area_m2(&corners).abs();
                (area < most_m2 && ow_math::polygon::holds_origin(&corners))
                    .then_some((area, building))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match found {
            Some((_, building)) => {
                building.footprint.clear();
                true
            }
            None => false,
        }
    }

    /// Leaves out the fences and hedges that lie wholly within `within_m`
    /// metres of a place, as those round something that is not drawn. Their
    /// panels keep their numbers, and so do those after them. Returns how
    /// many there were.
    pub fn leave_out_fences(&mut self, at: GeoPoint, within_m: f64) -> usize {
        let north_m = METRES_PER_DEGREE;
        let east_m = METRES_PER_DEGREE * at.latitude_deg.to_radians().cos();
        let is_near = |point: &RoadPoint| {
            let east = (point.point.longitude_deg - at.longitude_deg) * east_m;
            let north = (point.point.latitude_deg - at.latitude_deg) * north_m;
            east.hypot(north) <= within_m
        };
        let mut left_out = 0;
        for barrier in &mut self.barriers {
            let is_one = barrier.kind.gives_way() && barrier.height_m > 0.0;
            if is_one && barrier.points.iter().all(is_near) {
                barrier.height_m = 0.0;
                left_out += 1;
            }
        }
        left_out
    }

    /// Writes the tile in the built tile file format. Positions are rounded
    /// to about a centimetre and heights to a centimetre. Items longer than
    /// the format allows are cut short.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(BUILT_TILE_FORMAT_VERSION));
        w.u8(self.id.level);
        w.varint(u64::from(self.id.x));
        w.varint(u64::from(self.id.y));
        let mut coder = PointCoder::new(self.id);

        w.varint(self.buildings.len() as u64);
        for building in &self.buildings {
            let corners = building
                .footprint
                .get(..MAX_POINTS)
                .unwrap_or(&building.footprint);
            w.varint(corners.len() as u64);
            coder.restart();
            for corner in corners {
                coder.write(&mut w, *corner);
            }
            write_height(&mut w, building.base_m);
            write_height(&mut w, building.height_m);
            w.u8(building.roof.code());
            write_height(&mut w, building.roof_height_m);
            write_color(&mut w, building.wall_color);
            write_color(&mut w, building.roof_color);
        }

        w.varint(self.roads.len() as u64);
        for road in &self.roads {
            coder.write_line(&mut w, &road.points);
            write_height(&mut w, road.width_m);
            w.u8(road.kind.code());
        }

        w.varint(self.trees.len() as u64);
        coder.restart();
        for tree in &self.trees {
            coder.write(&mut w, tree.point);
            write_height(&mut w, tree.base_m);
            write_height(&mut w, tree.height_m);
            write_height(&mut w, tree.crown_radius_m);
            w.u8(tree.species.code());
        }

        w.varint(self.labels.len() as u64);
        coder.restart();
        for label in &self.labels {
            coder.write(&mut w, label.point);
            write_height(&mut w, label.height_m);
            write_name(&mut w, &label.text);
            w.u8(label.kind.code());
            w.u8(label.rank);
        }

        w.varint(self.places.len() as u64);
        for place in &self.places {
            w.varint(u64::from(place.building));
            w.varint(u64::from(place.edge));
            let along = if place.along.is_finite() {
                place.along.clamp(0.0, 1.0)
            } else {
                0.5
            };
            w.u16((along * f32::from(u16::MAX)).round() as u16);
            write_height(&mut w, place.floor_m);
            w.u8(place.kind);
            w.varint(u64::from(place.seed));
        }

        // What there is to say of a road beyond its line, for the few that
        // need it.
        let further = self.roads.iter().enumerate();
        let further: Vec<(usize, &Road)> = further
            .filter(|(_, road)| {
                road.one_way
                    || !road.bridges.is_empty()
                    || !road.leans.is_empty()
                    || road.trains != Trains::None
                    || !road.crowns.is_empty()
                    || road.round.is_some()
                    || road.steps
            })
            .collect();
        w.varint(further.len() as u64);
        for (index, road) in further {
            w.varint(index as u64);
            let leans = !road.leans.is_empty();
            let trains = match road.trains {
                Trains::None => 0,
                Trains::Freight => TRAINS,
                Trains::Passengers => TRAINS | PASSENGERS,
            };
            let crowns = !road.crowns.is_empty();
            let flag = |is: bool, bit: u8| if is { bit } else { 0 };
            w.u8(u8::from(road.one_way)
                | flag(leans, LEANS)
                | trains
                | flag(crowns, CROWNS)
                | flag(road.round.is_some(), ROUND)
                | flag(road.steps, STEPS));
            w.varint(road.bridges.len() as u64);
            for (first, last) in &road.bridges {
                w.varint(u64::from(*first));
                w.varint(u64::from(*last));
            }
            for point in 0..if leans { road.points.len() } else { 0 } {
                let lean = road.leans.get(point).copied().unwrap_or(0.0);
                let lean = if lean.is_finite() { lean } else { 0.0 };
                let steps = lean.clamp(-LEANS_MOST, LEANS_MOST) / LEAN_STEP;
                w.u8((steps.round() as i8).cast_unsigned());
            }
            for point in 0..if crowns { road.points.len() } else { 0 } {
                let falls = road.crowns.get(point).copied().unwrap_or(0.0);
                let falls = if falls.is_finite() { falls } else { 0.0 };
                w.u8((falls.clamp(0.0, CROWNS_MOST) / CROWN_STEP).round() as u8);
            }
            if let Some(round) = road.round {
                coder.restart();
                coder.write(&mut w, round.center);
                write_height(&mut w, round.radius_m);
            }
        }

        w.varint(self.standing.len() as u64);
        coder.restart();
        for thing in &self.standing {
            coder.write(&mut w, thing.point);
            write_height(&mut w, thing.base_m);
            w.varint(thing.kind.code().into());
            if matches!(thing.kind, FittingKind::Outdoor(_)) {
                let turns = thing.heading_rad.unwrap_or(0.0) / std::f64::consts::TAU;
                // What rounds to a whole turn is none.
                w.u8(((turns.rem_euclid(1.0) * STEPS_TO_A_TURN).round() % STEPS_TO_A_TURN) as u8);
            }
        }

        w.varint(self.barriers.len() as u64);
        for barrier in &self.barriers {
            coder.write_line(&mut w, &barrier.points);
            write_height(&mut w, barrier.height_m);
            w.u8(barrier.kind.code());
        }
        w.varint(self.poles.len() as u64);
        coder.restart();
        for pole in &self.poles {
            coder.write(&mut w, pole.point);
            write_height(&mut w, pole.base_m);
            write_height(&mut w, pole.height_m);
            w.u8(pole.kind.code());
        }
        w.varint(self.wires.len() as u64);
        for wire in &self.wires {
            coder.write_line(&mut w, wire);
        }
        w.varint(self.areas.len() as u64);
        for area in &self.areas {
            coder.write_line(&mut w, &area.outline);
            w.u8(area.kind.code());
        }
        w.varint(self.crossroads.len() as u64);
        coder.restart();
        for crossing in &self.crossroads {
            coder.write(&mut w, crossing.point);
            write_height(&mut w, crossing.height_m);
            for (name, way_rad) in &crossing.names {
                write_name(&mut w, name);
                let half_turns = (way_rad / std::f64::consts::PI).rem_euclid(1.0);
                w.u8((half_turns * WAY_STEPS).round().rem_euclid(WAY_STEPS) as u8);
            }
        }
        // Only those are named of which it is known, each by how many there are between it
        // and the one before.
        let own: Vec<(usize, Purpose)> = self
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, building)| building.purpose != Purpose::Other)
            .map(|(index, building)| (index, building.purpose))
            .collect();
        w.varint(own.len() as u64);
        let mut next = 0;
        for (index, purpose) in own {
            w.varint((index - next) as u64);
            w.u8(purpose.code());
            next = index + 1;
        }
        // And only those on a slope say how high the ground is at each corner.
        let sloped: Vec<(usize, &Building)> = self
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, building)| !building.ground_m.is_empty())
            .collect();
        w.varint(sloped.len() as u64);
        let mut next = 0;
        for (index, building) in sloped {
            w.varint((index - next) as u64);
            for corner in 0..building.footprint.len() {
                let ground_m = building.ground_m.get(corner).copied().unwrap_or_default();
                w.u8((ground_m / GROUND_STEP_M).round().clamp(0.0, 255.0) as u8);
            }
            next = index + 1;
        }
        // And which are in a style or stand round courts, as what they are for is written.
        let has_courts =
            |building: &Building| !building.courts.is_empty() && building.has_sound_courts();
        let on_stilts = |building: &Building| {
            let stilts = building.stilts.as_ref();
            stilts.is_some_and(|it| it.under_m.len() == building.footprint.len())
        };
        let styled: Vec<(usize, &Building)> = self
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, building)| {
                building.style != Style::Plain || has_courts(building) || on_stilts(building)
            })
            .collect();
        w.varint(styled.len() as u64);
        let mut next = 0;
        for (index, building) in styled {
            w.varint((index - next) as u64);
            next = index + 1;
            let stilts = building.stilts.as_ref().filter(|_| on_stilts(building));
            let with_courts = if has_courts(building) { WITH_COURTS } else { 0 };
            let with_stilts = stilts.map_or(0, |_| ON_STILTS);
            w.u8(building.style.code() | with_courts | with_stilts);
            if with_courts != 0 {
                w.varint(building.courts.len() as u64);
                for court in &building.courts {
                    w.varint(u64::from(court.into));
                    w.varint(u64::from(court.out));
                    write_height(&mut w, court.way_m);
                }
            }
            if let Some(stilts) = stilts {
                w.varint(stilts.deck.map_or(0, |wall| u64::from(wall) + 1));
                for under_m in &stilts.under_m {
                    w.u8((under_m / GROUND_STEP_M).round().clamp(0.0, 255.0) as u8);
                }
            }
        }
        w.into_bytes()
    }

    /// Reads a tile, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, BuiltTileError> {
        let mut r = ByteReader::new(bytes);
        for expected in MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic.into());
            }
        }
        let version = r.varint()?;
        if !(u64::from(OLDEST_READABLE_VERSION)..=u64::from(BUILT_TILE_FORMAT_VERSION))
            .contains(&version)
        {
            return Err(
                WireError::UnsupportedVersion(version.min(u64::from(u32::MAX)) as u32).into(),
            );
        }
        let level = r.u8()?;
        let x = u32::try_from(r.varint()?).map_err(|_| BuiltTileError::BadAddress)?;
        let y = u32::try_from(r.varint()?).map_err(|_| BuiltTileError::BadAddress)?;
        let id = TileId::new(level, x, y).ok_or(BuiltTileError::BadAddress)?;
        let mut coder = PointCoder::new(id);
        let short = |count: usize| {
            if count > MAX_POINTS {
                Err(BuiltTileError::TooLong)
            } else {
                Ok(count)
            }
        };

        // A building takes at least 13 bytes, a road 4, a tree 6, a label 6;
        // counts that could not fit in what is left are refused before any
        // memory is set aside for them.
        let mut buildings = Vec::new();
        for _ in 0..r.count(13)? {
            let corners = short(r.count(2)?)?;
            coder.restart();
            let mut footprint = Vec::with_capacity(corners);
            for _ in 0..corners {
                footprint.push(coder.read(&mut r)?);
            }
            buildings.push(Building {
                footprint,
                base_m: read_height(&mut r)?,
                height_m: read_height(&mut r)?,
                roof: Roof::from_code(r.u8()?)?,
                roof_height_m: read_height(&mut r)?,
                wall_color: read_color(&mut r)?,
                roof_color: read_color(&mut r)?,
                purpose: Purpose::Other,
                style: Style::Plain,
                ground_m: Vec::new(),
                courts: Vec::new(),
                stilts: None,
            });
        }

        let mut roads = Vec::new();
        for _ in 0..r.count(4)? {
            roads.push(Road {
                points: coder.read_line(&mut r)?,
                width_m: read_height(&mut r)?,
                kind: RoadKind::from_code(r.u8()?)?,
                ..Road::default()
            });
        }

        let mut trees = Vec::new();
        coder.restart();
        for _ in 0..r.count(6)? {
            trees.push(Tree {
                point: coder.read(&mut r)?,
                base_m: read_height(&mut r)?,
                height_m: read_height(&mut r)?,
                crown_radius_m: read_height(&mut r)?,
                species: TreeSpecies::from_code(r.u8()?)?,
            });
        }

        let mut labels = Vec::new();
        coder.restart();
        for _ in 0..r.count(6)? {
            let point = coder.read(&mut r)?;
            let height_m = read_height(&mut r)?;
            let text = read_name(&mut r)?;
            labels.push(Label {
                point,
                height_m,
                text,
                kind: LabelKind::from_code(r.u8()?)?,
                rank: r.u8()?,
            });
        }
        // A place takes at least 7 bytes. Version 1 has none.
        let mut places = Vec::new();
        if version >= 2 {
            for _ in 0..r.count(7)? {
                let building = u32::try_from(r.varint()?).map_err(|_| BuiltTileError::BadPlace)?;
                let edge = u16::try_from(r.varint()?).map_err(|_| BuiltTileError::BadPlace)?;
                let along = f32::from(r.u16()?) / f32::from(u16::MAX);
                let floor_m = read_height(&mut r)?;
                let kind = r.u8()?;
                let seed = u32::try_from(r.varint()?).map_err(|_| BuiltTileError::BadPlace)?;
                // A door must be in a wall that exists.
                let corners = buildings
                    .get(building as usize)
                    .map(|b: &Building| b.footprint.len())
                    .ok_or(BuiltTileError::BadPlace)?;
                if usize::from(edge) >= corners {
                    return Err(BuiltTileError::BadPlace);
                }
                places.push(Place {
                    building,
                    edge,
                    along,
                    floor_m,
                    kind,
                    seed,
                    letting: Letting::default(),
                });
            }
        }
        // At least 3 bytes for a road, 2 for a bridge.
        if version >= 3 {
            for _ in 0..r.count(3)? {
                let index = usize::try_from(r.varint()?).map_err(|_| BuiltTileError::BadRoad)?;
                let road = roads.get_mut(index).ok_or(BuiltTileError::BadRoad)?;
                let says = r.u8()?;
                road.one_way = says & 1 != 0;
                road.steps = says & STEPS != 0;
                road.trains = match (says & TRAINS != 0, says & PASSENGERS != 0) {
                    (false, _) => Trains::None,
                    (true, false) => Trains::Freight,
                    (true, true) => Trains::Passengers,
                };
                for _ in 0..r.count(2)? {
                    let first = u16::try_from(r.varint()?).map_err(|_| BuiltTileError::BadRoad)?;
                    let last = u16::try_from(r.varint()?).map_err(|_| BuiltTileError::BadRoad)?;
                    if first >= last || usize::from(last) >= road.points.len() {
                        return Err(BuiltTileError::BadRoad);
                    }
                    road.bridges.push((first, last));
                }
                // Before version 15 nothing but the first bit was written.
                if says & LEANS != 0 {
                    for _ in 0..road.points.len() {
                        let steps = r.u8()?.cast_signed();
                        road.leans.push(f32::from(steps) * LEAN_STEP);
                    }
                }
                if says & CROWNS != 0 {
                    for _ in 0..road.points.len() {
                        road.crowns.push(f32::from(r.u8()?) * CROWN_STEP);
                    }
                }
                if says & ROUND != 0 {
                    coder.restart();
                    road.round = Some(Round {
                        center: coder.read(&mut r)?,
                        radius_m: read_height(&mut r)?,
                    });
                }
            }
        }
        // At least 4 bytes each.
        let mut standing = Vec::new();
        if version >= 4 {
            coder.restart();
            for _ in 0..r.count(4)? {
                let (point, base_m) = (coder.read(&mut r)?, read_height(&mut r)?);
                // Before version 24 it was one byte, which held no more than 255 kinds.
                let code = if version >= 24 {
                    u16::try_from(r.varint()?).unwrap_or(u16::MAX)
                } else {
                    r.u8()?.into()
                };
                let kind = FittingKind::from_code(code)?;
                let heading_rad = match kind {
                    FittingKind::Outdoor(_) => {
                        Some(f64::from(r.u8()?) / STEPS_TO_A_TURN * std::f64::consts::TAU)
                    }
                    _ => None,
                };
                standing.push(Standing {
                    kind,
                    point,
                    base_m,
                    heading_rad,
                });
            }
        }
        let mut barriers = Vec::new();
        let mut poles = Vec::new();
        let mut wires = Vec::new();
        if version >= 5 {
            // At least 3 bytes each.
            for _ in 0..r.count(3)? {
                barriers.push(Barrier {
                    points: coder.read_line(&mut r)?,
                    height_m: read_height(&mut r)?,
                    kind: BarrierKind::from_code(r.u8()?)?,
                });
            }
            // At least 5 bytes each.
            let poles_here = r.count(5)?;
            coder.restart();
            for _ in 0..poles_here {
                poles.push(Pole {
                    point: coder.read(&mut r)?,
                    base_m: read_height(&mut r)?,
                    height_m: read_height(&mut r)?,
                    kind: PoleKind::from_code(r.u8()?)?,
                });
            }
            for _ in 0..r.count(1)? {
                wires.push(coder.read_line(&mut r)?);
            }
        }
        let mut areas = Vec::new();
        if version >= 7 {
            // At least 2 bytes each.
            for _ in 0..r.count(2)? {
                areas.push(PavedArea {
                    outline: coder.read_line(&mut r)?,
                    kind: PavedKind::from_code(r.u8()?)?,
                });
            }
        }
        let mut crossroads = Vec::new();
        if version >= 8 {
            // At least 7 bytes each.
            let here = r.count(7)?;
            coder.restart();
            for _ in 0..here {
                let point = coder.read(&mut r)?;
                let height_m = read_height(&mut r)?;
                let mut street = || -> Result<(String, f64), BuiltTileError> {
                    let name = read_name(&mut r)?;
                    let way = f64::from(r.u8()?) / WAY_STEPS;
                    Ok((name, way * std::f64::consts::PI))
                };
                crossroads.push(Crossroads {
                    point,
                    height_m,
                    names: [street()?, street()?],
                });
            }
        }
        if version >= 9 {
            // At least 2 bytes each.
            let mut rest = buildings.iter_mut();
            for _ in 0..r.count(2)? {
                let between = usize::try_from(r.varint()?).unwrap_or(usize::MAX);
                let purpose = Purpose::from_code(r.u8()?)?;
                rest.nth(between).ok_or(BuiltTileError::BadPurpose)?.purpose = purpose;
            }
        }
        if version >= 10 {
            // At least 1 byte for which it is, and one for each of 3 corners.
            let mut rest = buildings.iter_mut();
            for _ in 0..r.count(4)? {
                let between = usize::try_from(r.varint()?).unwrap_or(usize::MAX);
                let building = rest.nth(between).ok_or(BuiltTileError::BadSlope)?;
                for _ in 0..building.footprint.len() {
                    building.ground_m.push(f32::from(r.u8()?) * GROUND_STEP_M);
                }
            }
        }
        if version >= 16 {
            // At least 2 bytes each.
            let mut rest = buildings.iter_mut();
            for _ in 0..r.count(2)? {
                let between = usize::try_from(r.varint()?).unwrap_or(usize::MAX);
                let code = r.u8()?;
                let marks = if version >= 28 {
                    code & (WITH_COURTS | ON_STILTS)
                } else {
                    0
                };
                let style = Style::from_code(code & !marks).ok_or(BuiltTileError::BadStyle)?;
                let building = rest.nth(between).ok_or(BuiltTileError::BadStyle)?;
                building.style = style;
                if marks & WITH_COURTS != 0 {
                    // At least 3 bytes each.
                    for _ in 0..r.count(3)? {
                        let wall = |number: u64| {
                            u16::try_from(number).map_err(|_| BuiltTileError::BadCourt)
                        };
                        building.courts.push(Court {
                            into: wall(r.varint()?)?,
                            out: wall(r.varint()?)?,
                            way_m: read_height(&mut r)?,
                        });
                    }
                    if !building.has_sound_courts() {
                        return Err(BuiltTileError::BadCourt);
                    }
                }
                if marks & ON_STILTS != 0 {
                    let deck = r.varint()?.checked_sub(1);
                    let deck = deck
                        .map(|wall| u16::try_from(wall).map_err(|_| BuiltTileError::BadSlope))
                        .transpose()?;
                    let mut under_m = Vec::new();
                    for _ in 0..building.footprint.len() {
                        under_m.push(f32::from(r.u8()?) * GROUND_STEP_M);
                    }
                    building.stilts = Some(Stilts { under_m, deck });
                }
            }
        }
        Ok(Self {
            changed: Changed::default(),
            cranes: Vec::new(),
            crossroads,
            id,
            buildings,
            roads,
            trees,
            labels,
            places,
            standing,
            barriers,
            poles,
            wires,
            areas,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn sample_id() -> TileId {
        TileId::containing(15, 34.0086_f64.to_radians(), (-118.4986_f64).to_radians())
    }

    /// A tile with one of everything, near Santa Monica Pier.
    pub(crate) fn sample() -> BuiltTile {
        let at = |east_m: f64, north_m: f64| {
            GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0)
        };
        BuiltTile {
            id: sample_id(),
            buildings: vec![Building {
                footprint: vec![at(0.0, 0.0), at(20.0, 0.0), at(20.0, 10.0), at(0.0, 10.0)],
                base_m: 12.5,
                height_m: 6.0,
                roof: Roof::Gabled,
                roof_height_m: 2.0,
                wall_color: [220, 210, 190],
                roof_color: [120, 70, 60],
                purpose: Purpose::Other,
                style: Style::Plain,
                ground_m: Vec::new(),
                courts: Vec::new(),
                stilts: None,
            }],
            roads: vec![Road {
                points: vec![
                    RoadPoint {
                        point: at(-30.0, -10.0),
                        height_m: 12.0,
                    },
                    RoadPoint {
                        point: at(10.0, -10.0),
                        height_m: 12.4,
                    },
                    RoadPoint {
                        point: at(50.0, -5.0),
                        height_m: 13.1,
                    },
                ],
                width_m: 9.0,
                kind: RoadKind::Residential,
                ..Road::default()
            }],
            trees: vec![Tree {
                point: at(30.0, 5.0),
                base_m: 12.8,
                height_m: 14.0,
                crown_radius_m: 1.8,
                species: TreeSpecies::Palm,
            }],
            labels: vec![Label {
                point: at(0.0, -40.0),
                height_m: 10.0,
                text: "Santa Monica Pier".to_owned(),
                kind: LabelKind::Landmark,
                rank: 1,
            }],
            // A door in the middle of the south wall.
            places: vec![Place {
                building: 0,
                edge: 0,
                along: 0.5,
                floor_m: 12.5,
                kind: 4,
                seed: 77,
                letting: Letting::default(),
            }],
            standing: vec![Standing {
                kind: FittingKind::Bench,
                point: at(-10.0, -14.0),
                base_m: 12.2,
                heading_rad: None,
            }],
            barriers: vec![Barrier {
                kind: BarrierKind::Hedge,
                points: vec![
                    RoadPoint {
                        point: at(-10.0, 20.0),
                        height_m: 12.6,
                    },
                    RoadPoint {
                        point: at(10.0, 20.0),
                        height_m: 12.9,
                    },
                ],
                height_m: 1.4,
            }],
            poles: vec![Pole {
                kind: PoleKind::Tower,
                point: at(40.0, 30.0),
                base_m: 13.0,
                height_m: 30.0,
            }],
            wires: vec![vec![RoadPoint {
                point: at(40.0, 30.0),
                height_m: 42.6,
            }]],
            areas: vec![PavedArea {
                kind: PavedKind::CarPark,
                outline: [(60.0, 0.0), (80.0, 0.0), (80.0, 20.0)]
                    .map(|(east_m, north_m)| RoadPoint {
                        point: at(east_m, north_m),
                        height_m: 12.2,
                    })
                    .to_vec(),
            }],
            changed: Changed::default(),
            cranes: Vec::new(),
            crossroads: vec![Crossroads {
                point: at(0.0, 0.0),
                height_m: 12.4,
                names: [("Main".to_owned(), 0.5), ("Élan".to_owned(), 2.0)],
            }],
        }
    }

    /// The same tile with nothing in it that came after version 4.
    fn without_barriers() -> BuiltTile {
        BuiltTile {
            barriers: Vec::new(),
            poles: Vec::new(),
            wires: Vec::new(),
            areas: Vec::new(),
            crossroads: Vec::new(),
            ..sample()
        }
    }

    #[test]
    fn a_tile_survives_the_file_format_to_the_centimetre() {
        let tile = sample();
        let bytes = tile.encode();
        assert!(bytes.len() <= 200, "{} bytes", bytes.len());
        let back = BuiltTile::decode(&bytes).unwrap();
        assert_eq!(back.id, tile.id);
        assert_eq!(back.labels[0].text, tile.labels[0].text);
        assert_eq!(back.labels[0].kind, LabelKind::Landmark);
        assert_eq!(back.labels[0].rank, 1);
        assert!(
            (back.labels[0].point.longitude_deg - tile.labels[0].point.longitude_deg).abs() < 1e-7
        );
        assert!(
            (back.labels[0].point.latitude_deg - tile.labels[0].point.latitude_deg).abs() < 1e-7
        );
        assert_eq!(back.buildings[0].roof, Roof::Gabled);
        assert_eq!(back.buildings[0].wall_color, [220, 210, 190]);
        for (a, b) in back.buildings[0]
            .footprint
            .iter()
            .zip(&tile.buildings[0].footprint)
        {
            assert!((a.longitude_deg - b.longitude_deg).abs() < 1e-7);
            assert!((a.latitude_deg - b.latitude_deg).abs() < 1e-7);
        }
        assert!((back.roads[0].points[2].height_m - 13.1).abs() < 0.006);
        assert_eq!(back.roads[0].kind, RoadKind::Residential);
        assert!((back.trees[0].height_m - 14.0).abs() < 0.006);
        assert_eq!(back.places.len(), 1);
        assert_eq!((back.places[0].building, back.places[0].edge), (0, 0));
        assert_eq!((back.places[0].kind, back.places[0].seed), (4, 77));
        assert!((back.places[0].along - 0.5).abs() < 1e-4);
        assert!((back.places[0].floor_m - 12.5).abs() < 0.006);
        assert_eq!(back.standing[0].kind, FittingKind::Bench);
        assert!((back.standing[0].base_m - 12.2).abs() < 0.006);
        assert_eq!(back.barriers[0].kind, BarrierKind::Hedge);
        assert!((back.barriers[0].height_m - 1.4).abs() < 0.006);
        assert!((back.barriers[0].points[1].height_m - 12.9).abs() < 0.006);
        assert_eq!(back.poles[0].kind, PoleKind::Tower);
        assert!((back.poles[0].height_m - 30.0).abs() < 0.006);
        assert!((back.wires[0][0].height_m - 42.6).abs() < 0.006);
        let [main, elan] = &back.crossroads[0].names;
        assert_eq!((main.0.as_str(), elan.0.as_str()), ("Main", "Élan"));
        assert!((main.1 - 0.5).abs() < 0.01 && (elan.1 - 2.0).abs() < 0.01);
        assert!((back.crossroads[0].height_m - 12.4).abs() < 0.006);
        let mut pier = tile.clone();
        pier.buildings[0].roof = Roof::Deck;
        let back_again = BuiltTile::decode(&pier.encode()).unwrap();
        assert_eq!(back_again.buildings[0].roof, Roof::Deck);
        let mut church = tile.clone();
        church.buildings.push(tile.buildings[0].clone());
        church.buildings[1].purpose = Purpose::Church;
        church.buildings[1].style = Style::Spanish;
        church.buildings[1].ground_m = vec![0.6, 1.0, 3.2, 40.0];
        let back_again = BuiltTile::decode(&church.encode()).unwrap();
        let purposes = back_again.buildings.iter().map(|b| b.purpose);
        assert_eq!(
            purposes.collect::<Vec<_>>(),
            [Purpose::Other, Purpose::Church]
        );
        let styles = back_again.buildings.iter().map(|b| b.style);
        assert_eq!(styles.collect::<Vec<_>>(), [Style::Plain, Style::Spanish]);
        assert!(back_again.buildings[0].ground_m.is_empty());
        let ground = &back_again.buildings[1].ground_m;
        for (back, given) in ground.iter().zip([0.6, 1.0, 3.2, 25.5]) {
            assert!((back - given).abs() < 1e-4, "{ground:?}");
        }
        // Encoding what was decoded gives the same bytes: nothing drifts.
        assert_eq!(back.encode(), bytes);
    }

    #[test]
    fn a_version_one_tile_still_reads_and_has_no_places() {
        let mut tile = without_barriers();
        tile.places.clear();
        tile.standing.clear();
        let mut bytes = tile.encode();
        // Version 1 is the same bytes without the counts of places, of roads
        // there is more to say of, of what stands along them and of barriers,
        // poles and wires, and says 1 where this version says its own.
        assert_eq!(u32::from(bytes[4]), BUILT_TILE_FORMAT_VERSION);
        bytes[4] = 1;
        assert_eq!(bytes.split_off(bytes.len() - 10), [0; 10]);
        let back = BuiltTile::decode(&bytes).unwrap();
        assert!(back.places.is_empty());
        assert_eq!(back.buildings.len(), 1);
        bytes[4] = 100;
        assert!(matches!(
            BuiltTile::decode(&bytes),
            Err(BuiltTileError::Wire(WireError::UnsupportedVersion(100)))
        ));
    }

    #[test]
    fn a_version_two_tile_still_reads_and_every_road_goes_both_ways() {
        let mut tile = without_barriers();
        tile.standing.clear();
        let mut bytes = tile.encode();
        bytes[4] = 2;
        assert_eq!(bytes.split_off(bytes.len() - 10), [0; 10]);
        let back = BuiltTile::decode(&bytes).unwrap();
        assert_eq!(back.places.len(), 1);
        assert!(!back.roads[0].one_way && back.roads[0].bridges.is_empty());
    }

    #[test]
    fn a_version_three_tile_still_reads_with_nothing_on_the_map_along_it() {
        let mut tile = without_barriers();
        tile.roads[0].one_way = true;
        tile.standing.clear();
        let mut bytes = tile.encode();
        bytes[4] = 3;
        assert_eq!(bytes.split_off(bytes.len() - 7), [0; 7]);
        let back = BuiltTile::decode(&bytes).unwrap();
        assert!(back.roads[0].one_way && back.standing.is_empty());
    }

    #[test]
    fn a_version_four_tile_still_reads_with_no_barriers() {
        let mut bytes = without_barriers().encode();
        bytes[4] = 4;
        assert_eq!(bytes.split_off(bytes.len() - 7), [0; 7]);
        let back = BuiltTile::decode(&bytes).unwrap();
        assert!(back.barriers.is_empty() && back.standing.len() == 1);
    }

    #[test]
    fn a_street_keeps_its_crown_and_a_ring_its_roundabout() {
        let mut tile = sample();
        let points = tile.roads[0].points.len();
        tile.roads[0].width_m = 8.0;
        tile.roads[0].crowns = vec![0.02; points];
        tile.roads.push(tile.roads[0].clone());
        tile.roads[1].crowns.clear();
        let round = Round {
            center: tile.roads[0].points[1].point,
            radius_m: 9.5,
        };
        tile.roads[1].round = Some(round);
        let back = BuiltTile::decode(&tile.encode()).unwrap();
        let [street, ring] = [&back.roads[0], &back.roads[1]];
        assert_eq!((street.round, street.crowns.len()), (None, points));
        assert!(ring.crowns.is_empty());
        let kept = ring.round.unwrap();
        assert!((kept.radius_m - 9.5).abs() < 0.01);
        assert!((kept.center.latitude_deg - round.center.latitude_deg).abs() < 1e-6);
        // Highest in the middle, and nothing at the edges and beyond them.
        assert!((street.crown_m(0, 0.5, 0.0) - 0.08).abs() < 0.001);
        assert!((street.crown_m(0, 0.5, -2.0) - 0.04).abs() < 0.001);
        assert!(street.crown_m(0, 0.5, 4.0).abs() < 1e-9 && street.crown_m(0, 0.5, 6.0) == 0.0);
    }

    #[test]
    fn a_road_keeps_its_direction_and_its_bridges() {
        let mut tile = sample();
        tile.roads.push(tile.roads[0].clone());
        tile.roads[1].one_way = true;
        tile.roads[1].trains = Trains::Passengers;
        tile.roads[1].bridges = vec![(0, 1), (1, 2)];
        let back = BuiltTile::decode(&tile.encode()).unwrap();
        assert!(!back.roads[0].one_way && back.roads[0].bridges.is_empty());
        assert!(back.roads[1].one_way);
        assert_eq!(back.roads[0].trains, Trains::None);
        assert_eq!(back.roads[1].trains, Trains::Passengers);
        assert_eq!(back.roads[1].bridges, [(0, 1), (1, 2)]);
        assert!(back.roads[1].is_bridge(1) && !back.roads[1].is_bridge(2));
        // How it leans is kept to a hundredth, and only for one that does.
        tile.roads[1].leans = vec![0.254, -0.1, 7.0];
        let back = BuiltTile::decode(&tile.encode()).unwrap();
        assert!(back.roads[0].leans.is_empty());
        let apart = |(a, b): (&f32, f32)| (a - b).abs();
        let leans = back.roads[1].leans.iter().zip([0.25, -0.1, 1.0]);
        assert!(leans.map(apart).all(|apart| apart < 1e-4), "{back:?}");
        // A bridge to a point the road does not have is refused.
        tile.roads[1].bridges = vec![(1, 3)];
        assert_eq!(
            BuiltTile::decode(&tile.encode()),
            Err(BuiltTileError::BadRoad)
        );
    }

    #[test]
    fn a_place_without_a_wall_is_refused() {
        let mut tile = sample();
        tile.places[0].building = 5;
        assert_eq!(
            BuiltTile::decode(&tile.encode()),
            Err(BuiltTileError::BadPlace)
        );
        let mut tile = sample();
        tile.places[0].edge = 4;
        assert_eq!(
            BuiltTile::decode(&tile.encode()),
            Err(BuiltTileError::BadPlace)
        );
    }

    #[test]
    fn the_height_range_covers_everything() {
        let (low, high) = sample().height_range_m().unwrap();
        assert_eq!(low, 10.0);
        // The top of the tower that carries wires.
        assert!((high - 43.0).abs() < 1e-4);
        assert_eq!(BuiltTile::empty(sample_id()).height_range_m(), None);
        assert!(BuiltTile::empty(sample_id()).is_empty());
    }

    #[test]
    fn damaged_bytes_are_refused_without_panicking() {
        let bytes = sample().encode();
        assert!(BuiltTile::decode(b"OWTT").is_err());
        for cut in 0..bytes.len() {
            assert!(BuiltTile::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut wrong_version = bytes.clone();
        wrong_version[4] = 100;
        assert!(matches!(
            BuiltTile::decode(&wrong_version),
            Err(BuiltTileError::Wire(WireError::UnsupportedVersion(100)))
        ));
        // A count far larger than the bytes that follow must not allocate.
        let mut huge = bytes[..7].to_vec();
        huge.extend_from_slice(&[0xff, 0xff, 0xff, 0xff, 0x0f]);
        assert!(BuiltTile::decode(&huge).is_err());
    }

    #[test]
    fn a_building_left_out_keeps_the_others_numbers() {
        let mut tile = sample();
        let before = tile.clone();
        let corners = &tile.buildings[0].footprint;
        let share = 1.0 / corners.len() as f64;
        let middle = corners.iter().fold(GeoPoint::new(0.0, 0.0), |sum, corner| {
            GeoPoint::new(
                sum.longitude_deg + corner.longitude_deg * share,
                sum.latitude_deg + corner.latitude_deg * share,
            )
        });
        assert!(
            !tile.leave_out_building(middle, 1.0),
            "it is not that small"
        );
        assert_eq!(tile, before);
        assert!(tile.leave_out_building(middle, 1e6));
        assert_eq!(tile.buildings.len(), before.buildings.len());
        assert!(tile.buildings[0].footprint.is_empty());
        assert_eq!(tile.buildings[1..], before.buildings[1..]);
        assert!(!tile.leave_out_building(middle, 1e6), "it is gone already");
    }
}
