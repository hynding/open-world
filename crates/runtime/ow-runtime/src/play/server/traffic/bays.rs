//! Fire engines and ambulances that stand inside their station, and the ways between their bays
//! and the road.
//!
//! For each bay it is worked out once how its vehicle gets onto a lane that goes by: straight
//! out through the doorway and round onto the road, clear of the walls, trees and posts. Whoever
//! is called waits for the door to rise and takes that way. Once done they come back to where it
//! ends, stop there, and back in along the same way as soon as it is clear, as crews do.

use super::emergency::{LaneKey, Service, ways_from};
use super::parking::Near;
use super::pumps::{SWEEPS, TIGHTEST_M, WIDE_ENOUGH_M, plan};
use super::standing::Spot;
use super::{InTheWay, LEVELS_APART_M, Lane, PutOut, Shapes, Traffic, TrafficCar, put_out};
use crate::play::GroundTiles;
use ow_built::{RAMP_DOWN, StationBay};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, hypot};
use ow_port_physics::PhysicsPort;
use ow_traffic::{Curve, Pose, RoadClass};
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

/// How far to either side of a bay's middle a lane is looked for that goes by, in metres: at a
/// corner a road may begin just beside the bay.
const ALONG_FRONT_M: [f64; 5] = [0.0, 5.0, -5.0, 10.0, -10.0];
/// How far inside its door the front of a vehicle stands, in metres: the door swings through
/// what is nearer.
const STANDS_IN_M: f64 = 2.2;
/// How far out of the doorway the middle of a vehicle may be where it begins to turn, as shares
/// of half its length.
const TURNS_FROM: [f64; 4] = [0.1, 0.35, 0.6, 0.9];
/// The room it keeps to the sides of the doorway, and to trees and posts, in metres.
const BESIDE_JAMB_M: f64 = 0.12;
const BESIDE_POST_M: f64 = 0.3;
/// The lanes that are looked at pass this near, and a vehicle joins one so far along it from
/// the bay at most, in metres.
const LANES_WITHIN_M: f64 = 45.0;
const JOINS_WITHIN_M: f64 = 40.0;
/// How far from the ends of what cars drive of a lane it joins it, before and beyond, in metres.
const FROM_ENDS_M: (f64, f64) = (2.0, 8.0);
/// How far apart the places are along a lane where it may join, and the poses on a way that are
/// looked at, in metres.
const TRIED_EVERY_M: f64 = 2.0;
const LOOK_EVERY_M: f64 = 0.8;
/// Of the ways of a bay, how many are looked at for what stands in them.
const LOOKED_AT: usize = 160;
/// How much longer a way counts as that crosses the road, and for each metre that it turns
/// tighter, in metres.
const ACROSS_WEIGHS_M: f64 = 18.0;
const TURNS_WEIGH_M: f64 = 4.0;
/// How fast it picks up and slows down between the bay and the road, in metres per second
/// squared, and how fast it goes, forwards and back, in metres per second.
const EASES_M_S2: f64 = 1.3;
const DRIVES_OUT_M_S: f64 = 4.0;
const BACKS_IN_M_S: f64 = 1.7;
/// The room it keeps before what is in its way, and beside it, in metres.
const KEEPS_AHEAD_M: f64 = 1.5;
const KEEPS_ASIDE_M: f64 = 0.3;
/// How far open a door has to stand, 0 to 1, before anything goes through.
const OPEN_ENOUGH: f64 = 0.96;
/// How long a driver sits before they set out or back in, in seconds.
const SITS_S: f64 = 1.0;
/// How near the end of its way a vehicle has to come to rest to back in from there, in metres.
const COMES_WITHIN_M: f64 = 3.0;
/// How long one that comes back waits for its way in to be clear before it gives up, in seconds.
const GIVES_UP_AFTER_S: f64 = 60.0;
/// How far a station is from where one that comes back is put on the road, in metres along it.
const COMES_BACK_FROM_M: std::ops::Range<f64> = 120.0..700.0;
/// The room others leave behind one that is about to back in, in metres.
const LEFT_ROOM_M: f64 = 13.0;
/// How far from the middle of the way into a bay nobody stops, in metres: half the width of a
/// fire engine, half the length of a car and some room.
const STOPS_FROM_WAY_M: f64 = 5.0;
/// From how far before the way of one that backs in a driver slows for it, in metres.
const GIVES_WAY_WITHIN_M: f64 = 50.0;
const LEAVES_ROOM_WITHIN_M: f64 = 30.0;
/// How far somebody on foot reaches, in metres.
const PERSON_M: f64 = 0.35;
/// Half the width of the floor of a bay and of its ramp, in metres.
const FLOOR_HALF_M: f64 = 2.05;

/// A bay: the building it is in, by its tile and its number there, and which of the two it is.
pub(in crate::play::server) type BayKey = ((TileId, u32), usize);

