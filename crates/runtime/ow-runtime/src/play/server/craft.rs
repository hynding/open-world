//! Everything a player rides or wears that is not a car: the aeroplane, the
//! boat, the motorcycle, and the fall, wingsuit, parachute, jetpack and
//! grappling line.
//!
//! None of it needs a physics adapter. Each is moved by its own arithmetic
//! from the core crates and asks the world only where the ground and the
//! water are, so it behaves the same on every adapter.

mod afloat;
mod astride;
mod helicopter;
mod kind;
mod machine;
mod plane;
pub(super) mod rigging;
mod rules;
mod step;
mod walls;

pub(super) use helicopter::running;
pub(super) use kind::{Air, Craft, CraftUnit};
pub(super) use machine::Worked;
pub(crate) use rules::GearRules;
use walls::against_walls;

use super::decks::{beside_the_helm, craft_body, is_solid};
use super::offered::Sight;
use super::open_ground::Room;
use super::parts::{Wear, in_words, show_parts};
use super::scooters::OnHire;
use super::weather::wind_of;
use super::{Around, CAR_REACH_M, PlayServer, Player, is_on_a_level};
use crate::play::lead::{
    canopy_controls, freefall_controls, freefall_pitch_rad, jetpack_controls, stand_on_jets,
    wingsuit_controls,
};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_character::{Character, Mode, Rope, Surroundings, heading_vector};
use ow_flight::{Canopy, Flyer, Freefall, HelicopterMake, Jetpack, PlaneMake, heading_of};
use ow_games::StuntKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::GearKind;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_scenario::{Activity, Observation};
use ow_session::{Appearance, HeldLine, PlayerActivity, PlayerInput, RideKind, StandIn};
use ow_terrain::Ground;
use ow_vehicles::{
    Bike, Boat, Dinghy, Held, JetSki, MachineKind, Paddleboard, Parts, Sub, Windsurfer,
};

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
/// A slope steeper than this wrecks an aeroplane that meets it: the Y part
/// of the ground's unit normal.
const RUNWAY_NORMAL_Y: f32 = 0.9;
/// The colour of the aeroplane.
const PLANE_COLOR: [f32; 4] = [0.86, 0.86, 0.82, 1.0];
/// The colours of jets and of heavy helicopters.
const JET_COLORS: [[f32; 4]; 3] = [
    [0.88, 0.89, 0.9, 1.0],
    [0.06, 0.12, 0.26, 1.0],
    [0.5, 0.52, 0.55, 1.0],
];
const HEAVY_HELICOPTER_COLORS: [[f32; 4]; 2] = [[0.8, 0.3, 0.03, 1.0], [0.1, 0.2, 0.34, 1.0]];
/// How far to the left of the middle of an aircraft its pilot steps down, and how far ahead of
/// it the door of a jet is, before its wing, in metres.
const STEPS_DOWN_ASIDE_M: f64 = 3.0;
const JET_DOOR_AHEAD_M: f64 = 4.0;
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
/// The colour of the helicopter.
const HELICOPTER_COLOR: [f32; 4] = [0.55, 0.07, 0.06, 1.0];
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

/// The heaviest loose thing that an aircraft goes on over, in kilograms: a ball, not a crate.
const LIGHT_KG: f32 = 5.0;

/// How the vehicles here have gone, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CraftWatch {
    /// How many times a motorcycle or bicycle has shoved a loose thing
    /// out of its way.
    pub shoved: u32,
}

/// How many times its winch's speed someone on a grappling line can meet a
/// wall at and take it with their legs. Being reeled in over the last few
/// metres swings them in faster than the line comes in.
const BRACED_TIMES: f64 = 1.5;
/// An aeroplane that touches something solid slower than this only stops,
/// in metres per second. Faster wrecks it.
const PLANE_BUMP_M_S: f64 = 3.0;

/// How hard a landing at the fastest that does no harm strains what an aircraft stands on, as
/// a share of a car's strength. Twice as fast strains it four times as hard.
const LANDING_SHARE: f64 = 0.075;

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

