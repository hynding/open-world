//! What the ear needs to know of the world to hear it.

use crate::airliners::AirSort;
use crate::{ModSound, ModsHere};
use ow_built::HouseStage;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform};
use ow_port_audio::Space;
use ow_props::Prop;
use ow_session::{NetId, PlayerStatus, Snapshot};
use ow_sound::{Noise, Recipe};
use ow_terrain::CaveNear;
use std::collections::BTreeSet;

/// What is so far over the ear of somebody indoors, or so far under it, is on another storey, in
/// metres: a ceiling is less than two above it, and the floor less than two below.
const OVER_CEILING_M: f64 = 2.0;
const UNDER_FLOOR_M: f64 = 2.1;

/// What lies under someone's feet, as it sounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Underfoot {
    /// A road or a pavement.
    #[default]
    Paving,
    /// The deck of a pier.
    Boards,
    /// A beach.
    Sand,
    /// Open ground.
    Grass,
    /// Bare rock, as on the floor of a cave.
    Rock,
    /// The floor of a room.
    Floor,
}

/// The call of a small animal near by, or its leap into the water, or somebody in the sea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmallCall {
    /// What it sounds like.
    pub recipe: Recipe,
    /// Where it is, in Earth-centred metres.
    pub at: DVec3,
    /// How fast the sound is played: 1 as it was made. Each animal has its own.
    pub pitch: f32,
}

/// A creek near by with water in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Creek {
    /// The nearest place of it, in Earth-centred metres.
    pub place: DVec3,
    /// How much of its bed the water fills: a stage as in
    /// [`ow_terrain::StreamRuns::stage`].
    pub stage: usize,
    /// Whether the player is in its water.
    pub is_in: bool,
}

/// What shuts the player off from the sounds of the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shut {
    /// Nothing: they are in the open.
    #[default]
    Out,
    /// The walls of a building.
    House,
    /// The windows of a car or a bus.
    Vehicle,
    /// The sea.
    Water,
}

/// A building as it stands in the way of sound: its outline in metres east
/// and north of [`Around::frame`], and the heights of its foot and its top
/// in metres above the ellipsoid.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    /// The corners of its outline, in order.
    pub corners: Vec<(f64, f64)>,
    /// Where its walls begin and end.
    pub height_m: (f64, f64),
    /// Whether it is one high room, with no storeys in it.
    pub is_a_hall: bool,
}

/// A house near by that is being taken down or built.
#[derive(Debug, Clone, PartialEq)]
pub struct HouseWork {
    /// How it goes with it.
    pub stage: HouseStage,
    /// Where those who work on it stand when they are there, in Earth-centred metres, the first
    /// of them in its middle.
    pub posts: Vec<DVec3>,
}

/// What is heard of the docks near by.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Harbor {
    /// Places along the docks that float, in Earth-centred metres at the height of the sea.
    pub floats: Vec<DVec3>,
    /// The masts of the sailing boats that are moored there: halfway up each, in Earth-centred
    /// metres.
    pub masts: Vec<DVec3>,
    /// What stands on the docks: what it is and its middle, in Earth-centred metres.
    pub things: Vec<(Prop, DVec3)>,
}

