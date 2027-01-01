//! Everything a player rides or wears that is not a car: the aeroplane, the
//! boat, the motorcycle, and the fall, wingsuit, parachute, jetpack and
//! grappling line.
//!
//! None of it needs a physics adapter. Each is moved by its own arithmetic
//! from the core crates and asks the world only where the ground and the
//! water are, so it behaves the same on every adapter.

use super::decks::{beside_the_helm, bumps_up_to_m, craft_body, is_solid};
use super::open_ground::Room;
use super::parts::{Shed, Wear, in_words, show_parts};
use super::scooters::OnHire;
use super::surf::thick_m;
use super::weather::wind_of;
use super::{Around, CAR_REACH_M, PlayServer, Player, is_on_a_level};
use crate::play::lead::{
    PADDLED_SHARE, Wheels, bike_controls, boat_controls, canopy_controls, dinghy_controls,
    freefall_controls, freefall_pitch_rad, helicopter_controls, jetpack_controls,
    motor_boat_controls, pace_of, plane_controls, reins, run_dry, stand_on_jets, sub_controls,
    wingsuit_controls,
};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use std::collections::HashSet;

use ow_character::{Blocked, Character, GrappleRules, Mode, Rope, Surroundings, heading_vector};
use ow_entity::Entity;
use ow_flight::{
    Canopy, CanopyRules, FlightControls, FloatRules, Flyer, Freefall, FreefallRules, Helicopter,
    HelicopterControls, HelicopterRules, Jetpack, JetpackRules, PlaneRules, Wing, WingsuitRules,
    heading_of,
};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::GearKind;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_nature::NatureRules;
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, Shape};
use ow_port_telemetry::Severity;
use ow_rules::{RuleError, RuleSet};
use ow_scenario::{Activity, Observation};
use ow_session::{Appearance, HeldLine, NetId, PlayerActivity, PlayerInput, RideKind, StandIn};
use ow_terrain::Ground;
use ow_vehicles::{
    BicycleRules, Bike, BikeControls, BikeRules, Boat, BoatControls, BoatRules, Build, Dinghy,
    DinghyControls, DinghyRules, DirtBikeRules, DockRules, Flight, FuelRules, Handling, HorseRules,
    JetSki, JetSkiRules, KayakRules, Leap, Pace, Paddleboard, PaddleboardRules, PartRules, Parts,
    ScooterRules, SkateRules, SkateboardRules, Sub, SubControls, SubRules, Windsurfer,
    WindsurferRules, helicopter_part, plane_part,
};
use ow_weather::Weather;

/// A player is offered to shut a jetpack off no higher above what is under them than this, in
/// metres.
const SHUTS_OFF_M: f32 = 3.0;
/// How near a player must be to a boat or a motorcycle to get on, in metres.
const CRAFT_REACH_M: f64 = 5.0;
/// How far above the deck whoever leaves the helm of a boat comes down onto it, in metres:
/// clear of a deck that the sea tilts.
pub(super) const LANDS_FROM_M: f64 = 0.15;
/// The height above the ground the wind is read at for an aeroplane over
/// ground that has not loaded, in metres.
const UNKNOWN_GROUND_WIND_HEIGHT_M: f64 = 100.0;
/// How near a player must be to the aeroplane to get in, in metres.
const PLANE_REACH_M: f64 = 7.0;
/// The fastest a boat or motorcycle may be going for the rider to get off,
/// in metres per second.
pub(super) const DISMOUNT_SPEED_M_S: f64 = 3.0;
/// Where the aeroplane is parked: metres ahead and to the right of the start. In a town it
/// goes to the nearest place from there with room for it.
const PLANE_PARKED_AT_M: (f64, f64) = (0.0, 30.0);
/// Where the helicopter is parked: metres ahead and to the right of the
/// start, a good way behind the aeroplane. In a town it goes to the nearest
/// place from there with room for it.
const HELICOPTER_PARKED_AT_M: (f64, f64) = (-18.0, 32.0);
/// How far from the middle of a helicopter there is nothing in the way of its
/// rotor, in metres.
const HELICOPTER_ROOM_M: f64 = 7.0;
/// How far from the middle of the parked aeroplane nothing may stand and no road may run, in
/// metres: half of its wings, which are solid, and the width of a pavement, so that whoever
/// walks along a street has their way.
const PLANE_ROOM_M: f64 = 9.5;
/// How far ahead of a parked aeroplane it has to be dry, for it to get off the ground, how far
/// apart that is looked at, and how wide a strip has to be free, all in metres.
const TAKES_OFF_IN_M: f64 = 300.0;
const LOOKED_AHEAD_EVERY_M: f64 = 15.0;
const STRIP_HALF_M: f64 = 6.0;
/// How many ways round a better one is looked for.
const TAKE_OFF_WAYS: u32 = 24;
/// How often room for it is looked for until the ground is there, in ticks.
const ROOM_LOOKED_FOR_EVERY_TICKS: u64 = 15;
/// Where the motorcycle is parked: metres ahead and to the right of the start.
const BIKE_PARKED_AT_M: (f64, f64) = (2.0, -5.5);
/// How far from the walls of buildings a motorcycle or a bicycle is put out,
/// in metres.
const BIKE_ROOM_M: f64 = 1.3;
/// Where the bicycle is parked: metres ahead and to the right of the start.
const BICYCLE_PARKED_AT_M: (f64, f64) = (-2.0, -7.5);
/// How far from the start a boat is looked for water to float in, in metres.
const BOAT_SEARCH_M: f64 = 400.0;
/// The spacing of the places tried for the boat, in metres.
const BOAT_SEARCH_STEP_M: f64 = 20.0;
/// The depth of water the boat is moored in, in metres.
const BOAT_MOORING_DEPTH_M: f64 = 1.5;
/// A fall becomes freefall this far above the surface, in metres.
const FREEFALL_FROM_M: f64 = 15.0;
/// The least fuel a jetpack will start on, in kilograms.
const EMPTY_TANK_KG: f64 = 0.01;
/// A fall becomes freefall at this downward speed, in metres per second.
const FREEFALL_SPEED_M_S: f64 = 10.0;
/// Above this height a fall opens the wingsuit first, in metres; below it,
/// the parachute.
const WINGSUIT_FROM_M: f64 = 60.0;
/// How much of the speed at which a body hits water counts as hitting ground.
const WATER_IMPACT_SHARE: f64 = 0.4;
/// The height of the hand that holds the grappling line above the feet, in metres.
pub(crate) const GRIP_HEIGHT_M: f64 = 1.3;
/// The spacing of the points tried along a grappling line's flight, in metres.
pub(super) const RAY_STEP_M: f64 = 0.5;
/// How much of the slope of the water under it a boat's hull takes on.
const HULL_FOLLOWS: f64 = 0.8;
/// Water deeper than this stops a motorcycle, in metres.
const BIKE_WADE_M: f64 = 0.7;
/// A slope steeper than this wrecks an aeroplane that meets it: the Y part
/// of the ground's unit normal.
const RUNWAY_NORMAL_Y: f32 = 0.9;
/// A bank steeper than this wrecks an aeroplane that lands with it, in radians.
const LANDING_BANK_RAD: f64 = 0.45;
/// The colour of the aeroplane.
const PLANE_COLOR: [f32; 4] = [0.86, 0.86, 0.82, 1.0];
/// The seaplane's colour, linear.
const SEAPLANE_COLOR: [f32; 4] = [0.9, 0.62, 0.08, 1.0];
/// How far to starboard of the boat the dinghy is moored, and to port the jet
/// ski, in metres.
const MOORED_BESIDE_M: f64 = 14.0;
/// How far to starboard of the boat the seaplane is, clear of the dinghy with its wings,
/// in metres.
const SEAPLANE_BESIDE_M: f64 = 34.0;
/// How far to port of the boat the paddleboard is, on the far side of the jet ski, in metres.
const PADDLEBOARD_BESIDE_M: f64 = 20.0;
/// The same for the windsurfing board, past the paddleboard, in metres.
const WINDSURFER_BESIDE_M: f64 = 27.0;
/// The colour of the windsurfing board and its sail.
const WINDSURFER_COLOR: [f32; 4] = [0.85, 0.33, 0.02, 1.0];
/// The same for the kayak, past the seaplane on the other side, in metres.
const KAYAK_BESIDE_M: f64 = 43.0;
/// The colours of kayaks.
const KAYAK_COLORS: [[f32; 4]; 3] = [
    [0.92, 0.42, 0.02, 1.0],
    [0.75, 0.07, 0.05, 1.0],
    [0.02, 0.32, 0.62, 1.0],
];
/// The colours of dirt bikes.
const DIRT_BIKE_COLORS: [[f32; 4]; 3] = [
    [0.02, 0.16, 0.62, 1.0],
    [0.88, 0.2, 0.01, 1.0],
    [0.08, 0.42, 0.06, 1.0],
];
/// The colour of the paddleboard.
const PADDLEBOARD_COLOR: [f32; 4] = [0.05, 0.42, 0.5, 1.0];
/// The colour of the jet ski.
const JET_SKI_COLOR: [f32; 4] = [0.85, 0.22, 0.08, 1.0];
/// The colour of the dinghy.
const DINGHY_COLOR: [f32; 4] = [0.9, 0.9, 0.86, 1.0];
/// The share of the mast's height at which the wind counts for the sail.
const SAIL_AT_SHARE: f64 = 0.45;
/// The colour of the helicopter.
const HELICOPTER_COLOR: [f32; 4] = [0.55, 0.07, 0.06, 1.0];
/// The share of its working speed from which a rotor is drawn turning and
/// breaks on what it meets.
const ROTOR_TURNS_SHARE: f64 = 0.05;
/// Half the side of the square swept for a rotor, as a share of its radius.
const ROTOR_SWEPT_SHARE: f64 = 0.8;
/// Half the thickness of what is swept for a rotor, in metres.
const ROTOR_THICK_M: f32 = 0.1;
/// How hard someone in a helicopter is thrown about when its rotor hits
/// something, as a speed in metres per second.
const ROTOR_STRUCK_M_S: f64 = 9.0;
/// The colour of the boat.
const BOAT_COLOR: [f32; 4] = [0.9, 0.9, 0.88, 1.0];
/// The colour of the motorcycle.
pub(super) const BIKE_COLOR: [f32; 4] = [0.05, 0.25, 0.5, 1.0];
/// The colour of the bicycle.
pub(super) const BICYCLE_COLOR: [f32; 4] = [0.75, 0.12, 0.1, 1.0];
/// The colour of the bicycles on hire.
const DOCK_CYCLE_COLOR: [f32; 4] = [0.02, 0.42, 0.62, 1.0];
/// The coats horses have: bay, chestnut, grey, black and palomino.
const COATS: [[f32; 4]; 5] = [
    [0.13, 0.055, 0.027, 1.0],
    [0.24, 0.09, 0.035, 1.0],
    [0.42, 0.41, 0.4, 1.0],
    [0.022, 0.019, 0.018, 1.0],
    [0.5, 0.3, 0.12, 1.0],
];
const SKATEBOARD_COLOR: [f32; 4] = [0.75, 0.2, 0.12, 1.0];
const SKATES_COLOR: [f32; 4] = [0.82, 0.8, 0.76, 1.0];
const SCOOTER_COLOR: [f32; 4] = [0.12, 0.62, 0.28, 1.0];
/// The colour of the submersible: the yellow that shows under water.
const SUB_COLOR: [f32; 4] = [0.95, 0.75, 0.1, 1.0];
/// The least depth of water the submersible is moored in, in metres:
/// enough to go under.
const SUB_MOORING_DEPTH_M: f64 = 3.5;
/// How far from the boat the submersible must lie, in metres.
const SUB_CLEAR_OF_BOAT_M: f64 = 8.0;

/// The heaviest loose thing a motorcycle or bicycle shoves out of its
/// way and rides on, as a share of its own mass. Anything heavier stops
/// it as a wall does.
const SHOVED_MASS_SHARE: f64 = 0.5;
/// The heaviest loose thing that an aircraft goes on over, in kilograms: a ball, not a crate.
const LIGHT_KG: f32 = 5.0;
/// The slowest a shoved thing is sent off, in metres per second: a rider
/// setting off against it still moves it.
const SHOVE_LEAST_M_S: f64 = 1.5;
/// How much faster than what shoved it a shoved thing leaves, as a
/// share of that speed.
const SHOVE_AHEAD_SHARE: f64 = 1.3;

/// How the vehicles here have gone, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CraftWatch {
    /// How many times a motorcycle or bicycle has shoved a loose thing
    /// out of its way.
    pub shoved: u32,
}

/// How far short of something solid a body in the air or a hull stops, in
/// metres, so that it is free to move along it.
const WALL_SKIN_M: f64 = 0.02;
/// A surface that faces up or down more than this, as the Y part of its
/// unit normal, is a floor or a roof: it is landed on and not run into.
const WALL_NORMAL_Y: f64 = 0.7;
/// How far short of something upright a hull stops, in metres: enough for its
/// corners to be clear of it as it turns.
const HULL_SKIN_M: f64 = 0.15;
/// The radius of a hull's corners, in metres.
const HULL_CORNER_M: f64 = 0.25;
/// How much smaller than the hull the box swept for it is on each side, in
/// metres, so that the box lies within the rounded corners.
const HULL_TRIM_M: f64 = 0.1;
/// A hull that meets something slower than this only stops or slides along
/// it, in metres per second. Faster throws whoever is at the helm about.
const HULL_BUMP_M_S: f64 = 3.0;
/// How many times its winch's speed someone on a grappling line can meet a
/// wall at and take it with their legs. Being reeled in over the last few
/// metres swings them in faster than the line comes in.
const BRACED_TIMES: f64 = 1.5;
/// An aeroplane that touches something solid slower than this only stops,
/// in metres per second. Faster wrecks it.
const PLANE_BUMP_M_S: f64 = 3.0;

/// How a move that meets a wall comes out.
#[derive(Debug, Clone, Copy)]
struct Met {
    /// How far it gets, along the wall once it is reached, in metres.
    moved: DVec3,
    /// The unit normal of the wall.
    normal: DVec3,
}

/// Moves a person's body from `feet` by `motion` past whatever solid is in
/// the way. `None` when nothing upright is.
fn against_walls(around: &Around<'_>, feet: DVec3, motion: DVec3) -> Option<Met> {
    slide(feet, motion, WALL_SKIN_M, |from, motion| {
        around.sweep_solid(from, motion)
    })
}

/// The same for an aircraft, which goes on over the light things in `loose` that lie about:
/// what came off it above all.
fn against_walls_but(
    around: &Around<'_>,
    feet: DVec3,
    motion: DVec3,
    loose: &HashSet<BodyId>,
) -> Option<Met> {
    slide(feet, motion, WALL_SKIN_M, |from, motion| {
        around
            .sweep_body(from, motion)
            .filter(|(_, body)| !loose.contains(body))
            .map(|(blocked, _)| blocked)
    })
}

/// The wall that `sweep` finds in the way of `motion` from a place, as how
/// far off it is in metres and its unit normal.
fn upright(
    from: DVec3,
    motion: DVec3,
    sweep: impl Fn(DVec3, DVec3) -> Option<Blocked>,
) -> Option<(f64, DVec3)> {
    sweep(from, motion)
        .map(|hit| (hit.distance_m, hit.normal.as_dvec3()))
        .filter(|(distance_m, normal)| {
            *distance_m < motion.length()
                && normal.y.abs() < WALL_NORMAL_Y
                && motion.dot(*normal) < 0.0
        })
}

/// Moves something as far as the first wall `sweep` finds, stopping `skin_m`
/// short of it, and then along it.
fn slide(
    feet: DVec3,
    motion: DVec3,
    skin_m: f64,
    sweep: impl Fn(DVec3, DVec3) -> Option<Blocked>,
) -> Option<Met> {
    let wall = |from: DVec3, motion: DVec3| upright(from, motion, &sweep);
    let up_to = |motion: DVec3, distance_m: f64| {
        motion.normalize_or(DVec3::ZERO) * (distance_m - skin_m).max(0.0)
    };
    let (distance_m, normal) = wall(feet, motion)?;
    let reached = up_to(motion, distance_m);
    let left = motion - reached;
    let along = left - normal * left.dot(normal);
    let slid = match wall(feet + reached, along) {
        Some((distance_m, _)) => up_to(along, distance_m),
        None => along,
    };
    Some(Met {
        moved: reached + slid,
        normal,
    })
}

/// The part of a hull that can run into something, in metres. It is swept as
/// a box, and its corners, which are rounded, are swept when it turns.
#[derive(Debug, Clone, Copy)]
struct Hull {
    length_m: f64,
    width_m: f64,
    height_m: f64,
}

impl Hull {
    /// What a hull is turned by to face `heading_rad`.
    fn rotation(frame: &LocalFrame, heading_rad: f64) -> DQuat {
        frame.orientation() * DQuat::from_rotation_y(-heading_rad)
    }

    /// Whether something upright is in the way of its corners as it turns
    /// about `middle` from one heading to another.
    fn cannot_turn(&self, around: &Around<'_>, middle: DVec3, from_rad: f64, to_rad: f64) -> bool {
        let corner = Shape::Sphere {
            radius_m: HULL_CORNER_M as f32,
        };
        let (long, wide) = (
            self.length_m * 0.5 - HULL_CORNER_M,
            self.width_m * 0.5 - HULL_CORNER_M,
        );
        let at = |heading_rad: f64, along: f64, aside: f64| {
            let ahead = heading_vector(heading_rad);
            ahead * along + DVec3::new(-ahead.z, 0.0, ahead.x) * aside
        };
        [(long, wide), (long, -wide), (-long, wide), (-long, -wide)]
            .into_iter()
            .any(|(along, aside)| {
                let before = at(from_rad, along, aside);
                let motion = at(to_rad, along, aside) - before;
                upright(middle + before, motion, |from, motion| {
                    around
                        .sweep_shape(&corner, from, around.frame.orientation(), motion)
                        .map(|(blocked, _)| blocked)
                })
                .is_some()
            })
    }

