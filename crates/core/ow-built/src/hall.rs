//! Buildings that people walk into to do something there: offices, banks, clinics, churches,
//! libraries, galleries, gyms, hotels, schools, salons and fire stations.
//!
//! The map says which building is one and nothing of its inside, so that is ours: rooms as a
//! house has them behind a door that always stands open, with what belongs in them set out from
//! the door inwards. The same tile gives the same rooms to everybody.

use crate::bays::{bays_beside, bays_taken};
use crate::ceilings::Under;
use crate::entrance::{Doorway, OpenDoors, add_block};
use crate::goods::{Gone, MOST_FURNITURE};
use crate::home::{Home, MOST_ROOM_M, sides};
use crate::interior::{Standing, touch};
use crate::lettering::letters;
use crate::machines::{Machine, runs};
use crate::mesh::{
    BuiltMesh, FLOOR_LIFT_M, OPEN_DOOR, Site, WALL_THICKNESS_M, door_in_wall, is_reversed, linear,
    local_corners,
};
use crate::on_tops::{on_top_of, read_on_top_of};
use crate::own_walls::add_nave_inside;
use crate::paint::PAINT_FROM_LEVEL;
use crate::ruin::is_fallen;
use crate::tile::{BuiltTile, Place, Purpose};
use ow_math::polygon::holds_point;
use ow_math::{DVec3, SeededRng, hypot};
use ow_props::Prop;

mod rarer;

/// A place, or a way, in metres east and north, or to the right of a door and in from it.
type Plan = (f64, f64);

/// The bit of the kind of a [`Place`] that says it is a hall and no shop.
const IS_HALL: u8 = 0x80;
/// Where in the kind of a hall its size is, and the most that can be.
const SIZE_FROM_BIT: u8 = 4;
const MOST_SIZE: u8 = 7;
/// How deep the rooms of the smallest hall go from its door and how far to either side of it,
/// and how much more of each there is for each size, in metres.
const DEEP_M: Plan = (8.0, 2.0);
const ASIDE_M: Plan = (6.0, 1.0);

/// The room kept free behind the door: to either side and in from it, in metres.
const DOORWAY_M: Plan = (1.0, 2.2);
/// How far things keep from the walls of a room, what stands against one keeps, and how far
/// they keep from stairs, in metres.
const FROM_WALL_M: f64 = 0.13;
const AT_WALL_M: f64 = 0.02;
const FROM_STAIRS_M: f64 = 0.4;
/// How far things along a wall keep from its ends, in metres.
const FROM_CORNER_M: f64 = 0.35;
/// How far in from a window nothing high stands, in metres.
const FROM_WINDOW_M: f64 = 0.3;
/// The most things in one room.
const MOST_PIECES: usize = 84;
/// How wide the way is that is left to every side of a large thing, in metres.
const WALK_BY_M: f64 = 1.2;
/// Where the desk by the door is: how far to the right and in, in metres, and how far behind
/// its middle whoever works there stands, and before it whoever asks.
const DESK_AT_M: Plan = (2.4, 3.4);
const BEHIND_DESK_M: f64 = 0.75;
const BEFORE_DESK_M: f64 = 0.9;
/// How high the room of a fire station is at most, in metres: its doors lie under the ceiling
/// while they are open.
const STATION_ROOM_M: f64 = 4.8;
/// How far from the far wall an altar is, in metres.
const ALTAR_M: f64 = 1.75;

/// The frame round the door: how wide, and how far it stands out, in metres.
const FRAME_M: Plan = (0.14, 0.06);
const FRAME_COLOR: [u8; 3] = [60, 60, 64];
/// The sign over the door: how far over the door its foot is, how high it is, how far it
/// stands out, how high its letters are, and how much longer than its words it is, in metres.
const SIGN_OVER_M: f64 = 0.22;
const SIGN_M: Plan = (0.5, 0.07);
const LETTER_M: f64 = 0.27;
const SIGN_MORE_M: f64 = 0.5;
/// The longest a sign is, and how far it keeps from the ends of its wall, in metres.
const SIGN_LONGEST_M: f64 = 7.0;
const SIGN_FROM_END_M: f64 = 0.15;
const PAINT_OUT_M: f64 = 0.012;
const SIGN_LETTERS: [u8; 3] = [246, 242, 230];

/// How far from a seat a place to stand is looked for and how far apart those places are, and
/// how much room somebody who stands there has to every side, in metres.
const STANDS_WITHIN_M: f64 = 2.6;
const STANDS_EVERY_M: f64 = 0.25;
const STANDS_ROOM_M: f64 = 0.3;

/// What whoever works in a hall stands at: the first of these there is.
const WORKS_AT: [Prop; 3] = [Prop::Reception, Prop::Altar, Prop::Blackboard];

/// Sets the colours in a hall apart from its name, which is made from the same number.
const COLOR_SEED: u64 = 0x4A11_C010;
/// The same for what lies on its tables and desks.
const ON_TOPS_SEED: u64 = 0x4A11_7095;

/// What a building that people walk into is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hall {
    /// Desks with screens.
    Office,
    /// A counter with a queue before it.
    Bank,
    /// Beds, and somebody who sees to wounds.
    Clinic,
    /// Pews before an altar.
    Church,
    /// Shelves of books and tables to read at.
    Library,
    /// Pictures on the walls.
    Gallery,
    /// Machines to run on, and weights.
    Gym,
    /// A lobby.
    Hotel,
    /// Classrooms.
    School,
    /// Chairs before mirrors.
    Salon,
    /// Bays for a fire engine and an ambulance, and the gear of the crew.
    FireStation,
}

impl Hall {
    /// All of them, in the order of the numbers tiles store.
    pub const ALL: [Self; 11] = [
        Self::Office,
        Self::Bank,
        Self::Clinic,
        Self::Church,
        Self::Library,
        Self::Gallery,
        Self::Gym,
        Self::Hotel,
        Self::School,
        Self::Salon,
        Self::FireStation,
    ];

    /// What a [`Place`] stores as its kind for this hall in rooms of a size from 0 to
    /// [`Hall::SIZES`], which is not among them.
    pub fn kind(self, size: u8) -> u8 {
        let number = Self::ALL.iter().position(|hall| *hall == self).unwrap_or(0) as u8;
        IS_HALL | (size.min(MOST_SIZE) << SIZE_FROM_BIT) | number
    }

    /// How many sizes of rooms there are.
    pub const SIZES: u8 = MOST_SIZE + 1;

    /// What the kind of a [`Place`] says, or `None` for a shop.
    pub fn of_kind(kind: u8) -> Option<Self> {
        (kind & IS_HALL != 0)
            .then(|| Self::ALL.get(usize::from(kind & 0xF)).copied())
            .flatten()
    }

    /// What people call one.
    pub fn title(self) -> &'static str {
        match self {
            Self::Office => "office",
            Self::Bank => "bank",
            Self::Clinic => "clinic",
            Self::Church => "church",
            Self::Library => "library",
            Self::Gallery => "gallery",
            Self::Gym => "gym",
            Self::Hotel => "hotel",
            Self::School => "school",
            Self::Salon => "hair salon",
            Self::FireStation => "fire station",
        }
    }

    /// An invented name for one. The same seed always gives the same name. A fire station has a
    /// number instead, which is its seed.
    pub fn name(self, seed: u32) -> String {
        const FIRST: [&str; 12] = [
            "Pacific",
            "Harbor",
            "Sycamore",
            "Seaside",
            "Palm",
            "Canyon",
            "Lighthouse",
            "Bluff",
            "Coral",
            "Sunset",
            "Eucalyptus",
            "Pelican",
        ];
        if self == Self::FireStation {
            return format!("Fire Station {}", seed % 1000);
        }
        let mut rng = SeededRng::new(u64::from(seed));
        let first = FIRST[rng.index(FIRST.len())];
        let endings: &[&str] = match self {
            Self::Office => &["Partners", "Associates", "Design Studio"],
            Self::Bank => &["Savings Bank", "Credit Union", "Trust"],
            Self::Clinic => &["Clinic", "Medical Center", "Family Health"],
            Self::Church => &["Chapel", "Community Church", "Church"],
            Self::Library => &["Library", "Reading Room"],
            Self::Gallery => &["Gallery", "Art Rooms", "Museum of Art"],
            Self::Gym => &["Gym", "Fitness", "Strength Club"],
            Self::Hotel => &["Hotel", "Inn", "House Hotel"],
            Self::School => &["School", "Academy", "Learning Center"],
            Self::Salon => &["Hair Salon", "Barbers", "Hair Studio"],
            Self::FireStation => &["Fire Station"],
        };
        let ending = endings[rng.index(endings.len())];
        format!("{first} {ending}")
    }

    /// How many storeys of it are walked in at most.
    fn most_levels(self) -> usize {
        match self {
            Self::Office => 3,
            Self::Clinic | Self::Library | Self::Gallery | Self::Gym | Self::School => 2,
            Self::Bank | Self::Church | Self::Hotel | Self::Salon | Self::FireStation => 1,
        }
    }

    /// The colour of its floors, as sRGB.
    pub(crate) fn floor_color(self) -> [u8; 3] {
        match self {
            Self::Office => [112, 118, 126],
            Self::Bank | Self::Hotel => [186, 176, 158],
            Self::Clinic => [188, 198, 198],
            Self::Church | Self::Library => [128, 96, 68],
            Self::Gallery => [172, 148, 118],
            Self::Gym => [76, 80, 86],
            Self::School => [164, 148, 118],
            Self::Salon => [198, 192, 184],
            Self::FireStation => [146, 146, 142],
        }
    }

    /// The colour of its sign, as sRGB.
    fn sign_color(self) -> [u8; 3] {
        match self {
            Self::Office => [48, 58, 74],
            Self::Bank => [24, 70, 62],
            Self::Clinic => [28, 92, 128],
            Self::Church => [92, 66, 44],
            Self::Library => [104, 48, 44],
            Self::Gallery => [38, 38, 42],
            Self::Gym => [150, 56, 34],
            Self::Hotel => [78, 48, 78],
            Self::School => [52, 88, 54],
            Self::Salon => [132, 58, 92],
            Self::FireStation => [150, 28, 24],
        }
    }
}