/// What a machine is painted, as linear red, green, blue and alpha.
fn machine_color(kind: MachineKind) -> [f32; 4] {
    match kind {
        MachineKind::Forklift => [0.78, 0.16, 0.03, 1.0],
        MachineKind::PalletTruck => [0.07, 0.24, 0.5, 1.0],
        MachineKind::Digger => [0.8, 0.45, 0.03, 1.0],
        MachineKind::QuayCrane => [0.78, 0.46, 0.04, 1.0],
        MachineKind::TowerCrane => crate::machine_mesh::TOWER_CRANE_COLOR,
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

/// Where somebody stands who gets off a working machine: beside its seat, or where they stood at
/// its controls.
fn beside_machine(place: Geodetic, machine: &ow_vehicles::Machine) -> Geodetic {
    let heading_rad = machine.heading_rad;
    let (seat, sits) = crate::seats::machine_seat(machine.kind, &machine.joints);
    let beside = if sits {
        let right = heading_vector(heading_rad + std::f64::consts::FRAC_PI_2);
        right * -machine.kind.body_m()[0]
    } else {
        heading_vector(heading_rad) * -seat.translation.z
    };
    let at = DVec3::new(beside.x, place.height_m, beside.z);
    place_of(&frame_under(place), at)
}

/// The same, for whoever goes out of the world from any vehicle of these: none but a working
/// machine, which stays where it is, would have them come back inside it.
pub(super) fn beside_what_works(unit: &CraftUnit) -> Option<Geodetic> {
    match &unit.craft {
        Craft::Machine(worked) => Some(beside_machine(unit.place, &worked.machine)),
        _ => None,
    }
}

/// The place a local position is at, keeping its Y as the height.
fn place_of(frame: &LocalFrame, position: DVec3) -> Geodetic {
    let moved = Geodetic::from_ecef(frame.to_world(position));
    Geodetic::new(moved.latitude_rad, moved.longitude_rad, position.y)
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

/// How high a place `height_m` metres up is above the ground or the water under it, in metres,
/// for the wind there.
fn height_above(under: Option<(f64, Option<f64>)>, height_m: f64) -> f64 {
    under.map_or(UNKNOWN_GROUND_WIND_HEIGHT_M, |(ground, water)| {
        height_m - water.unwrap_or(ground)
    })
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
/// Whoever is in an aircraft lower than this is not offered to jump out of it, in metres.
const JUMPS_FROM_M: f32 = 60.0;
/// Lower than this, in metres, and slower up than that, in metres per second, a helicopter is about
/// to land: its pilot is told how to set it down, not what they could let down from it.
const LANDS_BELOW_M: f32 = 3.0;
const LANDS_BELOW_M_S: f64 = 0.5;
/// How fast a rider goes who is told how to lift the front wheel until they have done it, in
/// metres per second: only while they get going, so that nobody is told for the whole way.
const TELLS_WHEELIE_M_S: std::ops::Range<f64> = 4.0..11.0;
/// From and up to which share of its working speed a pilot is told that the rotor of a
/// helicopter on the ground is still getting there.
const SPINS_FROM: f64 = 0.01;
const SPUN_UP: f64 = 0.9;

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
    pub(super) fn craft_prompt(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
    ) -> Option<String> {
        if let Some(words) = self.machine_prompt(physics, player) {
            return Some(words.to_owned());
        }
        if let Some(unit) = self.ridden(player) {
            // Only offered while it can be done: nobody steps off at speed.
            let slow = unit.craft.velocity().length() <= DISMOUNT_SPEED_M_S;
            return Some(match unit.craft {
                Craft::Plane { on_ground, .. } | Craft::Helicopter { on_ground, .. }
                    if !on_ground =>
                {
                    if unit.is_dry(&self.garage.fuel) {
                        "The tank is empty: come down. Press E to jump out".to_owned()
                    } else if rigging::wants_wheels(&unit.craft, player.above_m) {
                        "Your wheels are up. Press G to lower them before you land".to_owned()
                    } else if let Some(words) =
                        rigging::sink_prompt(&unit.craft, player.above_m, &self.gear)
                    {
                        words.to_owned()
                    } else if let Some(words) = rigging::lever_prompt(&unit.craft, player.above_m) {
                        words.to_owned()
                    } else if matches!(unit.craft, Craft::Helicopter { .. })
                        && player.above_m < LANDS_BELOW_M
                        && unit.craft.velocity().dot(player.place.up()) < LANDS_BELOW_M_S
                    {
                        "Hold C to set it down".to_owned()
                    } else if let Some(words) = self.sling_prompt(physics, player) {
                        words
                    } else if let Craft::Helicopter { .. } = unit.craft
                        && let Some(words) = self
                            .buckets
                            .prompt(unit.entity, player.above_m >= JUMPS_FROM_M)
                    {
                        words.to_owned()
                    } else if player.above_m < JUMPS_FROM_M {
                        // So low no parachute opens in time, and nobody should be tempted.
                        String::new()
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
                Craft::Plane { .. } | Craft::Helicopter { .. }
                    if let Some((build, parts)) = unit.wear.worn()
                        && parts.that_are(Held::Off).next().is_some()
                        && let Some(words) = in_words(build, parts) =>
                {
                    if slow {
                        format!(
                            "{words}. It may not fly. Press E to {}",
                            unit.craft.left_by()
                        )
                    } else {
                        format!("{words}. It may not fly")
                    }
                }
                Craft::Helicopter {
                    ref machine,
                    wrecked: false,
                    ..
                } if (SPINS_FROM..SPUN_UP).contains(&machine.rotor_share) => {
                    format!(
                        "The rotor is getting up to speed: {:.0}%. Hold Space to take off",
                        machine.rotor_share * 100.0
                    )
                }
                _ if let Some(words) = rigging::lever_prompt(&unit.craft, player.above_m) => {
                    if slow {
                        format!("{words}, E to {}", unit.craft.left_by())
                    } else {
                        words.to_owned()
                    }
                }
                _ if slow => format!("Press E to {}", unit.craft.left_by()),
                Craft::Bike(_) | Craft::DirtBike(_)
                    if TELLS_WHEELIE_M_S.contains(&unit.craft.velocity().length())
                        && player.stunts.bests.of(StuntKind::Wheelie).is_none() =>
                {
                    "Hold W and C to lift the front wheel".to_owned()
                }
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
            if let Some((_, kind, ..)) = self.standing_machine(player) {
                return Some(format!("Press E to {}", kind::worked_by(kind)));
            }
            self.berth_in_reach(player)?;
            return Some("Press E to take the boat".to_owned());
        };
        if let Some(kind) = OnHire::of(&self.crafts[index].craft) {
            return Some(self.hire_prompt(kind, player));
        }
        Some(format!("Press E to {}", self.crafts[index].craft.name()))
    }

    /// What the words above are about.
    pub(super) fn craft_sight(&self, player: &Player) -> Option<Sight> {
        if let Some((index, _)) = self.craft_in_reach(player) {
            return Some(Sight::Net(self.crafts.get(index)?.net_id));
        }
        if let Some((_, kind, foot, heading_rad)) = self.standing_machine(player) {
            let [wide_m, high_m, long_m] = kind.body_m();
            return Some(Sight::spot(foot, heading_rad, (wide_m, high_m, long_m)));
        }
        let (_, boat) = self.berth_in_reach(player)?;
        let mut foot = boat.at;
        foot.height_m = self.tide_level_m();
        let rules = &self.gear.boat;
        let size_m = (rules.width_m, rules.height_m, rules.length_m);
        Some(Sight::spot(foot, boat.heading_rad, size_m))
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
            .filter(|(_, unit)| !player.behind_walls.has(unit.net_id) && unit.sunk_m.is_none())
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
            .filter(|(index, _)| {
                let is_afloat = self.crafts[*index].craft.is_of_water();
                is_afloat || !self.is_by_quarrel_or_goods(player)
            })
    }

    /// Whether a player holds on to something, or stands right at a tree to climb, a flower,
    /// something to play on, an iron cover, a tent or a booth with a game. An aircraft is got
    /// into from several metres away, and what is at hand comes before one that is no nearer
    /// than a car would have to be.
    fn is_at_something(&self, player: &Player) -> bool {
        player.character.mode == Mode::Climbing
            || self.stands_at_a_tree(player)
            || self.stands_at_a_flower(player)
            || self.stands_at_a_plaything(player)
            || self.cover_under(player).is_some()
            || self.stands_by_a_tent(player)
            || self.is_at_booth(player)
    }

    /// Room for an aircraft, unless it is where a street market is held: on a street for
    /// people on foot nothing else is in its way, and its wings would lie over the stalls.
    fn off_markets(&self, room: Room, clear_m: f64) -> Room {
        match room {
            Room::At(at) if self.town.has_market_at(at, clear_m) => Room::Nowhere,
            room => room,
        }
    }

    /// Takes away the aircraft that were parked where a market turned out to be, unless
    /// somebody has used them: where markets are is known only some time after the streets are.
    pub(super) fn take_aircraft_off_markets(&mut self, context: &mut ServerContext<'_>) {
        for index in (0..self.crafts.len()).rev() {
            let in_the_way = self.crafts.get(index).is_some_and(|unit| {
                let clear_m = match unit.craft {
                    Craft::Plane { .. } => PLANE_ROOM_M,
                    Craft::Helicopter { .. } => HELICOPTER_ROOM_M,
                    _ => return false,
                };
                unit.rider.is_none()
                    && unit.used_s.is_none()
                    && self.town.has_market_at(unit.place, clear_m)
            });
            if in_the_way {
                self.send_off_craft(index, context);
            }
        }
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
                let room =
                    self.off_markets(self.room_near(at, HELICOPTER_ROOM_M), HELICOPTER_ROOM_M);
                self.craft_spawned[5] = room != Room::Unknown;
                if let Room::At(ground) = room
                    && ground.height_m > sea + 0.5
                {
                    let height_m = ground.height_m + rules.gear_height_m;
                    let place = Geodetic { height_m, ..ground };
                    self.add_craft(
                        context,
                        Craft::parked_helicopter(HelicopterMake::Light, height_m, heading),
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
                let room = self.off_markets(room, PLANE_ROOM_M);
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
                        Craft::parked_plane(PlaneMake::Light, height_m, heading),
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
                    let seaplane = |at: DVec3| {
                        Craft::parked_plane(PlaneMake::Seaplane, at.y + stands_m, bearing)
                    };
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
            Craft::Plane { make, rigging, .. } => {
                let plane = self.gear.plane_of(make);
                let (kind, color, height_m) = match make {
                    PlaneMake::Light => (StandIn::Plane, PLANE_COLOR, plane.gear_height_m * 2.2),
                    PlaneMake::Seaplane => (
                        StandIn::Seaplane,
                        SEAPLANE_COLOR,
                        self.gear.plane.gear_height_m * 1.2 + plane.gear_height_m,
                    ),
                    PlaneMake::Jet => (
                        StandIn::Jet,
                        self.one_of(&JET_COLORS),
                        self.gear.jet.height_m,
                    ),
                };
                Appearance::Figure {
                    kind,
                    size: Vec3::new(plane.span_m as f32, height_m as f32, plane.length_m as f32),
                    color,
                    ground_drop: plane.gear_height_m as f32,
                    dents: ow_session::Dents::NONE.with_rigged(rigging::shown(&rigging, make)),
                }
            }
            Craft::Helicopter { make, .. } => self.helicopter_look(make, false),
            Craft::Machine(worked) => Appearance::Machine {
                kind: worked.machine.kind,
                color: machine_color(worked.machine.kind),
                joints: worked.machine.told(false),
            },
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
            Craft::DirtBike(_) => Appearance::Figure {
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
            painted: None,
            sunk_m: None,
            lies_low: false,
            moored: (place, heading_rad),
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

    /// How a helicopter is drawn.
    pub(super) fn helicopter_look(&self, make: HelicopterMake, turns: bool) -> Appearance {
        let rules = self.gear.helicopter_of(make);
        Appearance::Figure {
            kind: running(make, turns),
            size: Vec3::new(
                (rules.rotor_radius_m * 2.0) as f32,
                rules.height_m as f32,
                rules.length_m as f32,
            ),
            color: match make {
                HelicopterMake::Light => HELICOPTER_COLOR,
                HelicopterMake::Heavy => self.one_of(&HEAVY_HELICOPTER_COLORS),
            },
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
        } else if let Some(standing) = self.standing_machine(player) {
            match self.work_standing(standing, context) {
                Some(index) => index,
                None => return false,
            }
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
        self.come_off_craft(peer, index, false);
    }

    /// Takes a rider off what they ride: by their own will, or thrown.
    fn come_off_craft(&mut self, peer: PeerId, index: usize, is_thrown: bool) {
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
        // Nobody steps off what goes fast, but they can be thrown off it.
        let is_too_fast = !is_thrown && velocity.length() > DISMOUNT_SPEED_M_S;
        let heading_rad = unit.craft.heading_rad();
        let stands_m = unit.craft.stands_m(&self.gear);
        let on_floats = unit.craft.is_of_water();
        let door_ahead_m = match unit.craft {
            Craft::Plane {
                make: PlaneMake::Jet,
                ..
            } => JET_DOOR_AHEAD_M,
            _ => 0.0,
        };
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
                    if is_too_fast {
                        return;
                    }
                    // Out of the left-hand door, onto the ground.
                    let right = heading_vector(heading_rad + std::f64::consts::FRAC_PI_2);
                    let beside = DVec3::new(0.0, unit.place.height_m, 0.0)
                        - right * STEPS_DOWN_ASIDE_M
                        + heading_vector(heading_rad) * door_ahead_m;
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
                if is_too_fast || !sub.surfaced {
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
                if is_too_fast {
                    return;
                }
                let stands = beside_the_helm(&self.gear).as_dvec3();
                let at = heading_vector(heading_rad) * -stands.z;
                let up_m = unit.place.height_m + stands.y + LANDS_FROM_M;
                fresh(player, &self.character_rules);
                player.place = place_of(&frame, DVec3::new(at.x, up_m, at.z));
            }
            // Beside the seat, or where they stood at its controls.
            Craft::Machine(worked) => {
                if is_too_fast {
                    return;
                }
                let place = beside_machine(unit.place, &worked.machine);
                fresh(player, &self.character_rules);
                player.place = place;
            }
            Craft::Boat(_)
            | Craft::Dinghy(_)
            | Craft::JetSki(_)
            | Craft::Paddleboard(_)
            | Craft::Windsurfer(_)
            | Craft::Kayak(_)
            | Craft::Bike(_)
            | Craft::DirtBike(_)
            | Craft::Cycle(_)
            | Craft::DockCycle(_)
            | Craft::Scooter(_)
            | Craft::Skateboard(_)
            | Craft::Skates(_)
            | Craft::Horse { .. } => {
                if is_too_fast {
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
        if is_thrown && player.air.is_none() {
            player.character.velocity = velocity;
        }
        player.world_known = true;
        player.riding = None;
        unit.rider = None;
    }

    /// Throws a rider off what they ride, however fast it goes.
    pub(super) fn thrown_off_craft(&mut self, peer: PeerId, index: usize) {
        self.come_off_craft(peer, index, true);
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
                if unit.craft.flight().is_some_and(|flight| !flight.is_up) {
                    // On its wheels, be it on a bridge.
                    player.above_m = 0.0;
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
                    stunt: None,
                    vehicle: unit.craft.prop_kind(),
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
                stunt: None,
                vehicle: None,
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