    /// Moves it level from `middle` by `motion`, past whatever upright is in
    /// the way. `None` when nothing is.
    fn against_walls(
        &self,
        around: &Around<'_>,
        middle: DVec3,
        heading_rad: f64,
        motion: DVec3,
    ) -> Option<Met> {
        let half = |size_m: f64, trim_m: f64| (size_m * 0.5 - trim_m).max(0.05) as f32;
        let shape = Shape::Cuboid {
            half_extents_m: ow_math::Vec3::new(
                half(self.width_m, HULL_TRIM_M),
                half(self.height_m, 0.0),
                half(self.length_m, HULL_TRIM_M),
            ),
        };
        let rotation = Self::rotation(&around.frame, heading_rad);
        slide(middle, motion, HULL_SKIN_M, |from, motion| {
            around
                .sweep_shape(&shape, from, rotation, motion)
                .map(|(blocked, _)| blocked)
        })
    }
}

/// The rules for everything in this module.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GearRules {
    pub(crate) freefall: FreefallRules,
    pub(crate) wingsuit: WingsuitRules,
    pub(crate) canopy: CanopyRules,
    pub(crate) jetpack: JetpackRules,
    pub(crate) grapple: GrappleRules,
    pub(crate) plane: PlaneRules,
    pub(crate) floats: FloatRules,
    pub(crate) helicopter: HelicopterRules,
    pub(crate) boat: BoatRules,
    pub(crate) dinghy: DinghyRules,
    pub(crate) jet_ski: JetSkiRules,
    pub(crate) paddleboard: PaddleboardRules,
    pub(crate) windsurfer: WindsurferRules,
    pub(crate) kayak: KayakRules,
    pub(crate) bike: BikeRules,
    pub(crate) dirt_bike: DirtBikeRules,
    pub(crate) bicycle: BicycleRules,
    pub(crate) scooter: ScooterRules,
    pub(crate) dock: DockRules,
    pub(crate) skateboard: SkateboardRules,
    pub(crate) skates: SkateRules,
    pub(crate) horse: HorseRules,
    pub(crate) sub: SubRules,
    pub(crate) parts: PartRules,
    /// What the world is like that all of it is used in.
    pub(crate) nature: NatureRules,
    /// What a vehicle that has lost parts can still do of what the rules say, where that is
    /// not in the rules themselves.
    pub(crate) left: Handling,
}

impl GearRules {
    /// The realistic or the arcade presets.
    pub(crate) fn preset(arcade: bool) -> Self {
        if arcade {
            Self {
                freefall: FreefallRules::arcade(),
                wingsuit: WingsuitRules::arcade(),
                canopy: CanopyRules::arcade(),
                jetpack: JetpackRules::arcade(),
                grapple: GrappleRules::arcade(),
                plane: PlaneRules::arcade(),
                floats: FloatRules::default(),
                helicopter: HelicopterRules::arcade(),
                boat: BoatRules::arcade(),
                dinghy: DinghyRules::arcade(),
                jet_ski: JetSkiRules::arcade(),
                paddleboard: PaddleboardRules::arcade(),
                windsurfer: WindsurferRules::arcade(),
                kayak: KayakRules::arcade(),
                bike: BikeRules::arcade(),
                dirt_bike: DirtBikeRules::arcade(),
                bicycle: BicycleRules::default(),
                scooter: ScooterRules::default(),
                dock: DockRules::default(),
                skateboard: SkateboardRules::default(),
                skates: SkateRules::default(),
                horse: HorseRules::default(),
                sub: SubRules::arcade(),
                parts: PartRules::default(),
                nature: NatureRules::default(),
                left: Handling::default(),
            }
        } else {
            Self {
                freefall: FreefallRules::realistic(),
                wingsuit: WingsuitRules::realistic(),
                canopy: CanopyRules::realistic(),
                jetpack: JetpackRules::realistic(),
                grapple: GrappleRules::realistic(),
                plane: PlaneRules::realistic(),
                floats: FloatRules::default(),
                helicopter: HelicopterRules::realistic(),
                boat: BoatRules::realistic(),
                dinghy: DinghyRules::realistic(),
                jet_ski: JetSkiRules::realistic(),
                paddleboard: PaddleboardRules::realistic(),
                windsurfer: WindsurferRules::realistic(),
                kayak: KayakRules::realistic(),
                bike: BikeRules::realistic(),
                dirt_bike: DirtBikeRules::realistic(),
                bicycle: BicycleRules::default(),
                scooter: ScooterRules::default(),
                dock: DockRules::default(),
                skateboard: SkateboardRules::default(),
                skates: SkateRules::default(),
                horse: HorseRules::default(),
                sub: SubRules::realistic(),
                parts: PartRules::default(),
                nature: NatureRules::default(),
                left: Handling::default(),
            }
        }
    }

    /// What these come to in the world they are used in, for what does not reckon with it
    /// each step: lines swing by its gravity, propellers and sails push on its air.
    #[must_use]
    pub(crate) fn in_world(&self) -> Self {
        let mut here = *self;
        let nature = &self.nature;
        here.grapple = here.grapple.in_world(nature);
        // An engine gives no more than it is built for, however thick the air.
        let breathes = nature.air_share().min(1.0);
        here.plane.thrust_n *= breathes;
        here.plane.power_w *= breathes;
        here.dinghy.sail_m2 *= nature.air_share();
        here.windsurfer.sail_m2 *= nature.air_share();
        here
    }

    /// How the ground holds tyres and hooves in this weather and this world, 0 to 1.
    pub(crate) fn grip_in(&self, weather: &Weather) -> f64 {
        weather.grip() * self.nature.grip
    }

    /// The rules of an aeroplane on wheels, or of one on floats.
    pub(crate) fn plane_on(&self, floats: bool) -> PlaneRules {
        if floats {
            self.floats.under(&self.plane)
        } else {
            self.plane
        }
    }

    /// The rules of a vehicle whose parts are like this.
    #[must_use]
    pub(crate) fn worn(&self, build: Build, parts: Parts) -> Self {
        let mut worn = *self;
        if parts == Parts::WHOLE {
            return worn;
        }
        let left = parts.handling(build);
        worn.left = left;
        match build {
            // Each wheel of a car is reckoned with by itself.
            Build::Car => {}
            Build::Motorcycle => {
                let leans = |most_rad: f64| (most_rad.clamp(0.0, 1.4).tan() * left.grip).atan();
                let bike = &mut worn.bike;
                bike.power_w *= left.power;
                bike.drive_n *= left.power;
                bike.braking_m_s2 *= left.grip;
                bike.max_lean_rad = leans(bike.max_lean_rad);
                bike.rolling_drag += left.scrapes;
                let bike = &mut worn.dirt_bike;
                bike.power_w *= left.power;
                bike.drive_n *= left.power;
                bike.braking_m_s2 *= left.grip;
                bike.max_lean_rad = leans(bike.max_lean_rad);
                bike.rolling_drag += left.scrapes;
            }
            Build::Boat => {
                // Without its motor it is paddled.
                worn.boat.thrust_n *= left.power.max(PADDLED_SHARE.into());
                worn.boat.turn_rate_rad_s *= left.steering;
                worn.boat.hull_drag_n_s2_per_m2 *= left.drag;
            }
            Build::Aeroplane | Build::Seaplane => {
                let plane = &mut worn.plane;
                plane.wing_area_m2 *= left.lift;
                plane.thrust_n *= left.power;
                plane.power_w *= left.power;
                plane.pitch_rate_rad_s *= left.steering;
                plane.drag_at_zero_lift *= left.drag;
            }
            Build::Helicopter => {
                let helicopter = &mut worn.helicopter;
                helicopter.power_w *= left.power;
                // It spins faster than its pedals ever turned it.
                helicopter.turn_rate_rad_s *= left.steering.max(left.rolls * SPINS_TIMES);
            }
        }
        worn
    }

    /// What is left of a wing and of its pilot's hold on it when the aeroplane has lost
    /// parts: it slides, falls to one side and scrapes along the ground.
    pub(crate) fn wear_wing(&self, wing: &mut Wing, controls: &mut FlightControls, grounded: bool) {
        wing.side_force *= self.left.tracks;
        wing.rolling_drag += self.left.scrapes;
        if !grounded {
            controls.roll = (controls.roll + self.left.rolls).clamp(-1.0, 1.0);
        }
    }

    /// The same for a helicopter: without its tail rotor it turns round and round in the air.
    pub(crate) fn wear_rotors(&self, controls: &mut HelicopterControls, grounded: bool) {
        if !grounded {
            let keeps = 1.0 - self.left.rolls;
            controls.turn = (controls.turn * keeps + self.left.rolls).clamp(-1.0, 1.0);
        }
    }

    /// Lays a rule set over the presets.
    pub(crate) fn apply(&mut self, rules: &RuleSet) -> Result<(), RuleError> {
        self.freefall.apply(rules)?;
        self.wingsuit.apply(rules)?;
        self.canopy.apply(rules)?;
        self.jetpack.apply(rules)?;
        self.grapple.apply(rules)?;
        self.plane.apply(rules)?;
        self.floats.apply(rules)?;
        self.helicopter.apply(rules)?;
        self.boat.apply(rules)?;
        self.dinghy.apply(rules)?;
        self.jet_ski.apply(rules)?;
        self.paddleboard.apply(rules)?;
        self.windsurfer.apply(rules)?;
        self.kayak.apply(rules)?;
        self.dirt_bike.apply(rules)?;
        self.sub.apply(rules)?;
        self.parts.apply(rules)?;
        self.nature.apply(rules)?;
        self.bicycle.apply(rules)?;
        self.scooter.apply(rules)?;
        self.dock.apply(rules)?;
        self.skateboard.apply(rules)?;
        self.skates.apply(rules)?;
        self.horse.apply(rules)?;
        self.bike.apply(rules)
    }

    /// Every value as a rule set.
    pub(crate) fn rule_set(&self) -> RuleSet {
        let mut rules = self.freefall.rule_set();
        for part in [
            self.wingsuit.rule_set(),
            self.canopy.rule_set(),
            self.jetpack.rule_set(),
            self.grapple.rule_set(),
            self.plane.rule_set(),
            self.floats.rule_set(),
            self.helicopter.rule_set(),
            self.boat.rule_set(),
            self.dinghy.rule_set(),
            self.jet_ski.rule_set(),
            self.paddleboard.rule_set(),
            self.windsurfer.rule_set(),
            self.kayak.rule_set(),
            self.dirt_bike.rule_set(),
            self.bike.rule_set(),
            self.bicycle.rule_set(),
            self.scooter.rule_set(),
            self.dock.rule_set(),
            self.skateboard.rule_set(),
            self.skates.rule_set(),
            self.sub.rule_set(),
            self.parts.rule_set(),
            self.nature.rule_set(),
        ] {
            rules.overlay(&part);
        }
        rules
    }
}

/// How many times as fast as its pedals turn it a helicopter spins without its tail rotor.
const SPINS_TIMES: f64 = 2.4;

/// How a player is off the ground without a vehicle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Air {
    Freefall(Freefall),
    Wingsuit(Flyer),
    Parachute(Canopy),
    Jetpack(Jetpack),
    /// On a grappling line hooked at a place in the world, with this much
    /// line out, moving this fast in the player's local frame.
    Swinging {
        anchor: DVec3,
        length_m: f64,
        velocity: DVec3,
    },
}

impl Air {
    fn activity(&self) -> PlayerActivity {
        match self {
            Self::Freefall(_) => PlayerActivity::Freefall,
            Self::Wingsuit(_) => PlayerActivity::Wingsuit,
            Self::Parachute(_) => PlayerActivity::Parachute,
            Self::Jetpack(_) => PlayerActivity::Jetpack,
            Self::Swinging { .. } => PlayerActivity::Swinging,
        }
    }

    /// Stops it going further into a wall that faces `normal`, and gives how
    /// fast it was going into it, in metres per second.
    fn stop_against(&mut self, normal: DVec3) -> f64 {
        let velocity = match self {
            Self::Freefall(fall) => &mut fall.velocity,
            Self::Wingsuit(suit) => &mut suit.velocity,
            Self::Parachute(canopy) => &mut canopy.velocity,
            Self::Jetpack(pack) => &mut pack.velocity,
            Self::Swinging { velocity, .. } => velocity,
        };
        let into_m_s = (-velocity.dot(normal)).max(0.0);
        *velocity += normal * into_m_s;
        into_m_s
    }

    pub(super) fn velocity(&self) -> DVec3 {
        match self {
            Self::Freefall(fall) => fall.velocity,
            Self::Wingsuit(suit) => suit.velocity,
            Self::Parachute(canopy) => canopy.velocity,
            Self::Jetpack(pack) => pack.velocity,
            Self::Swinging { velocity, .. } => *velocity,
        }
    }
}

/// A vehicle moved by its own arithmetic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Craft {
    Plane {
        flyer: Flyer,
        /// It stands on floats and not on wheels alone.
        floats: bool,
        throttle: f64,
        on_ground: bool,
        wrecked: bool,
    },
    Helicopter {
        machine: Helicopter,
        on_ground: bool,
        wrecked: bool,
    },
    Boat(Boat),
    Dinghy(Dinghy),
    JetSki(JetSki),
    /// A board somebody stands on with a paddle.
    Paddleboard(Paddleboard),
    /// A board somebody stands on who holds on to its sail.
    Windsurfer(Windsurfer),
    /// A kayak: a narrower hull that is paddled as a paddleboard is.
    Kayak(Paddleboard),
    Bike(Bike),
    /// A dirt bike, which leaves the ground over a hump.
    DirtBike {
        bike: Bike,
        flight: Flight,
    },
    /// A bicycle: it moves as a motorcycle does, on its rider's legs.
    Cycle(Bike),
    /// A bicycle on hire from a dock.
    DockCycle(Bike),
    /// An electric scooter on hire.
    Scooter(Bike),
    /// A skateboard, for as long as somebody is on it.
    Skateboard(Bike),
    /// A pair of roller skates, for as long as somebody has them on.
    Skates(Bike),
    /// A horse, saddled.
    Horse {
        horse: Bike,
        /// Which coat it has, by its number.
        coat: u8,
        /// How it is off the ground, when it jumps.
        leap: Leap,
    },
    Sub(Sub),
}

impl Craft {
    /// Whether it comes out of the bag of whoever rides it, and goes back into it.
    pub(super) fn is_from_a_bag(&self) -> bool {
        matches!(self, Self::Skateboard(_) | Self::Skates(_))
    }

    /// Whether it is one that lies on the water: a boat, or an aeroplane on floats.
    fn is_of_water(&self) -> bool {
        matches!(
            self,
            Self::Boat(_)
                | Self::Dinghy(_)
                | Self::JetSki(_)
                | Self::Paddleboard(_)
                | Self::Windsurfer(_)
                | Self::Kayak(_)
                | Self::Sub(_)
                | Self::Plane { floats: true, .. }
        )
    }

    /// What it is called to leave it: whoever sits astride gets off.
    fn left_by(&self) -> &'static str {
        match self {
            Self::JetSki(_)
            | Self::Paddleboard(_)
            | Self::Windsurfer(_)
            | Self::Bike(_)
            | Self::DirtBike { .. }
            | Self::Cycle(_)
            | Self::DockCycle(_)
            | Self::Scooter(_)
            | Self::Horse { .. } => "get off",
            _ => "get out",
        }
    }

    fn activity(&self) -> PlayerActivity {
        match self {
            Self::Plane { .. } => PlayerActivity::Flying,
            Self::Helicopter { .. } => PlayerActivity::Helicopter,
            Self::Boat(_) => PlayerActivity::Boating,
            Self::Dinghy(_) => PlayerActivity::Sailing,
            Self::JetSki(_) => PlayerActivity::JetSkiing,
            Self::Paddleboard(_) => PlayerActivity::Paddling,
            Self::Windsurfer(_) => PlayerActivity::Windsurfing,
            Self::Kayak(_) => PlayerActivity::Kayaking,
            Self::Bike(_)
            | Self::DirtBike { .. }
            | Self::Cycle(_)
            | Self::DockCycle(_)
            | Self::Scooter(_)
            | Self::Skateboard(_)
            | Self::Skates(_)
            | Self::Horse { .. } => PlayerActivity::Riding,
            Self::Sub(_) => PlayerActivity::Submerged,
        }
    }

    pub(super) fn velocity(&self) -> DVec3 {
        match self {
            Self::Plane { flyer, .. } => flyer.velocity,
            Self::Helicopter { machine, .. } => machine.flyer.velocity,
            Self::Boat(boat) => boat.velocity(),
            Self::Dinghy(dinghy) => dinghy.hull.velocity(),
            Self::JetSki(ski) => ski.hull.velocity(),
            Self::Paddleboard(board) | Self::Kayak(board) => board.hull.velocity(),
            Self::Windsurfer(surfer) => surfer.board.hull.velocity(),
            Self::DirtBike { bike, flight } => {
                let climb_m_s = if flight.is_up { flight.climb_m_s } else { 0.0 };
                bike.velocity() + DVec3::Y * climb_m_s
            }
            Self::Bike(bike)
            | Self::Cycle(bike)
            | Self::DockCycle(bike)
            | Self::Scooter(bike)
            | Self::Skateboard(bike)
            | Self::Skates(bike)
            | Self::Horse { horse: bike, .. } => bike.velocity(),
            Self::Sub(sub) => sub.velocity(),
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Plane { floats: true, .. } => "fly the seaplane",
            Self::Plane { .. } => "fly",
            Self::Helicopter { .. } => "fly the helicopter",
            Self::Boat(_) => "take the boat",
            Self::Dinghy(_) => "sail the dinghy",
            Self::JetSki(_) => "ride the jet ski",
            Self::Paddleboard(_) => "stand up on the paddleboard",
            Self::Windsurfer(_) => "go windsurfing",
            Self::Kayak(_) => "take the kayak",
            Self::DirtBike { .. } => "ride the dirt bike",
            Self::Bike(_) => "ride",
            Self::Cycle(_) | Self::DockCycle(_) => "ride the bicycle",
            Self::Scooter(_) => "ride the scooter",
            Self::Skateboard(_) => "ride the skateboard",
            Self::Skates(_) => "skate",
            Self::Horse { .. } => "mount the horse",
            Self::Sub(_) => "take the submersible",
        }
    }
}

