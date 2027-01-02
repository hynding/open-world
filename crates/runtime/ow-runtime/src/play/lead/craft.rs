//! Showing the pilot of anything but a car their own steering before the
//! server has answered: aeroplanes, boats, motorcycles, bicycles, the
//! submersible, and a body in the air under a wing, a canopy or a jet, or
//! on a grappling line.
//!
//! The server moves each of these by arithmetic of its own that needs no
//! physics adapter, so the client can do the same sum. It keeps a shadow
//! craft. Each time the server is heard, the shadow is put where the
//! server's craft was after the newest controls it had acted on, its
//! speed is put right, and the controls the server has not answered are
//! acted on again.

use crate::play::server::craft::{GRIP_HEIGHT_M, GearRules, attitude, frame_under};
use crate::play::server::weather::{whirl_of, wind_of};
use ow_character::Rope;
use ow_flight::{
    Canopy, CanopyControls, FlightControls, Flyer, Freefall, FreefallControls, Helicopter,
    HelicopterControls, HelicopterMake, Jetpack, JetpackControls, PlaneMake, Rigging, SteadyRules,
    heading_of,
};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Quat, Vec3};
use ow_rules::{RuleError, RuleSet};
use ow_session::{PlayerActivity, PlayerInput, PlayerStatus};
use ow_vehicles::{
    Bike, BikeControls, BikeRules, Boat, BoatControls, Build, Dinghy, DinghyControls, Footing,
    GroundRules, JetSki, Pace, Paddleboard, Parts, Sub, SubControls, Weight, Windsurfer,
};
use std::collections::VecDeque;

/// How far a key pulls or pushes the stick, as a share of its travel. Less
/// than all of it, so a held key does not stall the wing.
const KEY_PITCH: f64 = 0.6;
/// How fast a held key opens or closes the throttle, per second.
pub(crate) const THROTTLE_PER_S: f64 = 0.6;
/// The share of its speed a jetpack loses to its pilot's feet on the
/// ground, per second.
const FEET_DRAG_PER_S: f64 = 6.0;
/// The longest run of unanswered controls that is led with, in seconds.
const LEAD_KEPT_S: f64 = 1.0;
/// The share of the difference in speed between the server's craft and the
/// shadow that is put right each time the server is heard.
const PUT_RIGHT: f64 = 0.5;
/// A difference in speed past which it is put right at once, in metres per
/// second: the craft has hit something.
const STRUCK_M_S: f64 = 6.0;
/// How quickly a correction is worked off, per second.
const SETTLE_PER_S: f64 = 6.0;
/// A correction past which the craft is drawn where it should be at once,
/// in metres.
const SNAP_M: f64 = 20.0;
/// Floats less than this over the level of the sea are in it, in metres.
const IN_WATER_M: f64 = 0.8;
/// An aeroplane whose wheels are less than this above the ground is on it,
/// in metres.
const WHEELS_DOWN_M: f64 = 0.02;
/// The depth of water a boat is taken to be in, in metres. The server says
/// when it runs aground by stopping it.
const DEEP_M: f64 = 100.0;
/// How far a motorcycle must have gone between two hearings for the slope
/// under it to be told from them, in metres.
const SLOPE_TOLD_M: f64 = 0.1;
/// The steepest slope believed, in metres up for each metre along.
const SLOPE_MOST: f64 = 0.5;

/// How hard a boat with an empty tank is paddled, as a share of its engine's
/// thrust.
pub(crate) const PADDLED_SHARE: f32 = 0.03;

fn key(pressed: bool) -> f64 {
    f64::from(u8::from(pressed))
}

/// What a pilot's keys ask of an aeroplane. Moves the throttle, 0 to 1,
/// as far as they move it in `dt` seconds.
pub(crate) fn plane_controls(
    input: &PlayerInput,
    steady: &SteadyRules,
    throttle: &mut f64,
    dt: f64,
) -> FlightControls {
    *throttle = (*throttle + f64::from(input.forward) * THROTTLE_PER_S * dt).clamp(0.0, 1.0);
    FlightControls {
        throttle: *throttle,
        brake: key(input.forward < 0.0 && *throttle <= 0.0),
        pitch: KEY_PITCH * (key(input.jump) - key(input.crouch)),
        roll: f64::from(input.right),
        steady: (steady.allowed > 0.0 && !input.flies_by_hand).then_some(*steady),
    }
}

/// What a sailor's keys ask of a dinghy: W hauls the sail in so that it draws
/// and A and D steer. Let go, the sail flies loose.
pub(crate) fn dinghy_controls(input: &PlayerInput) -> DinghyControls {
    DinghyControls {
        sheet: f64::from(input.forward).max(0.0),
        helm: f64::from(input.right),
    }
}

/// What a pilot's keys ask of a helicopter: W and S lean it, A and D turn
/// it, and Space and C work the collective.
pub(crate) fn helicopter_controls(input: &PlayerInput) -> HelicopterControls {
    HelicopterControls {
        forward: f64::from(input.forward),
        turn: f64::from(input.right),
        climb: key(input.jump) - key(input.crouch),
        engine: true,
    }
}

/// What a flier's keys ask of a wingsuit.
pub(crate) fn wingsuit_controls(input: &PlayerInput) -> FlightControls {
    FlightControls {
        // Forward dives for speed, back flares.
        pitch: -f64::from(input.forward),
        roll: f64::from(input.right),
        throttle: 0.0,
        brake: 0.0,
        steady: None,
    }
}

/// What a jumper's keys ask of an open canopy.
pub(crate) fn canopy_controls(input: &PlayerInput) -> CanopyControls {
    CanopyControls {
        steer: f64::from(input.right),
        brake: key(input.jump || input.forward < 0.0),
    }
}

/// What a faller's keys ask of their fall.
pub(crate) fn freefall_controls(input: &PlayerInput) -> FreefallControls {
    FreefallControls {
        forward: f64::from(input.forward),
        right: f64::from(input.right),
        heading_rad: f64::from(input.heading_rad),
        dive: input.crouch,
    }
}