/// What stands about a station that nothing drives into.
pub(in crate::play::server) struct Obstacles<'a> {
    /// Whether a place, Earth-centred, is inside a building.
    pub(in crate::play::server) is_indoors: &'a dyn Fn(DVec3) -> bool,
    /// Trees and posts, Earth-centred.
    pub(in crate::play::server) posts: &'a [DVec3],
}

/// The way from where a vehicle stands in its bay to a lane, in the metres of the bay.
#[derive(Debug, Clone, PartialEq)]
struct Way {
    stands: Pose,
    /// How far it goes on straight before it turns, in metres.
    straight_m: f64,
    round: Curve,
    sweep: f64,
    onto: LaneKey,
    joins_m: f64,
}

impl Way {
    fn length_m(&self) -> f64 {
        self.straight_m + self.round.length_m()
    }

    fn pose(&self, gone_m: f64) -> Pose {
        if gone_m >= self.straight_m {
            return self.round.pose(gone_m - self.straight_m);
        }
        ahead_of(self.stands, gone_m)
    }

    fn turns_at(&self) -> Pose {
        ahead_of(self.stands, self.straight_m)
    }
}

/// A pose so much farther ahead, in metres.
fn ahead_of(pose: Pose, by_m: f64) -> Pose {
    let (sin, cos) = pose.heading_rad.sin_cos();
    Pose {
        at_m: (pose.at_m.0 + sin * by_m, pose.at_m.1 + cos * by_m),
        ..pose
    }
}

/// A bay of a station with whoever belongs there.
#[derive(Debug, Clone)]
pub(super) struct Bay {
    /// The number of its station.
    pub(super) station: usize,
    pub(super) service: Service,
    pub(super) key: BayKey,
    /// About the middle of its sill.
    frame: LocalFrame,
    out_rad: f64,
    way: Way,
    /// For how long it has been empty with nobody on the way back, in seconds.
    empty_s: f64,
}

impl Bay {
    fn place(&self, pose: Pose) -> Geodetic {
        let at = DVec3::new(pose.at_m.0, 0.0, -pose.at_m.1);
        Geodetic::from_ecef(self.frame.to_world(at))
    }

    /// The lane its way leads onto, and how far along that, in metres.
    pub(super) fn joins(&self) -> (LaneKey, f64) {
        (self.way.onto, self.way.joins_m)
    }

    /// Where its vehicle stands, with half its width and half its length in metres.
    fn spot(&self, half_m: (f64, f64)) -> Spot {
        let place = self.place(self.way.stands);
        Spot {
            place,
            heading_rad: self.way.stands.heading_rad,
            half_m,
            kerb: self.place(self.way.pose(self.way.length_m())),
            lane: (self.way.onto, self.way.joins_m),
        }
    }

    /// How far out of the doorway a place is and how far to the side of its middle, in metres.
    fn off_door(&self, at: DVec3) -> (f64, f64) {
        off_door(plan(&self.frame, at), self.out_rad)
    }

    /// How high its floor or the ramp before it is at a place, in metres above the ellipsoid.
    fn floor_m(&self, at: Geodetic) -> Option<f64> {
        let (out_m, aside_m) = self.off_door(at.to_ecef());
        let is_on =
            aside_m.abs() < FLOOR_HALF_M && (-ow_built::BAY_DEEP_M..RAMP_DOWN.1).contains(&out_m);
        let sill_m = Geodetic::from_ecef(self.frame.origin).height_m;
        is_on.then(|| sill_m - out_m.max(0.0) * RAMP_DOWN.0)
    }
}

fn off_door(at_m: (f64, f64), out_rad: f64) -> (f64, f64) {
    let (sin, cos) = out_rad.sin_cos();
    (at_m.0 * sin + at_m.1 * cos, at_m.0 * cos - at_m.1 * sin)
}

/// How far somebody is on the way between a bay and the road, in metres from where they stand
/// in the bay.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Waits in the bay for the door, for so many seconds so far.
    Opens(f64),
    /// Drives out.
    Out(f64),
    /// Stands on the road and waits for the door and a clear way, for so many seconds so far.
    Waits(f64),
    /// Backs in.
    In(f64),
}

/// A vehicle's way out of its bay or back into it.
#[derive(Debug, Clone)]
pub(super) struct Yard {
    bay: Bay,
    stage: Stage,
    speed_m_s: f64,
}

impl Yard {
    fn gone_m(&self) -> f64 {
        match self.stage {
            Stage::Opens(_) => 0.0,
            Stage::Out(gone_m) | Stage::In(gone_m) => gone_m,
            Stage::Waits(_) => self.bay.way.length_m(),
        }
    }

    /// Where the vehicle is and which way it faces.
    pub(super) fn place(&self) -> (Geodetic, f64) {
        let pose = self.bay.way.pose(self.gone_m());
        (self.bay.place(pose), pose.heading_rad)
    }

    /// See [`Bay::floor_m`].
    pub(super) fn floor_m(&self, at: Geodetic) -> Option<f64> {
        self.bay.floor_m(at)
    }