impl Place {
    /// What hall it is, or `None` for a shop.
    pub fn hall(&self) -> Option<Hall> {
        Hall::of_kind(self.kind)
    }

    /// Whether it is a shop, with windows for its goods, and no hall.
    pub(crate) fn is_shop(&self) -> bool {
        self.kind & IS_HALL == 0
    }
}

/// How deep the rooms of a hall of this size go from its door, and how far to either side of
/// it, in metres.
pub fn hall_room_m(size: u8) -> (f64, f64) {
    let size = f64::from(size.min(MOST_SIZE));
    (DEEP_M.0 + DEEP_M.1 * size, ASIDE_M.0 + ASIDE_M.1 * size)
}

/// A hall behind a doorway.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HallIn {
    pub(crate) hall: Hall,
    pub(crate) seed: u32,
    /// The furniture that has been knocked over or carried off.
    pub(crate) gone: Gone,
}

impl HallIn {
    /// How many storeys are walked in at most.
    pub(crate) fn most_levels(self) -> usize {
        self.hall.most_levels()
    }

    /// The most its highest room goes up, in metres. That of a church goes up to its roof.
    pub(crate) fn most_room_m(self) -> f64 {
        match self.hall {
            Hall::Church => f64::INFINITY,
            Hall::FireStation => STATION_ROOM_M,
            _ => MOST_ROOM_M,
        }
    }
}

/// The doorway of a hall in the wall of a building with these corners as the tile has them,
/// or `None` where there is no room for one.
pub(crate) fn doorway_of(
    place: &Place,
    stored: &[Plan],
    reversed: bool,
    (base_m, height_m): (f64, f64),
) -> Option<Doorway> {
    let hall = place.hall()?;
    let door = door_in_wall(stored, place)?;
    let count = stored.len();
    let edge = usize::from(place.edge);
    let (wall, middle_m) = if reversed {
        ((2 * count - 2 - edge) % count, door.length - door.middle)
    } else {
        (edge, door.middle)
    };
    let foot_m = f64::from(place.floor_m) - base_m;
    let top_m = foot_m + crate::mesh::DOOR_HEIGHT_M;
    if foot_m.is_nan() || foot_m < 0.0 || top_m + FRAME_M.0 > height_m {
        return None;
    }
    let half_m = door.width / 2.0;
    let (deep_m, aside_m) = hall_room_m((place.kind >> SIZE_FROM_BIT) & MOST_SIZE);
    Some(Doorway {
        garage: None,
        bays: None,
        is_flat: false,
        flats: None,
        wall,
        hole: (middle_m - half_m, middle_m + half_m, foot_m, top_m),
        deep_m,
        aside_m,
        hall: Some(HallIn {
            hall,
            seed: place.seed,
            gone: Gone::default(),
        }),
    })
}

/// One thing in a room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Piece {
    prop: Prop,
    /// Its main colour, as sRGB.
    color: [u8; 3],
    /// The middle of its foot, and one metre to its front, east and north.
    at: Plan,
    front: Plan,
    /// Whether it is no longer there.
    is_gone: bool,
}

impl Piece {
    /// The place so far to its right, seen from behind it, and so far to its front.
    fn beside(&self, right_m: f64, ahead_m: f64) -> Plan {
        let right = (self.front.1, -self.front.0);
        (
            self.at.0 + right.0 * right_m + self.front.0 * ahead_m,
            self.at.1 + right.1 * right_m + self.front.1 * ahead_m,
        )
    }

    /// Its corners, or those of a place so much wider on every side.
    fn ring(&self, more_m: f64) -> Standing {
        let size = self.prop.size_m();
        let half = (
            f64::from(size.x) * 0.5 + more_m,
            f64::from(size.z) * 0.5 + more_m,
        );
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y): Plan| self.beside(x * half.0, y * half.1))
    }

    /// How high it stops people, in metres, or `None` for what hangs on a wall.
    fn solid_up_m(&self) -> Option<f64> {
        match self.prop {
            prop if hangs(prop) || prop.is_flat() => None,
            Prop::HospitalBed => Some(0.6),
            Prop::TableForTwo => Some(0.76),
            Prop::Pew
            | Prop::WaitingBench
            | Prop::Armchair
            | Prop::WingChair
            | Prop::RowOfJoinedSeats
            | Prop::ButtonedBench
            | Prop::ChairLikeAnEgg
            | Prop::ChairWithAReadingLamp
            | Prop::HighBackedPair
            | Prop::BeanbagsInARing
            | Prop::BishopsChair
            | Prop::GymBenchWithTowels
            | Prop::LoveSeatInVelvet
            | Prop::ChairsUnderHoods
            | Prop::CrewRecliners => Some(0.5),
            prop => Some(f64::from(prop.size_m().y)),
        }
    }

    /// Where people sit on it: to its right and to its front, in metres, which way they look as
    /// a way to its right and to its front, and how high the seat is.
    fn seats(&self) -> &'static [(Plan, Plan, f64)] {
        const AHEAD: Plan = (0.0, 1.0);
        const BACK: Plan = (0.0, -1.0);
        const RIGHT: Plan = (1.0, 0.0);
        const LEFT: Plan = (-1.0, 0.0);
        match self.prop {
            Prop::Pew => &[((-0.45, 0.05), AHEAD, 0.45), ((0.45, 0.05), AHEAD, 0.45)],
            Prop::WaitingBench => &[
                ((-0.55, 0.05), AHEAD, 0.45),
                ((0.0, 0.05), AHEAD, 0.45),
                ((0.55, 0.05), AHEAD, 0.45),
            ],
            Prop::Workplace => &[((0.0, -0.36), AHEAD, 0.47)],
            Prop::SchoolDesk => &[((0.0, -0.28), AHEAD, 0.44)],
            Prop::TableForTwo => &[
                ((-0.66, 0.0), (1.0, 0.0), 0.45),
                ((0.66, 0.0), (-1.0, 0.0), 0.45),
            ],
            Prop::Armchair | Prop::WingChair => &[((0.0, 0.05), AHEAD, 0.44)],
            Prop::Couch => &[((-0.42, 0.05), AHEAD, 0.44), ((0.42, 0.05), AHEAD, 0.44)],
            Prop::BarberChair => &[((0.0, 0.0), AHEAD, 0.55)],
            Prop::RowOfJoinedSeats => &[
                ((-0.57, 0.05), AHEAD, 0.45),
                ((0.0, 0.05), AHEAD, 0.45),
                ((0.57, 0.05), AHEAD, 0.45),
            ],
            Prop::ButtonedBench => &[((-0.42, 0.05), AHEAD, 0.45), ((0.42, 0.05), AHEAD, 0.45)],
            Prop::ChairLikeAnEgg => &[((0.0, 0.05), AHEAD, 0.46)],
            Prop::ChairWithAReadingLamp => &[((0.0, 0.05), AHEAD, 0.45)],
            Prop::HighBackedPair => &[((-0.66, 0.0), RIGHT, 0.44), ((0.66, 0.0), LEFT, 0.44)],
            Prop::BishopsChair => &[((0.0, 0.05), AHEAD, 0.51)],
            Prop::GymBenchWithTowels => &[((0.0, 0.0), AHEAD, 0.46)],
            Prop::LoveSeatInVelvet => &[((-0.38, 0.0), AHEAD, 0.45), ((0.38, 0.0), BACK, 0.45)],
            Prop::ChairsUnderHoods => &[((-0.42, 0.05), AHEAD, 0.49), ((0.42, 0.05), AHEAD, 0.49)],
            Prop::CrewRecliners => &[((-0.46, 0.05), AHEAD, 0.48), ((0.46, 0.05), AHEAD, 0.48)],
            Prop::StoolsAtATallDesk => &[((-0.36, 0.3), BACK, 0.72), ((0.36, 0.3), BACK, 0.72)],
            _ => &[],
        }
    }
}

/// Whether it hangs on a wall, where nobody walks into it.
fn hangs(prop: Prop) -> bool {
    matches!(
        prop,
        Prop::Painting
            | Prop::Blackboard
            | Prop::NoticeBoard
            | Prop::WorldMap
            | Prop::PierPicture
            | Prop::Portrait
            | Prop::ShapesPicture
            | Prop::RoundMirror
            | Prop::MenuBoard
            | Prop::EyeChart
            | Prop::HymnBoard
            | Prop::KeyCabinet
            | Prop::Defibrillator
            | Prop::SunMirror
            | Prop::ThreePictures
            | Prop::Tapestry
            | Prop::Calendar
            | Prop::ButterflyCase
    )
}

const WOOD: [[u8; 3]; 3] = [[134, 92, 58], [166, 124, 82], [98, 68, 48]];
const PALE_WOOD: [[u8; 3]; 3] = [[196, 164, 122], [208, 198, 180], [172, 138, 98]];
const CLOTH: [[u8; 3]; 4] = [[52, 84, 112], [124, 58, 52], [74, 98, 78], [96, 92, 100]];
const CLEAN: [[u8; 3]; 2] = [[226, 232, 234], [198, 218, 222]];
const PLANT: [u8; 3] = [68, 118, 62];
const METAL: [[u8; 3]; 3] = [[118, 124, 130], [84, 92, 104], [168, 170, 168]];
const RED: [[u8; 3]; 1] = [[178, 34, 30]];
const DARK: [[u8; 3]; 2] = [[52, 56, 62], [74, 80, 88]];
const STONE: [[u8; 3]; 2] = [[186, 180, 168], [150, 144, 136]];
const PAPER: [[u8; 3]; 3] = [[196, 78, 60], [62, 108, 122], [214, 162, 74]];
const BRONZE: [[u8; 3]; 3] = [[132, 98, 58], [92, 108, 102], [58, 60, 66]];