/// How far a falling body is pitched, in radians.
pub(crate) fn freefall_pitch_rad(input: &PlayerInput) -> f64 {
    if input.crouch { -1.1 } else { 0.0 }
}

/// What a pilot's keys ask of a jetpack.
pub(crate) fn jetpack_controls(input: &PlayerInput) -> JetpackControls {
    JetpackControls {
        forward: f64::from(input.forward),
        right: f64::from(input.right),
        heading_rad: f64::from(input.heading_rad),
        climb: key(input.jump) - key(input.crouch),
    }
}

/// Slows a jetpack that has come down onto the ground, `dt` seconds of it:
/// it goes no lower and its pilot's feet drag.
pub(crate) fn stand_on_jets(pack: &mut Jetpack, dt: f64) {
    let left = (1.0 - FEET_DRAG_PER_S * dt).max(0.0);
    pack.velocity.y = pack.velocity.y.max(0.0);
    pack.velocity.x *= left;
    pack.velocity.z *= left;
}

/// What a helmsman's keys ask of a boat.
pub(crate) fn boat_controls(input: &PlayerInput) -> BoatControls {
    BoatControls {
        throttle: f64::from(input.forward),
        helm: f64::from(input.right),
        trim: 0.0,
    }
}

/// What the keys of someone at the helm of a motor boat ask of it, whose engine tilts.
pub(crate) fn motor_boat_controls(input: &PlayerInput) -> BoatControls {
    BoatControls {
        trim: key(input.jump) - key(input.crouch),
        ..boat_controls(input)
    }
}

/// What is left of the keys of someone doing `activity` once the tank is
/// empty: a motorcycle only rolls and brakes, a boat or a jet ski is paddled, an aeroplane
/// glides, and a helicopter comes down on what is left in its pipes.
pub(crate) fn run_dry(input: &PlayerInput, activity: PlayerActivity) -> PlayerInput {
    let mut left = *input;
    match activity {
        PlayerActivity::Boating | PlayerActivity::JetSkiing => left.forward *= PADDLED_SHARE,
        PlayerActivity::Helicopter => (left.jump, left.crouch) = (false, true),
        _ => left.forward = left.forward.min(0.0),
    }
    left
}

/// What goes on two wheels, or an aeroplane on floats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wheels {
    Motorcycle,
    /// A dirt bike, which leaves the ground over a hump.
    DirtBike,
    Bicycle,
    Scooter,
    Skateboard,
    /// A roller skate on each foot.
    Skates,
    /// Four hooves.
    Hooves,
    Floats,
    /// The wheels of a jet, which fold.
    Folding,
    /// The wheels of a heavy helicopter.
    Heavy,
}

impl Wheels {
    /// Which aeroplane stands on them.
    fn of_plane(self) -> PlaneMake {
        match self {
            Self::Floats => PlaneMake::Seaplane,
            Self::Folding => PlaneMake::Jet,
            _ => PlaneMake::Light,
        }
    }

    /// Which helicopter stands on them, or on skids.
    fn of_helicopter(self) -> HelicopterMake {
        if self == Self::Heavy {
            HelicopterMake::Heavy
        } else {
            HelicopterMake::Light
        }
    }
}

/// What a pilot's keys ask of a submersible.
pub(crate) fn sub_controls(input: &PlayerInput) -> SubControls {
    SubControls {
        throttle: f64::from(input.forward),
        helm: f64::from(input.right),
        dive: key(input.crouch) - key(input.jump),
    }
}

/// How a rider's keys ask a horse to go: at a trot, at a gallop with the key for
/// sprinting, and at a walk with the key for crouching.
pub(crate) fn pace_of(input: &PlayerInput) -> Pace {
    if input.forward <= 0.0 || input.crouch {
        Pace::Walk
    } else if input.sprint {
        Pace::Gallop
    } else {
        Pace::Trot
    }
}

/// What a rider's keys ask of a motorcycle or a bicycle.
pub(crate) fn bike_controls(input: &PlayerInput) -> BikeControls {
    BikeControls {
        throttle: f64::from(input.forward.max(0.0)),
        brake: f64::from((-input.forward).max(0.0)).max(key(input.jump)),
        steer: f64::from(input.right),
        back: f64::from((-input.forward).max(0.0)),
    }
}

/// Whether something on wheels leaves the ground over a hump and goes on one wheel.
pub(crate) fn flies(wheels: Wheels) -> bool {
    matches!(
        wheels,
        Wheels::Motorcycle | Wheels::DirtBike | Wheels::Bicycle
    )
}

/// What a rider does with their weight: the key for crouching puts it back, the one for
/// sprinting forward.
pub(crate) fn weight_of(input: &PlayerInput) -> Weight {
    let controls = bike_controls(input);
    Weight {
        back: key(input.crouch) - key(input.sprint),
        throttle: controls.throttle,
        brake: controls.brake,
    }
}

/// What a rider's keys ask of a horse: as of a motorcycle, but that the key for jumping
/// has it jump instead of holding it back.
pub(crate) fn reins(input: &PlayerInput) -> BikeControls {
    BikeControls {
        brake: f64::from((-input.forward).max(0.0)),
        ..bike_controls(input)
    }
}