    /// Whether the door has to stand open for it, `half_long_m` metres from its middle to its
    /// ends.
    fn wants_door(&self, half_long_m: f64) -> bool {
        let pose = self.bay.way.pose(self.gone_m());
        let (out_m, _) = off_door(pose.at_m, self.bay.out_rad);
        match self.stage {
            Stage::Out(_) => out_m < half_long_m + 0.8,
            Stage::Opens(_) | Stage::Waits(_) | Stage::In(_) => true,
        }
    }
}

/// The corners of a vehicle in a pose and the middles of its sides, in metres.
fn edge(pose: Pose, half_m: (f64, f64)) -> [(f64, f64); 10] {
    let (sin, cos) = pose.heading_rad.sin_cos();
    [
        (-1.0, -1.0),
        (-1.0, -0.5),
        (-1.0, 0.0),
        (-1.0, 0.5),
        (-1.0, 1.0),
        (1.0, -1.0),
        (1.0, -0.5),
        (1.0, 0.0),
        (1.0, 0.5),
        (1.0, 1.0),
    ]
    .map(|(right, ahead)| {
        let (right_m, ahead_m) = (right * half_m.0, ahead * half_m.1);
        (
            pose.at_m.0 + cos * right_m + sin * ahead_m,
            pose.at_m.1 - sin * right_m + cos * ahead_m,
        )
    })
}

/// Whether a vehicle in a pose is clear of a place, by some metres.
fn is_clear_of(pose: Pose, half_m: (f64, f64), at_m: (f64, f64), by_m: f64) -> bool {
    let off = (at_m.0 - pose.at_m.0, at_m.1 - pose.at_m.1);
    let (ahead_m, right_m) = off_door(off, pose.heading_rad);
    ahead_m.abs() > half_m.1 + by_m || right_m.abs() > half_m.0 + by_m
}

/// The best way out of a bay for a vehicle, among lanes that go by.
fn best_way(
    lanes: &BTreeMap<TileId, Vec<Lane>>,
    (frame, out_rad): (&LocalFrame, f64),
    half_m: (f64, f64),
    half_wide_m: f64,
    obstacles: &Obstacles<'_>,
) -> Option<Way> {
    let stands = ahead_of(
        Pose {
            at_m: (0.0, 0.0),
            heading_rad: out_rad,
        },
        -(STANDS_IN_M + half_m.1),
    );
    let mut tried: Vec<(f64, Way)> = Vec::new();
    let sill_m = Geodetic::from_ecef(frame.origin).height_m;
    let fronts = ALONG_FRONT_M.map(|aside_m| {
        let at_m = ahead_of(
            Pose {
                at_m: (0.0, 0.0),
                heading_rad: out_rad + FRAC_PI_2,
            },
            aside_m,
        )
        .at_m;
        frame.to_world(DVec3::new(at_m.0, 0.0, -at_m.1))
    });
    for (tile, list) in lanes {
        for (number, lane) in list.iter().enumerate() {
            let Some((by_m, right_m)) = fronts.iter().find_map(|at| lane.beside(*at)) else {
                continue;
            };
            let is_near = right_m.abs() < LANES_WITHIN_M
                && !matches!(lane.class, RoadClass::Motorway)
                && (lane.height_m(lane.along_of(by_m)) - sill_m).abs() < LEVELS_APART_M;
            if !is_near {
                continue;
            }
            let first_m = (lane.start_back_m + FROM_ENDS_M.0).max(by_m - JOINS_WITHIN_M);
            let last_m = (lane.length_m - lane.end_back_m - FROM_ENDS_M.1 - half_m.1)
                .min(by_m + JOINS_WITHIN_M);
            let steps = ((last_m - first_m) / TRIED_EVERY_M).floor();
            let steps = if steps >= 0.0 { steps as u32 + 1 } else { 0 };
            for step in 0..steps {
                let joins_m = first_m + f64::from(step) * TRIED_EVERY_M;
                let Some(joins) = lane.pose_at(joins_m, frame) else {
                    continue;
                };
                if off_door(joins.at_m, out_rad).0 < half_m.0 {
                    continue;
                }
                for share in TURNS_FROM {
                    let straight_m = STANDS_IN_M + half_m.1 * (1.0 + share);
                    for sweep in SWEEPS {
                        let round = Curve::between(ahead_of(stands, straight_m), joins, sweep);
                        let tightest_m = round.tightest_m();
                        if tightest_m < TIGHTEST_M {
                            continue;
                        }
                        let ill = straight_m + round.length_m()
                            - TURNS_WEIGH_M * tightest_m.min(WIDE_ENOUGH_M)
                            + if right_m < 0.0 { ACROSS_WEIGHS_M } else { 0.0 };
                        let way = Way {
                            stands,
                            straight_m,
                            round,
                            sweep,
                            onto: (*tile, number),
                            joins_m,
                        };
                        tried.push((ill, way));
                    }
                }
            }
        }
    }
    tried.sort_by(|a, b| a.0.total_cmp(&b.0));
    let posts: Vec<(f64, f64)> = obstacles.posts.iter().map(|at| plan(frame, *at)).collect();
    // Within its doorway it keeps clear of the sides, and beyond of all that stands there.
    let fits = |way: &Way| {
        let long_m = way.length_m();
        let steps = (long_m / LOOK_EVERY_M).ceil() as u32;
        (0..=steps).all(|step| {
            let pose = way.pose(long_m * f64::from(step) / f64::from(steps.max(1)));
            let is_out = edge(pose, half_m).into_iter().all(|at_m| {
                let (out_m, aside_m) = off_door(at_m, out_rad);
                if out_m < 0.1 {
                    return aside_m.abs() < half_wide_m - BESIDE_JAMB_M;
                }
                let at = frame.to_world(DVec3::new(at_m.0, 0.0, -at_m.1));
                !(obstacles.is_indoors)(at)
            });
            is_out
                && posts
                    .iter()
                    .all(|post| is_clear_of(pose, half_m, *post, BESIDE_POST_M))
        })
    };
    tried
        .into_iter()
        .take(LOOKED_AT)
        .find(|(_, way)| fits(way))
        .map(|(_, way)| way)
}