/// One room as things are put into it.
struct Room<'a> {
    outline: &'a [Plan],
    /// The middle of the door of the building and one metre in from it.
    door: Plan,
    inward: Plan,
    /// What nothing may stand on, what nothing high may stand before, and whether the door is in
    /// this room.
    stairs: &'a [Standing],
    windows: Vec<Standing>,
    has_door: bool,
    pieces: Vec<Piece>,
    rng: SeededRng,
}

impl Room<'_> {
    /// The place so far to the right of the door and in from it, for whoever comes in.
    fn at(&self, (right_m, in_m): Plan) -> Plan {
        let right = (self.inward.1, -self.inward.0);
        (
            self.door.0 + right.0 * right_m + self.inward.0 * in_m,
            self.door.1 + right.1 * right_m + self.inward.1 * in_m,
        )
    }

    fn pick(&mut self, colors: &[[u8; 3]]) -> [u8; 3] {
        let index = self.rng.index(colors.len().max(1));
        colors.get(index).copied().unwrap_or(PLANT)
    }

    /// How far the room goes to the left and to the right of the door, and in from it, straight
    /// ahead, in metres.
    fn reach(&self) -> ((f64, f64), f64) {
        let mut aside = (0.0_f64, 0.0_f64);
        let mut deep_m = 0.0_f64;
        for corner in self.outline {
            let off = (corner.0 - self.door.0, corner.1 - self.door.1);
            let right_m = off.0 * self.inward.1 - off.1 * self.inward.0;
            aside = (aside.0.min(right_m), aside.1.max(right_m));
            deep_m = deep_m.max(off.0 * self.inward.0 + off.1 * self.inward.1);
        }
        (aside, deep_m)
    }

    /// Whether something has room where it is, with `beside_m` round it to other things.
    fn has_room(&self, piece: &Piece, beside_m: f64) -> bool {
        let wide = piece.ring(FROM_WALL_M);
        let is_inside = wide.iter().all(|corner| holds_point(self.outline, *corner));
        let own = piece.ring(0.0);
        let from_door = [
            (-DOORWAY_M.0, 0.0),
            (DOORWAY_M.0, 0.0),
            (DOORWAY_M.0, DOORWAY_M.1),
            (-DOORWAY_M.0, DOORWAY_M.1),
        ]
        .map(|place| self.at(place));
        let near_stairs = piece.ring(FROM_STAIRS_M);
        let near = piece.ring(beside_m);
        is_inside
            && !self
                .outline
                .iter()
                .any(|corner| holds_point(&wide, *corner))
            && !(self.has_door && touch(&own, &from_door))
            && !self.stairs.iter().any(|stairs| touch(stairs, &near_stairs))
            && !self
                .pieces
                .iter()
                .filter(|other| other.prop.is_flat() == piece.prop.is_flat())
                .any(|other| touch(&other.ring(0.0), &near))
    }

    /// Puts something in the room if it has room there, so far to the right of the door and in
    /// from it, its front in or out of the building. Whether it did.
    fn put(&mut self, prop: Prop, color: [u8; 3], at: Plan, looks_in: bool) -> bool {
        let turn = if looks_in { 1.0 } else { -1.0 };
        let piece = Piece {
            prop,
            color,
            at: self.at(at),
            front: (self.inward.0 * turn, self.inward.1 * turn),
            is_gone: false,
        };
        self.add(piece, 0.02)
    }

    fn add(&mut self, piece: Piece, beside_m: f64) -> bool {
        let has_room = self.pieces.len() < MOST_PIECES && self.has_room(&piece, beside_m);
        if has_room {
            self.pieces.push(piece);
        }
        has_room
    }

    /// Puts things along the walls, their backs to them and `every_m` apart at least, up to a
    /// number of them, those that are at least `from_m` in from the door. What is high or hangs
    /// keeps clear of windows.
    fn line_walls(
        &mut self,
        prop: Prop,
        colors: &[[u8; 3]],
        (every_m, from_m): (f64, f64),
        most: usize,
    ) {
        let size = prop.size_m();
        let is_high = size.y > 1.0 || hangs(prop);
        let back_m = WALL_THICKNESS_M + AT_WALL_M + f64::from(size.z) * 0.5;
        let walls: Vec<(Plan, Plan, f64)> = sides(self.outline)
            .map(|(_, from, along, length_m)| (from, along, length_m))
            .collect();
        let mut left = most;
        for (from, along, length_m) in walls {
            let room_m = length_m - 2.0 * FROM_CORNER_M;
            let count = (room_m / every_m.max(f64::from(size.x))).floor().max(0.0) as u32;
            let inward = (-along.1, along.0);
            for number in 0..count {
                let along_m = FROM_CORNER_M + room_m * (f64::from(number) + 0.5) / f64::from(count);
                let at = (
                    from.0 + along.0 * along_m + inward.0 * back_m,
                    from.1 + along.1 * along_m + inward.1 * back_m,
                );
                let in_m =
                    (at.0 - self.door.0) * self.inward.0 + (at.1 - self.door.1) * self.inward.1;
                if left == 0 || in_m < from_m {
                    continue;
                }
                let piece = Piece {
                    prop,
                    color: self.pick(colors),
                    at,
                    front: inward,
                    is_gone: false,
                };
                let ring = piece.ring(0.0);
                let is_before_window =
                    is_high && self.windows.iter().any(|window| touch(window, &ring));
                if !is_before_window && self.add(piece, 0.05) {
                    left -= 1;
                }
            }
        }
    }

    /// Puts things in rows across the room, `apart_m` from each other to the side and from row
    /// to row, between two places in from the door, with a way of `aisle_m` to either side of
    /// the middle left free.
    fn rows(
        &mut self,
        (prop, colors, looks_in): (Prop, &[[u8; 3]], bool),
        apart_m: Plan,
        (from_m, to_m): Plan,
        aisle_m: f64,
    ) {
        let ((left_m, right_m), _) = self.reach();
        let half_m = f64::from(prop.size_m().x) * 0.5;
        let color = self.pick(colors);
        let mut in_m = from_m;
        while in_m <= to_m {
            let mut aside_m = aisle_m + half_m;
            while aside_m < right_m.max(-left_m) {
                self.put(prop, color, (aside_m, in_m), looks_in);
                self.put(prop, color, (-aside_m, in_m), looks_in);
                aside_m += apart_m.0;
            }
            in_m += apart_m.1;
        }
    }

    /// Puts one of something against a wall, at least so far in from the door, for each of these.
    fn one_each(&mut self, things: &[(Prop, &[[u8; 3]])], from_m: f64) {
        for (prop, colors) in things {
            self.line_walls(*prop, colors, (0.5, from_m), 1);
        }
    }

    /// Puts some of what only some halls of a kind have against the walls, at least so far in
    /// from the door.
    fn rarer(&mut self, hall: Hall, from_m: f64) {
        let things = rarer::rarer(hall);
        let first = self.rng.index(things.len().max(1));
        let those = things.iter().cycle().skip(first);
        for (prop, colors) in those.take(things.len().min(rarer::IN_A_ROOM)) {
            self.line_walls(*prop, colors, (0.5, from_m), 1);
        }
    }

    /// Puts one large thing beside the way through the middle of a hall that has room to walk
    /// round it.
    fn large_piece(&mut self, hall: Hall) {
        const SHARES: [f64; 3] = [0.6, 0.7, 0.5];
        let things = rarer::large(hall);
        let ((left_m, right_m), deep_m) = self.reach();
        let first = self.rng.index(things.len().max(1));
        for (prop, colors) in things.iter().cycle().skip(first).take(things.len()) {
            let (wide_m, long_m) = (f64::from(prop.size_m().x), f64::from(prop.size_m().z));
            let aside_m = wide_m * 0.5 + WALK_BY_M;
            let has_way_round = right_m.min(-left_m) > wide_m + 2.0 * WALK_BY_M
                && deep_m > long_m + 4.0 * WALK_BY_M;
            let color = self.pick(colors);
            let is_put = has_way_round
                && SHARES.into_iter().any(|share| {
                    [aside_m, -aside_m]
                        .into_iter()
                        .any(|right_m| self.put(*prop, color, (right_m, deep_m * share), false))
                });
            if is_put {
                return;
            }
        }
    }

    fn desk(&mut self) {
        let color = self.pick(&WOOD);
        let (right_m, in_m) = DESK_AT_M;
        let _ = self.put(Prop::Reception, color, (right_m, in_m), false)
            || self.put(Prop::Reception, color, (-right_m, in_m), false)
            || self.put(Prop::Reception, color, (right_m - 0.6, in_m + 1.0), false)
            || self.put(Prop::Reception, color, (0.6 - right_m, in_m + 1.0), false);
    }

    /// Sets out a hall's room: the one with its door, or one upstairs.
    fn furnish(&mut self, hall: Hall) {
        let ((left_m, right_m), deep_m) = self.reach();
        let has_door = self.has_door;
        let from_m = if has_door { 5.6 } else { 1.2 };
        // Three quarters of a metre is left to walk by the far wall.
        let far_m = deep_m - 0.9;
        match hall {
            Hall::Office => {
                if has_door {
                    self.desk();
                    self.line_walls(Prop::WaitingBench, &CLOTH, (2.4, 0.5), 2);
                }
                if !has_door {
                    // Upstairs they meet round a table.
                    let color = self.pick(&WOOD);
                    let _ = self.put(Prop::MeetingTable, color, (right_m * 0.5, 2.4), true)
                        || self.put(Prop::MeetingTable, color, (left_m * 0.5, 2.4), true);
                }
                let desks = (Prop::Workplace, &PALE_WOOD[..], false);
                self.rows(desks, (1.7, 2.3), (from_m, far_m), 0.6);
                self.line_walls(Prop::PottedPlant, &[PLANT], (3.0, 0.5), 4);
                self.line_walls(Prop::FilingCabinet, &METAL, (0.5, 3.0), 4);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 5] = [
                    (Prop::Photocopier, &CLEAN),
                    (Prop::WaterCooler, &CLOTH),
                    (Prop::Whiteboard, &METAL),
                    (Prop::NoticeBoard, &WOOD),
                    (Prop::OpenShelves, &METAL),
                ];
                self.one_each(&more, 2.4);
                let machines: [(Prop, &[[u8; 3]]); 7] = [
                    (Prop::CoffeeStation, &PALE_WOOD),
                    (Prop::SnackMachine, &RED),
                    (Prop::PaperShredder, &METAL),
                    (Prop::ServerRack, &DARK),
                    (Prop::SnakePlant, &CLEAN),
                    (Prop::Calendar, &RED),
                    (Prop::ProjectorScreen, &DARK),
                ];
                self.one_each(&machines, 1.0);
                let more: [(Prop, &[[u8; 3]]); 4] = [
                    (Prop::PhonePod, &CLOTH),
                    (Prop::StandingDesk, &PALE_WOOD),
                    (Prop::FlipChart, &METAL),
                    (Prop::OfficeCubicle, &CLOTH),
                ];
                self.one_each(&more, 1.0);
            }
            Hall::Bank => {
                let color = self.pick(&WOOD);
                let in_m = (deep_m * 0.55).max(4.0);
                for right_m in [0.0, 2.9, -2.9, 5.8, -5.8] {
                    self.put(Prop::Reception, color, (right_m, in_m), false);
                }
                let desks = (Prop::Workplace, &WOOD[..], false);
                self.rows(desks, (2.0, 2.4), (in_m + 2.6, far_m), 0.6);
                self.line_walls(Prop::WaitingBench, &CLOTH, (2.2, 0.5), 3);
                self.line_walls(Prop::PottedPlant, &[PLANT], (2.6, 0.3), 4);
                self.line_walls(Prop::CashMachine, &CLOTH, (0.7, 0.3), 2);
                self.line_walls(Prop::FilingCabinet, &METAL, (0.5, in_m), 3);
                self.line_walls(Prop::PierPicture, &PAPER, (3.0, 0.5), 3);
                self.rarer(hall, 3.0);
                self.one_each(&[(Prop::Safe, &DARK), (Prop::PaperShredder, &METAL)], in_m);
                let more: [(Prop, &[[u8; 3]]); 3] = [
                    (Prop::GrandfatherClock, &WOOD),
                    (Prop::RubberPlant, &CLOTH),
                    (Prop::WaterCooler, &CLOTH),
                ];
                self.one_each(&more, 0.6);
            }
            Hall::Clinic => {
                if has_door {
                    self.desk();
                    let beds_m = deep_m * 0.55;
                    self.line_walls(Prop::HospitalBed, &CLEAN, (1.9, beds_m), 8);
                    self.line_walls(Prop::WaitingBench, &CLOTH, (2.0, 0.5), 4);
                } else {
                    self.line_walls(Prop::HospitalBed, &CLEAN, (2.0, 0.0), 12);
                }
                self.line_walls(Prop::PottedPlant, &[PLANT], (2.4, 0.3), 2);
                self.line_walls(Prop::DripStand, &CLOTH, (1.0, deep_m * 0.4), 3);
                self.line_walls(Prop::MedicalTrolley, &CLEAN, (0.8, 2.0), 2);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 6] = [
                    (Prop::Wheelchair, &CLOTH),
                    (Prop::HospitalScales, &METAL),
                    (Prop::Skeleton, &METAL),
                    (Prop::WaterCooler, &CLOTH),
                    (Prop::NoticeBoard, &PAPER),
                    (Prop::FireExtinguisher, &RED),
                ];
                self.one_each(&more, 1.0);
                let more: [(Prop, &[[u8; 3]]); 6] = [
                    (Prop::EyeChart, &METAL),
                    (Prop::Defibrillator, &RED),
                    (Prop::ExamLamp, &CLEAN),
                    (Prop::Crutches, &METAL),
                    (Prop::Stretcher, &CLOTH),
                    (Prop::LabBench, &CLEAN),
                ];
                self.one_each(&more, 1.0);
                let more: [(Prop, &[[u8; 3]]); 1] = [(Prop::DentistChair, &CLOTH)];
                self.one_each(&more, 2.4);
            }
            Hall::Church => {
                let color = self.pick(&WOOD);
                self.put(Prop::Altar, color, (0.0, deep_m - ALTAR_M), false);
                let pews = (Prop::Pew, &[color][..], true);
                self.rows(pews, (1.95, 1.05), (3.0, deep_m - ALTAR_M - 2.2), 0.8);
                let before_m = deep_m - ALTAR_M - 0.7;
                self.put(Prop::Lectern, color, (1.9, before_m), false);
                self.put(Prop::Font, [186, 180, 168], (-2.1, before_m), false);
                self.line_walls(Prop::CandleRack, &RED, (1.2, 1.0), 2);
                self.line_walls(Prop::NoticeBoard, &WOOD, (1.6, 0.2), 1);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 3] = [
                    (Prop::ChurchOrgan, &WOOD),
                    (Prop::HymnBoard, &WOOD),
                    (Prop::Statue, &STONE),
                ];
                self.one_each(&more, 1.0);
                let more: [(Prop, &[[u8; 3]]); 1] = [(Prop::Harp, &BRONZE)];
                self.one_each(&more, 1.0);
            }
            Hall::Library => {
                if has_door {
                    self.desk();
                }
                self.large_piece(hall);
                self.line_walls(Prop::Bookcase, &WOOD, (1.05, 0.4), 26);
                let half_m = f64::midpoint(from_m, far_m);
                let tables = (Prop::TableForTwo, &WOOD[..], true);
                self.rows(tables, (2.5, 1.9), (from_m, half_m), 0.7);
                // Shelves back to back.
                let color = self.pick(&WOOD);
                let mut in_m = half_m + 1.4;
                while in_m < far_m {
                    for step in 0..4 {
                        let right_m = 1.3 + 1.02 * f64::from(step);
                        for right_m in [right_m, -right_m] {
                            self.put(Prop::Bookcase, color, (right_m, in_m - 0.2), false);
                            self.put(Prop::Bookcase, color, (right_m, in_m + 0.2), true);
                        }
                    }
                    in_m += 2.2;
                }
                self.line_walls(Prop::WingChair, &CLOTH, (1.0, 1.0), 3);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 5] = [
                    (Prop::Bust, &BRONZE),
                    (Prop::WorldMap, &[[66, 104, 132]]),
                    (Prop::FloorLamp, &PAPER),
                    (Prop::NoticeBoard, &WOOD),
                    (Prop::FireExtinguisher, &RED),
                ];
                self.one_each(&more, 0.6);
                let more: [(Prop, &[[u8; 3]]); 3] = [
                    (Prop::BookTrolley, &CLOTH),
                    (Prop::GrandfatherClock, &WOOD),
                    (Prop::SnakePlant, &CLEAN),
                ];
                self.one_each(&more, 0.6);
                let more: [(Prop, &[[u8; 3]]); 2] =
                    [(Prop::ReadingNook, &CLOTH), (Prop::ButterflyCase, &WOOD)];
                self.one_each(&more, 0.6);
            }
            Hall::Gallery => {
                if has_door {
                    self.desk();
                }
                self.large_piece(hall);
                self.line_walls(Prop::Painting, &CLOTH, (2.2, 0.3), 24);
                let benches = (Prop::WaitingBench, &[[52, 50, 48]][..], true);
                self.rows(benches, (4.0, 3.6), (from_m, far_m - 1.0), 1.0);
                self.line_walls(Prop::PottedPlant, &[PLANT], (4.0, 0.3), 3);
                let color = self.pick(&BRONZE);
                for (right_m, in_m) in [(2.4, 0.45), (-2.4, 0.45), (3.2, 0.7), (-3.2, 0.7)] {
                    let made = if in_m < 0.5 {
                        Prop::Sculpture
                    } else {
                        Prop::DisplayCase
                    };
                    self.put(made, color, (right_m, deep_m * in_m + 0.9), false);
                }
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 6] = [
                    (Prop::DinosaurSkull, &BRONZE),
                    (Prop::SuitOfArmor, &METAL),
                    (Prop::SpaceSuit, &CLEAN),
                    (Prop::Sarcophagus, &BRONZE),
                    (Prop::Meteorite, &DARK),
                    (Prop::ButterflyCase, &WOOD),
                ];
                self.one_each(&more, 1.0);
                // A rocket, where the room is large enough to walk round it.
                let _ = [(1.4, 0.3), (-1.4, 0.3), (4.0, 0.3), (-4.0, 0.3)]
                    .into_iter()
                    .any(|(right_m, in_m)| {
                        self.put(Prop::ModelRocket, CLEAN[0], (right_m, deep_m * in_m), false)
                    });
                self.line_walls(Prop::Bust, &BRONZE, (1.8, 1.0), 4);
                self.line_walls(Prop::UrnOnPillar, &PAPER, (2.0, 1.0), 2);
                self.line_walls(Prop::Statue, &STONE, (2.4, 1.0), 2);
                // Old bones, where a room is large enough to walk round them.
                let places = [
                    (0.0, 0.62),
                    (2.2, 0.62),
                    (-2.2, 0.62),
                    (3.4, 0.5),
                    (-3.4, 0.5),
                ];
                let _ = places.into_iter().any(|(right_m, in_m)| {
                    self.put(Prop::Fossil, BRONZE[2], (right_m, deep_m * in_m), false)
                });
            }
            Hall::Gym => {
                if has_door {
                    self.desk();
                }
                self.line_walls(Prop::WeightRack, &[[70, 74, 80]], (2.2, deep_m * 0.4), 5);
                self.line_walls(Prop::Mirror, &[[84, 86, 90]], (1.3, deep_m * 0.4), 8);
                let end_m = far_m - 1.0;
                let half_m = from_m + (end_m - from_m) * 0.5;
                self.large_piece(hall);
                let runs = (Prop::Treadmill, &[[58, 62, 70]][..], false);
                self.rows(runs, (1.2, 2.6), (from_m, half_m), 0.8);
                // Behind them they ride, row and lift.
                let rides = (Prop::ExerciseBike, &CLOTH[..], false);
                self.rows(rides, (1.0, 6.0), (half_m + 1.2, end_m), 0.8);
                let lifts = (Prop::WeightBench, &CLOTH[..], false);
                self.rows(lifts, (2.4, 6.0), (half_m + 3.2, end_m), 0.8);
                self.rows(runs, (1.2, 2.6), (half_m + 0.3, end_m), 0.8);
                self.line_walls(Prop::Lockers, &METAL, (1.25, 0.5), 3);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 5] = [
                    (Prop::PunchingBag, &RED),
                    (Prop::GymBalls, &CLOTH),
                    (Prop::TowelRack, &CLOTH),
                    (Prop::WaterCooler, &CLOTH),
                    (Prop::RowingMachine, &METAL),
                ];
                self.one_each(&more, 0.5);
                let more: [(Prop, &[[u8; 3]]); 6] = [
                    (Prop::CrossTrainer, &RED),
                    (Prop::LegPress, &CLOTH),
                    (Prop::PullUpFrame, &DARK),
                    (Prop::MatRack, &CLOTH),
                    (Prop::Defibrillator, &RED),
                    (Prop::SnackMachine, &CLOTH),
                ];
                self.one_each(&more, 0.5);
                let more: [(Prop, &[[u8; 3]]); 3] = [
                    (Prop::SpinBike, &RED),
                    (Prop::StairClimber, &DARK),
                    (Prop::ClimbingWall, &PALE_WOOD),
                ];
                self.one_each(&more, 0.5);
            }
            Hall::Hotel => {
                self.desk();
                self.large_piece(hall);
                let cloth = self.pick(&CLOTH);
                let ends = [(left_m, -1.0), (right_m, 1.0)];
                let mut in_m = from_m + 0.6;
                while in_m < far_m - 0.6 {
                    for (end_m, side) in ends {
                        let middle_m = end_m * 0.55;
                        if end_m.abs() < 3.0 {
                            continue;
                        }
                        self.put(Prop::Couch, cloth, (middle_m, in_m + 0.9), false);
                        self.put(Prop::Armchair, cloth, (middle_m - 0.6, in_m - 0.8), true);
                        self.put(Prop::Armchair, cloth, (middle_m + 0.6, in_m - 0.8), true);
                        let plant_m = middle_m + side * 1.4;
                        self.put(Prop::PottedPlant, PLANT, (plant_m, in_m + 0.9), false);
                    }
                    in_m += 3.6;
                }
                // A grand piano, where there is room for one between the sofas.
                let _ = [(0.0, 0.8), (1.6, 0.7), (-1.6, 0.7)]
                    .into_iter()
                    .any(|(right_m, in_m)| {
                        self.put(Prop::GrandPiano, DARK[0], (right_m, deep_m * in_m), false)
                    });
                self.line_walls(Prop::Painting, &CLOTH, (3.2, 1.0), 6);
                self.line_walls(Prop::PottedPlant, &[PLANT], (2.6, 0.3), 5);
                let sofas: Vec<Piece> = self.pieces.clone();
                for sofa in sofas.iter().filter(|piece| piece.prop == Prop::Couch) {
                    let rug = Piece {
                        prop: Prop::Rug,
                        color: cloth,
                        at: sofa.beside(0.0, 0.85),
                        ..*sofa
                    };
                    self.add(rug, 0.0);
                }
                self.line_walls(Prop::LuggageTrolley, &CLOTH, (1.2, 0.5), 2);
                self.line_walls(Prop::FloorLamp, &PAPER, (2.0, 1.0), 4);
                self.line_walls(Prop::WingChair, &CLOTH, (1.6, 1.0), 2);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 6] = [
                    (Prop::KeyCabinet, &WOOD),
                    (Prop::GrandfatherClock, &WOOD),
                    (Prop::CoffeeStation, &PALE_WOOD),
                    (Prop::RubberPlant, &CLOTH),
                    (Prop::SunMirror, &BRONZE),
                    (Prop::UrnOnPillar, &PAPER),
                ];
                self.one_each(&more, 1.0);
            }
            Hall::School => {
                let wall_m = deep_m - WALL_THICKNESS_M - AT_WALL_M - 0.06;
                let board = [44, 78, 62];
                let asides = [0.0, 1.5, -1.5, 3.0, -3.0, 4.5, -4.5, 6.0, -6.0];
                let at_m = asides
                    .into_iter()
                    .find(|aside_m| self.put(Prop::Blackboard, board, (*aside_m, wall_m), false));
                if at_m.is_none() {
                    self.line_walls(Prop::Blackboard, &[board], (3.2, 0.5), 1);
                }
                let beside_m = at_m.unwrap_or(0.0) - 2.4;
                self.put(Prop::Workplace, WOOD[1], (beside_m, deep_m - 1.7), false);
                let desks = (Prop::SchoolDesk, &PALE_WOOD[..], true);
                let first_m = if has_door { 2.9 } else { 1.0 };
                self.rows(desks, (1.15, 1.35), (first_m, deep_m - 3.2), 0.45);
                self.line_walls(Prop::Bookcase, &WOOD, (1.3, 0.4), 4);
                self.line_walls(Prop::Lockers, &CLOTH, (1.25, 0.4), 3);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 5] = [
                    (Prop::WorldMap, &[[66, 104, 132]]),
                    (Prop::NoticeBoard, &WOOD),
                    (Prop::Skeleton, &METAL),
                    (Prop::Piano, &WOOD),
                    (Prop::FireExtinguisher, &RED),
                ];
                self.one_each(&more, 0.5);
                let more: [(Prop, &[[u8; 3]]); 4] = [
                    (Prop::TrophyCase, &WOOD),
                    (Prop::BookTrolley, &CLOTH),
                    (Prop::Calendar, &PAPER),
                    (Prop::Defibrillator, &RED),
                ];
                self.one_each(&more, 0.5);
                let more: [(Prop, &[[u8; 3]]); 4] = [
                    (Prop::MusicStand, &DARK),
                    (Prop::ButterflyCase, &WOOD),
                    (Prop::FlipChart, &METAL),
                    (Prop::Cello, &WOOD),
                ];
                self.one_each(&more, 0.5);
            }
            Hall::Salon => {
                self.desk();
                self.line_walls(Prop::Mirror, &WOOD, (1.9, 0.6), 8);
                // Each mirror has its chair, which looks at it.
                let mirrors: Vec<Piece> = self
                    .pieces
                    .iter()
                    .filter(|piece| piece.prop == Prop::Mirror)
                    .copied()
                    .collect();
                let cloth = self.pick(&CLOTH);
                for mirror in mirrors {
                    let chair = Piece {
                        prop: Prop::BarberChair,
                        color: cloth,
                        at: mirror.beside(0.0, 1.15),
                        front: (-mirror.front.0, -mirror.front.1),
                        is_gone: false,
                    };
                    self.add(chair, 0.1);
                }
                self.line_walls(Prop::WaitingBench, &CLOTH, (2.0, 0.3), 2);
                self.line_walls(Prop::PottedPlant, &[PLANT], (2.4, 0.3), 2);
                self.line_walls(Prop::HairDryer, &CLOTH, (0.9, 0.6), 2);
                self.line_walls(Prop::WashBasin, &CLOTH, (0.9, 2.0), 2);
                self.line_walls(Prop::ShapesPicture, &PAPER, (2.0, 0.3), 3);
                self.line_walls(Prop::TowelRack, &CLOTH, (1.0, 0.6), 1);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 3] = [
                    (Prop::SunMirror, &BRONZE),
                    (Prop::CoffeeStation, &PALE_WOOD),
                    (Prop::SnakePlant, &CLEAN),
                ];
                self.one_each(&more, 0.6);
            }
            Hall::FireStation => {
                // The desk of whoever keeps the watch, between the bays or behind them.
                let color = self.pick(&METAL);
                let places = [
                    (0.0, 5.0),
                    (0.0, deep_m - 2.2),
                    (0.0, 4.0),
                    (2.4, 3.4),
                    (-2.4, 3.4),
                ];
                let _ = places
                    .into_iter()
                    .any(|at| self.put(Prop::Reception, color, at, false));
                self.line_walls(Prop::TurnoutRack, &RED, (2.1, 1.0), 4);
                self.line_walls(Prop::Lockers, &METAL, (1.3, 1.0), 4);
                self.line_walls(Prop::OpenShelves, &METAL, (1.2, 1.0), 2);
                self.line_walls(Prop::NoticeBoard, &WOOD, (1.7, 0.4), 2);
                self.rarer(hall, 1.0);
                let more: [(Prop, &[[u8; 3]]); 6] = [
                    (Prop::FireExtinguisher, &RED),
                    (Prop::WorldMap, &[[66, 104, 132]]),
                    (Prop::WaterCooler, &CLOTH),
                    (Prop::WeightBench, &CLOTH),
                    (Prop::WaitingBench, &CLOTH),
                    (Prop::PunchingBag, &RED),
                ];
                self.one_each(&more, 0.6);
            }
        }
    }
}