impl Craft {
    /// An aeroplane standing on its wheels with its balance point `height_m` metres up.
    pub(super) fn parked_plane(height_m: f64, heading_rad: f64) -> Self {
        Self::Plane {
            flyer: Flyer {
                position: DVec3::new(0.0, height_m, 0.0),
                velocity: DVec3::ZERO,
                heading_rad,
                pitch_rad: 0.0,
                bank_rad: 0.0,
            },
            floats: false,
            throttle: 0.0,
            on_ground: true,
            wrecked: false,
        }
    }

    /// A helicopter standing with its rotor still and its balance point
    /// `height_m` metres up.
    pub(super) fn parked_helicopter(height_m: f64, heading_rad: f64) -> Self {
        Self::Helicopter {
            machine: Helicopter::new(DVec3::new(0.0, height_m, 0.0), heading_rad),
            on_ground: true,
            wrecked: false,
        }
    }

    /// A seaplane at rest on water at `at`, its balance point `stands_m` metres over it.
    pub(super) fn moored_seaplane(at: DVec3, stands_m: f64, heading_rad: f64) -> Self {
        Self::Plane {
            flyer: Flyer {
                position: at + DVec3::Y * stands_m,
                velocity: DVec3::ZERO,
                heading_rad,
                pitch_rad: 0.0,
                bank_rad: 0.0,
            },
            floats: true,
            throttle: 0.0,
            on_ground: true,
            wrecked: false,
        }
    }

    /// The compass direction it points, in radians.
    pub(super) fn heading_rad(&self) -> f64 {
        match self {
            Self::Plane { flyer, .. } => flyer.heading_rad,
            Self::Helicopter { machine, .. } => machine.flyer.heading_rad,
            Self::Boat(boat)
            | Self::Dinghy(Dinghy { hull: boat, .. })
            | Self::JetSki(JetSki { hull: boat, .. })
            | Self::Paddleboard(Paddleboard { hull: boat, .. })
            | Self::Kayak(Paddleboard { hull: boat, .. })
            | Self::Windsurfer(Windsurfer {
                board: Dinghy { hull: boat, .. },
                ..
            }) => boat.heading_rad,
            Self::Bike(bike)
            | Self::DirtBike { bike, .. }
            | Self::Cycle(bike)
            | Self::DockCycle(bike)
            | Self::Scooter(bike)
            | Self::Skateboard(bike)
            | Self::Skates(bike)
            | Self::Horse { horse: bike, .. } => bike.heading_rad,
            Self::Sub(sub) => sub.heading_rad,
        }
    }

    /// How wide and how long the hull of a boat is, in metres. Nothing for what is none.
    pub(super) fn hull_size_m(&self, gear: &GearRules) -> Option<(f64, f64)> {
        match self {
            Self::Boat(_) => Some((gear.boat.width_m, gear.boat.length_m)),
            Self::Dinghy(_) => Some((gear.dinghy.width_m, gear.dinghy.length_m)),
            Self::JetSki(_) => Some((gear.jet_ski.width_m, gear.jet_ski.length_m)),
            Self::Paddleboard(_) => Some((gear.paddleboard.width_m, gear.paddleboard.length_m)),
            Self::Windsurfer(_) => Some((gear.windsurfer.width_m, gear.windsurfer.length_m)),
            Self::Kayak(_) => Some((gear.kayak.width_m, gear.kayak.length_m)),
            _ => None,
        }
    }

    /// How heavy what [`Self::hull_size_m`] measures is, in kilograms.
    pub(super) fn hull_mass_kg(&self, gear: &GearRules) -> f64 {
        match self {
            Self::Boat(_) => gear.boat.mass_kg,
            Self::Dinghy(_) => gear.dinghy.mass_kg,
            Self::JetSki(_) => gear.jet_ski.mass_kg,
            Self::Paddleboard(_) => gear.paddleboard.mass_kg,
            Self::Kayak(_) => gear.kayak.mass_kg,
            _ => 0.0,
        }
    }

    /// Leaves a boat this share of its speed through the water, 0 to 1.
    pub(super) fn slow_hull(&mut self, keeps: f64) {
        let hull = match self {
            Self::Boat(hull)
            | Self::Dinghy(Dinghy { hull, .. })
            | Self::JetSki(JetSki { hull, .. })
            | Self::Paddleboard(Paddleboard { hull, .. })
            | Self::Kayak(Paddleboard { hull, .. }) => hull,
            _ => return,
        };
        hull.speed_m_s *= keeps;
        hull.drift_m_s *= keeps;
    }

    /// How high its place is above the ground it stands on, in metres.
    pub(super) fn stands_m(&self, gear: &GearRules) -> f64 {
        match self {
            Self::Plane { floats, .. } => gear.plane_on(*floats).gear_height_m,
            Self::Helicopter { .. } => gear.helicopter.gear_height_m,
            _ => 0.0,
        }
    }

    /// Leaves the engine idling, for what keeps its throttle where it is
    /// put.
    fn close_throttle(&mut self) {
        if let Self::Plane { throttle, .. } = self {
            *throttle = 0.0;
        }
    }
}

/// How hard a landing at the fastest that does no harm strains what an aircraft stands on, as
/// a share of a car's strength. Twice as fast strains it four times as hard.
const LANDING_SHARE: f64 = 0.075;
/// The share of its speed that an aeroplane loses at once when it comes down on what it
/// cannot roll on.
const DIGS_IN: f64 = 0.6;
/// An aeroplane that comes down this many times as fast as its wheels bear breaks up. Below
/// that it strains or loses parts and rolls on.
const BREAKS_UP_TIMES: f64 = 1.6;
/// An aeroplane that goes faster than this tears a wing off on what the wing meets, in metres
/// per second. Slower it only touches.
const TIP_FROM_M_S: f64 = 7.0;
/// How far such a blow swings the nose round, in radians, and the share of its speed it takes.
const TIP_SWINGS_RAD: f64 = 0.3;
const TIP_SLOWS: f64 = 0.15;
/// Where the outer piece of a wing is, as a share of the half span, how high over the balance
/// point it is, in metres, and half its size, in metres.
const TIP_OUT_SHARE: f64 = 0.8;
const TIP_UP_M: f64 = 1.05;
const TIP_HALF_M: Vec3 = Vec3::new(1.0, 0.08, 0.5);

/// A level way in the axes of something that heads so: X to its right and -Z ahead.
fn in_own_axes(heading_rad: f64, way: DVec3) -> Vec3 {
    let ahead = heading_vector(heading_rad);
    let right = DVec3::new(-ahead.z, 0.0, ahead.x);
    DVec3::new(way.dot(right), way.y, -way.dot(ahead)).as_vec3()
}

/// The blow of a landing at `sink_m_s` metres per second downward on what an aircraft
/// stands on.
fn landed(sink_m_s: f64, safe_m_s: f64) -> (Vec3, f64) {
    let share = (sink_m_s / safe_m_s.max(0.1)).powi(2) * LANDING_SHARE;
    // A gentle one strains nothing.
    let felt = if sink_m_s > safe_m_s * 0.5 {
        share
    } else {
        0.0
    };
    (-Vec3::Y, felt)
}

/// Whether the outer piece of a wing, the right one for a `side` of 1 and the left one for
/// -1, meets something solid as the aeroplane moves by `motion`.
fn tip_strikes(
    around: &Around<'_>,
    plane: &PlaneRules,
    flyer: &Flyer,
    from: DVec3,
    side: f64,
    motion: DVec3,
) -> bool {
    let (_, top, right) = flyer.axes();
    let tip = from + right * (side * plane.span_m * 0.5 * TIP_OUT_SHARE) + top * TIP_UP_M;
    let shape = Shape::Cuboid {
        half_extents_m: TIP_HALF_M,
    };
    let rotation = Hull::rotation(&around.frame, flyer.heading_rad);
    around
        .sweep_shape(&shape, tip, rotation, motion)
        .is_some_and(|(met, _)| motion.dot(met.normal.as_dvec3()) < 0.0)
}

/// The figure of a helicopter whose rotor turns, or stands still.
fn running(turns: bool) -> StandIn {
    if turns {
        StandIn::HelicopterRunning
    } else {
        StandIn::Helicopter
    }
}

/// Whether the rotor of a helicopter at `from` meets something solid as it
/// moves by `motion`. Unlike the cabin it breaks on a ceiling too.
fn rotor_strikes(
    around: &Around<'_>,
    rules: &HelicopterRules,
    from: DVec3,
    heading_rad: f64,
    motion: DVec3,
) -> bool {
    let half = (rules.rotor_radius_m * ROTOR_SWEPT_SHARE) as f32;
    let disc = Shape::Cuboid {
        half_extents_m: Vec3::new(half, ROTOR_THICK_M, half),
    };
    let hub = from + DVec3::new(0.0, rules.rotor_above_m(), 0.0);
    let rotation = Hull::rotation(&around.frame, heading_rad);
    around
        .sweep_shape(&disc, hub, rotation, motion)
        .is_some_and(|(met, _)| met.distance_m > 0.0 && motion.dot(met.normal.as_dvec3()) < 0.0)
}

/// How long a helmsman is told how the engine is tilted, in seconds, and from how far to either
/// side of level on it counts as tilted.
const TRIM_TOLD_S: f64 = 2.0;
const TRIMMED_FROM: f64 = 0.3;

/// What a helmsman is told about the tilt of the engine.
fn trim_words(trim: f64) -> &'static str {
    if trim > TRIMMED_FROM {
        "Trim: bow up"
    } else if trim < -TRIMMED_FROM {
        "Trim: bow down"
    } else {
        "Trim: level"
    }
}

/// One such vehicle in the world.
pub(super) struct CraftUnit {
    pub(super) craft: Craft,
    pub(super) entity: Entity,
    pub(super) net_id: NetId,
    pub(super) rider: Option<PeerId>,
    pub(super) place: Geodetic,
    /// How full its tank is, 0 to 1, if it has one.
    pub(super) fuel: f64,
    /// What is under its wheels, if it has two and somebody rides it.
    pub(super) ground: Ground,
    /// What others stand on and come up against, if it is a boat with a deck.
    pub(super) solid: Option<BodyId>,
    /// How whole it is.
    pub(super) wear: Wear,
    /// The second of play at which somebody last got on, if anyone has.
    pub(super) used_s: Option<f64>,
}

impl CraftUnit {
    /// Whether it is an aircraft that will not fly again until it is mended.
    pub(super) fn is_wrecked(&self) -> bool {
        matches!(
            self.craft,
            Craft::Plane { wrecked: true, .. } | Craft::Helicopter { wrecked: true, .. }
        )
    }

    /// Puts it back as it was made.
    pub(super) fn mend(&mut self) {
        self.wear.health = 1.0;
        if let Some(fixings) = &mut self.wear.fixings {
            fixings.mend();
        }
        if let Craft::Plane { wrecked, .. } | Craft::Helicopter { wrecked, .. } = &mut self.craft {
            *wrecked = false;
        }
    }

    /// How much its tank holds, in litres. Nothing for what burns no petrol.
    pub(super) fn tank_l(&self, rules: &FuelRules) -> Option<f64> {
        let holds_l = match self.craft {
            Craft::Bike(_) | Craft::DirtBike { .. } => rules.bike_tank_l,
            Craft::Boat(_) => rules.boat_tank_l,
            Craft::JetSki(_) => rules.jet_ski_tank_l,
            Craft::Plane { .. } => rules.plane_tank_l,
            Craft::Helicopter { .. } => rules.helicopter_tank_l,
            Craft::Dinghy(_)
            | Craft::Paddleboard(_)
            | Craft::Windsurfer(_)
            | Craft::Kayak(_)
            | Craft::Cycle(_)
            | Craft::DockCycle(_)
            | Craft::Scooter(_)
            | Craft::Skateboard(_)
            | Craft::Skates(_)
            | Craft::Horse { .. }
            | Craft::Sub(_) => return None,
        };
        rules.is_burnt().then_some(holds_l.max(1.0))
    }

    /// Whether it has a tank with nothing in it, or is on hire and nobody pays
    /// for it any more.
    pub(super) fn is_dry(&self, rules: &FuelRules) -> bool {
        let is_hired = matches!(self.craft, Craft::Scooter(_) | Craft::DockCycle(_));
        self.fuel <= 0.0 && (is_hired || self.tank_l(rules).is_some())
    }

    /// Takes what an engine that gives `power_w` watts burnt in `dt` seconds
    /// out of the tank.
    fn burn(&mut self, power_w: f64, dt: f64, rules: &FuelRules) {
        if let Some(holds_l) = self.tank_l(rules) {
            self.fuel = (self.fuel - rules.burnt_l(power_w, dt) / holds_l).max(0.0);
        }
    }

    /// What a player in this vehicle would be doing.
    pub(super) fn craft_activity(&self) -> PlayerActivity {
        self.craft.activity()
    }
}

/// The colour of a horse by the number of its coat. The numbers go round.
fn coat_color(coat: u8) -> [f32; 4] {
    let [first, ..] = COATS;
    COATS
        .get(usize::from(coat) % COATS.len())
        .copied()
        .unwrap_or(first)
}

/// The frame a thing at a place is moved in: on the ellipsoid under it, so
/// its Y is its height.
pub(crate) fn frame_under(place: Geodetic) -> LocalFrame {
    LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0))
}

/// The place a local position is at, keeping its Y as the height.
fn place_of(frame: &LocalFrame, position: DVec3) -> Geodetic {
    let moved = Geodetic::from_ecef(frame.to_world(position));
    Geodetic::new(moved.latitude_rad, moved.longitude_rad, position.y)
}

/// Below this speed an aeroplane that nobody flies stands, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.5;
/// How far an aeroplane without its nose wheel stands on its nose, in radians.
const ON_ITS_NOSE_RAD: f64 = 0.17;
/// How far one without the wheel under a wing leans that way, in radians.
const ON_ITS_WING_RAD: f64 = 0.14;

/// How far an aeroplane that stands on what is left of its wheels is pitched and banked, in
/// radians.
fn stands_on(parts: Parts) -> (f64, f64) {
    let gone = |part: usize| f64::from(u8::from(parts.is_off(part)));
    (
        -ON_ITS_NOSE_RAD * gone(plane_part::NOSE_GEAR),
        ON_ITS_WING_RAD * (gone(plane_part::RIGHT_GEAR) - gone(plane_part::LEFT_GEAR)),
    )
}

/// The rotation of something heading, pitched and banked as given, in the
/// world. Its own axes are X right, Y up and -Z forward.
pub(crate) fn attitude(
    frame: &LocalFrame,
    heading_rad: f64,
    pitch_rad: f64,
    bank_rad: f64,
) -> ow_math::Quat {
    (frame.orientation()
        * DQuat::from_rotation_y(-heading_rad)
        * DQuat::from_rotation_x(pitch_rad)
        * DQuat::from_rotation_z(-bank_rad))
    .as_quat()
}

/// The ground and the water at a spot in a frame: the height of whatever is
/// solid there at or below `below_m`, and the height of the water's surface
/// if there is water over it.
fn surface(
    around: &Around<'_>,
    east_m: f64,
    south_m: f64,
    below_m: f64,
) -> Option<(f64, Option<f64>)> {
    let ground = around.ground(east_m, south_m, below_m)?;
    let water = around
        .water_m(east_m, south_m)
        .filter(|level| *level > ground.height_m);
    Some((ground.height_m, water))
}

/// How far along a line from `from` the first solid thing is, within
/// `reach_m`: the terrain, and anything the physics adapter knows of.
fn ray(around: &Around<'_>, from: DVec3, direction: DVec3, reach_m: f64) -> Option<f64> {
    let mut nearest = None;
    if around.physics.capabilities().collisions {
        nearest = around
            .physics
            .raycast(
                around.frame.to_world(from),
                around.frame.direction_to_world(direction).as_vec3(),
                reach_m,
                around.ignore,
            )
            .map(|hit| hit.distance_m);
    }
    let mut along = RAY_STEP_M;
    while along <= reach_m {
        let point = from + direction * along;
        let at = around.geodetic(point.x, point.z);
        if around
            .ground
            .height_m(at.latitude_rad, at.longitude_rad)
            .is_some_and(|height| point.y <= height)
        {
            return Some(nearest.map_or(along, |hit: f64| hit.min(along)));
        }
        along += RAY_STEP_M;
    }
    nearest
}

