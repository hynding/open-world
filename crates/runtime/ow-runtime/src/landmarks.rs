//! Landmarks: places built by hand, in place of what the map has there.
//!
//! The map knows a landmark as an outline and a height. A
//! [`LandmarkModel`] is what it really looks like, made of pieces, and a
//! [`PlacedLandmark`] is one put down in the world. The viewer draws it and
//! the server makes it solid, so both are given the same list, and both
//! leave out of the tiles the blocks it stands in place of.

use crate::{GameSpot, PlacedWheel};
use ow_assembly::{Assembly, Piece, Ride};
use ow_built::{BuiltTile, GeoPoint};
use ow_destruction::{DamageBook, Material, ObjectKey, ObjectKind};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DQuat, DVec3, Quat, Transform, Vec3};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Damage to landmarks is kept by tiles this fine, which are not those of the
/// map or of wild plants, as pieces with numbers from `FIRST_PIECE` on, at
/// most `MOST_PIECES` for a landmark.
const KEPT_LEVEL: u8 = 18;
const FIRST_PIECE: u32 = 1 << 24;
const MOST_PIECES: u32 = 1 << 12;
/// Places that players put up have numbers past those of all other landmarks in a tile, so
/// many for each place.
const FIRST_PUT_UP: u32 = 1 << 12;
const THINGS_IN_PLACE: u32 = 1 << 8;
const _: () = assert!(ow_mods::MOST_PLACES <= THINGS_IN_PLACE as usize);

/// Where in the damage of the world the broken pieces of a landmark are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Kept {
    tile: TileId,
    first: u32,
}

impl Kept {
    /// Where those of each of some landmarks are, in their order.
    pub(crate) fn of(landmarks: &[PlacedLandmark]) -> Vec<Self> {
        let mut kept: Vec<Self> = Vec::with_capacity(landmarks.len());
        for landmark in landmarks {
            let foot = landmark.foot;
            let tile = TileId::containing(KEPT_LEVEL, foot.latitude_rad, foot.longitude_rad);
            let before = kept.iter().filter(|it| it.tile == tile).count() as u32;
            kept.push(Self {
                tile,
                first: FIRST_PIECE + before * MOST_PIECES,
            });
        }
        kept
    }

    /// Where those of a thing of a place that a player put up are, by the number of the place
    /// and its own there.
    pub(crate) fn of_put_up(foot: Geodetic, place: u32, thing: u32) -> Self {
        let slot = FIRST_PUT_UP + place * THINGS_IN_PLACE + thing;
        Self {
            tile: TileId::containing(KEPT_LEVEL, foot.latitude_rad, foot.longitude_rad),
            first: FIRST_PIECE + slot * MOST_PIECES,
        }
    }

    /// The record of a piece, by its place in [`LandmarkModel::pieces`].
    /// `None` for one past the most there are records for.
    pub(crate) fn record(self, piece: u32) -> Option<(TileId, ObjectKey)> {
        (piece < MOST_PIECES).then(|| {
            let key = ObjectKey::new(ObjectKind::Prop, self.first + piece);
            (self.tile, key)
        })
    }

    /// The pieces with a record, each with whether it is gone.
    pub(crate) fn recorded(self, book: &DamageBook) -> impl Iterator<Item = (u32, bool)> + '_ {
        let things = book.tile(self.tile).into_iter().flat_map(|it| it.iter());
        things
            .filter(|(key, _)| key.kind == ObjectKind::Prop)
            .filter_map(move |(key, condition)| {
                let piece = key.index.checked_sub(self.first)?;
                (piece < MOST_PIECES).then(|| (piece, condition.is_destroyed()))
            })
    }

    /// The pieces that are gone.
    pub(crate) fn lost(self, book: &DamageBook) -> BTreeSet<u32> {
        self.recorded(book)
            .filter_map(|(piece, is_gone)| is_gone.then_some(piece))
            .collect()
    }
}

/// A block of the map that something stands in place of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cleared {
    /// A point inside its outline.
    pub at: GeoPoint,
    /// A block that covers more than this is not the one meant, in square
    /// metres.
    pub most_m2: f64,
    /// The fences that lie wholly this near go with it, in metres.
    pub fences_m: f64,
}

impl Cleared {
    /// The smallest block under a place, if it covers no more than
    /// `most_m2` square metres.
    pub fn at(place: Geodetic, most_m2: f64) -> Self {
        Self {
            at: GeoPoint::new(
                place.longitude_rad.to_degrees(),
                place.latitude_rad.to_degrees(),
            ),
            most_m2,
            fences_m: 0.0,
        }
    }

    /// With the fences that lie wholly within `fences_m` metres.
    pub fn with_fences(self, fences_m: f64) -> Self {
        Self { fences_m, ..self }
    }
}