/// What stands in each storey of a hall, from below, with what is gone. `windows` are the holes in its walls that
/// rooms are behind: the storey, and both ends on the wall.
pub(crate) fn pieces_in(
    home: &Home,
    within: HallIn,
    (windows, bays): (&[(usize, Plan, Plan)], &[Standing]),
) -> Vec<Vec<Piece>> {
    let mut stairs: Vec<Standing> = home.stairs_taken();
    stairs.extend_from_slice(bays);
    let (door, inward) = home.door();
    let mut index = 0;
    (0..home.levels.len())
        .map(|level| {
            let before = windows.iter().filter(|(at, ..)| *at == level);
            let before = before.filter_map(|(_, from, to)| {
                let way = (to.0 - from.0, to.1 - from.1);
                let long_m = hypot(way.0, way.1);
                let into = (
                    -way.1 / long_m * FROM_WINDOW_M,
                    way.0 / long_m * FROM_WINDOW_M,
                );
                (long_m > 0.0).then_some([
                    *from,
                    *to,
                    (to.0 + into.0, to.1 + into.1),
                    (from.0 + into.0, from.1 + into.1),
                ])
            });
            let mut room = Room {
                outline: &home.outline,
                door,
                inward,
                stairs: &stairs,
                windows: before.collect(),
                has_door: level == 0,
                pieces: Vec::new(),
                rng: SeededRng::new(u64::from(within.seed) ^ COLOR_SEED ^ level as u64),
            };
            room.furnish(within.hall);
            for piece in &mut room.pieces {
                piece.is_gone = within.gone.has(index);
                index += 1;
            }
            room.pieces
        })
        .collect()
}