/// How fast someone goes sideways through the air when they are on their way
/// somewhere and not just falling, in metres per second.
const TRACKS_FROM_M_S: f64 = 8.0;

/// A wingsuit opened by someone falling. Its nose goes along their way through
/// the air if they have one, as after a jump from an aeroplane; else the way
/// they face, wherever the wind carries them.
fn suit_up(here: DVec3, velocity: DVec3, wind: DVec3, facing_rad: f64) -> Flyer {
    let mut suit = Flyer::new(here, velocity, facing_rad);
    let through = velocity - wind;
    suit.heading_rad = if through.x.hypot(through.z) >= TRACKS_FROM_M_S {
        heading_of(through).unwrap_or(facing_rad)
    } else {
        facing_rad
    };
    suit
}

impl PlayServer {
    /// What a player in the air or in one of these vehicles is doing.
    pub(super) fn special_activity(&self, player: &Player) -> Option<PlayerActivity> {
        if let Some(unit) = player.riding.and_then(|index| self.crafts.get(index)) {
            return Some(unit.craft.activity());
        }
        player.air.as_ref().map(Air::activity)
    }

    /// The vehicle a player is in, if it is one of these.
    pub(super) fn ridden(&self, player: &Player) -> Option<&CraftUnit> {
        player.riding.and_then(|index| self.crafts.get(index))
    }

    /// Fuel left in what the player flies or drives, 0 to 1, or negative with no tank.
    pub(super) fn fuel(&self, player: &Player) -> f32 {
        let rules = &self.garage.fuel;
        if let Some(unit) = player.driving.and_then(|index| self.cars.get(index)) {
            return if rules.is_burnt() {
                unit.fuel as f32
            } else {
                -1.0
            };
        }
        if let Some(unit) = self.ridden(player) {
            let shows = unit.tank_l(rules).is_some() || unit.is_dry(rules);
            return if shows { unit.fuel as f32 } else { -1.0 };
        }
        match &player.air {
            Some(Air::Jetpack(pack)) => {
                (pack.fuel_kg / self.gear.jetpack.fuel_kg.max(1e-6)).clamp(0.0, 1.0) as f32
            }
            _ => -1.0,
        }
    }

    /// The grappling line a player hangs on, if they do.
    pub(super) fn line(player: &Player) -> Option<HeldLine> {
        match &player.air {
            Some(Air::Swinging {
                anchor, length_m, ..
            }) => Some(HeldLine {
                to_hook_m: (*anchor - player.place.to_ecef()).as_vec3(),
                length_m: *length_m as f32,
            }),
            _ => None,
        }
    }

    /// What the use control would do with these vehicles, if anything.
    pub(super) fn craft_prompt(&self, player: &Player) -> Option<String> {
        if let Some(unit) = self.ridden(player) {
            // Only offered while it can be done: nobody steps off at speed.
            let slow = unit.craft.velocity().length() <= DISMOUNT_SPEED_M_S;
            return Some(match unit.craft {
                Craft::Plane { on_ground, .. } | Craft::Helicopter { on_ground, .. }
                    if !on_ground =>
                {
                    if unit.is_dry(&self.garage.fuel) {
                        "The tank is empty: come down. Press E to jump out".to_owned()
                    } else if let Craft::Helicopter { .. } = unit.craft
                        && let Some(words) = self.buckets.prompt(unit.entity)
                    {
                        words.to_owned()
                    } else {
                        "Press E to jump out".to_owned()
                    }
                }
                Craft::Sub(sub) if !sub.surfaced => "Space comes up, C goes down".to_owned(),
                Craft::Boat(_) | Craft::JetSki(_) if unit.is_dry(&self.garage.fuel) => {
                    "The tank is empty, so you paddle".to_owned()
                }
                Craft::Scooter(_) | Craft::DockCycle(_) if unit.is_dry(&self.garage.fuel) => {
                    "You cannot pay for more, and it has stopped. Press E to get off".to_owned()
                }
                _ if slow && let Some(price) = self.craft_mending_cents(unit) => {
                    let cannot = if player.inventory.money_cents < price {
                        " (you cannot pay)"
                    } else {
                        ""
                    };
                    let state = unit
                        .wear
                        .worn()
                        .and_then(|(build, parts)| in_words(build, parts))
                        .unwrap_or_else(|| "It is damaged".to_owned());
                    let fill = if self.can_fill_craft_up(unit) {
                        ", 3 to fill it up"
                    } else {
                        ""
                    };
                    format!(
                        "{state}. Press 2 to mend it for {}{cannot}{fill}, E to {}",
                        ow_inventory::money_text(price),
                        unit.craft.left_by()
                    )
                }
                _ if slow && self.can_fill_craft_up(unit) => {
                    let price = self.craft_filling_cents(unit);
                    let cannot = if player.inventory.money_cents < price {
                        " (you cannot pay)"
                    } else {
                        ""
                    };
                    format!(
                        "Press 3 to fill it up for {}{cannot}, E to {}",
                        ow_inventory::money_text(price),
                        unit.craft.left_by()
                    )
                }
                _ if slow && unit.is_dry(&self.garage.fuel) => {
                    format!("The tank is empty. Press E to {}", unit.craft.left_by())
                }
                Craft::DockCycle(_) if slow => self.dock_prompt(unit.place),
                Craft::Horse { ref horse, .. }
                    if horse.speed_m_s >= self.gear.horse.jumps_from_m_s
                        && self.gear.horse.jumps_m > 0.0
                        && unit
                            .rider
                            .is_some_and(|peer| !self.horses.jumped.contains(&peer)) =>
                {
                    "Press Space to jump".to_owned()
                }
                Craft::Skateboard(_) if slow => "Press E to step off".to_owned(),
                Craft::Skates(_) if slow => "Press E to take them off".to_owned(),
                _ if slow => format!("Press E to {}", unit.craft.left_by()),
                _ => String::new(),
            });
        }
        let carries = |gear| player.inventory.has_gear(gear, &self.town.catalogue);
        match &player.air {
            Some(Air::Freefall(_)) if carries(GearKind::Wingsuit) => {
                return Some("Press F for the wingsuit".to_owned());
            }
            Some(Air::Freefall(_) | Air::Wingsuit(_)) if carries(GearKind::Parachute) => {
                return Some("Press F for the parachute".to_owned());
            }
            Some(Air::Freefall(_) | Air::Wingsuit(_)) => return Some(String::new()),
            Some(Air::Jetpack(_)) if player.above_m <= SHUTS_OFF_M => {
                return Some("Press F to shut the jetpack off".to_owned());
            }
            // Up there it would be the end of them.
            Some(Air::Jetpack(_)) => return Some(String::new()),
            Some(Air::Swinging { .. }) => return Some("Press G to let go".to_owned()),
            Some(Air::Parachute(_)) => return Some(String::new()),
            None => {}
        }
        let Some((index, _)) = self.craft_in_reach(player) else {
            self.berth_in_reach(player)?;
            return Some("Press E to take the boat".to_owned());
        };
        if let Some(kind) = OnHire::of(&self.crafts[index].craft) {
            return Some(self.hire_prompt(kind, player));
        }
        Some(format!("Press E to {}", self.crafts[index].craft.name()))
    }

    /// How fast what a player rides goes, in metres a second, if they ride something.
    pub(super) fn ridden_at_m_s(&self, player: &Player) -> Option<f32> {
        self.ridden(player)
            .map(|unit| unit.craft.velocity().length() as f32)
    }