/// What stands and grows around the player. It is worked out now and then,
/// not every frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Around {
    /// The frame that [`Block`] is measured in: near the player, and at
    /// height 0 on the ellipsoid.
    pub frame: LocalFrame,
    /// Where the player was, in metres east and north of the frame and
    /// above the ellipsoid.
    pub ear: (f64, f64, f64),
    /// The buildings near enough to stand in the way.
    pub blocks: Vec<Block>,
    /// How much the walls about give sounds back, 0 to 1.
    pub echo: f32,
    /// What it sounds like when they do.
    pub space: Space,
    /// What shuts the player off.
    pub shut: Shut,
    /// What is under their feet.
    pub underfoot: Underfoot,
    /// Whether they are on one of the floors or ramps of a garage for cars.
    pub in_garage: bool,
    /// Places along the shore where waves break, in Earth-centred metres.
    pub shore: Vec<DVec3>,
    /// How far the nearest shore of the sea is, in metres; infinite when
    /// there is none about.
    pub sea_m: f64,
    /// The nearest creek with water in it, if one is near enough to hear.
    pub creek: Option<Creek>,
    /// Where the edge of a spent wave on the sand is nearest, in Earth-centred metres, and how
    /// fast it goes, in metres per second, up the beach above 0.
    pub run_up: Option<(DVec3, f64)>,
    /// The fountains near by that run, in Earth-centred metres.
    pub fountains: Vec<DVec3>,
    /// The dust devils near by, in Earth-centred metres.
    pub whirls: Vec<DVec3>,
    /// The feet of the waterspouts about, in Earth-centred metres.
    pub waterspouts: Vec<DVec3>,
    /// The bells of the churches about, in Earth-centred metres.
    pub bells: Vec<DVec3>,
    /// The shops near by that are being fitted out to open soon, in Earth-centred metres.
    pub fitted_out: Vec<DVec3>,
    /// The houses near by that are being taken down or built.
    pub works: Vec<HouseWork>,
    /// What stands outdoors near by and makes a sound of its own: what it is and its middle, in
    /// Earth-centred metres.
    pub things: Vec<(Prop, DVec3)>,
    /// The grills in gardens near by that somebody cooks on now, in Earth-centred metres.
    pub grills: Vec<DVec3>,
    /// The docks near by.
    pub harbor: Harbor,
    /// The nearest place of a rip current near by, in Earth-centred metres, and how strong it is,
    /// 0 to 1.
    pub rip: Option<(DVec3, f32)>,
    /// Trees near by, in Earth-centred metres.
    pub trees: Vec<DVec3>,
    /// How much of a town this is, from 0 for none to 1 for its middle.
    pub town: f32,
    /// What is on fire, in Earth-centred metres.
    pub fires: Vec<DVec3>,
    /// The cave the player is in, or one near by.
    pub cave: Option<CaveNear>,
    /// The things near by that hum, tick or play while there is power, and where each stands,
    /// in Earth-centred metres. What makes no sound may be among them.
    pub machines: Vec<(Prop, DVec3)>,
    /// The same of what mods and players have put down.
    pub placed: Vec<(Prop, DVec3)>,
}

impl Default for Around {
    fn default() -> Self {
        Self {
            frame: LocalFrame::at(Geodetic::new(0.0, 0.0, 0.0)),
            ear: (0.0, 0.0, 0.0),
            blocks: Vec::new(),
            echo: 0.0,
            space: Space::default(),
            shut: Shut::Out,
            underfoot: Underfoot::Paving,
            in_garage: false,
            shore: Vec::new(),
            sea_m: f64::INFINITY,
            creek: None,
            run_up: None,
            fountains: Vec::new(),
            whirls: Vec::new(),
            waterspouts: Vec::new(),
            bells: Vec::new(),
            fitted_out: Vec::new(),
            works: Vec::new(),
            things: Vec::new(),
            grills: Vec::new(),
            harbor: Harbor::default(),
            rip: None,
            trees: Vec::new(),
            town: 0.0,
            fires: Vec::new(),
            cave: None,
            machines: Vec::new(),
            placed: Vec::new(),
        }
    }
}

/// How far from a wall what hangs on it is at the most, and how far inside it is heard, in
/// metres.
const HANGS_WITHIN_M: f64 = 1.0;
const INSIDE_M: f64 = 1.5;

/// So far into a cave hardly anything is left of what is all around outside, in metres, and
/// what that is less by there, in decibels.
const CAVE_SHUTS_M: f64 = 13.0;
const CAVE_SHUTS_DB: f32 = 20.0;
/// The same for what sounds at one place outside, and the pitch nothing is left above of it,
/// in hertz.
const FROM_OUTSIDE_DB: f32 = 13.0;
const FROM_OUTSIDE_HZ: (f32, f32) = (12_000.0, 1_400.0);
/// How far from the line between the ends of a cave what is in it may be, over half its
/// width, in metres: caves bend.
const BENDS_M: f64 = 2.5;