/// Adds what stops people in the rooms of a hall: a block for each thing.
pub(crate) fn add_solid_pieces(
    mesh: &mut BuiltMesh,
    site: &Site,
    home: &Home,
    pieces: &[Vec<Piece>],
) {
    for (level, pieces) in home.levels.iter().zip(pieces) {
        for piece in pieces.iter().filter(|piece| !piece.is_gone) {
            let Some(up_m) = piece.solid_up_m() else {
                continue;
            };
            let ring = piece.ring(0.0);
            let at = |corner: usize, up_m: f64| {
                let (east, north) = ring[corner % ring.len()];
                site.world(east, north, level.floor_m + up_m)
            };
            let color = linear(piece.color, 1.0);
            // The ring runs counter-clockwise from above.
            for side in 0..ring.len() {
                mesh.quad(
                    [
                        at(side, 0.0),
                        at(side + 1, 0.0),
                        at(side + 1, up_m),
                        at(side, up_m),
                    ],
                    color,
                );
            }
            mesh.quad([at(0, up_m), at(1, up_m), at(2, up_m), at(3, up_m)], color);
        }
    }
}

/// A place to sit in a hall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HallSeat {
    /// The floor under whoever sits there, in Earth-centred metres.
    pub floor: DVec3,
    /// The compass direction they look, in radians clockwise from north.
    pub heading_rad: f64,
    /// How high the seat is over the floor, in metres.
    pub height_m: f64,
    /// The floor beside it where there is room to stand, in Earth-centred metres.
    pub beside: DVec3,
}

