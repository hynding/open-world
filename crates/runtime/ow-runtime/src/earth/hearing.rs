//! What stands around the player, as it matters to the ear: worked out now
//! and then from the tiles held for drawing.

use crate::PlacedLandmark;
use crate::earth::BuiltLayer;
use crate::earth::built::Standing;
use crate::paving::{Flat, is_by_a_wall, is_road_at};
use crate::play::inside_footprint;
use crate::play::sound::{Around, Block, Harbor, Shut, Underfoot};
use ow_built::Building;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_audio::Space;
use ow_session::PlayerActivity;
use ow_terrain::CaveNear;
use std::f64::consts::{PI, TAU};

/// How often the surroundings are worked out again, in frames, and how far
/// the player may go before they are worked out sooner, in metres.
const EVERY_FRAMES: u32 = 30;
const SOONER_M: f64 = 12.0;
/// How far off buildings are minded, in metres.
const BLOCKS_WITHIN_M: f64 = 140.0;
/// How far off buildings are counted to say how much of a town this is, in
/// metres, and what share of the ground they cover in the middle of one.
const TOWN_WITHIN_M: f64 = 450.0;
/// How far off the bells of churches are listened for, in metres.
const BELLS_WITHIN_M: f64 = 1_400.0;
/// The same for machines that hum, in metres.
const MACHINES_WITHIN_M: f64 = 30.0;
const TOWN_COVER: f64 = 0.28;
/// How far off the middle of a landmark may be for its rooms to be minded,
/// in metres.
const HALLS_WITHIN_M: f64 = 200.0;
/// How far off shops that are being fitted out are listened for, in metres.
const FITTED_OUT_WITHIN_M: f64 = 80.0;
/// The same for houses that are taken down or built, and for what stands on squares, beaches and
/// quays and is heard, in metres.
const WORKS_WITHIN_M: f64 = 160.0;
const THINGS_WITHIN_M: f64 = 60.0;
/// How far off trees are listened to, in metres, and the most of them.
const TREES_WITHIN_M: f64 = 60.0;
const MOST_TREES: usize = 40;
/// How far off burning trees are listened to, in metres.
const FIRES_WITHIN_M: f64 = 400.0;
/// The ways the shore is looked for, how far off in metres, and how nearly
/// it is found, as so many halvings of the last step.
const SHORE_WAYS: usize = 16;
const SHORE_STEPS_M: [f64; 8] = [15.0, 30.0, 60.0, 120.0, 240.0, 480.0, 1_000.0, 2_000.0];
const SHORE_HALVINGS: usize = 5;
/// Places along the shore nearer to each other than this break as one, in
/// metres.
const BREAKS_APART_M: f64 = 18.0;
/// Ground lower than this is sea, in metres above the ellipsoid's sea level.
const SEA_BELOW_M: f64 = -0.02;
/// The ways walls are looked for, and how far off one still echoes, in
/// metres.
const ECHO_WAYS: usize = 8;
const ECHOES_WITHIN_M: f64 = 35.0;
/// How much of a sound comes back in a room, 0 to 1.
const ROOM_ECHO: f32 = 0.45;
/// How long sound lives on in a room, between walls out of doors, and in
/// the open, in seconds, and how much duller it comes back, 0 to 1.
const ROOM: Space = Space {
    dies_s: 0.5,
    dulls: 0.6,
};
/// How much comes back between the walls of a cave, 0 to 1, and how it dies away.
const CAVE_ECHO: f32 = 0.6;
const CAVE: Space = Space {
    dies_s: 1.8,
    dulls: 0.35,
};
const STREET: Space = Space {
    dies_s: 1.3,
    dulls: 0.45,
};
/// An echo weaker than this does not make a street, 0 to 1.
const STREET_FROM: f32 = 0.08;
/// How high the ear is over the middle of the body, in metres.
const EAR_ABOVE_M: f64 = 0.7;
/// A flat top this far above the ground is a deck or a roof, in metres. One
/// over ground lower than so much above the sea is a pier, of boards.
const DECK_FROM_M: f64 = 1.0;
const PIER_OVER_M: f64 = 4.0;
/// Sand reaches so far from the sea, in metres, and so high above it.
const SAND_WITHIN_M: f64 = 160.0;
const SAND_UP_TO_M: f64 = 5.5;

/// The height of the ground at a latitude and longitude in radians, in
/// metres above the ellipsoid, where it is known.
type GroundM<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

/// Keeps what is around the player up to date.
#[derive(Default)]
pub(crate) struct Surroundings {
    around: Around,
    /// Where they were last worked out for, in Earth-centred metres, and
    /// how many frames ago.
    last: Option<(DVec3, u32)>,
    /// What is underfoot there out of doors.
    ground: Underfoot,
}