impl TrafficCar {
    /// Whether it is between its bay and the road, and does not follow its lane.
    pub(super) fn is_in_a_yard(&self) -> bool {
        self.yard.is_some()
    }

    /// The room whoever comes behind leaves it that is about to back into its bay, in metres.
    pub(super) fn wants_yard_room_m(&self, lane: Option<&Lane>) -> f64 {
        let backs = match self.yard.as_ref().map(|yard| yard.stage) {
            Some(Stage::Waits(_)) => true,
            Some(_) => false,
            None => {
                self.is_homing()
                    && lane
                        .and_then(|lane| self.errand_ahead_m(lane, None))
                        .is_some_and(|ahead_m| ahead_m < LEAVES_ROOM_WITHIN_M)
            }
        };
        if backs { LEFT_ROOM_M } else { 0.0 }
    }
}

impl Traffic {
    /// Works out the ways of the bays of the station of a number, for a fire engine first and
    /// for an ambulance after it, unless they are known.
    pub(in crate::play::server) fn see_bays(
        &mut self,
        station: usize,
        bays: &[(BayKey, StationBay)],
        obstacles: &Obstacles<'_>,
        shapes: &Shapes,
    ) {
        for service in [Service::Fire, Service::Ambulance] {
            if self.bay_of(station, service).is_some() {
                continue;
            }
            let half_m = super::standing::half_of(service, shapes);
            let found = bays
                .iter()
                .filter(|(key, _)| self.bays.iter().all(|bay| bay.key != *key))
                .find_map(|(key, part)| {
                    let frame = LocalFrame::at_ecef(part.sill);
                    let out_rad = part.door.shut.heading_rad;
                    let half_wide_m = part.door.size_m.0 * 0.5;
                    let about = (&frame, out_rad);
                    let way = best_way(&self.lanes, about, half_m, half_wide_m, obstacles)?;
                    Some(Bay {
                        station,
                        service,
                        key: *key,
                        frame,
                        out_rad,
                        way,
                        empty_s: 0.0,
                    })
                });
            self.bays.extend(found);
        }
    }

    /// Forgets the bays that `is_over` says so of, with whoever stands in them.
    pub(in crate::play::server) fn forget_bays(
        &mut self,
        is_over: impl Fn(usize, BayKey) -> bool,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let gone: Vec<BayKey> = self
            .bays
            .extract_if(.., |bay| is_over(bay.station, bay.key))
            .map(|bay| bay.key)
            .collect();
        if gone.is_empty() {
            return;
        }
        self.clear_bays_of(&gone, world, physics);
        for car in &mut self.cars {
            if car.bay.is_some_and(|key| gone.contains(&key)) {
                car.bay = None;
            }
        }
    }

    /// Forgets the bays whose road is not there any more.
    pub(super) fn forget_bays_without_roads(
        &mut self,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let lost: Vec<BayKey> = self
            .bays
            .iter()
            .filter(|bay| !self.lanes.contains_key(&bay.way.onto.0))
            .map(|bay| bay.key)
            .collect();
        self.forget_bays(|_, key| lost.contains(&key), world, physics);
    }

    pub(super) fn bay_of(&self, station: usize, service: Service) -> Option<&Bay> {
        let mut bays = self.bays.iter();
        bays.find(|bay| bay.station == station && bay.service == service)
    }

    /// Where one of a service stands in its bay at a station, if that has one with a way out,
    /// and the bay.
    pub(in crate::play::server) fn spot_inside(
        &self,
        (station, service): (usize, Service),
        shapes: &Shapes,
    ) -> Option<(Spot, BayKey)> {
        let bay = self.bay_of(station, service)?;
        let half_m = super::standing::half_of(service, shapes);
        Some((bay.spot(half_m), bay.key))
    }

    /// How many times one has backed into its bay.
    pub(in crate::play::server) fn backed_in(&self) -> u32 {
        self.watch.backed_in
    }