/// Where along the way from `a` to `b` a wall from `c` to `d` crosses it, 0
/// to 1, if it does.
fn crosses(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> Option<f64> {
    let (way, wall) = ((b.0 - a.0, b.1 - a.1), (d.0 - c.0, d.1 - c.1));
    let across = way.0 * wall.1 - way.1 * wall.0;
    if across.abs() < 1e-9 {
        return None;
    }
    let from = (c.0 - a.0, c.1 - a.1);
    let along = (from.0 * wall.1 - from.1 * wall.0) / across;
    let on_wall = (from.0 * way.1 - from.1 * way.0) / across;
    ((0.0..=1.0).contains(&along) && (0.0..=1.0).contains(&on_wall)).then_some(along)
}

impl Around {
    /// A place as metres east and north of the frame and above the
    /// ellipsoid.
    pub fn local(&self, place: DVec3) -> (f64, f64, f64) {
        let local = self.frame.to_local(place);
        (local.x, -local.z, local.y)
    }

    /// How shut off from the open the player is by the rock of a cave they are in, 0 to 1.
    pub fn deep_in_cave(&self) -> f32 {
        let in_m = self.cave.and_then(|cave| cave.in_m);
        in_m.map_or(0.0, |in_m| (in_m / CAVE_SHUTS_M).clamp(0.0, 1.0) as f32)
    }

    /// What is all around outside is so much louder where the player is, in decibels: less
    /// than nothing. `house_db` is that of the walls of a house or the windows of a car.
    pub(super) fn ambience_db(&self, house_db: f32) -> f32 {
        if self.shut == Shut::Out {
            -CAVE_SHUTS_DB * self.deep_in_cave()
        } else {
            house_db
        }
    }

    /// What the rock takes from something that sounds at a place, in decibels, and the pitch
    /// it leaves nothing above, in hertz, if the player is in a cave and it is not.
    pub(super) fn rock_takes(&self, place: DVec3) -> Option<(f32, f32)> {
        let deep = self.deep_in_cave();
        let cave = self.cave.filter(|_| deep > 0.0)?;
        let (mouth, end) = (cave.mouth.to_ecef(), cave.end.to_ecef());
        let way = end - mouth;
        let along = ((place - mouth).dot(way) / way.dot(way).max(1e-6)).clamp(0.0, 1.0);
        let aside_m = place.distance(mouth + way * along);
        let (bright_hz, dull_hz) = FROM_OUTSIDE_HZ;
        (aside_m > cave.mouth_m[0].max(cave.mouth_m[1]) * 0.5 + BENDS_M).then(|| {
            let hz = bright_hz * (dull_hz / bright_hz).powf(deep);
            (FROM_OUTSIDE_DB * deep, hz)
        })
    }

    /// Whether a wall stands between the player and a place.
    pub fn is_behind_wall(&self, place: DVec3) -> bool {
        let to = self.local(place);
        self.blocks.iter().any(|block| {
            block.walls().any(|(from, until)| {
                crosses((self.ear.0, self.ear.1), (to.0, to.1), from, until).is_some_and(|along| {
                    let height_m = self.ear.2 + (to.2 - self.ear.2) * along;
                    (block.height_m.0..block.height_m.1).contains(&height_m)
                })
            })
        })
    }

    /// The building the player is in, if they are in one.
    fn house(&self) -> Option<&Block> {
        let (east, north, up) = self.ear;
        self.blocks.iter().find(|block| {
            (block.height_m.0..block.height_m.1).contains(&up) && block.is_around((east, north))
        })
    }

    /// Whether a floor lies between a player who is indoors and a place in the same building.
    pub(super) fn is_on_another_storey(&self, place: DVec3) -> bool {
        let over_m = self.local(place).2 - self.ear.2;
        !(-UNDER_FLOOR_M..OVER_CEILING_M).contains(&over_m)
            && self.house().is_some_and(|house| !house.is_a_hall)
    }

    /// How far over the ear of a player who is indoors the top of the building is, in metres.
    pub(super) fn under_roof_m(&self) -> f64 {
        self.house()
            .map_or(0.0, |house| house.height_m.1 - self.ear.2)
    }

    /// Where something that hangs on the outside of a wall is heard, for a building's own alarm: just
    /// inside for whoever is in the building, as it sounds in its rooms too, and otherwise where
    /// it is.
    pub fn sounds_in(&self, place: DVec3) -> DVec3 {
        let (to, ear) = (self.local(place), self.ear);
        let is_theirs = self.shut == Shut::House
            && self.blocks.iter().any(|block| {
                block.height_m.0 <= ear.2
                    && ear.2 < block.height_m.1
                    && block.is_around((ear.0, ear.1))
                    && block.wall_from_m((to.0, to.1)) < HANGS_WITHIN_M
            });
        if !is_theirs {
            return place;
        }
        let way = (ear.0 - to.0, ear.1 - to.1);
        let share = (INSIDE_M / way.0.hypot(way.1).max(1e-6)).min(1.0);
        let (east, north) = (to.0 + way.0 * share, to.1 + way.1 * share);
        self.frame.to_world(DVec3::new(east, to.2, -north))
    }

    /// How far from the player the nearest wall towards a compass direction
    /// in radians is, in metres, if one is within `within_m`.
    pub fn wall_towards_m(&self, heading_rad: f64, within_m: f64) -> Option<f64> {
        let (sin, cos) = heading_rad.sin_cos();
        let to = (self.ear.0 + sin * within_m, self.ear.1 + cos * within_m);
        self.blocks
            .iter()
            .filter(|block| (block.height_m.0..block.height_m.1).contains(&self.ear.2))
            .flat_map(Block::walls)
            .filter_map(|(from, until)| crosses((self.ear.0, self.ear.1), to, from, until))
            .min_by(f64::total_cmp)
            .map(|along| along * within_m)
    }
}

impl Block {
    /// Whether a place, in metres east and north of the frame, is within its walls.
    fn is_around(&self, place: (f64, f64)) -> bool {
        let crossed = self
            .walls()
            .filter(|((_, from), (_, until))| (*from > place.1) != (*until > place.1));
        crossed
            .filter(|(from, until)| {
                let along = (place.1 - from.1) / (until.1 - from.1);
                place.0 < from.0 + (until.0 - from.0) * along
            })
            .count()
            % 2
            == 1
    }

    /// How far from its nearest wall a place is, in metres.
    fn wall_from_m(&self, place: (f64, f64)) -> f64 {
        let from_wall = |(from, until): ((f64, f64), (f64, f64))| {
            let wall = (until.0 - from.0, until.1 - from.1);
            let to = (place.0 - from.0, place.1 - from.1);
            let along = (to.0 * wall.0 + to.1 * wall.1) / (wall.0.powi(2) + wall.1.powi(2));
            // A wall without a length has no way along it.
            let along = if along.is_finite() {
                along.clamp(0.0, 1.0)
            } else {
                0.0
            };
            (to.0 - wall.0 * along).hypot(to.1 - wall.1 * along)
        };
        self.walls().map(from_wall).fold(f64::INFINITY, f64::min)
    }

    /// Its walls, each from one corner to the next.
    fn walls(&self) -> impl Iterator<Item = ((f64, f64), (f64, f64))> {
        let next = self.corners.iter().cycle().skip(1);
        self.corners
            .iter()
            .zip(next)
            .map(|(from, until)| (*from, *until))
    }
}

/// Something that stands somewhere and sounds while there is power, such as
/// a carousel's organ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixedSound {
    /// What it plays.
    pub recipe: Recipe,
    /// Where it stands.
    pub at: Geodetic,
    /// The hours it plays between, in local solar time, such as 10 to 22.
    pub hours: (f64, f64),
}