/// The ground a building covers, in square metres.
fn covers_m2(corners: &[(f64, f64)]) -> f64 {
    let next = corners.iter().cycle().skip(1);
    corners
        .iter()
        .zip(next)
        .map(|(a, b)| a.0 * b.1 - b.0 * a.1)
        .sum::<f64>()
        .abs()
        * 0.5
}

/// Places along the shore, and how far the nearest is, in metres; none when
/// the sea is not about.
fn shore(place: Geodetic, flat: &Flat, ground_m: GroundM<'_>) -> (Vec<DVec3>, f64) {
    let is_sea = |away_m: f64, (sin, cos): (f64, f64)| {
        let (latitude, longitude) = flat.back(sin * away_m, cos * away_m);
        ground_m(latitude, longitude).map(|height| height < SEA_BELOW_M)
    };
    let mut found: Vec<(f64, DVec3)> = Vec::new();
    let Some(from_sea) =
        ground_m(place.latitude_rad, place.longitude_rad).map(|height| height < SEA_BELOW_M)
    else {
        return (Vec::new(), f64::INFINITY);
    };
    for way in 0..SHORE_WAYS {
        let towards = (way as f64 / SHORE_WAYS as f64 * TAU).sin_cos();
        let mut near_m = 0.0;
        for far_m in SHORE_STEPS_M {
            match is_sea(far_m, towards) {
                Some(sea) if sea != from_sea => {
                    let (mut near, mut far) = (near_m, far_m);
                    for _ in 0..SHORE_HALVINGS {
                        let middle = (near + far) * 0.5;
                        if is_sea(middle, towards) == Some(from_sea) {
                            near = middle;
                        } else {
                            far = middle;
                        }
                    }
                    let (latitude, longitude) = flat.back(towards.0 * far, towards.1 * far);
                    found.push((far, Geodetic::new(latitude, longitude, 0.0).to_ecef()));
                    break;
                }
                Some(_) => near_m = far_m,
                None => break,
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    let nearest_m = found.first().map_or(f64::INFINITY, |(away_m, _)| *away_m);
    let mut places: Vec<DVec3> = Vec::new();
    for (_, place) in found {
        if places
            .iter()
            .all(|other| other.distance(place) > BREAKS_APART_M)
        {
            places.push(place);
        }
    }
    (places, nearest_m)
}

/// What is under the feet of someone in the middle of `flat`.
fn underfoot(
    standing: &Standing<'_>,
    flat: &Flat,
    ground_height_m: Option<f64>,
    deck_m: Option<f64>,
    sea_m: f64,
) -> Underfoot {
    let ground = ground_height_m.unwrap_or(f64::INFINITY);
    if deck_m.is_some_and(|deck| deck - ground > DECK_FROM_M) {
        return if ground < PIER_OVER_M {
            Underfoot::Boards
        } else {
            Underfoot::Paving
        };
    }
    if is_road_at(standing.roads.iter().copied(), flat) {
        return Underfoot::Paving;
    }
    if sea_m < SAND_WITHIN_M && ground < SAND_UP_TO_M {
        return Underfoot::Sand;
    }
    if is_by_a_wall(standing.buildings.iter().copied(), flat) {
        Underfoot::Paving
    } else {
        Underfoot::Grass
    }
}

impl Surroundings {
    /// What the player's feet were on when it was last looked.
    pub(crate) fn underfoot(&self) -> Underfoot {
        self.around.underfoot
    }

    /// What is around a player at `place`, the middle of their body, who is
    /// doing `activity`.
    pub(crate) fn at(
        &mut self,
        place: Geodetic,
        activity: PlayerActivity,
        built: Option<&BuiltLayer>,
        landmarks: &[PlacedLandmark],
        ground_m: GroundM<'_>,
    ) -> &mut Around {
        let world = place.to_ecef();
        let is_stale = self.last.is_none_or(|(before, frames)| {
            frames >= EVERY_FRAMES || before.distance(world) > SOONER_M
        });
        if is_stale {
            self.work_out(place, built, landmarks, ground_m);
            self.last = Some((world, 0));
        } else if let Some((_, frames)) = &mut self.last {
            *frames += 1;
        }
        let (east, north, up) = self.around.local(world);
        self.around.ear = (east, north, up + EAR_ABOVE_M);
        self.around.shut = match activity {
            PlayerActivity::Diving | PlayerActivity::Submerged => Shut::Water,
            PlayerActivity::Driving
            | PlayerActivity::OnBus
            | PlayerActivity::DrivingTrain
            | PlayerActivity::Passenger
            | PlayerActivity::OnLift
            | PlayerActivity::Flying
            | PlayerActivity::Helicopter => Shut::Vehicle,
            _ if self.is_indoors() => Shut::House,
            _ => Shut::Out,
        };
        // Wherever a building stands, on whichever storey, it has a floor. That of a pier's
        // halls is its deck.
        let has_floor = self.around.shut == Shut::House && self.ground != Underfoot::Boards;
        self.around.underfoot = if has_floor {
            Underfoot::Floor
        } else {
            self.ground
        };
        &mut self.around
    }

    /// Whether a building near by stands between the player and the sun, which
    /// is that way from anywhere on Earth.
    pub(crate) fn is_shaded(&self, sun_direction: DVec3) -> bool {
        let (east, north, up) = self.around.ear;
        let ear = self.around.frame.to_world(DVec3::new(east, up, -north));
        self.around
            .is_behind_wall(ear + sun_direction * BLOCKS_WITHIN_M)
    }

    /// Whether the player's ear is within the walls of a building.
    pub(crate) fn is_indoors(&self) -> bool {
        let (east, north, up) = self.around.ear;
        self.around.blocks.iter().any(|block| {
            (block.height_m.0..block.height_m.1).contains(&up)
                && inside_footprint(&block.corners, (east, north))
        })
    }

    fn work_out(
        &mut self,
        place: Geodetic,
        built: Option<&BuiltLayer>,
        landmarks: &[PlacedLandmark],
        ground_m: GroundM<'_>,
    ) {
        let flat = Flat::around(place);
        let frame = LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0));
        let ground = ground_m(place.latitude_rad, place.longitude_rad);
        let deck = built.and_then(|built| {
            built.flat_top_under(
                place.latitude_rad,
                place.longitude_rad,
                place.height_m + DECK_FROM_M - EAR_ABOVE_M,
            )
        });
        let (shore, sea_m) = shore(place, &flat, ground_m);
        let standing = built
            .map(|built| built.standing_near(&flat, TOWN_WITHIN_M))
            .unwrap_or_default();
        let corners = |building: &Building| -> Vec<(f64, f64)> {
            building
                .footprint
                .iter()
                .map(|corner| flat.of(*corner))
                .collect()
        };
        let mut covered_m2 = 0.0;
        let mut blocks = Vec::new();
        for building in &standing.buildings {
            let corners = corners(building);
            covered_m2 += covers_m2(&corners);
            if corners
                .iter()
                .any(|(east, north)| east.hypot(*north) < BLOCKS_WITHIN_M)
            {
                blocks.push(Block {
                    corners,
                    height_m: (
                        f64::from(building.base_m),
                        f64::from(building.base_m + building.height_m),
                    ),
                    is_a_hall: false,
                });
            }
        }
        let world = place.to_ecef();
        // The halls of landmarks stand where blocks of the map were left out.
        let halls = landmarks
            .iter()
            .filter(|landmark| landmark.foot.to_ecef().distance(world) < HALLS_WITHIN_M)
            .flat_map(PlacedLandmark::rooms);
        for (floor, high_m) in halls {
            let floor = floor.map(|corner| frame.to_local(corner));
            let low_m = floor[0].y;
            blocks.push(Block {
                corners: floor.map(|corner| (corner.x, -corner.z)).to_vec(),
                height_m: (low_m, low_m + high_m),
                is_a_hall: true,
            });
        }
        let mut trees: Vec<(f64, DVec3)> = standing
            .trees
            .iter()
            .map(|tree| (tree.distance(world), *tree))
            .filter(|(away_m, _)| *away_m < TREES_WITHIN_M)
            .collect();
        trees.sort_by(|a, b| a.0.total_cmp(&b.0));
        trees.truncate(MOST_TREES);
        let mut around = Around {
            whirls: Vec::new(),
            waterspouts: Vec::new(),
            frame,
            ear: (0.0, 0.0, place.height_m + EAR_ABOVE_M),
            blocks,
            echo: 0.0,
            space: Space::default(),
            shut: Shut::Out,
            creek: None,
            run_up: None,
            fountains: Vec::new(),
            bells: built.map_or_else(Vec::new, |built| built.bells_near(world, BELLS_WITHIN_M)),
            fitted_out: built.map_or_else(Vec::new, |built| {
                built.fitted_out_near(world, FITTED_OUT_WITHIN_M)
            }),
            works: built.map_or_else(Vec::new, |built| built.works_near(world, WORKS_WITHIN_M)),
            things: built.map_or_else(Vec::new, |built| {
                built.sounding_near(world, THINGS_WITHIN_M)
            }),
            grills: Vec::new(),
            harbor: Harbor::default(),
            rip: None,
            underfoot: underfoot(&standing, &flat, ground, deck, sea_m),
            shore,
            sea_m,
            trees: trees.into_iter().map(|(_, tree)| tree).collect(),
            town: (covered_m2 / (PI * TOWN_WITHIN_M * TOWN_WITHIN_M) / TOWN_COVER).min(1.0) as f32,
            fires: standing
                .fires
                .into_iter()
                .filter(|fire| fire.distance(world) < FIRES_WITHIN_M)
                .collect(),
            cave: None,
            placed: Vec::new(),
            machines: built.map_or_else(Vec::new, |built| {
                built.machines_near(world, MACHINES_WITHIN_M)
            }),
        };
        let given_back: f64 = (0..ECHO_WAYS)
            .filter_map(|way| {
                around.wall_towards_m(way as f64 / ECHO_WAYS as f64 * TAU, ECHOES_WITHIN_M)
            })
            .map(|away_m| 1.0 - away_m / ECHOES_WITHIN_M)
            .sum();
        // Half of what is sent out goes up and never comes back.
        around.echo = (given_back / ECHO_WAYS as f64 * 0.5) as f32;
        if around.echo > STREET_FROM {
            around.space = STREET;
        }
        self.ground = around.underfoot;
        self.around = around;
        if self.is_indoors() {
            self.around.echo = ROOM_ECHO;
            self.around.space = ROOM;
        }
    }
}

impl Around {
    /// Takes the cave the player is in, or one near by. In it everything is heard as it is
    /// between walls of rock.
    pub(crate) fn go_by_a_cave(&mut self, cave: Option<CaveNear>) {
        self.cave = cave;
        let Some(cave) = cave.filter(|cave| cave.in_m.is_some()) else {
            return;
        };
        self.echo = CAVE_ECHO;
        self.space = CAVE;
        if cave.has_floor {
            self.underfoot = Underfoot::Rock;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Land that ends in sea to the south, forty metres from the middle.
    fn beach(latitude_rad: f64, _: f64) -> Option<f64> {
        let north_m = (latitude_rad - 34.0_f64.to_radians()) * ow_geo::WGS84_A_M;
        Some((north_m + 40.0) * 0.05)
    }

    #[test]
    fn the_sea_is_found_where_the_land_ends() {
        let place = Geodetic::from_degrees(34.0, -118.5, 3.0);
        let mut surroundings = Surroundings::default();
        let around = surroundings.at(place, PlayerActivity::OnFoot, None, &[], &beach);
        assert!((around.sea_m - 40.0).abs() < 2.0, "{}", around.sea_m);
        assert!(around.shore.len() >= 3, "{}", around.shore.len());
        for shore in &around.shore {
            let (_, north, _) = around.local(*shore);
            assert!((north + 40.0).abs() < 60.0 && north < 0.0, "{north}");
        }
        assert_eq!(around.underfoot, Underfoot::Sand);
        assert_eq!(around.shut, Shut::Out);
    }

    #[test]
    fn far_from_the_sea_there_is_none_to_hear_and_the_ground_is_grass() {
        let place = Geodetic::from_degrees(34.0, -118.5, 101.0);
        let mut surroundings = Surroundings::default();
        let around = surroundings.at(place, PlayerActivity::Driving, None, &[], &|_, _| {
            Some(100.0)
        });
        assert_eq!(around.sea_m, f64::INFINITY);
        assert!(around.shore.is_empty());
        assert_eq!(around.underfoot, Underfoot::Grass);
        assert_eq!(around.shut, Shut::Vehicle);
    }

    #[test]
    fn a_wall_before_the_sun_casts_shade() {
        let place = Geodetic::from_degrees(34.0, -118.5, 101.0);
        let mut surroundings = Surroundings::default();
        surroundings.at(place, PlayerActivity::OnFoot, None, &[], &|_, _| {
            Some(100.0)
        });
        let (_, _, up) = surroundings.around.ear;
        // Twelve metres high and ten metres to the south.
        surroundings.around.blocks = vec![Block {
            corners: vec![(-20.0, -10.0), (20.0, -10.0), (20.0, -20.0), (-20.0, -20.0)],
            height_m: (up - 2.0, up + 10.0),
            is_a_hall: false,
        }];
        let frame = surroundings.around.frame;
        let sun = |south: f64, high: f64| {
            let towards = DVec3::new(0.0, high, south).normalize_or(DVec3::Y);
            frame.to_world(towards) - frame.to_world(DVec3::ZERO)
        };
        assert!(surroundings.is_shaded(sun(1.0, 0.5)));
        assert!(!surroundings.is_shaded(sun(1.0, 1.5)), "over the roof");
        assert!(!surroundings.is_shaded(sun(-1.0, 0.5)), "from the north");
    }
}