/// A shadow of what the server moves.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shadow {
    Plane {
        flyer: Flyer,
        make: PlaneMake,
        rigging: Rigging,
        throttle: f64,
    },
    Helicopter(Helicopter, HelicopterMake),
    Wingsuit(Flyer),
    Canopy(Canopy),
    Freefall {
        fall: Freefall,
        turned: (f64, f64),
    },
    Jetpack {
        pack: Jetpack,
        heading_rad: f64,
    },
    /// A boat, and how the waves hold it: pitch and bank, in radians.
    Boat(Boat, f64, f64),
    /// A dinghy, and how the waves and the wind hold it, as for a boat.
    Dinghy(Dinghy, f64, f64),
    /// A jet ski, and how the waves and its rider hold it, as for a boat.
    JetSki(JetSki, f64, f64),
    /// A paddleboard, and how the waves and its rider hold it, as for a boat.
    Paddleboard(Paddleboard, f64, f64),
    /// The same for a kayak.
    Kayak(Paddleboard, f64, f64),
    /// A windsurfing board, and how the waves and the wind hold it, as for a boat.
    Windsurfer(Windsurfer, f64, f64),
    Sub(Sub),
    /// Something on two wheels, which has no place of its own.
    Bike {
        bike: Bike,
        position: DVec3,
        wheels: Wheels,
    },
    /// Someone hanging on a line, by their feet.
    Swinging {
        rope: Rope,
        position: DVec3,
        velocity: DVec3,
        heading_rad: f64,
    },
}

/// The line the server says a player at `position` in a local frame hangs
/// on.
fn rope_of(status: &PlayerStatus, frame: &LocalFrame, position: DVec3) -> Option<Rope> {
    let line = status.line?;
    Some(Rope {
        anchor: position + frame.direction_to_local(line.to_hook_m.as_dvec3()),
        length_m: f64::from(line.length_m),
    })
}

/// How something is turned: heading, pitch and bank, in radians.
type Turned = (f64, f64, f64);

/// What is around the craft, as far as the server's words tell it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Surroundings {
    /// The air's velocity, in metres per second.
    wind: DVec3,
    /// The part of it that whirls round a waterspout, in metres per second.
    whirl: DVec3,
    /// The height an aeroplane's balance point is at with its wheels on
    /// the ground, in metres, when they are.
    rest_m: Option<f64>,
    /// The height of the water, in metres.
    sea_m: f64,
    /// How the ground rises for each metre ahead.
    slope: f64,
    /// The height of the ground or water under someone in the air, in
    /// metres.
    floor_m: f64,
    /// What the ground does for tyres.
    footing: Footing,
}

/// A dirt bike farther than this over the ground is in the air, in metres.
const LEAPS_FROM_M: f32 = 0.12;

/// The unit vector along a heading, in a local frame.
fn ahead(heading_rad: f64) -> DVec3 {
    let (sin, cos) = heading_rad.sin_cos();
    DVec3::new(sin, 0.0, -cos)
}

/// How something heading as given moves by the server's word, in metres per
/// second.
fn moving(status: &PlayerStatus, heading_rad: f64) -> DVec3 {
    ahead(heading_rad) * f64::from(status.speed_m_s)
        + DVec3::new(0.0, f64::from(status.climb_m_s), 0.0)
}

/// How the server says the aeroplane that a player flies is rigged.
fn rigging_of(status: &PlayerStatus) -> Rigging {
    status
        .rigging
        .map_or_else(Rigging::default, |told| Rigging {
            flaps: told.flaps,
            wheels: told.wheels,
            flaps_out: told.flaps_out.into(),
            wheels_out: told.wheels_out.into(),
            runs: told.runs.into(),
        })
}

impl Shadow {
    /// The shadow of what someone doing `activity` moves in, where and as
    /// the server has it. `None` for what is not led.
    fn new(
        status: &PlayerStatus,
        wheels: Wheels,
        position: DVec3,
        turned: Turned,
        frame: &LocalFrame,
        rules: &GearRules,
    ) -> Option<Self> {
        let (heading_rad, pitch_rad, bank_rad) = turned;
        let speed_m_s = f64::from(status.speed_m_s);
        let velocity = moving(status, heading_rad);
        let flyer = Flyer {
            position,
            velocity,
            heading_rad,
            pitch_rad,
            bank_rad,
        };
        Some(match status.activity {
            PlayerActivity::Flying => Self::Plane {
                flyer,
                make: wheels.of_plane(),
                rigging: rigging_of(status),
                throttle: 0.0,
            },
            PlayerActivity::Helicopter => {
                let machine = Helicopter {
                    flyer,
                    // Off the ground it turns at full speed. On the ground the
                    // server says when it is up.
                    rotor_share: if status.above_m > 0.0 { 1.0 } else { 0.0 },
                    turning_rad_s: 0.0,
                };
                Self::Helicopter(machine, wheels.of_helicopter())
            }
            PlayerActivity::Wingsuit => Self::Wingsuit(flyer),
            PlayerActivity::Parachute => {
                Self::Canopy(Canopy::open(position, velocity, heading_rad))
            }
            PlayerActivity::Freefall => Self::Freefall {
                fall: Freefall::new(position, velocity),
                turned: (heading_rad, pitch_rad),
            },
            PlayerActivity::Jetpack => Self::Jetpack {
                pack: Jetpack::new(position, velocity, &rules.jetpack),
                heading_rad,
            },
            PlayerActivity::Boating => {
                let mut boat = Boat::new(position, heading_rad);
                boat.speed_m_s = speed_m_s;
                Self::Boat(boat, pitch_rad, bank_rad)
            }
            PlayerActivity::Sailing => {
                let mut dinghy = Dinghy::new(position, heading_rad);
                dinghy.hull.speed_m_s = speed_m_s;
                Self::Dinghy(dinghy, pitch_rad, bank_rad)
            }
            PlayerActivity::JetSkiing => {
                let mut ski = JetSki::new(position, heading_rad);
                ski.hull.speed_m_s = speed_m_s;
                Self::JetSki(ski, pitch_rad, bank_rad)
            }
            PlayerActivity::Paddling => {
                let mut board = Paddleboard::new(position, heading_rad);
                board.hull.speed_m_s = speed_m_s;
                Self::Paddleboard(board, pitch_rad, bank_rad)
            }
            PlayerActivity::Kayaking => {
                let mut kayak = Paddleboard::new(position, heading_rad);
                kayak.hull.speed_m_s = speed_m_s;
                Self::Kayak(kayak, pitch_rad, bank_rad)
            }
            PlayerActivity::Windsurfing => {
                let mut surfer = Windsurfer::new(position, heading_rad);
                surfer.board.hull.speed_m_s = speed_m_s;
                Self::Windsurfer(surfer, pitch_rad, bank_rad)
            }
            PlayerActivity::Submerged => {
                let mut sub = Sub::new(position, heading_rad);
                sub.speed_m_s = speed_m_s;
                sub.climb_m_s = f64::from(status.climb_m_s);
                Self::Sub(sub)
            }
            PlayerActivity::Riding => {
                let mut bike = Bike::new(heading_rad);
                bike.speed_m_s = speed_m_s;
                bike.lean_rad = bank_rad;
                bike.flight.nose_rad = pitch_rad;
                Self::Bike {
                    bike,
                    position,
                    wheels,
                }
            }
            PlayerActivity::Swinging => Self::Swinging {
                rope: rope_of(status, frame, position)?,
                position,
                velocity,
                heading_rad,
            },
            _ => return None,
        })
    }