/// A ride's train or a big wheel, as it is heard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ride {
    /// A train of a roller coaster: where its middle is, in Earth-centred
    /// metres.
    Train(DVec3),
    /// A big wheel: its hub, and how fast it turns in radians per second.
    Wheel(DVec3, f64),
}

/// What there is to hear of the mods of the server's world.
#[derive(Debug, Clone, Copy)]
pub struct FromMods<'a> {
    /// The mods, their files, and how high their places are.
    pub mods: &'a ModsHere,
    /// What their scripts have had played since the frame before.
    pub played: &'a [ModSound],
    /// The places that are broken down and make no sound any more.
    pub quiet: &'a BTreeSet<u32>,
}

/// A moment of a film that is heard: whoever is filmed is one among others there, and the ear
/// is where the camera is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Filmed {
    /// How many seconds of the moment go by in one of the film: 0 while it stands still, when
    /// nothing is heard.
    pub pace: f32,
    /// Whether whoever is filmed is in something with an engine, which runs even as it stands.
    pub runs: bool,
}

/// Everything there is to hear in one frame.
#[derive(Clone, Copy)]
pub struct SoundScene<'a> {
    /// What the server shows.
    pub snapshot: &'a Snapshot,
    /// What the server says of this player.
    pub status: &'a PlayerStatus,
    /// The entity the player is: themselves, or what they ride.
    pub own: NetId,
    /// Where the player hears from and which way they face.
    pub ear: Transform,
    /// The time everyone shares, in seconds of play.
    pub seconds: f64,
    /// Seconds since the frame before.
    pub elapsed_s: f64,
    /// What the server said was heard since then.
    pub noises: &'a [Noise],
    /// What stands and grows around.
    pub around: &'a Around,
    /// The rides near by.
    pub rides: &'a [Ride],
    /// What plays by itself.
    pub fixed: &'a [FixedSound],
    /// Where fireworks are let off from.
    pub fireworks_from: Option<Geodetic>,
    /// The airliners that are heard: the number of each, what it is, and where the sound
    /// that arrives now was made, in Earth-centred metres.
    pub airliners: &'a [(u64, AirSort, DVec3)],
    /// The aeroplanes of an air show that are heard: which, and where the sound that arrives
    /// now was made, in Earth-centred metres.
    pub show_planes: &'a [(u64, DVec3)],
    /// Where flocks of pigeons went up since the frame before, in Earth-centred metres.
    pub flocks_up: &'a [DVec3],
    /// Where crabs took fright and ran since the frame before, in Earth-centred metres.
    pub crabs_off: &'a [DVec3],
    /// What small animals and people in the sea let hear since the frame before.
    pub small_calls: &'a [SmallCall],
    /// How high the sun is, in radians.
    pub sun_rad: f64,
    /// The hour of the day by the sun, 0 to 24.
    pub hour: f64,
    /// How what is heard is filmed, if it is not the player who hears it as it happens. The
    /// other times here are those of the moment that is filmed.
    pub film: Option<Filmed>,
    /// What mods bring to be heard, if the server has any.
    pub from_mods: Option<FromMods<'a>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A house ten metres square, twenty to thirty metres north.
    fn beside_a_house() -> Around {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 0.0));
        Around {
            frame,
            ear: (0.0, 0.0, 11.7),
            blocks: vec![Block {
                corners: vec![(-5.0, 20.0), (5.0, 20.0), (5.0, 30.0), (-5.0, 30.0)],
                height_m: (10.0, 17.0),
                is_a_hall: false,
            }],
            ..Around::default()
        }
    }

    fn at(around: &Around, east: f64, north: f64, up: f64) -> DVec3 {
        around.frame.to_world(DVec3::new(east, up, -north))
    }

    #[test]
    fn a_house_stands_in_the_way_of_what_is_behind_it_only() {
        let around = beside_a_house();
        assert!(around.is_behind_wall(at(&around, 0.0, 40.0, 11.0)));
        assert!(!around.is_behind_wall(at(&around, 0.0, 15.0, 11.0)));
        assert!(!around.is_behind_wall(at(&around, 20.0, 20.0, 11.0)));
        // Nor of what flies over it.
        assert!(!around.is_behind_wall(at(&around, 0.0, 40.0, 60.0)));
    }

    #[test]
    fn an_alarm_on_a_house_is_heard_within_it() {
        let mut around = beside_a_house();
        let alarm = at(&around, 0.0, 19.9, 12.7);
        assert_eq!(around.sounds_in(alarm), alarm);
        around.ear = (1.0, 26.0, 11.7);
        around.shut = Shut::House;
        assert!(around.is_behind_wall(alarm));
        let heard = around.sounds_in(alarm);
        assert!(!around.is_behind_wall(heard));
        assert!(heard.distance(alarm) < 1.6);
        // That of the house over the street stays out there.
        let other = at(&around, 0.0, 5.0, 12.7);
        assert_eq!(around.sounds_in(other), other);
    }

    #[test]
    fn walls_are_found_the_way_one_looks() {
        let around = beside_a_house();
        let ahead = around.wall_towards_m(0.0, 50.0).unwrap();
        assert!((ahead - 20.0).abs() < 1e-6, "{ahead}");
        assert_eq!(around.wall_towards_m(0.0, 15.0), None);
        assert_eq!(around.wall_towards_m(std::f64::consts::PI, 50.0), None);
    }
}