    /// Whether the one that belongs in a bay of a station is out on the road.
    pub(in crate::play::server) fn is_out(&self, station: usize, service: Service) -> bool {
        self.bay_of(station, service)
            .is_some_and(|bay| self.cars.iter().any(|car| car.bay == Some(bay.key)))
    }

    /// Whether the fire engine and the ambulance that belong in a building are out on the road.
    pub(in crate::play::server) fn are_out(&self, hall: (TileId, u32)) -> [bool; 2] {
        [Service::Fire, Service::Ambulance].map(|service| {
            let mut bays = self.bays.iter();
            let bay = bays.find(|bay| bay.key.0 == hall && bay.service == service);
            bay.is_some_and(|bay| !self.stands_at(bay.station, service))
        })
    }

    /// Places on the ways out of the bays of a station, which nothing is to stand on.
    pub(in crate::play::server) fn ways_out(&self, station: usize) -> Vec<DVec3> {
        let bays = self.bays.iter().filter(|bay| bay.station == station);
        bays.flat_map(places_on_way).collect()
    }

    /// What is left of the ways of those who back into their bays, or are about to.
    pub(super) fn ways_in(&self) -> Vec<WayIn> {
        let cars = self.cars.iter().enumerate();
        cars.filter_map(|(car, one)| {
            let yard = one.yard.as_ref()?;
            let gone_m = match yard.stage {
                Stage::Waits(_) => yard.bay.way.length_m(),
                Stage::In(gone_m) => gone_m,
                Stage::Opens(_) | Stage::Out(_) => return None,
            };
            let steps = (gone_m / TRIED_EVERY_M) as u32;
            let places = (0..=steps).map(|step| {
                let pose = yard.bay.way.pose(f64::from(step) * TRIED_EVERY_M);
                yard.bay.place(pose).to_ecef()
            });
            Some(WayIn {
                car,
                half_m: one.half_m,
                places: places.collect(),
            })
        })
        .collect()
    }

    /// Whether a car that stopped within so many metres of a place could stand in the way of
    /// one that backs into its bay.
    pub(super) fn is_before_a_bay(&self, at: DVec3, within_m: f64) -> bool {
        let mut ways = self.bays.iter().flat_map(places_on_way);
        ways.any(|place| place.distance(at) < within_m + STOPS_FROM_WAY_M)
    }

    /// The bays whose doors have to stand open now.
    pub(in crate::play::server) fn open_bays(&self) -> Vec<BayKey> {
        let yards = self.cars.iter().filter_map(|car| {
            let yard = car.yard.as_ref()?;
            yard.wants_door(car.half_m.1).then_some(yard.bay.key)
        });
        yards.collect()
    }

    /// How far open the doors of the bays stand, 0 to 1.
    pub(in crate::play::server) fn set_bay_doors(&mut self, doors: BTreeMap<BayKey, f64>) {
        self.bay_doors = doors;
    }

    /// Whether any vehicle of the traffic, or one that waits at a station, is within so many
    /// metres of a place, or over it.
    pub(in crate::play::server) fn is_anyone_at(&self, at: DVec3, within_m: f64) -> bool {
        let is_near = |place: Geodetic, heading_rad: f64, half_m: (f64, f64)| {
            let off = plan(&LocalFrame::at_ecef(at), place.to_ecef());
            let pose = Pose {
                at_m: off,
                heading_rad,
            };
            !is_clear_of(pose, half_m, (0.0, 0.0), within_m)
        };
        let mut cars = self.cars.iter();
        cars.any(|car| is_near(car.place, car.heading_rad, car.half_m))
            || self
                .standing_poses()
                .any(|(place, heading_rad, half_m)| is_near(place, heading_rad, half_m))
    }

    /// The rules of who comes when somebody calls.
    pub(in crate::play::server) fn emergency_rules(&self) -> ow_traffic::EmergencyRules {
        self.emergency
    }

    /// Has a car that stood in a bay drive out as soon as the door is open.
    pub(super) fn begins_from_bay(&self, car: &mut TrafficCar, key: BayKey) {
        let Some(bay) = self.bays.iter().find(|bay| bay.key == key) else {
            return;
        };
        car.bay = Some(key);
        car.yard = Some(Box::new(Yard {
            bay: bay.clone(),
            stage: Stage::Opens(0.0),
            speed_m_s: 0.0,
        }));
        (car.place, car.heading_rad) = (bay.place(bay.way.stands), bay.way.stands.heading_rad);
        car.driver.speed_m_s = 0.0;
    }