/// A building of a tile that people walk into, and what they find there.
#[derive(Debug, Clone, PartialEq)]
pub struct HallInside {
    /// The number of its building in its tile.
    pub building: u32,
    /// What it is for.
    pub hall: Hall,
    /// The number its name is made from.
    pub seed: u32,
    /// The middle of its doorway on the floor, in Earth-centred metres.
    pub door: DVec3,
    /// The compass direction that leads in by the door, in radians clockwise from north.
    pub inward_rad: f64,
    /// Where whoever works there stands and which way they look, and where whoever asks them
    /// something stands, if there is a desk or an altar.
    pub desk: Option<HallDesk>,
    /// Where people sit, those of the storey with the door first.
    pub seats: Vec<HallSeat>,
}

/// Where somebody works in a hall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HallDesk {
    /// The floor under them, in Earth-centred metres.
    pub floor: DVec3,
    /// The compass direction they look, in radians clockwise from north.
    pub heading_rad: f64,
    /// The floor before the desk, where people ask, in Earth-centred metres.
    pub before: DVec3,
}

/// The nearest place to a seat with room to stand, among the things in its room.
fn beside_seat(home: &Home, pieces: &[Piece], stairs: &[Standing], seat: Plan) -> Option<Plan> {
    let blocks: Vec<Standing> = pieces
        .iter()
        .filter(|piece| piece.solid_up_m().is_some())
        .filter(|piece| hypot(piece.at.0 - seat.0, piece.at.1 - seat.1) < STANDS_WITHIN_M * 2.0)
        .map(|piece| piece.ring(STANDS_ROOM_M))
        .collect();
    let steps = (STANDS_WITHIN_M / STANDS_EVERY_M).round() as i32;
    let reach_m = STANDS_ROOM_M + WALL_THICKNESS_M;
    let mut best: Option<(f64, Plan)> = None;
    for x in -steps..=steps {
        for y in -steps..=steps {
            let off = (f64::from(x) * STANDS_EVERY_M, f64::from(y) * STANDS_EVERY_M);
            let away_m = hypot(off.0, off.1);
            if away_m > STANDS_WITHIN_M || best.is_some_and(|(best_m, _)| best_m <= away_m) {
                continue;
            }
            let at = (seat.0 + off.0, seat.1 + off.1);
            let is_inside = [
                (reach_m, 0.0),
                (-reach_m, 0.0),
                (0.0, reach_m),
                (0.0, -reach_m),
            ]
            .into_iter()
            .all(|(x, y)| holds_point(&home.outline, (at.0 + x, at.1 + y)));
            let mut taken = blocks.iter().chain(stairs);
            if is_inside && !taken.any(|block| holds_point(block, at)) {
                best = Some((away_m, at));
            }
        }
    }
    best.map(|(_, at)| at)
}

fn compass_rad(way: Plan) -> f64 {
    way.0.atan2(way.1)
}

/// The way into a hall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HallDoor {
    /// The number of its building in its tile.
    pub building: u32,
    /// What it is for.
    pub hall: Hall,
    /// The number its name is made from.
    pub seed: u32,
    /// The middle of its doorway on the floor, in Earth-centred metres.
    pub at: DVec3,
}

/// The halls of a tile that can be walked into, with what `lost_walls` says of each building.
/// One with a wall knocked in is still open, and one that has fallen is not.
pub fn halls(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) -> Vec<HallDoor> {
    let mut found = Vec::new();
    let mut doors = OpenDoors::of(tile, lost_walls);
    let places = tile.places.iter().filter(|place| !place.is_shop());
    for building in places.map(|place| place.building) {
        let Some((site, corners, doorway)) = doors.doorway(building) else {
            continue;
        };
        let wall = sides(&corners).find(|(index, ..)| *index == doorway.wall);
        let (Some(within), Some((_, from, along, _))) = (doorway.hall, wall) else {
            continue;
        };
        let middle_m = f64::midpoint(doorway.hole.0, doorway.hole.1);
        found.push(HallDoor {
            building,
            hall: within.hall,
            seed: within.seed,
            at: site.world(
                from.0 + along.0 * middle_m,
                from.1 + along.1 * middle_m,
                doorway.hole.2 + FLOOR_LIFT_M,
            ),
        });
    }
    found
}

/// What there is inside one of the [`halls`] of a tile.
pub fn hall_inside(
    tile: &BuiltTile,
    building: u32,
    lost_walls: &dyn Fn(u32) -> u64,
) -> Option<HallInside> {
    let mut doors = OpenDoors::of(tile, lost_walls);
    let (site, home, within, pieces, stairs) = laid_out(tile, &mut doors, building)?;
    let (door, inward) = home.door();
    let floor_m = home.levels.first().map_or(0.0, |level| level.floor_m);
    let ground = pieces.first().map_or(&[][..], Vec::as_slice);
    let desk = WORKS_AT.iter().find_map(|prop| {
        let desk = ground.iter().find(|piece| piece.prop == *prop)?;
        let (stands_m, before_m) = match prop {
            // Whoever teaches stands before the board.
            Prop::Blackboard => (0.8, 2.2),
            _ => (-BEHIND_DESK_M, BEFORE_DESK_M),
        };
        let place = |ahead_m: f64| {
            let at = desk.beside(0.0, ahead_m);
            site.world(at.0, at.1, floor_m)
        };
        Some(HallDesk {
            floor: place(stands_m),
            heading_rad: compass_rad(desk.front),
            before: place(before_m),
        })
    });
    let seats = home.levels.iter().zip(&pieces).flat_map(|(level, pieces)| {
        let there = pieces.iter().filter(|piece| !piece.is_gone);
        there.flat_map(|piece| {
            piece
                .seats()
                .iter()
                .filter_map(|((right_m, ahead_m), look, height_m)| {
                    let at = piece.beside(*right_m, *ahead_m);
                    let to = piece.beside(look.0, look.1);
                    let beside = beside_seat(&home, pieces, &stairs, at)?;
                    Some(HallSeat {
                        floor: site.world(at.0, at.1, level.floor_m),
                        heading_rad: compass_rad((to.0 - piece.at.0, to.1 - piece.at.1)),
                        height_m: *height_m,
                        beside: site.world(beside.0, beside.1, level.floor_m),
                    })
                })
        })
    });
    Some(HallInside {
        building,
        hall: within.hall,
        seed: within.seed,
        door: site.world(door.0, door.1, floor_m),
        inward_rad: compass_rad(inward),
        desk,
        seats: seats.collect(),
    })
}