    /// Whether the player still moves in the same sort of thing.
    fn is_for(&self, activity: PlayerActivity, now: Wheels) -> bool {
        match (self, activity) {
            (Self::Plane { make, .. }, PlayerActivity::Flying) => *make == now.of_plane(),
            (Self::Helicopter(_, make), PlayerActivity::Helicopter) => *make == now.of_helicopter(),
            (Self::Wingsuit(_), PlayerActivity::Wingsuit)
            | (Self::Canopy(_), PlayerActivity::Parachute)
            | (Self::Freefall { .. }, PlayerActivity::Freefall)
            | (Self::Jetpack { .. }, PlayerActivity::Jetpack)
            | (Self::Boat(..), PlayerActivity::Boating)
            | (Self::Dinghy(..), PlayerActivity::Sailing)
            | (Self::JetSki(..), PlayerActivity::JetSkiing)
            | (Self::Paddleboard(..), PlayerActivity::Paddling)
            | (Self::Kayak(..), PlayerActivity::Kayaking)
            | (Self::Windsurfer(..), PlayerActivity::Windsurfing)
            | (Self::Sub(_), PlayerActivity::Submerged)
            | (Self::Swinging { .. }, PlayerActivity::Swinging) => true,
            (Self::Bike { wheels, .. }, PlayerActivity::Riding) => *wheels == now,
            _ => false,
        }
    }

    fn position(&self) -> DVec3 {
        match self {
            Self::Plane { flyer, .. } | Self::Wingsuit(flyer) => flyer.position,
            Self::Helicopter(craft, _) => craft.flyer.position,
            Self::Canopy(canopy) => canopy.position,
            Self::Freefall { fall, .. } => fall.position,
            Self::Jetpack { pack, .. } => pack.position,
            Self::Boat(boat, ..) => boat.position,
            Self::Dinghy(dinghy, ..) => dinghy.hull.position,
            Self::JetSki(ski, ..) => ski.hull.position,
            Self::Paddleboard(board, ..) | Self::Kayak(board, ..) => board.hull.position,
            Self::Windsurfer(surfer, ..) => surfer.board.hull.position,
            Self::Sub(sub) => sub.position,
            Self::Bike { position, .. } | Self::Swinging { position, .. } => *position,
        }
    }