    /// Has the vehicle of a number that is done go back to its station, if there is an empty bay
    /// for it that a road leads to from where it is. Returns whether it does.
    pub(super) fn heads_home(&mut self, id: u64) -> bool {
        if self.emergency.returns < 0.5 {
            return false;
        }
        let Some(car) = self.cars.iter().find(|car| car.id == id) else {
            return false;
        };
        let here = (car.tile, car.lane);
        let from = car.turn.as_ref().and(car.next).unwrap_or(here);
        let gone_m = self
            .lanes
            .get(&from.0)
            .and_then(|list| list.get(from.1))
            .map_or(0.0, |lane| lane.gone_m(car.driver.along_m) + car.half_m.1);
        let own = car.bay;
        let is_free = |bay: &&Bay| {
            let is_taken = self
                .cars
                .iter()
                .any(|other| other.id != id && other.bay == Some(bay.key));
            bay.service.ride() == car.ride && !is_taken && !self.stands_at(bay.station, bay.service)
        };
        let half_long_m = car.half_m.1;
        let mut free: Vec<&Bay> = self.bays.iter().filter(is_free).collect();
        // Its own before those of others.
        free.sort_by_key(|bay| own != Some(bay.key));
        let found = free.into_iter().find_map(|bay| {
            let goal = (bay.way.onto, bay.way.joins_m + half_long_m);
            let ways = self.ways_to(goal.0, goal.1);
            let is_past = from == goal.0 && gone_m > goal.1;
            let leads = if is_past {
                ways_from(&ways, &self.lanes, from)
            } else {
                ways.contains_key(&from)
            };
            leads.then_some((bay.key, goal, ways))
        });
        let Some((key, goal, ways)) = found else {
            return false;
        };
        self.set_goal(id, goal, &ways);
        for car in self.cars.iter_mut().filter(|car| car.id == id) {
            car.bay = Some(key);
            car.goes_home();
        }
        true
    }

    /// Puts one that has been away for long enough on the road out of sight of `players`, on its
    /// way back to its bay at a station where somebody waits. `for_s` is how much longer it has
    /// been away since this was last asked, in seconds.
    pub(in crate::play::server) fn brings_back(
        &mut self,
        (station, service, id): (usize, Service, u64),
        for_s: f64,
        players: &[DVec3],
        shapes: &Shapes,
        (world, physics): (&mut World, &mut dyn PhysicsPort),
    ) -> bool {
        let rules = self.emergency;
        let mut bays = self.bays.iter_mut();
        let Some(bay) = bays.find(|bay| bay.station == station && bay.service == service) else {
            return false;
        };
        bay.empty_s += for_s;
        if bay.empty_s < rules.back_after_s || rules.returns < 0.5 {
            return false;
        }
        let shape = super::standing::shape_of(service, shapes);
        let half_long_m = f64::from(shape.size.z) * 0.5;
        let (key, goal) = (bay.key, (bay.way.onto, bay.way.joins_m + half_long_m));
        let ways = self.ways_to(goal.0, goal.1);
        let taken: Vec<DVec3> = self.cars.iter().map(|car| car.place.to_ecef()).collect();
        let found = ways
            .iter()
            .filter(|(from, _)| **from != goal.0 && !self.is_shut(**from))
            .filter_map(|(from, way_m)| {
                let lane = self.lanes.get(&from.0)?.get(from.1)?;
                let in_m = lane.length_m * 0.5;
                let left_m = way_m - in_m;
                if lane.length_m < super::SHORTEST_LANE_M
                    || lane.class == RoadClass::Motorway
                    || !COMES_BACK_FROM_M.contains(&left_m)
                {
                    return None;
                }
                let along_m = lane.along_of(in_m);
                let (place, heading_rad) = lane.place(along_m, lane.height_m(along_m))?;
                let at = place.to_ecef();
                let is_unseen = players
                    .iter()
                    .all(|eye| eye.distance(at) > rules.out_of_sight_m);
                let is_free = taken.iter().all(|car| car.distance(at) > half_long_m * 4.0);
                (is_unseen && is_free).then_some((left_m, *from, along_m, place, heading_rad))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, from, along_m, place, heading_rad)) = found else {
            return false;
        };
        let Some(lane) = self.lanes.get(&from.0).and_then(|list| list.get(from.1)) else {
            return false;
        };
        let mut car = put_out(
            PutOut {
                id,
                home: (from.0, from.1, usize::MAX),
                ride: service.ride(),
                shape,
                person_m: shapes.person,
            },
            lane,
            (along_m, place, heading_rad),
            &self.rules,
            None,
            world,
            physics,
        );
        car.bay = Some(key);
        self.cars.push(car);
        self.set_goal(id, goal, &ways);
        for car in self.cars.iter_mut().filter(|car| car.id == id) {
            car.goes_home();
        }
        true
    }