/// Fewer metres than there are to a degree, north or east, anywhere that people build.
const LEAST_METRES_PER_DEGREE: f64 = 20_000.0;

/// Leaves blocks out of a tile.
pub(crate) fn make_room(tile: &mut BuiltTile, cleared: &[Cleared]) {
    // Most are of other tiles, and to look for each among all the buildings takes long.
    let walls = tile.buildings.iter().flat_map(|one| &one.footprint);
    let fences = tile.barriers.iter().flat_map(|one| &one.points);
    let (mut low, mut high) = ([f64::MAX; 2], [f64::MIN; 2]);
    for point in walls.chain(fences.map(|point| &point.point)) {
        low = [
            low[0].min(point.longitude_deg),
            low[1].min(point.latitude_deg),
        ];
        high = [
            high[0].max(point.longitude_deg),
            high[1].max(point.latitude_deg),
        ];
    }
    let may_be_here = |block: &Cleared| {
        // Its fences may stand in the tile where it does not.
        let aside_deg = block.fences_m / LEAST_METRES_PER_DEGREE;
        let (east, north) = (block.at.longitude_deg, block.at.latitude_deg);
        (low[0] - aside_deg..=high[0] + aside_deg).contains(&east)
            && (low[1] - aside_deg..=high[1] + aside_deg).contains(&north)
    };
    for block in cleared.iter().filter(|block| may_be_here(block)) {
        tile.leave_out_building(block.at, block.most_m2);
        if block.fences_m > 0.0 {
            tile.leave_out_fences(block.at, block.fences_m);
        }
    }
}

/// A landmark in place of a block larger than this, in square metres, is open to the sky within,
/// as a stadium is.
const OPEN_FROM_M2: f64 = 40_000.0;
/// How far round its middle it reaches, as a share of the side of a square as large: it is
/// longer than it is wide.
const OPEN_REACH: f64 = 0.6;

/// Where nothing wild grows, since a landmark stands there that is open above: the middle of
/// each, and how far round it in metres. Within any other what grows is under its floors.
pub(crate) fn bare_within(landmarks: &[PlacedLandmark]) -> Vec<(Geodetic, f64)> {
    let largest_m2 = |landmark: &PlacedLandmark| {
        let blocks = landmark.cleared.iter().map(|block| block.most_m2);
        blocks.fold(0.0, f64::max)
    };
    landmarks
        .iter()
        .map(|landmark| (landmark.foot, largest_m2(landmark)))
        .filter(|(_, block_m2)| *block_m2 > OPEN_FROM_M2)
        .map(|(foot, block_m2)| (foot, block_m2.sqrt() * OPEN_REACH))
        .collect()
}

/// The blocks of the map that wheels and landmarks stand in place of.
pub(crate) fn cleared_by(wheels: &[PlacedWheel], landmarks: &[PlacedLandmark]) -> Vec<Cleared> {
    wheels
        .iter()
        .map(PlacedWheel::cleared)
        .chain(landmarks.iter().flat_map(|it| it.cleared.iter().copied()))
        .collect()
}

/// A room of a landmark that people can walk into: a box by the landmark's
/// own axes, in metres. The model has its walls; this says what is indoors,
/// for what is heard there, and lights it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Room {
    /// The corner with the least of each of X, Y and Z.
    pub low: Vec3,
    /// The corner with the most of each.
    pub high: Vec3,
    /// The lights in it, on whenever there is power. By day the light of
    /// the windows comes from the same places and is much stronger.
    pub lights: Vec<RoomLight>,
}

/// A light in a room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoomLight {
    /// Where it hangs, by the landmark's own axes, in metres.
    pub at: Vec3,
    /// How strong it is, in lumens.
    pub lumens: f32,
    /// How far it reaches, in metres.
    pub reach_m: f32,
}

/// What a landmark is made of. Its own axes have Y up from the ground, its
/// front looks along -Z, and +X is on the right of someone looking out from
/// the front.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LandmarkModel {
    /// What stands still.
    pub assembly: Assembly,
    /// The rides that run on it: trains, carousels and drop towers.
    pub rides: Vec<Ride>,
    /// The rooms people can walk into.
    pub rooms: Vec<Room>,
    /// The flags that fly from its poles.
    pub flags: Vec<Flag>,
    /// What its pieces are made of, which says how hard they are to break.
    /// One of `None` cannot be broken.
    pub made_of: Option<Material>,
    /// The numbers of the pieces that are only seen until what is shown in
    /// their place has come: the solids inside a model from a file.
    pub unseen: BTreeSet<u32>,
    /// The games that can be played on it, and where prizes are given for tickets.
    pub games: Vec<GameSpot>,
}