    fn turned(&self) -> Turned {
        match self {
            Self::Plane { flyer, .. } | Self::Wingsuit(flyer) => {
                (flyer.heading_rad, flyer.pitch_rad, flyer.bank_rad)
            }
            Self::Helicopter(Helicopter { flyer, .. }, _) => {
                (flyer.heading_rad, flyer.pitch_rad, flyer.bank_rad)
            }
            Self::Canopy(canopy) => (canopy.heading_rad, 0.0, 0.0),
            Self::Freefall { turned, .. } => (turned.0, turned.1, 0.0),
            Self::Jetpack { heading_rad, .. } | Self::Swinging { heading_rad, .. } => {
                (*heading_rad, 0.0, 0.0)
            }
            Self::Boat(boat, pitch_rad, bank_rad)
            | Self::Dinghy(Dinghy { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::JetSki(JetSki { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::Paddleboard(Paddleboard { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::Kayak(Paddleboard { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::Windsurfer(
                Windsurfer {
                    board: Dinghy { hull: boat, .. },
                    ..
                },
                pitch_rad,
                bank_rad,
            ) => (boat.heading_rad, *pitch_rad, *bank_rad),
            Self::Sub(sub) => (sub.heading_rad, 0.0, 0.0),
            Self::Bike { bike, .. } => (bike.heading_rad, bike.flight.nose_rad, bike.lean_rad),
        }
    }

    /// Puts it where the server has it and speeds it up by `faster`, in
    /// metres per second.
    fn put(&mut self, at: DVec3, to: Turned, faster: DVec3) {
        let along = faster.dot(ahead(to.0));
        match self {
            Self::Plane { flyer, .. }
            | Self::Wingsuit(flyer)
            | Self::Helicopter(Helicopter { flyer, .. }, _) => {
                flyer.position = at;
                (flyer.heading_rad, flyer.pitch_rad, flyer.bank_rad) = to;
                flyer.velocity += faster;
            }
            Self::Canopy(canopy) => {
                canopy.position = at;
                canopy.heading_rad = to.0;
                canopy.velocity += faster;
            }
            Self::Freefall { fall, turned } => {
                fall.position = at;
                fall.velocity += faster;
                *turned = (to.0, to.1);
            }
            Self::Jetpack { pack, heading_rad } => {
                pack.position = at;
                pack.velocity += faster;
                *heading_rad = to.0;
            }
            Self::Boat(boat, pitch_rad, bank_rad)
            | Self::Dinghy(Dinghy { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::JetSki(JetSki { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::Paddleboard(Paddleboard { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::Kayak(Paddleboard { hull: boat, .. }, pitch_rad, bank_rad)
            | Self::Windsurfer(
                Windsurfer {
                    board: Dinghy { hull: boat, .. },
                    ..
                },
                pitch_rad,
                bank_rad,
            ) => {
                boat.position = at;
                (boat.heading_rad, *pitch_rad, *bank_rad) = to;
                boat.speed_m_s += along;
                boat.drift_m_s += faster.dot(ahead(to.0 + std::f64::consts::FRAC_PI_2));
            }
            Self::Sub(sub) => {
                sub.position = at;
                sub.heading_rad = to.0;
                sub.speed_m_s += along;
                sub.climb_m_s += faster.y;
            }
            Self::Bike { bike, position, .. } => {
                *position = at;
                bike.flight.nose_rad = to.1;
                bike.heading_rad = to.0;
                bike.lean_rad = to.2;
                bike.speed_m_s = (bike.speed_m_s + along).max(0.0);
            }
            Self::Swinging {
                position,
                velocity,
                heading_rad,
                ..
            } => {
                *position = at;
                *velocity += faster;
                *heading_rad = to.0;
            }
        }
    }

    /// Acts on controls for `dt` seconds.
    fn step(&mut self, input: &PlayerInput, dt: f64, rules: &GearRules, around: &Surroundings) {
        let wind = around.wind;
        let height_m = self.position().y;
        let aloft = rules.nature.aloft(wind, height_m);
        match self {
            Self::Plane {
                flyer,
                make,
                rigging,
                throttle,
            } => {
                let mut controls = plane_controls(input, &rules.steady, throttle, dt);
                let grounded = around.rest_m.is_some_and(|rest| flyer.position.y <= rest);
                let aloft = if grounded { aloft.calm() } else { aloft };
                let airspeed_m_s = (flyer.velocity - wind).length();
                rules.rig(rigging, *make, (airspeed_m_s, controls.throttle), dt);
                controls.throttle = rigging.runs;
                let foot_m = flyer.position.y - rules.stands_m(*make, rigging);
                let in_water = foot_m < around.sea_m + IN_WATER_M;
                let mut wing = rules.wing_of(*make, rigging, in_water);
                rules.wear_wing(&mut wing, &mut controls, grounded);
                flyer.step(dt, &wing, &controls, &aloft, around.rest_m);
            }
            Self::Helicopter(craft, make) => {
                let mut controls = helicopter_controls(input);
                rules.wear_rotors(&mut controls, around.rest_m.is_some());
                if around.rest_m.is_none() {
                    craft.rotor_share = 1.0;
                }
                craft.step(
                    dt,
                    &rules.helicopter_of(*make),
                    &controls,
                    &aloft,
                    around.rest_m,
                );
                if around.rest_m.is_none() {
                    craft.whirled(dt, around.whirl);
                }
            }
            Self::Wingsuit(suit) => {
                let controls = wingsuit_controls(input);
                suit.step(dt, &rules.wingsuit.wing(), &controls, &aloft, None);
                suit.position.y = suit.position.y.max(around.floor_m);
            }
            Self::Canopy(canopy) => {
                canopy.step(dt, &rules.canopy, &canopy_controls(input), &aloft);
                canopy.position.y = canopy.position.y.max(around.floor_m);
            }
            Self::Freefall { fall, turned } => {
                fall.step(dt, &rules.freefall, &freefall_controls(input), &aloft);
                fall.position.y = fall.position.y.max(around.floor_m);
                *turned = (f64::from(input.heading_rad), freefall_pitch_rad(input));
            }
            Self::Jetpack { pack, heading_rad } => {
                pack.step(dt, &rules.jetpack, &jetpack_controls(input), &aloft);
                if pack.position.y < around.floor_m {
                    pack.position.y = around.floor_m;
                    stand_on_jets(pack, dt);
                }
                *heading_rad = f64::from(input.heading_rad);
            }
            Self::Boat(boat, ..) => {
                let controls = motor_boat_controls(input);
                boat.step(dt, &rules.boat, &controls, around.sea_m, DEEP_M);
            }
            Self::JetSki(ski, ..) => {
                let controls = boat_controls(input);
                ski.step(dt, &rules.jet_ski, &controls, around.sea_m, DEEP_M);
            }
            Self::Paddleboard(board, ..) => {
                let controls = boat_controls(input);
                board.step(dt, &rules.paddleboard, &controls, around.sea_m, DEEP_M);
            }
            Self::Kayak(kayak, ..) => {
                let (rules, controls) = (rules.kayak.moving(), boat_controls(input));
                kayak.step(dt, &rules, &controls, around.sea_m, DEEP_M);
            }
            Self::Windsurfer(surfer, ..) => {
                let controls = dinghy_controls(input);
                surfer.step(dt, &rules.windsurfer, &controls, wind, around.sea_m, DEEP_M);
            }
            Self::Dinghy(dinghy, ..) => {
                let controls = dinghy_controls(input);
                dinghy.step(dt, &rules.dinghy, &controls, wind, around.sea_m, DEEP_M);
            }
            Self::Sub(sub) => {
                let floor_m = around.sea_m - rules.sub.rated_depth_m;
                sub.step(dt, &rules.sub, &sub_controls(input), around.sea_m, floor_m);
            }
            Self::Bike {
                bike,
                position,
                wheels,
            } => {
                let weight = weight_of(input);
                if bike.flight.is_up {
                    // It goes on as it left the ground.
                    let level = bike.velocity() * dt;
                    *position += DVec3::new(level.x, level.y, level.z);
                    let flight = &mut bike.flight;
                    flight.climb_m_s -= rules.nature.gravity_m_s2 * dt;
                    position.y = position.y.max(around.floor_m);
                    let _ = flight.tilt(dt, (0.0, bike.speed_m_s, false), &weight, &rules.stunts);
                    return;
                }
                let moving = match wheels {
                    Wheels::Motorcycle
                    | Wheels::Floats
                    | Wheels::Folding
                    | Wheels::Heavy
                    | Wheels::Hooves => rules.bike,
                    Wheels::DirtBike => rules.dirt_bike.moving(),
                    Wheels::Bicycle => rules.bicycle.moving(input.sprint && input.forward > 0.0),
                    Wheels::Scooter => rules.scooter.moving(bike.speed_m_s),
                    Wheels::Skateboard => rules.skateboard.moving(bike.speed_m_s),
                    Wheels::Skates => rules.skates.moving(bike.speed_m_s),
                };
                let (east, south) = if *wheels == Wheels::Hooves {
                    let controls = reins(input);
                    let pace = pace_of(input);
                    rules
                        .horse
                        .step(bike, dt, &controls, pace, around.slope, &rules.nature)
                } else {
                    let controls = bike_controls(input);
                    let footing = if *wheels == Wheels::DirtBike {
                        rules.dirt_bike.grips(around.footing)
                    } else {
                        around.footing
                    };
                    let moving = moving.over(footing);
                    bike.step(dt, &moving, &controls, around.slope, &rules.nature)
                };
                if flies(*wheels) {
                    let seen = (around.slope, bike.speed_m_s, false);
                    let _ = bike.flight.tilt(dt, seen, &weight, &rules.stunts);
                }
                *position += DVec3::new(east, around.slope * east.hypot(south), south);
            }
            Self::Swinging {
                rope,
                position,
                velocity,
                heading_rad,
            } => {
                let grip = DVec3::new(0.0, GRIP_HEIGHT_M, 0.0);
                let mut hand = *position + grip;
                let reel = key(input.jump) - key(input.crouch);
                rope.swing(dt, &mut hand, velocity, reel, &rules.grapple);
                *position = hand - grip;
                *heading_rad = heading_of(*velocity).unwrap_or(f64::from(input.heading_rad));
            }
        }
    }
}

/// Controls sent, and the shadow after them.
#[derive(Debug, Clone, Copy)]
struct Sent {
    input: PlayerInput,
    seconds: f64,
    /// `None` for controls sent before the server said what the player
    /// moves in.
    after: Option<Shadow>,
}

/// What the server last said of the craft.
#[derive(Debug, Clone, Copy)]
struct Heard {
    sequence: u32,
    /// The server's clock, in seconds.
    at_s: f64,
    place_m: DVec3,
    frame: LocalFrame,
    around: Surroundings,
    /// The shadow then, put right.
    shadow: Shadow,
}

/// What the client has of its own craft from the server at one tick.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CraftNews<'a> {
    /// What the server said of the player.
    pub(crate) status: &'a PlayerStatus,
    /// The server's clock at that tick, in seconds.
    pub(crate) at_s: f64,
    /// Where the craft was, in Earth-centred metres.
    pub(crate) place_m: DVec3,
    /// How it was turned.
    pub(crate) rotation: Quat,
    /// Which two wheels they are, if it has two.
    pub(crate) wheels: Wheels,
    /// What it is put together from and how its parts are held, if any can come off.
    pub(crate) worn: Option<(Build, Parts)>,
    /// Where it was drawn until now, in Earth-centred metres.
    pub(crate) drawn_m: DVec3,
}

/// The lead of whatever a client's own player moves in, other than a car.
pub(crate) struct CraftLead {
    /// The rules of whatever it is with its parts as they are, and as it was made.
    rules: GearRules,
    made: GearRules,
    ground: GroundRules,
    now: Option<Shadow>,
    unanswered: VecDeque<Sent>,
    heard: Option<Heard>,
    /// How far what is drawn still is from where it should be.
    off_m: DVec3,
    off_turn: Quat,
}

impl CraftLead {
    /// A lead with nothing sent yet.
    pub(crate) fn new() -> Self {
        Self::by(GearRules::preset(false), GroundRules::default())
    }

    fn by(rules: GearRules, ground: GroundRules) -> Self {
        Self {
            rules,
            made: rules,
            ground,
            now: None,
            unanswered: VecDeque::new(),
            heard: None,
            off_m: DVec3::ZERO,
            off_turn: Quat::IDENTITY,
        }
    }

    /// Leads by the rules a server says are in force.
    pub(crate) fn play_by(&mut self, rules: &RuleSet) -> Result<(), RuleError> {
        let mut in_force = GearRules::preset(false);
        in_force.apply(rules)?;
        let mut ground = GroundRules::default();
        ground.apply(rules)?;
        *self = Self::by(in_force.in_world(), ground);
        Ok(())
    }

    /// Whether someone doing `activity` moves in something this leads.
    pub(crate) fn leads(activity: PlayerActivity) -> bool {
        matches!(
            activity,
            PlayerActivity::Flying
                | PlayerActivity::Helicopter
                | PlayerActivity::Wingsuit
                | PlayerActivity::Parachute
                | PlayerActivity::Freefall
                | PlayerActivity::Jetpack
                | PlayerActivity::Boating
                | PlayerActivity::Sailing
                | PlayerActivity::JetSkiing
                | PlayerActivity::Paddling
                | PlayerActivity::Kayaking
                | PlayerActivity::Windsurfing
                | PlayerActivity::Submerged
                | PlayerActivity::Riding
                | PlayerActivity::Swinging
        )
    }

    /// Which two wheels something of `size` in metres is: all look alike from here but for
    /// their size.
    pub(crate) fn wheels_of(&self, size: Vec3) -> Wheels {
        let rules = &self.rules;
        let bikes = [
            (Wheels::Motorcycle, rules.bike),
            (Wheels::DirtBike, rules.dirt_bike.moving()),
            (Wheels::Bicycle, rules.bicycle.moving(false)),
            (Wheels::Scooter, rules.scooter.moving(0.0)),
            (Wheels::Skateboard, rules.skateboard.moving(0.0)),
            (Wheels::Skates, rules.skates.moving(0.0)),
        ];
        let far = |own: &BikeRules| {
            (f64::from(size.z) - own.length_m).abs()
                + (f64::from(size.x) - own.width_m).abs()
                + (f64::from(size.y) - own.height_m).abs()
        };
        bikes
            .iter()
            .min_by(|(_, one), (_, other)| far(one).total_cmp(&far(other)))
            .map_or(Wheels::Motorcycle, |(wheels, _)| *wheels)
    }

    /// Forgets everything: the player is in nothing that is led.
    pub(crate) fn rest(&mut self) {
        if self.now.is_some() {
            *self = Self::by(self.made, self.ground);
        }
    }

    /// Whether what someone doing `activity` moves in runs on petrol.
    pub(crate) fn has_tank(activity: PlayerActivity) -> bool {
        matches!(
            activity,
            PlayerActivity::Flying
                | PlayerActivity::Helicopter
                | PlayerActivity::Boating
                | PlayerActivity::JetSkiing
                | PlayerActivity::Riding
        )
    }

    /// The engine has stopped for want of fuel.
    pub(crate) fn cut_engine(&mut self) {
        if let Some(Shadow::Plane { throttle, .. }) = &mut self.now {
            *throttle = 0.0;
        }
    }

    /// Notes controls as they are sent. `seconds` is how long they stand
    /// for.
    pub(crate) fn sent(&mut self, input: &PlayerInput, seconds: f64) {
        let seconds = if seconds.is_finite() {
            seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        // A silent server is not run ahead of for longer than this.
        let ahead_s: f64 = self.unanswered.iter().map(|one| one.seconds).sum();
        if ahead_s + seconds <= LEAD_KEPT_S
            && let (Some(shadow), Some(heard)) = (&mut self.now, &self.heard)
        {
            shadow.step(input, seconds, &self.rules, &heard.around);
        }
        self.unanswered.push_back(Sent {
            input: *input,
            seconds,
            after: self.now,
        });
        let mut held = ahead_s + seconds;
        while held > LEAD_KEPT_S {
            let Some(dropped) = self.unanswered.pop_front() else {
                break;
            };
            held -= dropped.seconds;
        }
    }

    /// Takes in what the server last said.
    pub(crate) fn heard(&mut self, news: &CraftNews<'_>) {
        if self.heard.is_some_and(|before| news.at_s <= before.at_s) {
            return;
        }
        let status = news.status;
        let sequence = status.input_sequence;
        let shown = self.place(0.0).or(Some((news.drawn_m, news.rotation)));
        let at = Geodetic::from_ecef(news.place_m);
        let frame = frame_under(at);
        let position = DVec3::new(0.0, at.height_m, 0.0);
        let turned = turned_in(&frame, news.rotation);
        if self
            .now
            .is_some_and(|shadow| !shadow.is_for(status.activity, news.wheels))
        {
            self.rest();
        }
        self.rules = match news.worn {
            Some((build, parts)) => self.made.worn(build, parts),
            None => self.made,
        };
        let before = self.heard.take();
        // The shadow as it was after the newest controls answered.
        let mut held_s = 0.0;
        let mut answered = None;
        while let Some(first) = self.unanswered.front() {
            if !super::at_or_before(first.input.sequence, sequence) {
                break;
            }
            held_s += first.seconds;
            answered = first.after;
            self.unanswered.pop_front();
        }
        let shadow = match before {
            None => Shadow::new(status, news.wheels, position, turned, &frame, &self.rules),
            Some(before) => {
                let mut shadow = answered.unwrap_or(before.shadow);
                let took_s = news.at_s - before.at_s;
                let faster = if before.sequence != sequence && held_s > 0.0 && took_s > 0.0 {
                    let went = (shadow.position() - before.shadow.position()) / held_s;
                    let really =
                        before.frame.to_local(news.place_m) - before.frame.to_local(before.place_m);
                    let missing = really / took_s - went;
                    if missing.length() > STRUCK_M_S {
                        missing
                    } else {
                        missing * PUT_RIGHT
                    }
                } else {
                    DVec3::ZERO
                };
                shadow.put(position, turned, faster);
                Some(shadow)
            }
        };
        let Some(mut shadow) = shadow else {
            self.now = None;
            return;
        };
        if let Shadow::Jetpack { pack, .. } = &mut shadow {
            pack.fuel_kg = f64::from(status.fuel) * self.rules.jetpack.fuel_kg;
        }
        if let Shadow::Plane { rigging, .. } = &mut shadow {
            *rigging = rigging_of(status);
        }
        if let Shadow::Bike { wheels, bike, .. } = &mut shadow {
            let flight = &mut bike.flight;
            flight.is_up = flies(*wheels) && status.above_m > LEAPS_FROM_M;
            flight.climb_m_s = f64::from(status.climb_m_s);
        }
        if let Shadow::Swinging { rope, velocity, .. } = &mut shadow
            && let Some(told) = rope_of(status, &frame, position)
        {
            // A line pulls hard and turns a swinger fast, but they face the
            // way they go, so the server's word says all of their motion.
            *rope = told;
            *velocity = moving(status, turned.0);
        }
        let around = self.around(status, position, before.as_ref(), news.place_m);
        self.heard = Some(Heard {
            sequence,
            at_s: news.at_s,
            place_m: news.place_m,
            frame,
            around,
            shadow,
        });
        for one in &mut self.unanswered {
            shadow.step(&one.input, one.seconds, &self.rules, &around);
            one.after = Some(shadow);
        }
        self.now = Some(shadow);
        // What was drawn stays where it was and settles from there.
        self.off_m = DVec3::ZERO;
        self.off_turn = Quat::IDENTITY;
        if let (Some((was_m, was_turned)), Some((place_m, rotation))) = (shown, self.target())
            && was_m.distance(place_m) <= SNAP_M
        {
            self.off_m = was_m - place_m;
            self.off_turn = (was_turned * rotation.inverse()).normalize();
        }
    }

    /// What is around the craft now, from what the server said.
    fn around(
        &self,
        status: &PlayerStatus,
        position: DVec3,
        before: Option<&Heard>,
        place_m: DVec3,
    ) -> Surroundings {
        let above_m = f64::from(status.above_m);
        let slope = before
            .and_then(|before| {
                let went = before.frame.to_local(place_m) - before.frame.to_local(before.place_m);
                let along_m = went.x.hypot(went.z);
                (along_m > SLOPE_TOLD_M).then(|| went.y / along_m)
            })
            .or(before.map(|before| before.around.slope))
            .unwrap_or(0.0);
        Surroundings {
            wind: wind_of(&status.weather, above_m.max(0.0)),
            whirl: whirl_of(&status.weather),
            rest_m: (above_m < WHEELS_DOWN_M).then_some(position.y),
            sea_m: match status.activity {
                PlayerActivity::Submerged => position.y - above_m,
                _ => position.y,
            },
            slope: slope.clamp(-SLOPE_MOST, SLOPE_MOST),
            floor_m: position.y - above_m.max(0.0),
            footing: self.ground.footing(
                status.ground,
                status.weather.wetness,
                self.rules.grip_in(&status.weather),
            ),
        }
    }

    /// Where the craft should be drawn, in Earth-centred metres.
    fn target(&self) -> Option<(DVec3, Quat)> {
        let (shadow, heard) = (self.now?, self.heard?);
        let (heading_rad, pitch_rad, bank_rad) = shadow.turned();
        Some((
            heard.frame.to_world(shadow.position()),
            attitude(&heard.frame, heading_rad, pitch_rad, bank_rad),
        ))
    }

    /// Where to draw the craft now, in Earth-centred metres, given the
    /// seconds since the last frame. `None` until the server has been
    /// heard of something that is led.
    pub(crate) fn place(&mut self, seconds: f64) -> Option<(DVec3, Quat)> {
        let (place_m, rotation) = self.target()?;
        let left = (-seconds.max(0.0) * SETTLE_PER_S).exp();
        self.off_m *= left;
        self.off_turn = Quat::IDENTITY.slerp(self.off_turn, left as f32);
        Some((place_m + self.off_m, (self.off_turn * rotation).normalize()))
    }
}

/// How something turned by `rotation` in the world is heading, pitched and
/// banked in a local frame: [`attitude`] undone.
fn turned_in(frame: &LocalFrame, rotation: Quat) -> Turned {
    let own: DQuat = frame.orientation().inverse() * rotation.as_dquat();
    let nose = own.rotate(-DVec3::Z);
    let right = own.rotate(DVec3::X);
    let heading_rad = nose.x.atan2(-nose.z);
    let level_right = ahead(heading_rad + std::f64::consts::FRAC_PI_2);
    let top = level_right.cross(nose);
    (
        heading_rad,
        nose.y.clamp(-1.0, 1.0).asin(),
        (-right.dot(top)).atan2(right.dot(level_right)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn off_the_pier(height_m: f64) -> (LocalFrame, DVec3) {
        let frame = frame_under(Geodetic::new(0.5935, -2.0686, 0.0));
        (frame, frame.to_world(DVec3::new(0.0, height_m, 0.0)))
    }

    #[test]
    fn a_rotation_is_read_back_as_the_heading_pitch_and_bank_it_was_made_of() {
        let (frame, _) = off_the_pier(0.0);
        for (heading, pitch, bank) in [
            (0.0, 0.0, 0.0),
            (2.5, 0.4, -0.8),
            (-1.2, -1.1, 0.0),
            (-3.0, 0.2, 1.0),
        ] {
            let read = turned_in(&frame, attitude(&frame, heading, pitch, bank));
            assert!((read.0 - heading).abs() < 1e-5, "{read:?}");
            assert!((read.1 - pitch).abs() < 1e-5, "{read:?}");
            assert!((read.2 - bank).abs() < 1e-5, "{read:?}");
        }
    }

    fn submerged(sequence: u32, depth_m: f64) -> PlayerStatus {
        PlayerStatus {
            activity: PlayerActivity::Submerged,
            above_m: -depth_m as f32,
            input_sequence: sequence,
            ..PlayerStatus::default()
        }
    }

    #[test]
    fn a_submersible_goes_down_as_soon_as_it_is_asked() {
        let (frame, place_m) = off_the_pier(-5.0);
        let mut lead = CraftLead::new();
        lead.heard(&CraftNews {
            worn: None,
            status: &submerged(0, 5.0),
            at_s: 1.0,
            place_m,
            rotation: attitude(&frame, 1.0, 0.0, 0.0),
            wheels: Wheels::Motorcycle,
            drawn_m: place_m,
        });
        for sequence in 1..=18 {
            let input = PlayerInput {
                sequence,
                crouch: true,
                ..PlayerInput::default()
            };
            lead.sent(&input, DT);
        }
        let (shown_m, _) = lead.place(DT).unwrap();
        let went = frame.to_local(shown_m) - frame.to_local(place_m);
        assert!(went.y < -0.02, "{went:?}");
        assert!(went.x.hypot(went.z) < 0.01, "{went:?}");
    }

    #[test]
    fn a_dead_link_does_not_sail_the_boat_off() {
        let (frame, place_m) = off_the_pier(0.0);
        let status = PlayerStatus {
            activity: PlayerActivity::Boating,
            speed_m_s: 10.0,
            ..PlayerStatus::default()
        };
        let mut lead = CraftLead::new();
        lead.heard(&CraftNews {
            worn: None,
            status: &status,
            at_s: 1.0,
            place_m,
            rotation: attitude(&frame, 0.0, 0.0, 0.0),
            wheels: Wheels::Motorcycle,
            drawn_m: place_m,
        });
        for sequence in 1..=1_200 {
            let input = PlayerInput {
                sequence,
                forward: 1.0,
                ..PlayerInput::default()
            };
            lead.sent(&input, DT);
        }
        let (shown_m, _) = lead.place(DT).unwrap();
        let went_m = shown_m.distance(place_m);
        assert!((5.0..15.0).contains(&went_m), "{went_m}");
        // Getting out forgets all of it.
        lead.rest();
        assert_eq!(lead.place(DT), None);
    }
}