    /// Has those between their bay and the road go on for `dt` seconds. `people` are those on
    /// foot near by, in Earth-centred metres.
    pub(super) fn step_yards(
        &mut self,
        dt: f64,
        others: &[(DVec3, &InTheWay)],
        people: &dyn Fn() -> Vec<DVec3>,
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        self.pull_up_at_home();
        if self.cars.iter().all(|car| car.yard.is_none()) {
            return;
        }
        let mut things: Vec<Near> = self.cars.iter().map(Near::of).collect();
        things.extend(others.iter().map(|(at, thing)| Near::other(*at, thing)));
        things.extend(people().into_iter().map(|at| Near {
            at,
            heading_rad: None,
            half_m: (PERSON_M, PERSON_M),
            speed_m_s: 0.0,
        }));
        let mut home: Vec<usize> = Vec::new();
        for index in 0..self.cars.len() {
            let Some(car) = self.cars.get_mut(index) else {
                continue;
            };
            let Some(mut yard) = car.yard.take() else {
                continue;
            };
            if car.wreck_s.is_some() || car.halted_s > 0.0 {
                yard.speed_m_s = 0.0;
                car.yard = Some(yard);
                continue;
            }
            let half_m = car.half_m;
            let is_open = self
                .bay_doors
                .get(&yard.bay.key)
                .is_none_or(|open| *open >= OPEN_ENOUGH);
            let long_m = yard.bay.way.length_m();
            let mut joins = false;
            // Not wanted any more before it was out: back the way it came.
            if let (true, Stage::Opens(_) | Stage::Out(_)) = (car.is_homing(), &yard.stage) {
                yard.speed_m_s = 0.0;
                yard.stage = Stage::In(yard.gone_m());
            }
            match yard.stage {
                Stage::Opens(for_s) => {
                    yard.stage = if is_open && for_s >= SITS_S {
                        Stage::Out(0.0)
                    } else {
                        Stage::Opens(for_s + dt)
                    };
                }
                Stage::Out(gone_m) => {
                    let left_m = way_free_m(&yard, 1.0, half_m, index, &things);
                    let step_m = yard.goes(DRIVES_OUT_M_S, left_m, dt);
                    let gone_m = gone_m + step_m;
                    joins = gone_m >= long_m;
                    yard.stage = Stage::Out(gone_m.min(long_m));
                }
                Stage::Waits(for_s) => {
                    yard.speed_m_s = 0.0;
                    let left_m = way_free_m(&yard, -1.0, half_m, index, &things);
                    if is_open && for_s >= SITS_S && left_m > KEEPS_AHEAD_M {
                        yard.stage = Stage::In(long_m);
                    } else if for_s > GIVES_UP_AFTER_S {
                        // It drives on along its lane, and somebody else finds the way in.
                        car.gives_up_going_home();
                        continue;
                    } else {
                        yard.stage = Stage::Waits(for_s + dt);
                    }
                }
                Stage::In(gone_m) => {
                    let left_m = way_free_m(&yard, -1.0, half_m, index, &things).min(gone_m);
                    let step_m = yard.goes(BACKS_IN_M_S, left_m, dt);
                    let gone_m = gone_m - step_m;
                    if gone_m < 0.02 {
                        home.push(index);
                    }
                    yard.stage = Stage::In(gone_m.max(0.0));
                }
            }
            car.driver.speed_m_s = yard.speed_m_s;
            let (onto, joins_m) = (yard.bay.way.onto, yard.bay.way.joins_m);
            let speed_m_s = yard.speed_m_s;
            car.yard = (!joins).then_some(yard);
            if joins {
                let Some(lane) = self.lanes.get(&onto.0).and_then(|list| list.get(onto.1)) else {
                    continue;
                };
                car.joins(onto, lane, joins_m, speed_m_s);
            }
            if let Some(lane) = self
                .lanes
                .get(&car.tile)
                .and_then(|list| list.get(car.lane))
            {
                let moved_m = Self::show(car, lane, ground, world, physics);
                self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
            }
        }
        for index in home.into_iter().rev() {
            let car = self.cars.remove(index);
            self.watch.backed_in += 1;
            self.stands_again(car);
        }
    }

    /// Has those who have come back stand still where they back in from.
    fn pull_up_at_home(&mut self) {
        for index in 0..self.cars.len() {
            let Some(car) = self.cars.get(index) else {
                continue;
            };
            if !car.is_homing() || car.yard.is_some() || car.turn.is_some() {
                continue;
            }
            let Some(bay) = self.bays.iter().find(|bay| Some(bay.key) == car.bay) else {
                if let Some(car) = self.cars.get_mut(index) {
                    car.gives_up_going_home();
                }
                continue;
            };
            let lane_of = |(tile, number): LaneKey| self.lanes.get(&tile)?.get(number);
            let ahead_m = lane_of((car.tile, car.lane))
                .and_then(|lane| car.errand_ahead_m(lane, lane_of(bay.way.onto)));
            let is_there = car.driver.speed_m_s < 0.1
                && ahead_m.is_some_and(|ahead_m| ahead_m.abs() < COMES_WITHIN_M);
            if !is_there {
                continue;
            }
            // From exactly where it stands.
            let stands = Pose {
                at_m: plan(&bay.frame, car.place.to_ecef()),
                heading_rad: car.heading_rad,
            };
            let mut bay = bay.clone();
            bay.way.round = Curve::between(bay.way.turns_at(), stands, bay.way.sweep);
            if let Some(car) = self.cars.get_mut(index) {
                (car.aside_m, car.lean_rad) = (0.0, 0.0);
                car.yard = Some(Box::new(Yard {
                    bay,
                    stage: Stage::Waits(0.0),
                    speed_m_s: 0.0,
                }));
            }
        }
    }