    /// The nearest free vehicle of these the player can reach, and how far
    /// it is in metres.
    pub(super) fn craft_in_reach(&self, player: &Player) -> Option<(usize, f64)> {
        let here = player.place.to_ecef();
        self.crafts
            .iter()
            .enumerate()
            .filter(|(_, unit)| unit.rider.is_none() && !unit.craft.is_from_a_bag())
            .filter(|(_, unit)| !player.behind_walls.has(unit.net_id))
            .map(|(index, unit)| (index, unit, unit.place.to_ecef()))
            // One climbs down to a boat from a dock, and to nothing else.
            .filter(|(_, unit, at)| unit.craft.is_of_water() || is_on_a_level(here, *at))
            .map(|(index, _, at)| (index, at.distance(here)))
            .filter(|(index, distance)| {
                let reach = match self.crafts[*index].craft {
                    Craft::Plane { .. } | Craft::Helicopter { .. } => PLANE_REACH_M,
                    _ => CRAFT_REACH_M,
                };
                *distance <= reach
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|(_, distance)| *distance <= CAR_REACH_M || !self.is_at_something(player))
    }

    /// Whether a player holds on to something, or stands right at a tree to climb, a flower or something to play on. An
    /// aircraft is got into from several metres away, and what is at hand comes before one that
    /// is no nearer than a car would have to be.
    fn is_at_something(&self, player: &Player) -> bool {
        player.character.mode == Mode::Climbing
            || self.stands_at_a_tree(player)
            || self.stands_at_a_flower(player)
            || self.stands_at_a_plaything(player)
    }

    /// Puts out the aeroplane, the motorcycle, the bicycle, the boat and
    /// the submersible, each once the ground where it goes has arrived.
    pub(super) fn spawn_crafts(&mut self, context: &mut ServerContext<'_>) {
        if self.scenario_brings_its_own() {
            return;
        }
        let start = self.config.start;
        let frame = frame_under(start);
        let ahead = heading_vector(self.config.heading_rad);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let heading = self.config.heading_rad;
        let spot = |forward_m: f64, right_m: f64| {
            let mut at = Geodetic::from_ecef(frame.to_world(ahead * forward_m + right * right_m));
            at.height_m = 0.0;
            at
        };
        let sea = self.config.ocean.level_m();

        if self.starts_at_home() {
            // Nothing but what they left there stands in their doorway.
            self.craft_spawned[1] = true;
            self.craft_spawned[4] = true;
        }
        if !self.craft_spawned[5] {
            let at = spot(HELICOPTER_PARKED_AT_M.0, HELICOPTER_PARKED_AT_M.1);
            let rules = self.gear.helicopter;
            if rules.present < 0.5 {
                self.craft_spawned[5] = true;
            } else if context
                .clock
                .tick()
                .0
                .is_multiple_of(ROOM_LOOKED_FOR_EVERY_TICKS)
            {
                let room = self.room_near(at, HELICOPTER_ROOM_M);
                self.craft_spawned[5] = room != Room::Unknown;
                if let Room::At(ground) = room
                    && ground.height_m > sea + 0.5
                {
                    let height_m = ground.height_m + rules.gear_height_m;
                    let place = Geodetic { height_m, ..ground };
                    self.add_craft(
                        context,
                        Craft::parked_helicopter(height_m, heading),
                        place,
                        heading,
                    );
                }
            }
        }

        // After the helicopter, which needs more room and so gets its place first.
        if self.craft_spawned[5] && !self.craft_spawned[0] {
            let at = spot(PLANE_PARKED_AT_M.0, PLANE_PARKED_AT_M.1);
            if self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
                && context
                    .clock
                    .tick()
                    .0
                    .is_multiple_of(ROOM_LOOKED_FOR_EVERY_TICKS)
            {
                // It stands on any slope where nothing is in its way.
                let room = if self.is_open(at, PLANE_ROOM_M) {
                    self.ground
                        .height_m(at.latitude_rad, at.longitude_rad)
                        .map_or(Room::Unknown, |height_m| {
                            Room::At(Geodetic { height_m, ..at })
                        })
                } else {
                    self.room_near(at, PLANE_ROOM_M)
                };
                self.craft_spawned[0] = room != Room::Unknown;
                // Not in the sea.
                if let Room::At(ground) = room
                    && ground.height_m > sea + 0.5
                {
                    let height_m = ground.height_m + self.gear.plane.gear_height_m;
                    let place = Geodetic { height_m, ..ground };
                    let heading = self.way_to_take_off(ground, heading);
                    self.add_craft(
                        context,
                        Craft::parked_plane(height_m, heading),
                        place,
                        heading,
                    );
                }
            }
        }

        if !self.craft_spawned[1] {
            let at = self.clear_of_buildings(&spot, BIKE_PARKED_AT_M, BIKE_ROOM_M);
            let at = spot(at.0, at.1);
            if self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
                && let Some(height) = self.ground.height_m(at.latitude_rad, at.longitude_rad)
            {
                self.craft_spawned[1] = true;
                if height > sea + 0.2 {
                    let place = Geodetic::new(at.latitude_rad, at.longitude_rad, height);
                    self.add_craft(context, Craft::Bike(Bike::new(heading)), place, heading);
                }
            }
        }

        if !self.craft_spawned[4] {
            let at = self.clear_of_buildings(&spot, BICYCLE_PARKED_AT_M, BIKE_ROOM_M);
            let at = spot(at.0, at.1);
            if self.gear.bicycle.present < 0.5 {
                self.craft_spawned[4] = true;
            } else if self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
                && let Some(height) = self.ground.height_m(at.latitude_rad, at.longitude_rad)
            {
                self.craft_spawned[4] = true;
                if height > sea + 0.2 {
                    let place = Geodetic::new(at.latitude_rad, at.longitude_rad, height);
                    self.add_craft(context, Craft::Cycle(Bike::new(heading)), place, heading);
                }
            }
        }

        if !self.craft_spawned[2] {
            // The nearest water deep enough to float in, looking outward
            // from the start along eight compass lines. A place whose
            // ground has not arrived stops the search for now, so that the
            // same world always moors the boat in the same place.
            let mut found = None;
            let mut all_known = true;
            let mut out = BOAT_SEARCH_STEP_M;
            'search: while out <= BOAT_SEARCH_M {
                for line in 0..8 {
                    let bearing = f64::from(line) * std::f64::consts::FRAC_PI_4;
                    let at = Geodetic::from_ecef(frame.to_world(heading_vector(bearing) * out));
                    match self.ground.height_m(at.latitude_rad, at.longitude_rad) {
                        Some(height) if height < sea - BOAT_MOORING_DEPTH_M => {
                            found = Some((at, bearing));
                            break 'search;
                        }
                        Some(_) => {}
                        None => {
                            all_known = false;
                            break 'search;
                        }
                    }
                }
                out += BOAT_SEARCH_STEP_M;
            }
            if let Some((at, bearing)) = found {
                self.craft_spawned[2] = true;
                let place = Geodetic::new(at.latitude_rad, at.longitude_rad, sea);
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "the boat is moored at {:.5}, {:.5}",
                        at.latitude_rad.to_degrees(),
                        at.longitude_rad.to_degrees()
                    ),
                );
                // Bow out to sea.
                let up = DVec3::new(0.0, sea, 0.0);
                self.add_craft(context, Craft::Boat(Boat::new(up, bearing)), place, bearing);
                if self.gear.dinghy.present >= 0.5 && !self.has_one(RideKind::Dinghy) {
                    let dinghy = |at| Craft::Dinghy(Dinghy::new(at, bearing));
                    self.moor_beside(context, place, bearing, MOORED_BESIDE_M, dinghy);
                }
                if self.gear.jet_ski.present >= 0.5 && !self.has_one(RideKind::JetSki) {
                    let ski = |at| Craft::JetSki(JetSki::new(at, bearing));
                    self.moor_beside(context, place, bearing, -MOORED_BESIDE_M, ski);
                }
                if self.gear.paddleboard.present >= 0.5 && !self.has_one(RideKind::Paddleboard) {
                    let board = |at| Craft::Paddleboard(Paddleboard::new(at, bearing));
                    self.moor_beside(context, place, bearing, -PADDLEBOARD_BESIDE_M, board);
                }
                if self.gear.windsurfer.present >= 0.5 && !self.has_one(RideKind::Windsurfer) {
                    let board = |at| Craft::Windsurfer(Windsurfer::new(at, bearing));
                    self.moor_beside(context, place, bearing, -WINDSURFER_BESIDE_M, board);
                }
                if self.gear.kayak.present >= 0.5 && !self.has_one(RideKind::Kayak) {
                    let kayak = |at| Craft::Kayak(Paddleboard::new(at, bearing));
                    self.moor_beside(context, place, bearing, KAYAK_BESIDE_M, kayak);
                }
                if self.gear.floats.present >= 0.5 && !self.has_one(RideKind::Seaplane) {
                    let stands_m = self.gear.floats.stands_m;
                    let seaplane = |at| Craft::moored_seaplane(at, stands_m, bearing);
                    self.moor_beside(context, place, bearing, SEAPLANE_BESIDE_M, seaplane);
                }
            } else if all_known {
                // Dry land all round: no boat here.
                self.craft_spawned[2] = true;
            }
        }

        if self.craft_spawned[2] && !self.craft_spawned[3] {
            // The nearest water deep enough to go under in, found the
            // same way, and clear of the boat.
            let boat = self
                .crafts
                .iter()
                .find(|unit| matches!(unit.craft, Craft::Boat(_)))
                .map(|unit| unit.place.to_ecef());
            let mut found = None;
            let mut all_known = true;
            let mut out = BOAT_SEARCH_STEP_M;
            'search: while out <= BOAT_SEARCH_M {
                for line in 0..8 {
                    let bearing = f64::from(line) * std::f64::consts::FRAC_PI_4;
                    let at = Geodetic::from_ecef(frame.to_world(heading_vector(bearing) * out));
                    let clear = boat.is_none_or(|boat| {
                        Geodetic::new(at.latitude_rad, at.longitude_rad, sea)
                            .to_ecef()
                            .distance(boat)
                            >= SUB_CLEAR_OF_BOAT_M
                    });
                    match self.ground.height_m(at.latitude_rad, at.longitude_rad) {
                        Some(height) if clear && height < sea - SUB_MOORING_DEPTH_M => {
                            found = Some((at, bearing));
                            break 'search;
                        }
                        Some(_) => {}
                        None => {
                            all_known = false;
                            break 'search;
                        }
                    }
                }
                out += BOAT_SEARCH_STEP_M;
            }
            if let Some((at, bearing)) = found {
                self.craft_spawned[3] = true;
                let afloat = sea - self.gear.sub.surfaced_depth_m();
                let place = Geodetic::new(at.latitude_rad, at.longitude_rad, afloat);
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "the submersible is moored at {:.5}, {:.5}",
                        at.latitude_rad.to_degrees(),
                        at.longitude_rad.to_degrees()
                    ),
                );
                self.add_craft(
                    context,
                    Craft::Sub(Sub::new(DVec3::new(0.0, afloat, 0.0), bearing)),
                    place,
                    bearing,
                );
            } else if all_known {
                // Nowhere deep enough: no submersible here.
                self.craft_spawned[3] = true;
            }
        }
    }

    /// Puts a vehicle into the world and returns its number.
    pub(super) fn add_craft(
        &mut self,
        context: &mut ServerContext<'_>,
        craft: Craft,
        place: Geodetic,
        heading_rad: f64,
    ) -> usize {
        let appearance = match craft {
            Craft::Plane { floats, .. } => {
                let plane = &self.gear.plane;
                let stands_m = self.gear.plane_on(floats).gear_height_m;
                Appearance::Figure {
                    kind: if floats {
                        StandIn::Seaplane
                    } else {
                        StandIn::Plane
                    },
                    size: Vec3::new(
                        plane.span_m as f32,
                        (plane.gear_height_m * 1.2 + stands_m) as f32,
                        plane.length_m as f32,
                    ),
                    color: if floats { SEAPLANE_COLOR } else { PLANE_COLOR },
                    ground_drop: stands_m as f32,
                    dents: ow_session::Dents::NONE,
                }
            }
            Craft::Helicopter { .. } => self.helicopter_look(false),
            Craft::Boat(_) => Appearance::Figure {
                kind: StandIn::Boat,
                size: Vec3::new(
                    self.gear.boat.width_m as f32,
                    self.gear.boat.height_m as f32,
                    self.gear.boat.length_m as f32,
                ),
                color: BOAT_COLOR,
                ground_drop: self.gear.boat.draught_m as f32,
                dents: ow_session::Dents::NONE,
            },
            Craft::JetSki(_) => Appearance::Figure {
                kind: StandIn::JetSki,
                size: Vec3::new(
                    self.gear.jet_ski.width_m as f32,
                    self.gear.jet_ski.height_m as f32,
                    self.gear.jet_ski.length_m as f32,
                ),
                color: JET_SKI_COLOR,
                ground_drop: self.gear.jet_ski.draught_m as f32,
                dents: ow_session::Dents::NONE,
            },
            Craft::Paddleboard(_) => Appearance::Figure {
                kind: StandIn::Paddleboard,
                size: Vec3::new(
                    self.gear.paddleboard.width_m as f32,
                    self.gear.paddleboard.height_m as f32,
                    self.gear.paddleboard.length_m as f32,
                ),
                color: PADDLEBOARD_COLOR,
                ground_drop: self.gear.paddleboard.draught_m as f32,
                dents: ow_session::Dents::NONE,
            },
            Craft::Windsurfer(_) => Appearance::Figure {
                kind: StandIn::WindBoard,
                size: Vec3::new(
                    self.gear.windsurfer.width_m as f32,
                    self.gear.windsurfer.height_m as f32,
                    self.gear.windsurfer.length_m as f32,
                ),
                color: WINDSURFER_COLOR,
                ground_drop: self.gear.windsurfer.draught_m as f32,
                dents: ow_session::Dents::NONE,
            },
            Craft::Kayak(_) => Appearance::Figure {
                kind: StandIn::Kayak,
                size: Vec3::new(
                    self.gear.kayak.width_m as f32,
                    self.gear.kayak.height_m as f32,
                    self.gear.kayak.length_m as f32,
                ),
                color: self.one_of(&KAYAK_COLORS),
                ground_drop: self.gear.kayak.draught_m as f32,
                dents: ow_session::Dents::NONE,
            },
            Craft::Dinghy(_) => Appearance::Figure {
                kind: StandIn::Dinghy,
                size: Vec3::new(
                    self.gear.dinghy.width_m as f32,
                    self.gear.dinghy.height_m as f32,
                    self.gear.dinghy.length_m as f32,
                ),
                color: DINGHY_COLOR,
                ground_drop: self.gear.dinghy.draught_m as f32,
                dents: ow_session::Dents::NONE,
            },
            Craft::Sub(_) => Appearance::Figure {
                kind: StandIn::Submersible,
                size: Vec3::new(
                    self.gear.sub.width_m as f32,
                    self.gear.sub.height_m as f32,
                    self.gear.sub.length_m as f32,
                ),
                color: SUB_COLOR,
                ground_drop: (self.gear.sub.height_m * 0.5) as f32,
                dents: ow_session::Dents::NONE,
            },
            Craft::Bike(_) => Appearance::Figure {
                kind: StandIn::Bike,
                size: Vec3::new(
                    self.gear.bike.width_m as f32,
                    self.gear.bike.height_m as f32,
                    self.gear.bike.length_m as f32,
                ),
                color: BIKE_COLOR,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            Craft::DirtBike { .. } => Appearance::Figure {
                kind: StandIn::Bike,
                size: Vec3::new(
                    self.gear.dirt_bike.width_m as f32,
                    self.gear.dirt_bike.height_m as f32,
                    self.gear.dirt_bike.length_m as f32,
                ),
                color: self.one_of(&DIRT_BIKE_COLORS),
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            Craft::Scooter(_) => Appearance::Figure {
                kind: StandIn::Bike,
                size: Vec3::new(
                    self.gear.scooter.width_m as f32,
                    self.gear.scooter.height_m as f32,
                    self.gear.scooter.length_m as f32,
                ),
                color: SCOOTER_COLOR,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            Craft::Skateboard(_) => Appearance::Figure {
                kind: StandIn::Bike,
                size: Vec3::new(
                    self.gear.skateboard.width_m as f32,
                    self.gear.skateboard.height_m as f32,
                    self.gear.skateboard.length_m as f32,
                ),
                color: SKATEBOARD_COLOR,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            Craft::Skates(_) => Appearance::Figure {
                kind: StandIn::Bike,
                size: Vec3::new(
                    self.gear.skates.width_m as f32,
                    self.gear.skates.height_m as f32,
                    self.gear.skates.length_m as f32,
                ),
                color: SKATES_COLOR,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            Craft::Horse { coat, .. } => Appearance::Figure {
                kind: StandIn::Horse,
                size: Vec3::new(
                    self.gear.horse.width_m as f32,
                    self.gear.horse.height_m as f32,
                    self.gear.horse.length_m as f32,
                ),
                color: coat_color(coat),
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            Craft::Cycle(_) | Craft::DockCycle(_) => Appearance::Figure {
                kind: StandIn::Bike,
                size: Vec3::new(
                    self.gear.bicycle.width_m as f32,
                    self.gear.bicycle.height_m as f32,
                    self.gear.bicycle.length_m as f32,
                ),
                color: if matches!(craft, Craft::DockCycle(_)) {
                    DOCK_CYCLE_COLOR
                } else {
                    BICYCLE_COLOR
                },
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
        };
        let frame = LocalFrame::at(place);
        let transform = Transform::from_translation(frame.origin).with_rotation(attitude(
            &frame,
            heading_rad,
            0.0,
            0.0,
        ));
        let (entity, net_id) = spawn_replicated(context.world, transform, appearance);
        let solid = is_solid(&craft, false)
            .then(|| {
                craft_body(
                    context.ports.physics.as_mut(),
                    &craft,
                    transform,
                    &self.gear,
                )
            })
            .flatten();
        self.crafts.push(CraftUnit {
            wear: Wear::new(&craft, net_id.0, 1.0, Parts::WHOLE),
            craft,
            entity,
            net_id,
            rider: None,
            place,
            fuel: 1.0,
            ground: Ground::default(),
            solid,
            used_s: None,
        });
        self.crafts.len() - 1
    }

    /// The colour of the next vehicle that is put out, so that those side by side differ.
    fn one_of(&self, colors: &[[f32; 4]]) -> [f32; 4] {
        let number = self.crafts.len() % colors.len().max(1);
        colors.get(number).copied().unwrap_or([1.0; 4])
    }

    /// Gives a vehicle the strength and the parts that were kept of it.
    pub(super) fn wear_craft(
        &mut self,
        index: usize,
        (health, parts): (f32, Parts),
        context: &mut ServerContext<'_>,
    ) {
        if let Some(unit) = self.crafts.get_mut(index) {
            unit.wear = Wear::new(&unit.craft, unit.net_id.0, health.into(), parts);
            show_parts(context.world, unit.entity, unit.wear.parts());
        }
    }

    /// True when a saved game brought something of this kind, or will.
    fn has_one(&self, kind: RideKind) -> bool {
        self.crafts
            .iter()
            .any(|unit| super::kept::kind_of(&unit.craft) == Some(kind))
            || self.crafts_due.iter().any(|kept| kept.kind == kind)
    }

    /// Moors something `starboard_m` metres to starboard of the boat, if the
    /// water is deep enough there.
    fn moor_beside(
        &mut self,
        context: &mut ServerContext<'_>,
        boat: Geodetic,
        bearing: f64,
        starboard_m: f64,
        craft: impl FnOnce(DVec3) -> Craft,
    ) {
        let aside = heading_vector(bearing + std::f64::consts::FRAC_PI_2) * starboard_m;
        let mut place = Geodetic::from_ecef(frame_under(boat).to_world(aside));
        place.height_m = boat.height_m;
        let bottom = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad);
        if bottom.is_some_and(|bottom| bottom < boat.height_m - BOAT_MOORING_DEPTH_M) {
            let up = DVec3::new(0.0, boat.height_m, 0.0);
            let craft = craft(up);
            place.height_m += craft.stands_m(&self.gear);
            self.add_craft(context, craft, place, bearing);
        }
    }

    /// How the helicopter is drawn.
    pub(super) fn helicopter_look(&self, turns: bool) -> Appearance {
        let rules = &self.gear.helicopter;
        Appearance::Figure {
            kind: running(turns),
            size: Vec3::new(
                (rules.rotor_radius_m * 2.0) as f32,
                rules.height_m as f32,
                rules.length_m as f32,
            ),
            color: HELICOPTER_COLOR,
            ground_drop: rules.gear_height_m as f32,
            dents: ow_session::Dents::NONE,
        }
    }

    /// Takes a vehicle whose rider went to a neighbouring server out of
    /// this world. The vehicles after it are renumbered, and so are the
    /// numbers their riders hold.
    pub(super) fn send_off_craft(&mut self, index: usize, context: &mut ServerContext<'_>) {
        if index >= self.crafts.len() {
            return;
        }
        let unit = self.crafts.remove(index);
        context.world.despawn(unit.entity);
        if let Some(solid) = unit.solid {
            let _ = context.ports.physics.remove_body(solid);
        }
        for player in self.players.values_mut() {
            player.riding = match player.riding {
                Some(held) if held == index => None,
                Some(held) if held > index => Some(held - 1),
                held => held,
            };
        }
    }

    /// Puts a player on a vehicle.
    pub(super) fn mount(&mut self, peer: PeerId, index: usize, context: &mut ServerContext<'_>) {
        let Some(unit) = self.crafts.get_mut(index) else {
            return;
        };
        unit.rider = Some(peer);
        unit.used_s = Some(context.clock.simulated_seconds());
        if let Some(player) = self.players.get_mut(&peer) {
            player.riding = Some(index);
            if let Some(body) = player.body.take() {
                let _ = context.ports.physics.remove_body(body);
            }
        }
    }

    /// Acts on the use control for these vehicles. Returns true when it did
    /// something, so the control is not also used on a car.
    pub(super) fn use_craft(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if let Some(index) = player.riding {
            self.leave_craft(peer, index);
            return true;
        }
        if player.air.is_some() || player.driving.is_some() || !player.character.is_alive() {
            return player.air.is_some();
        }
        let index = if let Some((index, _)) = self.craft_in_reach(player) {
            index
        } else if let Some(berth) = self.berth_in_reach(player) {
            self.take_off_berth(berth, context)
        } else {
            return false;
        };
        if let Some(kind) = OnHire::of(&self.crafts[index].craft)
            && !self.hires(kind, peer, index, context)
        {
            return true;
        }
        if matches!(self.crafts[index].craft, Craft::Cycle(_)) {
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "a player got on a bicycle");
        }
        if matches!(self.crafts[index].craft, Craft::Horse { .. }) {
            self.mounted_a_horse(context);
        }
        self.mount(peer, index, context);
        true
    }

    /// Gets a rider out of a vehicle, if it is going slowly enough, or out
    /// of an aeroplane in the air whatever it is doing.
    fn leave_craft(&mut self, peer: PeerId, index: usize) {
        let Some(unit) = self.crafts.get_mut(index) else {
            if let Some(player) = self.players.get_mut(&peer) {
                player.riding = None;
            }
            return;
        };
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let velocity = unit.craft.velocity();
        let heading_rad = unit.craft.heading_rad();
        let stands_m = unit.craft.stands_m(&self.gear);
        let on_floats = matches!(unit.craft, Craft::Plane { floats: true, .. });
        let frame = frame_under(unit.place);
        let facing = player.character.facing_rad;
        let fresh = |player: &mut Player, rules| {
            let (health, stamina_s, air_s) = (
                player.character.health,
                player.character.stamina_s,
                player.character.air_s,
            );
            player.character = Character::new(DVec3::ZERO, facing, rules);
            player.character.health = health;
            player.character.stamina_s = stamina_s;
            player.character.air_s = air_s;
        };
        match &mut unit.craft {
            Craft::Plane { on_ground, .. } | Craft::Helicopter { on_ground, .. } => {
                if *on_ground {
                    if velocity.length() > DISMOUNT_SPEED_M_S {
                        return;
                    }
                    // Out of the left-hand door, onto the ground.
                    let right = heading_vector(heading_rad + std::f64::consts::FRAC_PI_2);
                    let beside = DVec3::new(0.0, unit.place.height_m, 0.0) - right * 3.0;
                    let mut place = place_of(&frame, beside);
                    let stood_m = place.height_m - stands_m;
                    let ground_m = self
                        .ground
                        .height_m(place.latitude_rad, place.longitude_rad)
                        .unwrap_or(stood_m);
                    // Off a float it is into the water, and not to the bed of the sea.
                    place.height_m = if on_floats {
                        ground_m.max(stood_m)
                    } else {
                        ground_m
                    };
                    fresh(player, &self.character_rules);
                    player.place = place;
                } else {
                    // Out into the air, a little below.
                    let mut place = unit.place;
                    place.height_m -= 1.5;
                    fresh(player, &self.character_rules);
                    player.place = place;
                    player.air = Some(Air::Freefall(Freefall::new(
                        DVec3::new(0.0, place.height_m, 0.0),
                        velocity,
                    )));
                    unit.craft.close_throttle();
                }
            }
            Craft::Sub(sub) => {
                // The hatch opens only at the surface.
                if velocity.length() > DISMOUNT_SPEED_M_S || !sub.surfaced {
                    return;
                }
                // Into the water beside it.
                let level = unit.place.height_m + self.gear.sub.surfaced_depth_m();
                let aside = heading_vector(sub.heading_rad + std::f64::consts::FRAC_PI_2) * -2.0;
                let place = place_of(&frame, DVec3::new(aside.x, level, aside.z));
                fresh(player, &self.character_rules);
                player.place = place;
            }
            // Up from the helm, onto the deck.
            Craft::Boat(_) if unit.solid.is_some() => {
                if velocity.length() > DISMOUNT_SPEED_M_S {
                    return;
                }
                let stands = beside_the_helm(&self.gear).as_dvec3();
                let at = heading_vector(heading_rad) * -stands.z;
                let up_m = unit.place.height_m + stands.y + LANDS_FROM_M;
                fresh(player, &self.character_rules);
                player.place = place_of(&frame, DVec3::new(at.x, up_m, at.z));
            }
            Craft::Boat(_)
            | Craft::Dinghy(_)
            | Craft::JetSki(_)
            | Craft::Paddleboard(_)
            | Craft::Windsurfer(_)
            | Craft::Kayak(_)
            | Craft::Bike(_)
            | Craft::DirtBike { .. }
            | Craft::Cycle(_)
            | Craft::DockCycle(_)
            | Craft::Scooter(_)
            | Craft::Skateboard(_)
            | Craft::Skates(_)
            | Craft::Horse { .. } => {
                if velocity.length() > DISMOUNT_SPEED_M_S {
                    return;
                }
                let aside = heading_vector(facing + std::f64::consts::FRAC_PI_2) * -1.2;
                let place = place_of(&frame, DVec3::new(aside.x, unit.place.height_m, aside.z));
                fresh(player, &self.character_rules);
                player.place = place;
            }
        }
        // The character works out for itself whether it is standing,
        // falling or afloat.
        player.character.mode = Mode::Falling;
        player.world_known = true;
        player.riding = None;
        unit.rider = None;
    }

    /// Has whoever is on a board that goes step off it, however fast it is.
    pub(super) fn leave_skateboard(&mut self, index: usize) {
        let Some(unit) = self.crafts.get_mut(index) else {
            return;
        };
        if let Craft::Skateboard(board) | Craft::Skates(board) = &mut unit.craft {
            board.speed_m_s = 0.0;
        }
        if let Some(peer) = unit.rider {
            self.leave_craft(peer, index);
        }
    }

    /// Frees whatever a departing player was riding.
    pub(super) fn release_craft(&mut self, index: usize) {
        if let Some(unit) = self.crafts.get_mut(index) {
            unit.rider = None;
        }
    }

    /// Acts on the gear control: the jetpack on the ground, the wingsuit
    /// and then the parachute in the air.
    pub(super) fn gear_pressed(&mut self, peer: PeerId, input: &PlayerInput) {
        let has_wingsuit = self.carries_gear(peer, GearKind::Wingsuit);
        let has_parachute = self.carries_gear(peer, GearKind::Parachute);
        let has_jetpack = self.carries_gear(peer, GearKind::Jetpack);
        let weather = self.weather_of(Some(peer));
        let gear = self.gear;
        let ground = &self.ground;
        let sea = self.config.ocean.level_m();
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        if player.riding.is_some()
            || player.driving.is_some()
            || player.is_carried()
            || !player.character.is_alive()
        {
            return;
        }
        let here = DVec3::new(0.0, player.place.height_m, 0.0);
        let above = ground
            .height_m(player.place.latitude_rad, player.place.longitude_rad)
            .map_or(0.0, |height| player.place.height_m - height.max(sea));
        let facing = f64::from(input.heading_rad);
        let wind = wind_of(&weather, above);
        player.air = match player.air.take() {
            Some(Air::Freefall(fall)) if has_wingsuit => {
                Some(Air::Wingsuit(suit_up(here, fall.velocity, wind, facing)))
            }
            Some(Air::Freefall(fall)) if has_parachute => {
                Some(Air::Parachute(Canopy::open(here, fall.velocity, facing)))
            }
            Some(Air::Wingsuit(suit)) if has_parachute => Some(Air::Parachute(Canopy::open(
                here,
                suit.velocity,
                suit.heading_rad,
            ))),
            Some(Air::Jetpack(pack)) => {
                // Off. High up that is a fall; near the ground the
                // character sorts itself out.
                if above > FREEFALL_FROM_M {
                    Some(Air::Freefall(Freefall::new(here, pack.velocity)))
                } else {
                    player.character.velocity = pack.velocity;
                    player.character.mode = Mode::Falling;
                    None
                }
            }
            Some(other) => Some(other),
            None => match player.character.mode {
                Mode::OnFoot if has_jetpack && player.tank_kg > EMPTY_TANK_KG => {
                    let mut pack =
                        Jetpack::new(here, player.character.velocity_over_ground(), &gear.jetpack);
                    pack.fuel_kg = player.tank_kg.min(pack.fuel_kg);
                    Some(Air::Jetpack(pack))
                }
                Mode::Falling if above > WINGSUIT_FROM_M && has_wingsuit => Some(Air::Wingsuit(
                    suit_up(here, player.character.velocity, wind, facing),
                )),
                Mode::Falling if has_parachute => Some(Air::Parachute(Canopy::open(
                    here,
                    player.character.velocity,
                    facing,
                ))),
                Mode::OnFoot | Mode::Falling | Mode::Swimming | Mode::Climbing => None,
            },
        };
    }

    /// Acts on the grappling control: fires the hook where the camera
    /// looks, or lets go of the line.
    pub(super) fn grapple_pressed(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let physics = &*context.ports.physics;
        let rules = self.gear.grapple;
        let has_line = self.carries_gear(peer, GearKind::Grapple);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        if let Some(Air::Swinging { velocity, .. }) = player.air {
            // Let go, keeping the swing's speed.
            player.character.velocity = velocity;
            player.character.mode = Mode::Falling;
            player.air = None;
            return;
        }
        if !has_line
            || player.air.is_some()
            || player.riding.is_some()
            || player.driving.is_some()
            || player.is_carried()
            || !player.character.is_alive()
            || player.character.mode == Mode::Swimming
            || !player.world_known
        {
            return;
        }
        let around = Around {
            frame: frame_under(player.place),
            ground: &self.ground,
            physics,
            ocean: &self.config.ocean,
            inflow: &self.surges.inflow,
            seconds,
            ignore: player.body,
            rules: &self.character_rules,
            people: &[],
            ladders: &[],
            stems: &[],
            escalators: (&[], 0.0),
            carried_m_s: DVec3::ZERO,
            traffic: &[],
            others: &[],
        };
        let hand = DVec3::new(0.0, player.place.height_m + GRIP_HEIGHT_M, 0.0);
        let pitch = f64::from(input.pitch_rad);
        let aim =
            heading_vector(f64::from(input.heading_rad)) * pitch.cos() + DVec3::Y * pitch.sin();
        let Some(distance) = ray(&around, hand, aim, rules.range_m) else {
            return;
        };
        let anchor = hand + aim * distance;
        if let Some(rope) = Rope::hook(anchor, hand, &rules) {
            player.air = Some(Air::Swinging {
                anchor: around.frame.to_world(anchor),
                length_m: rope.length_m,
                velocity: player.character.velocity,
            });
        }
    }

    /// Starts a steered fall for a character that has been falling fast and
    /// far. Called after the character's own step.
    pub(super) fn begin_freefall(player: &mut Player, above_m: f64) {
        if player.air.is_none()
            && player.character.mode == Mode::Falling
            && player.character.velocity.y < -FREEFALL_SPEED_M_S
            && above_m > FREEFALL_FROM_M
        {
            player.air = Some(Air::Freefall(Freefall::new(
                DVec3::new(0.0, player.place.height_m, 0.0),
                player.character.velocity,
            )));
        }
    }

    /// The way an aeroplane parked at a place faces, in radians: as `heading_rad` says, or
    /// where that runs into the sea, along the flattest dry strip with nothing in its way.
    fn way_to_take_off(&self, at: Geodetic, heading_rad: f64) -> f64 {
        let frame = frame_under(at);
        let strip = |heading_rad: f64| {
            let steps = (TAKES_OFF_IN_M / LOOKED_AHEAD_EVERY_M) as u32;
            (1..=steps).map(move |step| {
                let ahead = heading_vector(heading_rad) * (f64::from(step) * LOOKED_AHEAD_EVERY_M);
                Geodetic::from_ecef(frame.to_world(ahead))
            })
        };
        let height_m = |at: Geodetic| self.ground.height_m(at.latitude_rad, at.longitude_rad);
        let dry_m = self.config.ocean.level_m() + 0.5;
        // What has not arrived is no reason to turn.
        let is_dry = strip(heading_rad).all(|at| height_m(at).is_none_or(|m| m > dry_m));
        if is_dry {
            return heading_rad;
        }
        (1..TAKE_OFF_WAYS)
            .map(|way| {
                heading_rad + f64::from(way) / f64::from(TAKE_OFF_WAYS) * std::f64::consts::TAU
            })
            .filter_map(|way_rad| {
                // How much it goes up and down on the way.
                let mut before_m = at.height_m;
                let mut uneven_m = 0.0;
                for at in strip(way_rad) {
                    let here_m = height_m(at).filter(|here_m| *here_m > dry_m)?;
                    uneven_m += (here_m - before_m).abs();
                    before_m = here_m;
                }
                let is_free = strip(way_rad).all(|at| self.is_open(at, STRIP_HALF_M));
                is_free.then_some((way_rad, uneven_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(heading_rad, |(way_rad, _)| ow_math::wrap_angle(way_rad))
    }

    /// Moves the aeroplane, the boat and the motorcycle.
    pub(super) fn step_crafts(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let physics = &*context.ports.physics;
        let made = self.gear;
        let on_ground = self.weather;
        let breaking = self.damage.rules;
        let mut shed: Vec<Shed> = Vec::new();
        let mut thrown: Vec<(PeerId, usize, f64)> = Vec::new();
        let mut told: Vec<String> = Vec::new();
        let mut trimmed: Vec<(PeerId, &'static str)> = Vec::new();
        // Loose things a motorcycle or bicycle ran into, and the push
        // each is given, in kilogram metres per second in the world.
        let mut shoved: Vec<(BodyId, DVec3)> = Vec::new();
        let (surf, surf_map) = (self.surf.rules, self.surf_map());
        // What an aircraft does not run into.
        let light: HashSet<BodyId> = self
            .props
            .iter()
            .filter(|prop| prop.mass_kg <= LIGHT_KG)
            .map(|prop| prop.body)
            .chain(self.damage.loose())
            .collect();
        // Where the boats with decks are now.
        let mut decks: Vec<(BodyId, Transform)> = Vec::new();
        for (index, unit) in self.crafts.iter_mut().enumerate() {
            let weather = unit
                .rider
                .and_then(|peer| self.players.get(&peer))
                .map_or(on_ground, |player| player.weather);
            let frame = frame_under(unit.place);
            let gear = match unit.wear.worn() {
                Some((build, parts)) => made.worn(build, parts),
                None => made,
            };
            let went = unit.craft.velocity();
            // The blows it takes in this tick: what lies so in its own axes, and the share
            // of a car's strength that would cost. And the parts that come off.
            let mut blows: Vec<(Vec3, f64)> = Vec::new();
            let mut off: Vec<usize> = Vec::new();
            let crash = |lost_m_s: f64| ow_destruction::crash(lost_m_s, dt, &breaking).0;
            let around = Around {
                frame,
                ground: &self.ground,
                physics,
                ocean: &self.config.ocean,
                inflow: &self.surges.inflow,
                seconds,
                ignore: unit.solid,
                rules: &self.character_rules,
                people: &[],
                ladders: &[],
                stems: &[],
                escalators: (&[], 0.0),
                carried_m_s: DVec3::ZERO,
                traffic: &[],
                others: &[],
            };
            let input = unit.rider.and_then(|peer| inputs.of(peer)).copied();
            let dry = unit.is_dry(&self.garage.fuel);
            let activity = unit.craft.activity();
            let input = input.map(|input| {
                if dry {
                    run_dry(&input, activity)
                } else {
                    input
                }
            });
            if dry {
                unit.craft.close_throttle();
            }
            let mut power_w = 0.0;
            let footing =
                self.garage
                    .ground
                    .footing(unit.ground, weather.wetness, gear.grip_in(&weather));
            let height = unit.place.height_m;
            let wheels = match unit.craft {
                Craft::Cycle(_) | Craft::DockCycle(_) => Wheels::Bicycle,
                Craft::Scooter(_) => Wheels::Scooter,
                Craft::Skateboard(_) => Wheels::Skateboard,
                Craft::Skates(_) => Wheels::Skates,
                Craft::Horse { .. } => Wheels::Hooves,
                Craft::DirtBike { .. } => Wheels::DirtBike,
                _ => Wheels::Motorcycle,
            };
            let footing = if wheels == Wheels::DirtBike {
                gear.dirt_bike.grips(footing)
            } else {
                footing
            };
            // How a dirt bike is off the ground.
            let mut flown = match unit.craft {
                Craft::DirtBike { flight, .. } => Some(flight),
                _ => None,
            };
            let mut rose_m = 0.0;
            if let Craft::Horse { horse, leap, .. } = &mut unit.craft {
                let asked = input.is_some_and(|input| input.jump);
                rose_m = leap.step(
                    dt,
                    asked,
                    horse.speed_m_s,
                    &gear.horse,
                    gear.nature.gravity_m_s2,
                );
                if let Some(peer) = unit.rider.filter(|_| leap.is_up()) {
                    self.horses.jumped.insert(peer);
                }
            }
            let (position, rotation) = match &mut unit.craft {
                Craft::Plane {
                    flyer,
                    floats,
                    throttle,
                    on_ground,
                    wrecked,
                } => {
                    let plane = gear.plane_on(*floats);
                    flyer.position = DVec3::new(0.0, height, 0.0);
                    let under = surface(&around, 0.0, 0.0, height + 2.0);
                    if under.is_none() && *on_ground {
                        // The world here has not arrived: hold still. In
                        // the air it flies on over whatever comes.
                        continue;
                    }
                    let water = under.and_then(|(_, water)| water);
                    let slope = around
                        .ground(0.0, 0.0, height + 2.0)
                        .map_or(1.0, |ground| ground.normal.y);
                    let rest =
                        under.map(|(ground, water)| water.unwrap_or(ground) + plane.gear_height_m);
                    let wind_aloft = wind_of(
                        &weather,
                        under.map_or(UNKNOWN_GROUND_WIND_HEIGHT_M, |(ground, water)| {
                            height - water.unwrap_or(ground)
                        }),
                    );
                    let mut wing = plane.wing();
                    if *floats && water.is_some() {
                        wing = gear.floats.in_water(wing);
                    }
                    let mut controls = FlightControls::default();
                    match input {
                        Some(input) if !*wrecked => {
                            controls = plane_controls(&input, throttle, dt);
                        }
                        _ => {
                            // Nobody at the controls: the engine idles and,
                            // on the ground, the brakes are on.
                            *throttle = 0.0;
                            controls.brake = 1.0;
                        }
                    }
                    gear.wear_wing(&mut wing, &mut controls, *on_ground);
                    power_w = *throttle * wing.power_w;
                    let banked = flyer.bank_rad.abs();
                    let was_flying = !*on_ground;
                    let report = flyer.step(
                        dt,
                        &wing,
                        &controls,
                        // A parked aeroplane is held by its brakes; the
                        // wind is felt once it flies.
                        &gear
                            .nature
                            .aloft(if *on_ground { DVec3::ZERO } else { wind_aloft }, height),
                        rest,
                    );
                    *on_ground = report.on_ground;
                    // A person's body where the cabin is stands for the
                    // whole aeroplane.
                    let from = DVec3::new(0.0, height, 0.0);
                    let feet = from - DVec3::new(0.0, plane.gear_height_m, 0.0);
                    if let Some(met) =
                        against_walls_but(&around, feet, flyer.position - from, &light)
                    {
                        flyer.position = from + met.moved;
                        let speed = flyer.velocity.length();
                        blows.push((in_own_axes(flyer.heading_rad, flyer.velocity), crash(speed)));
                        if speed > PLANE_BUMP_M_S && !*wrecked {
                            *wrecked = true;
                            told.push(format!("an aeroplane hit a wall at {speed:.0} m/s"));
                            if let Some(peer) = unit.rider {
                                thrown.push((peer, index, speed));
                            }
                        }
                        flyer.velocity = DVec3::new(0.0, flyer.velocity.y.min(0.0), 0.0);
                    } else if report.on_ground && !*wrecked {
                        if let Some(sink) = report.touchdown_m_s {
                            blows.push(landed(sink, plane.safe_touchdown_m_s));
                        }
                        let hard = report
                            .touchdown_m_s
                            .is_some_and(|sink| sink > plane.safe_touchdown_m_s * BREAKS_UP_TIMES);
                        let ditched = water.is_some() && !*floats;
                        // The bed of the sea is not what floats come down on.
                        let slope = if water.is_some() { 1.0 } else { slope };
                        let bad_ground =
                            was_flying && (banked > LANDING_BANK_RAD || slope < RUNWAY_NORMAL_Y);
                        if hard || ditched || bad_ground {
                            *wrecked = true;
                            let speed = flyer.velocity.length();
                            told.push(if ditched {
                                format!("an aeroplane ran into the water at {speed:.0} m/s")
                            } else if hard {
                                let sink = report.touchdown_m_s.unwrap_or(0.0);
                                format!(
                                    "an aeroplane came down at {sink:.0} m/s, going {speed:.0} m/s"
                                )
                            } else {
                                format!("an aeroplane tipped over at {speed:.0} m/s")
                            });
                            // It digs in with its nose.
                            blows.push((-Vec3::Z, crash(speed * DIGS_IN)));
                            flyer.velocity = DVec3::ZERO;
                            if let Some(peer) = unit.rider {
                                // They feel what it loses at once, not the sliding after.
                                let sink = report.touchdown_m_s.unwrap_or(0.0);
                                let felt_m_s = sink.hypot(speed * DIGS_IN);
                                thrown.push((peer, index, if ditched { 0.0 } else { felt_m_s }));
                            }
                        }
                    }
                    if unit.rider.is_some() && flyer.velocity.length() > TIP_FROM_M_S {
                        let motion = flyer.position - from;
                        for (part, side) in
                            [(plane_part::LEFT_WING, -1.0), (plane_part::RIGHT_WING, 1.0)]
                        {
                            let is_on = !unit.wear.parts().is_off(part);
                            if is_on && tip_strikes(&around, &plane, flyer, from, side, motion) {
                                unit.wear.torn(part, &gear.parts, &mut off);
                                // It is swung round and held back by that wing.
                                flyer.heading_rad += side * TIP_SWINGS_RAD;
                                flyer.velocity *= 1.0 - TIP_SLOWS;
                                told.push("an aeroplane struck something with a wing".to_owned());
                            }
                        }
                    }
                    let is_left = unit.rider.is_none()
                        && *on_ground
                        && !*floats
                        && flyer.velocity.length() < STANDS_BELOW_M_S;
                    let (dips, leans) = if is_left {
                        stands_on(unit.wear.parts())
                    } else {
                        (0.0, 0.0)
                    };
                    (
                        flyer.position,
                        attitude(
                            &frame,
                            flyer.heading_rad,
                            flyer.pitch_rad + dips,
                            flyer.bank_rad + leans,
                        ),
                    )
                }
                Craft::Helicopter {
                    machine,
                    on_ground,
                    wrecked,
                } => {
                    if unit.rider.is_none()
                        && *on_ground
                        && machine.rotor_share <= 0.0
                        && machine.flyer.velocity == DVec3::ZERO
                    {
                        // It stands where it was left. The roof under it need
                        // not be here to hold it.
                        continue;
                    }
                    let rules = gear.helicopter;
                    let from = DVec3::new(0.0, height, 0.0);
                    machine.flyer.position = from;
                    let under = surface(&around, 0.0, 0.0, height + 2.0);
                    if under.is_none() && *on_ground {
                        continue;
                    }
                    let water = under.and_then(|(_, water)| water);
                    let rest =
                        under.map(|(ground, water)| water.unwrap_or(ground) + rules.gear_height_m);
                    let wind = wind_of(
                        &weather,
                        under.map_or(UNKNOWN_GROUND_WIND_HEIGHT_M, |(ground, water)| {
                            height - water.unwrap_or(ground)
                        }),
                    );
                    let mut controls = match input {
                        // One that has come down with nothing in its tank
                        // stays down.
                        Some(input) if !*wrecked && !(dry && *on_ground) => {
                            helicopter_controls(&input)
                        }
                        // Nobody at the controls: the engine stops.
                        _ => HelicopterControls::default(),
                    };
                    gear.wear_rotors(&mut controls, *on_ground);
                    let was_flying = !*on_ground;
                    let turning = machine.rotor_share > ROTOR_TURNS_SHARE;
                    let report = machine.step(
                        dt,
                        &rules,
                        &controls,
                        &gear
                            .nature
                            .aloft(if *on_ground { DVec3::ZERO } else { wind }, height),
                        rest,
                    );
                    if controls.engine {
                        // Running light it still turns its blades.
                        power_w = (report.power_share.min(1.0) * rules.power_w)
                            .max(rules.profile_power_w);
                    }
                    *on_ground = report.on_ground;
                    let motion = machine.flyer.position - from;
                    let feet = from - DVec3::new(0.0, rules.gear_height_m, 0.0);
                    let speed = machine.flyer.velocity.length();
                    let heading_rad = machine.flyer.heading_rad;
                    let mut broken = None;
                    if let Some(met) = against_walls_but(&around, feet, motion, &light) {
                        let towards = in_own_axes(heading_rad, machine.flyer.velocity);
                        blows.push((towards, crash(speed)));
                        machine.flyer.position = from + met.moved;
                        machine.flyer.velocity =
                            DVec3::new(0.0, machine.flyer.velocity.y.min(0.0), 0.0);
                        if speed > PLANE_BUMP_M_S {
                            broken = Some((format!("hit a wall at {speed:.0} m/s"), speed));
                        }
                    }
                    if turning
                        && !*wrecked
                        && rotor_strikes(&around, &rules, from, heading_rad, motion)
                    {
                        machine.flyer.position = from;
                        machine.flyer.velocity = DVec3::ZERO;
                        unit.wear
                            .torn(helicopter_part::ROTOR, &gear.parts, &mut off);
                        broken = Some((
                            "put its rotor into something".to_owned(),
                            speed.max(ROTOR_STRUCK_M_S),
                        ));
                    }
                    if let Some(sink) = report.touchdown_m_s.filter(|_| !*wrecked) {
                        blows.push(landed(sink, rules.safe_touchdown_m_s));
                    }
                    if report.on_ground && broken.is_none() {
                        let level = around
                            .ground(0.0, 0.0, height + 2.0)
                            .map_or(1.0, |ground| ground.normal.y);
                        if water.is_some() {
                            broken = Some(("came down in the water".to_owned(), 0.0));
                        } else if let Some(sink) = report
                            .touchdown_m_s
                            .filter(|sink| *sink > rules.safe_touchdown_m_s)
                        {
                            broken = Some((format!("came down at {sink:.0} m/s"), sink));
                        } else if was_flying && level < RUNWAY_NORMAL_Y {
                            broken = Some(("tipped over on a slope".to_owned(), speed));
                        }
                    }
                    if let Some((how, felt_m_s)) = broken.filter(|_| !*wrecked) {
                        *wrecked = true;
                        machine.rotor_share = 0.0;
                        machine.flyer.velocity = DVec3::ZERO;
                        told.push(format!("a helicopter {how}"));
                        if let Some(peer) = unit.rider {
                            thrown.push((peer, index, felt_m_s));
                        }
                    }
                    let turns = machine.rotor_share > ROTOR_TURNS_SHARE;
                    if let Some(Appearance::Figure { kind, .. }) =
                        context.world.get_mut::<Appearance>(unit.entity)
                    {
                        let wanted = running(turns);
                        if *kind != wanted {
                            *kind = wanted;
                        }
                    }
                    let flyer = &machine.flyer;
                    (
                        flyer.position,
                        attitude(&frame, flyer.heading_rad, flyer.pitch_rad, flyer.bank_rad),
                    )
                }
                // In the air it goes on as it left the ground.
                Craft::Horse { horse, leap, .. } if leap.is_up() => {
                    let Some((under, _)) = surface(&around, 0.0, 0.0, height + 1.0) else {
                        continue;
                    };
                    let mut motion = heading_vector(horse.heading_rad) * (horse.speed_m_s * dt);
                    let feet = DVec3::new(0.0, height, 0.0);
                    let blocked = around
                        .sweep(feet, motion)
                        .filter(|blocked| blocked.distance_m < motion.length());
                    if let Some(blocked) = blocked {
                        horse.speed_m_s = 0.0;
                        motion =
                            motion.normalize_or(DVec3::ZERO) * (blocked.distance_m - 0.05).max(0.0);
                    }
                    let up_m = height + rose_m;
                    let next = surface(&around, motion.x, motion.z, up_m.max(under) + 0.5)
                        .map_or(under, |(next, _)| next);
                    if up_m <= next {
                        leap.land(&gear.horse);
                    }
                    (
                        DVec3::new(motion.x, up_m.max(next), motion.z),
                        attitude(&frame, horse.heading_rad, 0.0, 0.0),
                    )
                }
                craft @ (Craft::Boat(_)
                | Craft::Dinghy(_)
                | Craft::JetSki(_)
                | Craft::Paddleboard(_)
                | Craft::Kayak(_)
                | Craft::Windsurfer(_)) => {
                    let at = unit.place;
                    let Some(bottom) = self.ground.height_m(at.latitude_rad, at.longitude_rad)
                    else {
                        continue;
                    };
                    // A breaker that comes in lifts it and lets it down.
                    let (surf_east, surf_north) = surf_map.of(at);
                    let (along_m, _) = surf.along_across_m(surf_east, surf_north);
                    let deep_m = self.config.ocean.level_m() - bottom;
                    let half_m = f64::from(thick_m(surf.face_m(deep_m))) * 0.5;
                    let (lifted_m, rises) = surf.lifts(along_m, deep_m, half_m, seconds);
                    let level = lifted_m
                        + around
                            .water_m(0.0, 0.0)
                            .unwrap_or_else(|| self.config.ocean.level_m());
                    let from = DVec3::new(0.0, height, 0.0);
                    let faced_rad = craft.heading_rad();
                    let is_kayak = matches!(craft, Craft::Kayak(_));
                    let mut bow_up_rad = 0.0;
                    let (boat, heel_rad, hull, draught_m) = match craft {
                        Craft::Dinghy(dinghy) => {
                            let rules = &gear.dinghy;
                            let controls = input
                                .as_ref()
                                .map_or(DinghyControls::default(), dinghy_controls);
                            // Nobody holds an empty one against the wind: it
                            // lies to its anchor.
                            let wind = if input.is_some() {
                                wind_of(&weather, rules.mast_m * SAIL_AT_SHARE)
                            } else {
                                DVec3::ZERO
                            };
                            dinghy.hull.position = from;
                            dinghy.step(dt, rules, &controls, wind, level, level - bottom);
                            let hull = Hull {
                                length_m: rules.length_m,
                                width_m: rules.width_m,
                                height_m: rules.height_m,
                            };
                            (&mut dinghy.hull, dinghy.heel_rad, hull, rules.draught_m)
                        }
                        Craft::Windsurfer(surfer) => {
                            let rules = &gear.windsurfer;
                            let controls = input
                                .as_ref()
                                .map_or(DinghyControls::default(), dinghy_controls);
                            // With the sail in the water no wind takes it along.
                            let wind = if input.is_some() {
                                wind_of(&weather, rules.mast_m * SAIL_AT_SHARE)
                            } else {
                                DVec3::ZERO
                            };
                            surfer.board.hull.position = from;
                            // The sail lies on the water until somebody pulls it up.
                            if let Some(Appearance::Figure { kind, .. }) =
                                context.world.get_mut::<Appearance>(unit.entity)
                            {
                                *kind = if input.is_some() {
                                    StandIn::WindBoardSailed
                                } else {
                                    StandIn::WindBoard
                                };
                            }
                            surfer.step(dt, rules, &controls, wind, level, level - bottom);
                            let hull = Hull {
                                length_m: rules.length_m,
                                width_m: rules.width_m,
                                height_m: rules.height_m,
                            };
                            let Dinghy {
                                hull: boat,
                                heel_rad,
                            } = &mut surfer.board;
                            (boat, *heel_rad, hull, rules.draught_m)
                        }
                        Craft::JetSki(ski) => {
                            let rules = &gear.jet_ski;
                            let controls = input
                                .as_ref()
                                .map_or(BoatControls::default(), boat_controls);
                            if !dry {
                                power_w = ski.power_w(&controls, rules);
                            }
                            ski.hull.position = from;
                            ski.step(dt, rules, &controls, level, level - bottom);
                            let hull = Hull {
                                length_m: rules.length_m,
                                width_m: rules.width_m,
                                height_m: rules.height_m,
                            };
                            (&mut ski.hull, ski.lean_rad, hull, rules.draught_m)
                        }
                        Craft::Paddleboard(board) | Craft::Kayak(board) => {
                            let rules = if is_kayak {
                                &gear.kayak.moving()
                            } else {
                                &gear.paddleboard
                            };
                            let controls = input
                                .as_ref()
                                .map_or(BoatControls::default(), boat_controls);
                            board.hull.position = from;
                            board.step(dt, rules, &controls, level, level - bottom);
                            let hull = Hull {
                                length_m: rules.length_m,
                                width_m: rules.width_m,
                                height_m: rules.height_m,
                            };
                            (&mut board.hull, board.tips_rad, hull, rules.draught_m)
                        }
                        Craft::Boat(boat) => {
                            let rules = &gear.boat;
                            let controls = input
                                .as_ref()
                                .map_or(BoatControls::default(), motor_boat_controls);
                            if !dry {
                                power_w = boat.power_w(&controls, rules);
                            }
                            boat.position = from;
                            let was = trim_words(boat.trim);
                            if input.is_none() {
                                // Whoever takes the helm next finds the engine level.
                                boat.trim = 0.0;
                            }
                            boat.step(dt, rules, &controls, level, level - bottom);
                            let words = trim_words(boat.trim);
                            if words != was
                                && let Some(peer) = unit.rider
                            {
                                trimmed.push((peer, words));
                            }
                            bow_up_rad = boat.bow_up_rad();
                            let hull = Hull {
                                length_m: rules.length_m,
                                width_m: rules.width_m,
                                height_m: bumps_up_to_m(&made),
                            };
                            (boat, 0.0, hull, rules.draught_m)
                        }
                        _ => continue,
                    };
                    // An empty one lies to its anchor in a current.
                    if input.is_some() {
                        boat.position += around.current_m_s(0.0, 0.0) * dt;
                    }
                    // The middle of the hull, which sits its draught deep.
                    let raised_m = hull.height_m * 0.5 - draught_m;
                    let middle = DVec3::new(0.0, level + raised_m, 0.0);
                    if hull.cannot_turn(&around, middle, faced_rad, boat.heading_rad) {
                        boat.heading_rad = faced_rad;
                    }
                    let motion = DVec3::new(boat.position.x, 0.0, boat.position.z);
                    if let Some(met) = hull.against_walls(&around, middle, boat.heading_rad, motion)
                    {
                        boat.position.x = met.moved.x;
                        boat.position.z = met.moved.z;
                        let into_m_s = -boat.velocity().dot(met.normal);
                        boat.stop_against(met.normal);
                        if into_m_s > HULL_BUMP_M_S {
                            blows.push((
                                in_own_axes(boat.heading_rad, -met.normal),
                                crash(into_m_s),
                            ));
                            told.push(format!("a boat ran into something at {into_m_s:.0} m/s"));
                            if let Some(peer) = unit.rider {
                                thrown.push((peer, usize::MAX, into_m_s));
                            }
                        }
                    }
                    // The hull lies on the water, which is steeper than a
                    // hull that spans several metres of it.
                    let (east, north) = crate::sea::sea_map(at);
                    let (east, north) = self.config.ocean.slope_over(
                        east,
                        north,
                        seconds,
                        self.config.ocean.level_m() - bottom,
                    );
                    let (toward_east, toward_north) = surf.toward();
                    let (east, north) = (east + toward_east * rises, north + toward_north * rises);
                    let (sin, cos) = boat.heading_rad.sin_cos();
                    let pitch = (HULL_FOLLOWS * (east * sin + north * cos)).atan();
                    let bank = -(HULL_FOLLOWS * (east * cos - north * sin)).atan();
                    let pitch = pitch + bow_up_rad;
                    (
                        boat.position,
                        attitude(&frame, boat.heading_rad, pitch, bank + heel_rad),
                    )
                }
                Craft::Sub(sub) => {
                    sub.position = DVec3::new(0.0, height, 0.0);
                    let at = unit.place;
                    let Some(bottom) = self.ground.height_m(at.latitude_rad, at.longitude_rad)
                    else {
                        continue;
                    };
                    let level = self.config.ocean.level_m();
                    let controls = input.as_ref().map_or(SubControls::default(), sub_controls);
                    // The floor ahead, so it does not nose into a slope.
                    let ahead = heading_vector(sub.heading_rad) * (gear.sub.length_m * 0.5);
                    let nose = place_of(&frame, DVec3::new(ahead.x, 0.0, ahead.z));
                    let floor = self
                        .ground
                        .height_m(nose.latitude_rad, nose.longitude_rad)
                        .map_or(bottom, |ahead| ahead.max(bottom));
                    let (was_down, was_up) = (sub.on_bottom, sub.surfaced);
                    let faced_rad = sub.heading_rad;
                    sub.step(dt, &gear.sub, &controls, level, floor);
                    let hull = Hull {
                        length_m: gear.sub.length_m,
                        width_m: gear.sub.width_m,
                        height_m: gear.sub.height_m,
                    };
                    let middle = DVec3::new(0.0, sub.position.y, 0.0);
                    if hull.cannot_turn(&around, middle, faced_rad, sub.heading_rad) {
                        sub.heading_rad = faced_rad;
                    }
                    let motion = DVec3::new(sub.position.x, 0.0, sub.position.z);
                    if let Some(met) = hull.against_walls(&around, middle, sub.heading_rad, motion)
                    {
                        sub.position.x = met.moved.x;
                        sub.position.z = met.moved.z;
                        sub.stop_against(met.normal);
                    }
                    if sub.on_bottom && !was_down && !sub.surfaced {
                        told.push(format!(
                            "the submersible settled on the sea floor, {:.0} m down",
                            sub.depth_m(level)
                        ));
                    } else if sub.surfaced && !was_up {
                        told.push("the submersible came up to the surface".to_owned());
                    }
                    (sub.position, attitude(&frame, sub.heading_rad, 0.0, 0.0))
                }
                Craft::Bike(bike)
                | Craft::DirtBike { bike, .. }
                | Craft::Cycle(bike)
                | Craft::DockCycle(bike)
                | Craft::Scooter(bike)
                | Craft::Skateboard(bike)
                | Craft::Skates(bike)
                | Craft::Horse { horse: bike, .. } => {
                    let moving = match wheels {
                        // A horse goes by its own rules, below.
                        Wheels::Motorcycle | Wheels::Floats | Wheels::Hooves => gear.bike,
                        Wheels::DirtBike => gear.dirt_bike.moving(),
                        Wheels::Scooter => gear.scooter.moving(bike.speed_m_s),
                        Wheels::Skateboard => gear.skateboard.moving(bike.speed_m_s),
                        Wheels::Skates => gear.skates.moving(bike.speed_m_s),
                        Wheels::Bicycle => {
                            // Sprinting on the pedals costs what it costs on
                            // foot.
                            let hard =
                                input.is_some_and(|input| input.sprint && input.forward > 0.0);
                            let made = unit
                                .rider
                                .and_then(|peer| self.players.get_mut(&peer))
                                .is_some_and(|player| {
                                    player.character.exert(dt, hard, &self.character_rules)
                                });
                            gear.bicycle.moving(made)
                        }
                    };
                    let Some((here, _)) = surface(&around, 0.0, 0.0, height + 1.0) else {
                        continue;
                    };
                    let ahead = heading_vector(bike.heading_rad);
                    let slope = surface(&around, ahead.x, ahead.z, height + 1.5)
                        .map_or(0.0, |(next, _)| next - here);
                    let is_horse = wheels == Wheels::Hooves;
                    let controls = input.as_ref().map_or(
                        BikeControls {
                            brake: 1.0,
                            ..BikeControls::default()
                        },
                        if is_horse { reins } else { bike_controls },
                    );
                    let moving = moving.over(footing);
                    let is_up = flown.is_some_and(|flight| flight.is_up);
                    if matches!(wheels, Wheels::Motorcycle | Wheels::DirtBike) {
                        power_w = bike.power_w(&controls, &moving);
                    }
                    let (east, south) = if is_up {
                        // Nothing pushes, holds or turns it there.
                        let went = bike.velocity() * dt;
                        (went.x, went.z)
                    } else if is_horse {
                        let pace = input.as_ref().map_or(Pace::Walk, pace_of);
                        gear.horse
                            .step(bike, dt, &controls, pace, slope, &gear.nature)
                    } else {
                        bike.step(dt, &moving, &controls, slope, &gear.nature)
                    };
                    let mass_kg = if is_horse {
                        gear.horse.mass_kg
                    } else {
                        moving.mass_kg
                    };
                    let mut motion = DVec3::new(east, 0.0, south);
                    let up_m = if is_up { height.max(here) } else { here };
                    let feet = DVec3::new(0.0, up_m, 0.0);
                    let blocked = around
                        .sweep(feet, motion)
                        .filter(|blocked| blocked.distance_m < motion.length());
                    // A loose thing much lighter than the bike is shoved
                    // on ahead and the bike rides on, a little slower.
                    let loose = blocked.and_then(|blocked| {
                        let (solid, body) = around.sweep_body(feet, motion)?;
                        let prop = self.props.iter().find(|prop| prop.body == body)?;
                        (solid.distance_m <= blocked.distance_m
                            && f64::from(prop.mass_kg) <= mass_kg * SHOVED_MASS_SHARE)
                            .then_some((solid.distance_m, body, f64::from(prop.mass_kg)))
                    });
                    if let Some((distance_m, body, shoved_kg)) = loose {
                        let along = motion.normalize_or(DVec3::ZERO);
                        let sent_m_s = (bike.speed_m_s * SHOVE_AHEAD_SHARE).max(SHOVE_LEAST_M_S);
                        shoved.push((
                            body,
                            frame.direction_to_world(along) * (sent_m_s * shoved_kg),
                        ));
                        bike.speed_m_s *= mass_kg / (mass_kg + shoved_kg);
                        motion = along * (distance_m - 0.05).max(0.0);
                    } else if let Some(blocked) = blocked {
                        // Into a wall: the bike stops and the rider feels it. A horse
                        // stops of itself.
                        let hit = bike.speed_m_s;
                        blows.push((-Vec3::Z, crash(hit)));
                        bike.speed_m_s = 0.0;
                        motion =
                            motion.normalize_or(DVec3::ZERO) * (blocked.distance_m - 0.05).max(0.0);
                        if let Some(peer) = unit.rider.filter(|_| hit > 4.0 && !is_horse) {
                            thrown.push((peer, usize::MAX, hit));
                        }
                    }
                    let (next, water) =
                        surface(&around, motion.x, motion.z, up_m + 1.5).unwrap_or((here, None));
                    let mut y = if motion == DVec3::ZERO { here } else { next };
                    let mut nose_rad = 0.0;
                    if let Some(flight) = &mut flown {
                        // It went on from where it was as the ground went down under it.
                        let gravity_m_s2 = gear.nature.gravity_m_s2;
                        let (at_m, met_m_s) = flight.step(dt, height, y, gravity_m_s2);
                        flight.tilt(dt, slope, bike.speed_m_s);
                        (y, nose_rad) = (at_m, flight.nose_rad);
                        let lands_at_m_s = gear.dirt_bike.lands_at_m_s;
                        if let Some(met_m_s) = met_m_s.filter(|met| *met > lands_at_m_s) {
                            blows.push((-Vec3::Y, crash(met_m_s)));
                            told.push(format!("a dirt bike came down at {met_m_s:.0} m/s"));
                            bike.speed_m_s = bike.speed_m_s.min(DISMOUNT_SPEED_M_S * 0.5);
                            if let Some(peer) = unit.rider {
                                thrown.push((peer, index, met_m_s));
                            }
                        }
                    }
                    let wades_m = if is_horse {
                        gear.horse.wades_m
                    } else {
                        BIKE_WADE_M
                    };
                    if water.is_some_and(|level| level - next > wades_m && y < level) {
                        // Too deep to ride: it stops where it was.
                        bike.speed_m_s = 0.0;
                        motion = DVec3::ZERO;
                        y = here;
                        // A horse goes no further in, and keeps its rider.
                        if let Some(peer) = unit.rider.filter(|_| !is_horse) {
                            thrown.push((peer, index, 0.0));
                        }
                    }
                    (
                        DVec3::new(motion.x, y, motion.z),
                        attitude(&frame, bike.heading_rad, nose_rad, bike.lean_rad),
                    )
                }
            };
            if let (Craft::DirtBike { flight, .. }, Some(flown)) = (&mut unit.craft, flown) {
                *flight = flown;
            }
            for (towards, share) in blows {
                unit.wear.crashed(towards, share, &gear.parts, &mut off);
            }
            if let Some(fixings) = &mut unit.wear.fixings {
                off.extend(fixings.dragged(went.length() * dt, &gear.parts));
            }
            show_parts(context.world, unit.entity, unit.wear.parts());
            if !off.is_empty() {
                shed.push(Shed {
                    entity: unit.entity,
                    parts: off,
                    velocity: frame.direction_to_world(went).as_vec3(),
                });
            }
            unit.place = place_of(&frame, position);
            if unit.rider.is_some() {
                unit.burn(power_w, dt, &self.garage.fuel);
            }
            if let Some(transform) = context.world.get_mut::<Transform>(unit.entity) {
                transform.translation = unit.place.to_ecef();
                transform.rotation = rotation;
                decks.extend(unit.solid.map(|solid| (solid, *transform)));
            }
        }
        for (solid, transform) in decks {
            let _ = context.ports.physics.set_body_transform(solid, transform);
        }
        self.solidify_crafts(context);
        self.throw_parts(shed, context);

        for (peer, words) in trimmed {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((words.to_owned(), seconds + TRIM_TOLD_S));
            }
        }
        for line in told {
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }

        if !shoved.is_empty() {
            self.craft_watch.shoved += shoved.len() as u32;
            for (body, push) in shoved {
                let _ = context.ports.physics.apply_impulse(body, push.as_vec3());
            }
        }
        context.world.insert_resource(self.craft_watch);

        // Riders hurt in a crash, and riders tipped out.
        for (peer, index, speed) in thrown {
            if let Some(player) = self.players.get_mut(&peer) {
                let excess = speed - self.character_rules.safe_landing_speed_m_s;
                if excess > 0.0 {
                    player.character.health = (player.character.health
                        - excess * self.character_rules.fall_damage_per_m_s)
                        .max(0.0);
                }
            }
            // Who has nothing left falls off what they ride.
            let off = self
                .players
                .get(&peer)
                .filter(|player| !player.character.is_alive())
                .and_then(|player| player.riding);
            if let Some(index) = off.or(Some(index).filter(|index| *index != usize::MAX)) {
                // Out of a ditched aeroplane or a drowned motorcycle,
                // whatever speed it had is gone.
                self.leave_craft(peer, index);
            }
        }
    }

    /// Makes aircraft solid while they stand empty, and no longer once somebody is in one.
    fn solidify_crafts(&mut self, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        for unit in &mut self.crafts {
            let wants = is_solid(&unit.craft, unit.rider.is_some());
            match unit.solid {
                Some(solid) if !wants => {
                    let _ = physics.remove_body(solid);
                    unit.solid = None;
                }
                None if wants => {
                    if let Some(at) = context.world.get::<Transform>(unit.entity) {
                        unit.solid = craft_body(physics, &unit.craft, *at, &self.gear);
                    }
                }
                _ => {}
            }
        }
    }

    /// Moves the players who are in the air or in one of these vehicles,
    /// and shows them to the clients.
    pub(super) fn step_special(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let gear = self.gear;
        let wing = gear.wingsuit.wing();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let input = inputs.of(peer).copied().unwrap_or_default();
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let before = player.place;

            // In a vehicle the player simply goes where it goes.
            if let Some(unit) = player.riding.and_then(|index| self.crafts.get(index)) {
                let velocity = unit.craft.velocity();
                player.place = unit.place;
                player.world_known = true;
                player.climb_m_s = velocity.y as f32;
                player.speed_m_s = velocity.x.hypot(velocity.z) as f32;
                let floor = self
                    .ground
                    .height_m(player.place.latitude_rad, player.place.longitude_rad)
                    .unwrap_or(player.place.height_m)
                    .max(self.config.ocean.level_m());
                let drop = unit.craft.stands_m(&gear);
                player.above_m = (player.place.height_m - drop - floor).max(0.0) as f32;
                if matches!(unit.craft, Craft::Sub(_)) {
                    // Under the surface it is a depth: below nothing.
                    player.above_m =
                        (player.place.height_m - self.config.ocean.level_m()).min(0.0) as f32;
                }
                let moved_m = before.to_ecef().distance(player.place.to_ecef());
                player.did(&Observation {
                    dt_seconds: dt,
                    activity: Activity::Driving,
                    moved_m: if moved_m < 100.0 { moved_m } else { 0.0 },
                    speed_m_s: f64::from(player.speed_m_s),
                    sprinting: false,
                    jumped: false,
                    looked_rad: f64::from(input.looked_rad),
                    latitude_deg: player.place.latitude_rad.to_degrees(),
                    longitude_deg: player.place.longitude_rad.to_degrees(),
                    script_done: player.script_done,
                });
                continue;
            }

            let Some(mut air) = player.air.take() else {
                continue;
            };
            let wind = wind_of(&player.weather, f64::from(player.above_m));
            let frame = frame_under(player.place);
            let around = Around {
                frame,
                ground: &self.ground,
                physics: &*context.ports.physics,
                ocean: &self.config.ocean,
                inflow: &self.surges.inflow,
                seconds,
                ignore: player.body,
                rules: &self.character_rules,
                people: &[],
                ladders: &[],
                stems: &[],
                escalators: (&[], 0.0),
                carried_m_s: DVec3::ZERO,
                traffic: &[],
                others: &[],
            };
            let here = DVec3::new(0.0, player.place.height_m, 0.0);
            let aloft = gear.nature.aloft(wind, here.y);
            let heading = f64::from(input.heading_rad);
            let up_down = f64::from(u8::from(input.jump)) - f64::from(u8::from(input.crouch));
            // Where the feet end up, and how the figure is turned.
            let (position, figure, turned) = match &mut air {
                Air::Freefall(fall) => {
                    fall.position = here;
                    fall.step(dt, &gear.freefall, &freefall_controls(&input), &aloft);
                    let pitch = freefall_pitch_rad(&input);
                    (fall.position, StandIn::Flier, (heading, pitch, 0.0))
                }
                Air::Wingsuit(suit) => {
                    suit.position = here;
                    suit.step(dt, &wing, &wingsuit_controls(&input), &aloft, None);
                    (
                        suit.position,
                        StandIn::Wingsuit,
                        (suit.heading_rad, suit.pitch_rad, suit.bank_rad),
                    )
                }
                Air::Parachute(canopy) => {
                    canopy.position = here;
                    canopy.step(dt, &gear.canopy, &canopy_controls(&input), &aloft);
                    (
                        canopy.position,
                        StandIn::Parachutist,
                        (canopy.heading_rad, 0.0, 0.0),
                    )
                }
                Air::Jetpack(pack) => {
                    pack.position = here;
                    pack.step(dt, &gear.jetpack, &jetpack_controls(&input), &aloft);
                    (pack.position, StandIn::Jetpacker, (heading, 0.0, 0.0))
                }
                Air::Swinging {
                    anchor,
                    length_m,
                    velocity,
                } => {
                    let mut rope = Rope {
                        anchor: frame.to_local(*anchor),
                        length_m: *length_m,
                    };
                    let mut hand = here + DVec3::new(0.0, GRIP_HEIGHT_M, 0.0);
                    rope.swing(dt, &mut hand, velocity, up_down, &gear.grapple);
                    *length_m = rope.length_m;
                    let facing = heading_of(*velocity).unwrap_or(heading);
                    (
                        hand - DVec3::new(0.0, GRIP_HEIGHT_M, 0.0),
                        StandIn::Person,
                        (facing, 0.0, 0.0),
                    )
                }
            };

            // Has it met a wall? Whoever hits one hard is hurt by it and
            // falls from there.
            let mut position = position;
            let mut struck_m_s = 0.0;
            if let Some(met) = against_walls(&around, here, position - here) {
                position = here + met.moved;
                struck_m_s = air.stop_against(met.normal);
            }
            // Someone reeling themselves in meets the wall feet first.
            let braced_m_s = match air {
                Air::Swinging { .. } => gear.grapple.reel_speed_m_s * BRACED_TIMES,
                _ => 0.0,
            };
            let hard_m_s = struck_m_s - braced_m_s.max(self.character_rules.safe_landing_speed_m_s);
            if hard_m_s > 0.0 {
                player.character.health = (player.character.health
                    - hard_m_s * self.character_rules.wall_damage_per_m_s)
                    .max(0.0);
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a player in the air hit a wall at {struck_m_s:.0} m/s"),
                );
            }

            // Has it met the ground or the water?
            let mut velocity = air.velocity();
            let met = surface(&around, position.x, position.z, position.y + 2.0);
            let (floor, water) = met.unwrap_or((f64::MIN, None));
            let top = water.unwrap_or(floor);
            let mut landed = met.is_some() && position.y <= top;
            if let Air::Jetpack(pack) = &mut air {
                if landed && water.is_none() {
                    // Standing on its jets: it does not land until shut off.
                    position.y = floor;
                    stand_on_jets(pack, dt);
                    landed = false;
                }
                if !pack.has_fuel() {
                    // Out of fuel: a fall from here.
                    velocity = pack.velocity;
                    air = Air::Freefall(Freefall::new(position, velocity));
                    if position.y - top < FREEFALL_FROM_M {
                        landed = true;
                    }
                }
            }

            player.place = place_of(&frame, position);
            player.climb_m_s = velocity.y as f32;
            player.speed_m_s = velocity.x.hypot(velocity.z) as f32;
            player.above_m = if met.is_some() {
                (position.y - top).max(0.0) as f32
            } else {
                0.0
            };
            player.character.facing_rad = turned.0;

            if landed {
                // Back to the character, which lands or goes into the
                // water by its own rules. A body that arrives fast and
                // flat is hurt by its whole speed, not only the fall.
                let fast = matches!(air, Air::Freefall(_) | Air::Wingsuit(_));
                if fast && position.y - top < 1.0 {
                    let share = if water.is_some() {
                        WATER_IMPACT_SHARE
                    } else {
                        1.0
                    };
                    let excess =
                        velocity.length() * share - self.character_rules.safe_landing_speed_m_s;
                    if excess > 0.0 {
                        player.character.health = (player.character.health
                            - excess * self.character_rules.fall_damage_per_m_s)
                            .max(0.0);
                    }
                    velocity = DVec3::new(0.0, -1.0, 0.0);
                }
                player.place.height_m = position.y.max(floor);
                player.character.velocity = velocity;
                player.character.mode = Mode::Falling;
                player.air = None;
            } else if hard_m_s > 0.0 {
                player.character.velocity = velocity;
                player.character.mode = Mode::Falling;
                player.air = None;
            } else {
                player.air = Some(air);
            }

            if let Some(body) = player.body.take() {
                let _ = context.ports.physics.remove_body(body);
            }
            let look = Appearance::Figure {
                kind: figure,
                size: match figure {
                    StandIn::Flier | StandIn::Wingsuit => Vec3::new(
                        if figure == StandIn::Wingsuit {
                            1.9
                        } else {
                            1.5
                        },
                        0.3,
                        self.character_rules.height_m as f32,
                    ),
                    _ => Vec3::new(
                        (self.character_rules.radius_m * 1.7) as f32,
                        self.character_rules.height_m as f32,
                        (self.character_rules.radius_m * 0.9) as f32,
                    ),
                },
                color: super::PERSON_COLOR,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            };
            let at = LocalFrame::at(player.place);
            if let Some(held) = context.world.get_mut::<Transform>(player.entity) {
                *held = Transform::from_translation(at.origin)
                    .with_rotation(attitude(&at, turned.0, turned.1, turned.2));
            }
            if let Some(appearance) = context.world.get_mut::<Appearance>(player.entity)
                && *appearance != look
            {
                *appearance = look;
            }
            let moved_m = before.to_ecef().distance(player.place.to_ecef());
            player.did(&Observation {
                dt_seconds: dt,
                activity: Activity::Airborne,
                moved_m: if moved_m < 100.0 { moved_m } else { 0.0 },
                speed_m_s: f64::from(player.speed_m_s),
                sprinting: false,
                jumped: false,
                looked_rad: f64::from(input.looked_rad),
                latitude_deg: player.place.latitude_rad.to_degrees(),
                longitude_deg: player.place.longitude_rad.to_degrees(),
                script_done: player.script_done,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wingsuit_opens_the_way_its_wearer_faces_whatever_the_wind() {
        let (west_wind, south) = (DVec3::new(6.0, 0.0, 0.0), std::f64::consts::PI);
        let falling = DVec3::new(6.0, -50.0, 0.0);
        let suit = suit_up(DVec3::ZERO, falling, west_wind, south);
        assert_eq!(suit.heading_rad, south);
        // Just out of an aeroplane that flew east.
        let thrown = DVec3::new(36.0, -5.0, 0.0);
        let suit = suit_up(DVec3::ZERO, thrown, west_wind, south);
        assert!((suit.heading_rad - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    }
}