/// The rooms of a hall, what is in them, and what of their floor is kept free.
type LaidOut = (Site, Home, HallIn, Vec<Vec<Piece>>, Vec<Standing>);

fn laid_out(tile: &BuiltTile, doors: &mut OpenDoors<'_>, building: u32) -> Option<LaidOut> {
    let (site, corners, doorway) = doors.doorway(building)?;
    let within = doorway.hall?;
    let own = tile.buildings.get(building as usize)?;
    let reversed = is_reversed(own, &site);
    let walls = crate::glass::Walls::of(own, &corners, reversed, false);
    let home = Home::of(&walls, &corners, &doorway)?;
    let windows = home.windows(&walls, &corners, &doorway);
    let bays = bays_taken(&doorway, &corners);
    let pieces = pieces_in(&home, within, (&windows, &bays));
    let mut taken = home.stairs_taken();
    taken.extend(bays);
    Some((site, home, within, pieces, taken))
}

/// The machines in a hall that run all day.
pub(crate) fn hall_machines(
    tile: &BuiltTile,
    doors: &mut OpenDoors<'_>,
    building: u32,
) -> Vec<Machine> {
    let Some((site, home, _, pieces, _)) = laid_out(tile, doors, building) else {
        return Vec::new();
    };
    let levels = home.levels.iter().zip(&pieces);
    let all = levels.flat_map(|(level, pieces)| pieces.iter().map(move |piece| (level, piece)));
    all.filter(|(_, piece)| runs(piece.prop) && !piece.is_gone)
        .map(|(level, Piece { prop, at, .. })| {
            let up_m = level.floor_m + f64::from(prop.size_m().y) * 0.5;
            Machine {
                prop: *prop,
                at: site.world(at.0, at.1, up_m),
            }
        })
        .collect()
}

/// A piece of the furniture of a hall that can be knocked over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Furniture {
    /// Which of the hall it is: see [`crate::furniture_number`].
    pub index: u32,
    /// What it is.
    pub prop: Prop,
    /// Its main colour, as sRGB.
    pub color: [u8; 3],
    /// The middle of its foot, in Earth-centred metres.
    pub foot: DVec3,
    /// The compass direction its front looks, in radians clockwise from north.
    pub heading_rad: f64,
    /// Whether it hangs on a wall.
    pub hangs: bool,
}

/// The furniture of a hall that is still where it belongs. Rugs are left out, and the desk, altar
/// or board that somebody works at.
pub fn hall_furniture(
    tile: &BuiltTile,
    building: u32,
    lost_walls: &dyn Fn(u32) -> u64,
) -> Vec<Furniture> {
    let mut doors = OpenDoors::of(tile, lost_walls);
    let Some((site, home, _, pieces, _)) = laid_out(tile, &mut doors, building) else {
        return Vec::new();
    };
    let levels = home.levels.iter().zip(&pieces);
    let all = levels.flat_map(|(level, pieces)| pieces.iter().map(move |piece| (level, piece)));
    (0..MOST_FURNITURE)
        .zip(all)
        .filter(|(_, (_, piece))| {
            !piece.is_gone && !piece.prop.is_flat() && !WORKS_AT.contains(&piece.prop)
        })
        .map(|(index, (level, piece))| Furniture {
            index,
            prop: piece.prop,
            color: piece.color,
            foot: site.world(piece.at.0, piece.at.1, level.floor_m),
            heading_rad: compass_rad(piece.front),
            hangs: hangs(piece.prop),
        })
        .collect()
}

/// What is seen in the rooms of a hall from near by: its furniture, and the coloured windows
/// of a church from inside. `None` for a building that is no hall or has fallen.
pub fn hall_looks(
    tile: &BuiltTile,
    building: u32,
    lost_walls: &dyn Fn(u32) -> u64,
) -> Option<BuiltMesh> {
    let mut doors = OpenDoors::of(tile, lost_walls);
    let (site, home, within, pieces, _) = laid_out(tile, &mut doors, building)?;
    let mut mesh = BuiltMesh::new(tile);
    let mut rng = SeededRng::new(u64::from(within.seed) ^ ON_TOPS_SEED);
    for (index, (level, pieces)) in home.levels.iter().zip(&pieces).enumerate() {
        home.hang_models(&mut mesh, &site, index, Under::Hall(within.hall));
        for piece in pieces {
            let place = |[right, up, back]: [f32; 3]| {
                let at = piece.beside(f64::from(right), -f64::from(back));
                site.world(at.0, at.1, level.floor_m + f64::from(up))
            };
            let on_it = match within.hall {
                Hall::Library => read_on_top_of(piece.prop, &mut rng),
                _ => on_top_of(piece.prop, &mut rng),
            };
            // What lies on it draws its lots all the same: that on the next stays as it is.
            if piece.is_gone {
                continue;
            }
            mesh.model(&piece.prop.solid(linear(piece.color, 1.0)), &place);
            for (thing, color, [right, up, back]) in on_it {
                let solid = thing.solid(linear(color, 1.0));
                mesh.model(&solid, &|[x, y, z]| place([right + x, up + y, back + z]));
            }
        }
    }
    mesh.bare_from_here();
    let own = tile.buildings.get(building as usize)?;
    let is_whole = lost_walls(building) & ((1 << OPEN_DOOR) - 1) == 0;
    if within.hall == Hall::Church && own.purpose == Purpose::Church && is_whole {
        let corners = crate::entrance::corners_of(own, &site);
        let (_, _, open) = doors.doorway(building)?;
        add_nave_inside(&mut mesh, own, (&site, &corners), &home, &open);
        mesh.bare_from_here();
    }
    Some(mesh)
}

/// Adds the frames round the doors of the halls of a tile, to be seen from the street.
pub(crate) fn add_hall_doors(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
) {
    let color = linear(FRAME_COLOR, 1.0);
    each_door(tile, lost_walls, |_, at, doorway, _| {
        let bays = doorway.bays.iter().flatten().copied();
        for (start, end, foot, top) in bays.chain([doorway.hole]) {
            for (left, right, low) in [
                (start - FRAME_M.0, start, foot),
                (end, end + FRAME_M.0, foot),
                (start, end, top),
            ] {
                let place = (left, right, low, top + FRAME_M.0);
                add_block(mesh, at, place, FRAME_M.1, low > foot, color);
            }
        }
    });
}

/// Adds the signs over the doors of the halls of a tile. `name` says what one is called.
pub(crate) fn add_hall_signs(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    name: &dyn Fn(&Place) -> Option<String>,
) {
    each_door(
        tile,
        lost_walls,
        |place, at, doorway, (length_m, high_m)| {
            let (Some(words), Some(hall)) = (name(place), place.hall()) else {
                return;
            };
            let (start, end, _, top) = doorway.hole;
            let middle_m = f64::midpoint(start, end);
            let to_end_m = middle_m.min(length_m - middle_m) - SIGN_FROM_END_M;
            let most_m = SIGN_LONGEST_M.min(to_end_m * 2.0) - SIGN_MORE_M;
            // Over the bays of a fire station as well.
            let bays = doorway.bays.iter().flatten();
            let top = bays.fold(top, |top, bay| top.max(bay.3));
            let foot_m = top + SIGN_OVER_M;
            if most_m <= 0.0 || foot_m + SIGN_M.0 > high_m {
                return;
            }
            let (strokes, long_m) = letters(&words, LETTER_M, most_m);
            let half_m = (long_m + SIGN_MORE_M) * 0.5;
            let board = (
                middle_m - half_m,
                middle_m + half_m,
                foot_m,
                foot_m + SIGN_M.0,
            );
            add_block(
                mesh,
                at,
                board,
                SIGN_M.1,
                true,
                linear(hall.sign_color(), 1.0),
            );
            let words_m = foot_m + (SIGN_M.0 - LETTER_M) * 0.5;
            for stroke in strokes {
                let corners = stroke.map(|(across, up)| {
                    at(middle_m + across, words_m + up, SIGN_M.1 + PAINT_OUT_M)
                });
                mesh.quad(corners, linear(SIGN_LETTERS, 1.0));
            }
        },
    );
}

/// Gives `take` each hall of a tile that stands: its place, places by the wall its door is in as
/// metres along it, up and out, its doorway, and how long and how high that wall is, in metres.
fn each_door(
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    mut take: impl FnMut(&Place, &dyn Fn(f64, f64, f64) -> DVec3, &Doorway, Plan),
) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let mut doors = OpenDoors::of(tile, lost_walls);
    for place in tile.places.iter().filter(|place| !place.is_shop()) {
        let Some((site, corners, doorway)) = doors.doorway(place.building) else {
            continue;
        };
        let Some((_, from, along, length_m)) =
            sides(&corners).find(|(wall, ..)| *wall == doorway.wall)
        else {
            continue;
        };
        let at = |along_m: f64, up_m: f64, out_m: f64| {
            site.world(
                from.0 + along.0 * along_m + along.1 * out_m,
                from.1 + along.1 * along_m - along.0 * out_m,
                up_m,
            )
        };
        let own = tile.buildings.get(place.building as usize);
        let high_m = own.map_or(0.0, |own| f64::from(own.height_m));
        take(place, &at, &doorway, (length_m, high_m));
    }
}