    /// Notes that a bay has its vehicle again.
    pub(super) fn fills_bay(&mut self, key: BayKey) {
        for bay in self.bays.iter_mut().filter(|bay| bay.key == key) {
            bay.empty_s = 0.0;
        }
    }
}

impl Yard {
    /// How far it goes in `dt` seconds at a speed of at most `most_m_s`, with `left_m` metres
    /// free.
    fn goes(&mut self, most_m_s: f64, left_m: f64, dt: f64) -> f64 {
        let stops_m_s = (2.0 * EASES_M_S2 * left_m.max(0.0)).sqrt();
        // Slow at the very end, but not so slow that it never comes there.
        let most_m_s = most_m_s.min(stops_m_s.max(0.15));
        self.speed_m_s = (self.speed_m_s + EASES_M_S2 * dt).min(most_m_s);
        let step_m = (self.speed_m_s * dt).min(left_m.max(0.0));
        if step_m <= 0.0 {
            self.speed_m_s = 0.0;
        }
        step_m
    }
}

/// The way that a vehicle still has to back into its bay.
pub(super) struct WayIn {
    /// Which of the cars it is.
    pub(super) car: usize,
    /// Half its width and half its length, in metres.
    half_m: (f64, f64),
    /// Places on the way in Earth-centred metres.
    places: Vec<DVec3>,
}

impl WayIn {
    /// How far a car can go on before it, in metres, if it crosses the car's line and the car
    /// is not on it yet: that one drives on, out of the way. `from_car` tells how far ahead of
    /// the car's middle and to its right a place is, and `half_m` is half the car's width and
    /// length.
    pub(super) fn gap_m(
        &self,
        from_car: &dyn Fn(DVec3) -> (f64, f64),
        half_m: (f64, f64),
    ) -> Option<f64> {
        let beside_m = half_m.0 + self.half_m.0 + KEEPS_ASIDE_M;
        let first_m = self
            .places
            .iter()
            .map(|at| from_car(*at))
            .filter(|(ahead_m, aside_m)| *ahead_m > f64::MIN && aside_m.abs() < beside_m)
            .map(|(ahead_m, _)| ahead_m)
            .fold(f64::INFINITY, f64::min);
        let nose_m = first_m - half_m.1;
        (nose_m > 0.0 && nose_m < GIVES_WAY_WITHIN_M).then_some(nose_m - self.half_m.1)
    }
}

/// Places on the way out of a bay, two metres from one to the next.
fn places_on_way(bay: &Bay) -> impl Iterator<Item = DVec3> {
    let steps = (bay.way.length_m() / 2.0) as u32;
    (0..=steps).map(|step| bay.place(bay.way.pose(f64::from(step) * 2.0)).to_ecef())
}

/// How far a vehicle can go on along its way before something is near, in metres, up to a
/// little more than it needs to stop. `way` is 1 on the way out and -1 back.
fn way_free_m(yard: &Yard, way: f64, half_m: (f64, f64), own: usize, things: &[Near]) -> f64 {
    const LOOKS_M: f64 = DRIVES_OUT_M_S * DRIVES_OUT_M_S / (2.0 * EASES_M_S2) + 2.0;
    const EVERY_M: f64 = 0.4;
    let from_m = yard.gone_m();
    let here = yard.bay.way.pose(from_m).at_m;
    let near: Vec<((f64, f64), &Near)> = things
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != own)
        .map(|(_, thing)| (plan(&yard.bay.frame, thing.at), thing))
        .filter(|(at_m, thing)| {
            hypot(at_m.0 - here.0, at_m.1 - here.1)
                < LOOKS_M + half_m.1 + thing.half_m.1 + KEEPS_AHEAD_M
        })
        .collect();
    let steps = (LOOKS_M / EVERY_M).ceil() as u32;
    let blocked = (0..=steps).find(|step| {
        let gone_m = from_m + way * f64::from(*step) * EVERY_M;
        if gone_m < 0.0 || gone_m > yard.bay.way.length_m() {
            return false;
        }
        let pose = yard.bay.way.pose(gone_m);
        near.iter().any(|(at_m, thing)| {
            let off = (at_m.0 - pose.at_m.0, at_m.1 - pose.at_m.1);
            let (ahead_m, right_m) = off_door(off, pose.heading_rad);
            let its_m = thing.reaches(pose.heading_rad);
            // What is at its other end is not run into by going on.
            let to_m = ahead_m * way;
            to_m > 0.0
                && to_m < half_m.1 + its_m.1 + KEEPS_AHEAD_M
                && right_m.abs() < half_m.0 + its_m.0 + KEEPS_ASIDE_M
        })
    });
    match blocked {
        Some(step) => (f64::from(step) - 1.0).max(0.0) * EVERY_M,
        None => LOOKS_M,
    }
}