/// What a flag looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagKind {
    /// The lifeguards': green, yellow or red by how high the surf is, by day.
    Surf,
    /// The country's.
    Country,
    /// California's, with its bear.
    State,
}

/// A flag on a pole of a landmark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flag {
    /// Where its upper corner is held, by the landmark's own axes, in metres.
    pub at: Vec3,
    /// How long it is from the pole to its free end, in metres.
    pub long_m: f32,
    /// How high it is along the pole, in metres.
    pub high_m: f32,
    /// What it looks like.
    pub kind: FlagKind,
}

impl LandmarkModel {
    /// Every piece that stands still, where it is on the landmark.
    pub fn pieces(&self) -> Vec<Piece> {
        self.assembly
            .parts()
            .iter()
            .zip(self.assembly.placed(&[]))
            .flat_map(|(part, placed)| {
                part.pieces
                    .iter()
                    .map(move |piece| piece.carried(placed.at, placed.rotation))
            })
            .collect()
    }

    /// How far its furthest piece reaches from its foot, in metres.
    pub fn reach_m(&self) -> f32 {
        self.pieces()
            .iter()
            .map(|piece| piece.center.length() + piece.extent_m() * 0.5)
            .fold(0.0, f32::max)
    }
}

/// A landmark and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedLandmark {
    /// What it is called.
    pub name: String,
    /// The ground under its middle.
    pub foot: Geodetic,
    /// The compass direction its front looks, in radians.
    pub facing_rad: f64,
    /// What it is made of. Landmarks that are alike share one model.
    pub model: Arc<LandmarkModel>,
    /// The blocks of the map it stands in place of.
    pub cleared: Vec<Cleared>,
}

impl PlacedLandmark {
    /// Where something is in the world, given where it is on the model in
    /// metres and how it is turned there.
    pub fn place(&self, at: Vec3, rotation: Quat) -> Transform {
        let frame = LocalFrame::at(self.foot);
        let turn = frame.orientation() * DQuat::from_rotation_y(-self.facing_rad);
        Transform::from_translation(frame.origin + turn.rotate(at.as_dvec3()))
            .with_rotation(turn.as_quat() * rotation)
    }

    /// Where a place in Earth-centred metres is by the landmark's own axes,
    /// in metres.
    pub fn local(&self, world: DVec3) -> Vec3 {
        let frame = LocalFrame::at(self.foot);
        let turn = frame.orientation() * DQuat::from_rotation_y(-self.facing_rad);
        turn.inverse().rotate(world - frame.origin).as_vec3()
    }

    /// Whether a place in Earth-centred metres is in one of its rooms.
    pub(crate) fn has_indoors(&self, world: DVec3) -> bool {
        let at = self.local(world);
        self.model.rooms.iter().any(|room| {
            let (low, high) = (room.low, room.high);
            (low.x..high.x).contains(&at.x)
                && (low.y..high.y).contains(&at.y)
                && (low.z..high.z).contains(&at.z)
        })
    }