/// The place of the hall in each building that has one and no shop, for buildings that stand.
pub(crate) fn hall_doorway(
    tile: &BuiltTile,
    place: &Place,
    lost: u64,
) -> Option<(Site, Vec<Plan>, Doorway)> {
    let own = tile.buildings.get(place.building as usize)?;
    if is_fallen(lost) || own.footprint.len() < 3 {
        return None;
    }
    let site = Site::at(own.footprint.first().copied()?, f64::from(own.base_m));
    let mut corners = local_corners(own, &site);
    let reversed = is_reversed(own, &site);
    let sizes = (f64::from(own.base_m), f64::from(own.height_m));
    let mut doorway = doorway_of(place, &corners, reversed, sizes)?;
    if reversed {
        corners.reverse();
    }
    doorway.bays = bays_beside(&doorway, &corners, sizes.1);
    Some((site, corners, doorway))
}

/// How high the floor of a hall lies over the foot of its door, in metres.
pub const HALL_FLOOR_LIFT_M: f64 = FLOOR_LIFT_M;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::mesh::{breach_of, buildings_look_as, buildings_mesh_as, solid_as};
    use crate::tile::GeoPoint;
    use crate::tile::tests::sample;

    /// A tile with one flat building, so long along its street, so deep and so high, in metres,
    /// with a hall of this kind and size behind a door in the middle of its south wall.
    pub(crate) fn town(
        hall: Hall,
        size: u8,
        (long_m, deep_m, high_m): (f64, f64, f32),
    ) -> BuiltTile {
        let mut tile = sample();
        let first = tile.buildings[0].footprint[0];
        let site = Site::at(first, 0.0);
        let at = |east: f64, north: f64| {
            let place = ow_geo::Geodetic::from_ecef(site.world(east, north, 0.0));
            GeoPoint::new(
                place.longitude_rad.to_degrees(),
                place.latitude_rad.to_degrees(),
            )
        };
        let building = &mut tile.buildings[0];
        building.footprint = vec![
            at(0.0, 0.0),
            at(long_m, 0.0),
            at(long_m, deep_m),
            at(0.0, deep_m),
        ];
        building.height_m = high_m;
        building.ground_m = Vec::new();
        building.roof = crate::Roof::Flat;
        let base_m = building.base_m;
        let place = &mut tile.places[0];
        (place.edge, place.along) = (0, 0.5);
        place.floor_m = base_m + 0.6;
        place.kind = hall.kind(size);
        tile
    }

    fn rooms(tile: &BuiltTile) -> (Home, Vec<Vec<Piece>>) {
        let mut doors = OpenDoors::of(tile, &|_| 0);
        let (_, home, _, pieces, _) = laid_out(tile, &mut doors, 0).unwrap();
        (home, pieces)
    }

    #[test]
    fn a_kind_keeps_its_hall_and_its_size_and_is_never_a_shop() {
        for hall in Hall::ALL {
            for size in 0..Hall::SIZES {
                let kind = hall.kind(size);
                assert_eq!(Hall::of_kind(kind), Some(hall));
                assert_eq!((kind >> SIZE_FROM_BIT) & MOST_SIZE, size);
            }
        }
        assert_eq!(Hall::of_kind(4), None);
        assert_eq!(Hall::of_kind(0x8F), None);
        assert!(hall_room_m(7).0 > hall_room_m(0).0);
    }

    #[test]
    fn every_hall_has_what_belongs_in_it_and_a_way_to_the_desk_and_the_stairs() {
        for hall in Hall::ALL {
            for (size, walls) in [
                (0, (14.0, 9.0, 4.2)),
                (2, (24.0, 13.0, 7.5)),
                (4, (24.0, 18.0, 12.5)),
                (7, (40.0, 30.0, 9.0)),
            ] {
                let tile = town(hall, size, walls);
                let (home, pieces) = rooms(&tile);
                assert!(pieces[0].len() >= 4, "{hall:?} {size}: {}", pieces[0].len());
                let inside = hall_inside(&tile, 0, &|_| 0).unwrap();
                let site = Site::at(tile.buildings[0].footprint[0], 0.0);
                let desk = inside.desk.unwrap_or_else(|| panic!("{hall:?} {size}"));
                let plan = |at: DVec3| {
                    let at = ow_geo::Geodetic::from_ecef(at);
                    let point =
                        GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees());
                    let (east, north, _) = site.local(point, 0.0);
                    (east, north)
                };
                let mut goals = vec![plan(desk.before)];
                goals.extend(home.stairs_foot());
                let (door, inward) = home.door();
                let start = (door.0 + inward.0 * 0.6, door.1 + inward.1 * 0.6);
                for goal in goals {
                    assert!(
                        reaches(&home, &pieces[0], start, goal),
                        "{hall:?} {size} {goal:?}"
                    );
                }
                assert_eq!(
                    home.levels.len() > 1,
                    size == 2 && hall.most_levels() > 1 || size > 2 && hall.most_levels() > 1,
                    "{hall:?} {size}"
                );
                for level in &pieces[1..] {
                    assert!(level.len() >= 3, "{hall:?} {size} upstairs {}", level.len());
                }
            }
        }
    }

    /// Whether somebody half a metre wide gets from one place in a room to another.
    fn reaches(home: &Home, pieces: &[Piece], from: Plan, to: Plan) -> bool {
        const STEP_M: f64 = 0.2;
        let blocks: Vec<Standing> = pieces
            .iter()
            .filter(|piece| piece.solid_up_m().is_some())
            .map(|piece| piece.ring(0.25))
            .collect();
        let at = |(x, y): (i32, i32)| {
            (
                from.0 + f64::from(x) * STEP_M,
                from.1 + f64::from(y) * STEP_M,
            )
        };
        let mut seen = std::collections::BTreeSet::from([(0, 0)]);
        let mut open = vec![(0, 0)];
        while let Some(cell) = open.pop() {
            let here = at(cell);
            if hypot(here.0 - to.0, here.1 - to.1) < 0.3 {
                return true;
            }
            for way in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (cell.0 + way.0, cell.1 + way.1);
                let place = at(next);
                let is_free = holds_point(&home.outline, place)
                    && !blocks.iter().any(|block| holds_point(block, place));
                if is_free && seen.insert(next) {
                    open.push(next);
                }
            }
        }
        false
    }

    #[test]
    fn a_hall_has_a_door_through_its_wall_and_no_front_of_a_shop() {
        let tile = town(Hall::Library, 2, (24.0, 13.0, 7.5));
        assert!(crate::shop_windows(&tile).is_empty());
        assert!(crate::house_doors(&tile).is_empty());
        let rooms = crate::home_rooms(&tile, &|_| 0);
        assert_eq!(rooms.len(), 2);
        assert!(rooms[0].stairs.is_some());
        // Its solid mesh has the furniture and what is drawn from afar has not.
        let solid = solid_as(&tile, &|_| 0, &|_| &[]);
        let drawn = buildings_mesh_as(&tile, &|_| 0);
        assert!(!solid.indices.is_empty() && !drawn.indices.is_empty());
        let looks = hall_looks(&tile, 0, &|_| 0).unwrap();
        assert!(looks.indices.len() / 3 > 1000);
        assert_eq!(looks.uvs.len(), looks.positions.len());
        // A shop in the same building goes before it.
        let mut shop = tile.clone();
        shop.places.push(Place {
            kind: 1,
            edge: 1,
            ..shop.places[0]
        });
        assert!(halls(&shop, &|_| 0).is_empty());
        // Whoever breaks its windows leaves the door alone.
        let panes = crate::window_panes(&tile, 0);
        assert!(!panes.is_empty());
        let door = halls(&tile, &|_| 0)[0].at;
        assert!(panes.iter().all(|pane| pane.middle.distance(door) > 1.2));
    }

    #[test]
    fn a_hall_with_a_wall_knocked_in_stays_open_and_a_fallen_one_does_not() {
        let tile = town(Hall::Office, 4, (24.0, 18.0, 12.5));
        assert!(breach_of(&tile.buildings[0], 9).is_some());
        assert_eq!(halls(&tile, &|_| 1 << 9).len(), 1);
        let all = 1_u64 << crate::FALLEN;
        assert!(halls(&tile, &|_| all).is_empty());
        assert!(hall_looks(&tile, 0, &|_| all).is_none());
        assert!(!buildings_look_as(&tile, &|_| 1 << 9).indices.is_empty());
    }

    #[test]
    fn a_church_shows_its_windows_inside_and_goes_up_to_its_roof() {
        let mut tile = town(Hall::Church, 6, (20.0, 26.0, 9.0));
        tile.buildings[0].purpose = Purpose::Church;
        let (home, pieces) = rooms(&tile);
        assert!(home.levels[0].ceiling_m > 8.5);
        assert!(pieces[0].iter().filter(|it| it.prop == Prop::Pew).count() > 20);
        let church = hall_looks(&tile, 0, &|_| 0).unwrap();
        tile.buildings[0].purpose = Purpose::Office;
        let plain = hall_looks(&tile, 0, &|_| 0).unwrap();
        assert!(church.indices.len() > plain.indices.len() + 500);
    }

    #[test]
    fn a_sign_says_what_a_hall_is_called() {
        let tile = town(Hall::Clinic, 1, (20.0, 12.0, 5.0));
        let mut mesh = BuiltMesh::new(&tile);
        let name = |place: &Place| place.hall().map(|hall| hall.name(place.seed));
        crate::add_shop_names(&mut mesh, &tile, &|_| 0, &name);
        assert!(mesh.indices.len() > 60);
        assert_eq!(Hall::Clinic.name(7), Hall::Clinic.name(7));
        // A tile seen from far off has neither.
        let mut far = tile;
        far.id.level = PAINT_FROM_LEVEL - 1;
        assert!(halls(&far, &|_| 0).is_empty());
    }
}