    /// The corners of the floor of each room in turn, in Earth-centred
    /// metres, and how high the room is over them, in metres.
    pub(crate) fn rooms(&self) -> impl Iterator<Item = ([DVec3; 4], f64)> {
        self.model.rooms.iter().map(|room| {
            let (low, high) = (room.low, room.high);
            let corners = [
                (low.x, low.z),
                (high.x, low.z),
                (high.x, high.z),
                (low.x, high.z),
            ]
            .map(|(x, z)| {
                self.place(Vec3::new(x, low.y, z), Quat::IDENTITY)
                    .translation
            });
            (corners, f64::from(high.y - low.y))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_assembly::{Connection, Part};
    use std::f64::consts::FRAC_PI_2;

    fn part(on: Option<usize>, at: Vec3) -> Part {
        Part {
            name: String::new(),
            on,
            at,
            connection: Connection::Fixed,
            pieces: vec![Piece::block(Vec3::Y, Vec3::ONE, [1.0; 4])],
        }
    }

    #[test]
    fn nothing_wild_grows_within_a_stadium() {
        let foot = Geodetic::from_degrees(34.0, -118.5, 20.0);
        let placed = |most_m2: f64| PlacedLandmark {
            name: String::new(),
            foot,
            facing_rad: 0.0,
            model: Arc::new(LandmarkModel {
                assembly: Assembly::new(vec![part(None, Vec3::ZERO)]).unwrap(),
                rides: Vec::new(),
                rooms: Vec::new(),
                flags: Vec::new(),
                made_of: None,
                unseen: BTreeSet::new(),
                games: Vec::new(),
            }),
            cleared: vec![Cleared::at(foot, 90.0), Cleared::at(foot, most_m2)],
        };
        assert_eq!(
            bare_within(&[placed(900.0), placed(62_500.0)]),
            [(foot, 150.0)]
        );
    }

    #[test]
    fn blocks_of_other_tiles_are_passed_over_and_none_of_this_one() {
        let id = ow_geo::TileId::containing(15, 34.0_f64.to_radians(), -118.5_f64.to_radians());
        let point = |east: f64, north: f64| GeoPoint {
            longitude_deg: -118.5 + east * 1e-4,
            latitude_deg: 34.0 + north * 1e-4,
        };
        let square = |east: f64, north: f64| -> Vec<GeoPoint> {
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .map(|(aside, on)| point(east + aside, north + on))
                .to_vec()
        };
        let mut tile = BuiltTile::empty(id);
        tile.buildings.extend((0..6).map(|n| ow_built::Building {
            footprint: square(f64::from(n) * 2.0, f64::from(n)),
            base_m: 0.0,
            height_m: 5.0,
            roof: ow_built::Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200; 3],
            roof_color: [90; 3],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        }));
        tile.barriers.push(ow_built::Barrier {
            kind: ow_built::BarrierKind::Fence,
            points: [point(0.0, 8.0), point(1.0, 8.0)]
                .map(|point| ow_built::RoadPoint {
                    point,
                    height_m: 0.0,
                })
                .to_vec(),
            height_m: 1.5,
        });
        for (east, north, fences_m) in [
            (0.5, 0.5, 0.0),
            (10.5, 5.5, 0.0),
            (0.5, 9.0, 40.0),
            (400.0, 0.0, 40.0),
            (0.0, -400.0, 40.0),
        ] {
            let block = Cleared {
                at: point(east, north),
                most_m2: 1e6,
                fences_m,
            };
            let (mut ours, mut each) = (tile.clone(), tile.clone());
            make_room(&mut ours, &[block]);
            each.leave_out_building(block.at, block.most_m2);
            each.leave_out_fences(block.at, block.fences_m);
            assert!(ours == each, "{block:?}");
            assert_eq!(ours == tile, east.abs().max(north.abs()) > 100.0);
        }
    }

    #[test]
    fn a_front_that_faces_east_looks_east() {
        let landmark = PlacedLandmark {
            name: "Test".to_owned(),
            foot: Geodetic::from_degrees(34.0, -118.5, 7.0),
            facing_rad: FRAC_PI_2,
            model: Arc::default(),
            cleared: Vec::new(),
        };
        let frame = LocalFrame::at(landmark.foot);
        let front = frame.to_local(landmark.place(-Vec3::Z * 5.0, Quat::IDENTITY).translation);
        assert!((front.x - 5.0).abs() < 1e-5, "{front:?}");
        let back = landmark.local(
            landmark
                .place(Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY)
                .translation,
        );
        assert!(back.distance(Vec3::new(1.0, 2.0, 3.0)) < 1e-3, "{back:?}");
        // Someone looking out east has the south on their right.
        let right = frame.to_local(landmark.place(Vec3::X * 5.0, Quat::IDENTITY).translation);
        assert!((right.z - 5.0).abs() < 1e-5, "{right:?}");
    }

    #[test]
    fn pieces_are_carried_with_their_parts() {
        let model = LandmarkModel {
            assembly: Assembly::new(vec![part(None, Vec3::X), part(Some(0), Vec3::X * 2.0)])
                .unwrap(),
            rides: Vec::new(),
            rooms: Vec::new(),
            flags: Vec::new(),
            made_of: None,
            ..LandmarkModel::default()
        };
        let pieces = model.pieces();
        assert_eq!(pieces[1].center, Vec3::new(3.0, 1.0, 0.0));
        assert!((model.reach_m() - (10.0_f32.sqrt() + 0.5)).abs() < 1e-5);
    }

    #[test]
    fn landmarks_side_by_side_keep_their_broken_pieces_apart() {
        let landmark = PlacedLandmark {
            name: "Test".to_owned(),
            foot: Geodetic::from_degrees(34.0, -118.5, 7.0),
            facing_rad: 0.0,
            model: Arc::default(),
            cleared: Vec::new(),
        };
        let kept = Kept::of(&[landmark.clone(), landmark]);
        let mut book = DamageBook::new();
        let mut condition = ow_destruction::Condition::AS_BUILT;
        condition.hit(1.0);
        let (tile, key) = kept[1].record(5).unwrap();
        book.set(tile, key, condition);
        assert!(kept[0].lost(&book).is_empty());
        assert_eq!(kept[1].lost(&book), BTreeSet::from([5]));
        assert_eq!(kept[1].record(MOST_PIECES), None);
    }
}
