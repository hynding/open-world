//! How everything that is ridden on the ground moves: motorcycles, bicycles, boards on wheels,
//! skates and horses.

use super::step::{Placed, Tick, Toll};
use super::{DISMOUNT_SPEED_M_S, attitude, surface};
use crate::play::lead::{Wheels, bike_controls, flies, pace_of, reins, weight_of};
use crate::play::server::Prop;
use ow_character::Surroundings;
use ow_character::heading_vector;
use ow_destruction::impact_energy_j;
use ow_math::{DVec3, Vec3};
use ow_sound::NoiseKind;
use ow_vehicles::{Bike, BikeControls, BikeRules, Flight, Leap, Pace, Spill};

/// Water deeper than this stops a motorcycle, in metres.
const BIKE_WADE_M: f64 = 0.7;
/// The heaviest loose thing a motorcycle or bicycle shoves out of its
/// way and rides on, as a share of its own mass. Anything heavier stops
/// it as a wall does.
const SHOVED_MASS_SHARE: f64 = 0.5;
/// The slowest a shoved thing is sent off, in metres per second: a rider
/// setting off against it still moves it.
const SHOVE_LEAST_M_S: f64 = 1.5;
/// How much faster than what shoved it a shoved thing leaves, as a
/// share of that speed.
const SHOVE_AHEAD_SHARE: f64 = 1.3;
/// How fast a bike has to go to leave the ground, in metres per second.
const FLIES_FROM_M_S: f64 = 1.0;
/// The share of its speed that a rider who comes off meets the ground at.
const SPILLS_AT_SHARE: f64 = 0.5;
/// A bike that comes down on its wheels faster than this is heard to, in metres per second: what
/// is less the springs take in.
const LANDS_FROM_M_S: f64 = 1.1;
/// The same of one wheel that its rider lets down, and the share of the mass that is on it.
const WHEEL_FROM_M_S: f64 = 0.9;
const ON_ONE_SHARE: f64 = 0.35;
/// How far short of what is in its way a ride stops, in metres.
const STOPS_SHORT_M: f64 = 0.05;
/// A rider is hurt by a wall that is run into faster than this, in metres per second.
const THROWS_RIDER_M_S: f64 = 4.0;

/// What a ride goes on.
pub(super) struct Going<'a> {
    pub(super) wheels: Wheels,
    /// The share of its grip and the drag that what is under it leaves it.
    pub(super) footing: ow_vehicles::Footing,
    /// Whether its rider has it in their legs to sprint, if it has pedals.
    pub(super) sprints: bool,
    /// The loose things that lie about.
    pub(super) props: &'a [Prop],
}

impl Going<'_> {
    /// The rules that it moves by now.
    fn rules(&self, bike: &Bike, tick: &Tick<'_>) -> BikeRules {
        let gear = tick.gear;
        let moving = match self.wheels {
            // A horse goes by its own rules.
            Wheels::Motorcycle
            | Wheels::Floats
            | Wheels::Folding
            | Wheels::Heavy
            | Wheels::Hooves => gear.bike,
            Wheels::DirtBike => gear.dirt_bike.moving(),
            Wheels::Scooter => gear.scooter.moving(bike.speed_m_s),
            Wheels::Skateboard => gear.skateboard.moving(bike.speed_m_s),
            Wheels::Skates => gear.skates.moving(bike.speed_m_s),
            Wheels::Bicycle => gear.bicycle.moving(self.sprints),
        };
        moving.over(self.footing)
    }

    /// The loose thing in the way of a ride of `mass_kg` that it shoves on ahead, where
    /// nothing solid is nearer than `within_m`: how far off it is in metres, and itself.
    fn shoved(
        &self,
        tick: &Tick<'_>,
        (feet, motion): (DVec3, DVec3),
        within_m: f64,
        mass_kg: f64,
    ) -> Option<(f64, &Prop)> {
        let (solid, body) = tick.around.sweep_body(feet, motion)?;
        let prop = self.props.iter().find(|prop| prop.body == body)?;
        (solid.distance_m <= within_m && f64::from(prop.mass_kg) <= mass_kg * SHOVED_MASS_SHARE)
            .then_some((solid.distance_m, prop))
    }
}

/// Moves what somebody sits astride or stands on by one tick. Nothing where the world
/// under it has not arrived.
pub(super) fn step(
    bike: &mut Bike,
    going: &Going<'_>,
    tick: &Tick<'_>,
    toll: &mut Toll,
) -> Option<Placed> {
    let &Tick {
        dt,
        around,
        gear,
        height_m,
        ..
    } = tick;
    let input = tick.input.as_ref();
    let (here, _) = surface(around, 0.0, 0.0, height_m + 1.0)?;
    let ahead = heading_vector(bike.heading_rad);
    let slope =
        surface(around, ahead.x, ahead.z, height_m + 1.5).map_or(0.0, |(next, _)| next - here);
    let is_horse = going.wheels == Wheels::Hooves;
    let controls = input.map_or(
        BikeControls {
            brake: 1.0,
            ..BikeControls::default()
        },
        if is_horse { reins } else { bike_controls },
    );
    let moving = going.rules(bike, tick);
    let is_up = bike.flight.is_up;
    if matches!(going.wheels, Wheels::Motorcycle | Wheels::DirtBike) {
        toll.power_w = bike.power_w(&controls, &moving);
    }
    let (east, south) = if is_up {
        // Nothing pushes, holds or turns it there.
        let went = bike.velocity() * dt;
        (went.x, went.z)
    } else if is_horse {
        let pace = input.map_or(Pace::Walk, pace_of);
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
    let up_m = if is_up { height_m.max(here) } else { here };
    let feet = DVec3::new(0.0, up_m, 0.0);
    let mut motion = meet(
        bike,
        (feet, DVec3::new(east, 0.0, south)),
        mass_kg,
        going,
        tick,
        toll,
    );
    let (next, water) = surface(around, motion.x, motion.z, up_m + 1.5).unwrap_or((here, None));
    let mut y = if motion == DVec3::ZERO { here } else { next };
    if flies(going.wheels) {
        y = fly(bike, (y, slope), (going.wheels, &moving), tick, toll);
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
        if let Some(peer) = tick.rider.filter(|_| !is_horse) {
            toll.thrown.push((peer, tick.index, 0.0));
        }
    }
    Some((
        DVec3::new(motion.x, y, motion.z),
        attitude(
            &around.frame,
            bike.heading_rad,
            bike.flight.nose_rad,
            bike.lean_rad,
        ),
    ))
}

/// What a bike does over ground that is at `ground_m` where it gets to and rises by `slope`
/// for each metre ahead: it leaves it, comes down on it, or goes on over it on both its wheels
/// or on one. Gives how high it is then, in metres.
fn fly(
    bike: &mut Bike,
    (ground_m, slope): (f64, f64),
    (wheels, rules): (Wheels, &BikeRules),
    tick: &Tick<'_>,
    toll: &mut Toll,
) -> f64 {
    let gear = tick.gear;
    let gravity_m_s2 = gear.nature.gravity_m_s2;
    let (at_m, met_m_s) = if !bike.flight.is_up && bike.speed_m_s.abs() < FLIES_FROM_M_S {
        // One that stands is not thrown up by who gets on it, or by what is put under it.
        bike.flight.climb_m_s = 0.0;
        (ground_m, None)
    } else {
        // It went on from where it was as the ground went down under it.
        bike.flight.step(
            tick.dt,
            tick.height_m,
            ground_m,
            gravity_m_s2,
            rules.springs_follow_m_s,
        )
    };
    let weight = tick.input.as_ref().map(weight_of).unwrap_or_default();
    let seen = (slope, bike.speed_m_s, met_m_s.is_some());
    let raised_rad = bike.flight.raised_rad;
    let spill = bike.flight.tilt(tick.dt, seen, &weight, &gear.stunts);
    toll.lift_m = bike.flight.lifted_m(rules.wheelbase_m);
    let name = match wheels {
        Wheels::DirtBike => "dirt bike",
        Wheels::Bicycle => "bicycle",
        _ => "motorcycle",
    };
    let hard = met_m_s.filter(|met| *met > rules.lands_at_m_s);
    let thrown_m_s = match (hard, spill) {
        (Some(met_m_s), _) => {
            toll.told
                .push(format!("a {name} came down at {met_m_s:.0} m/s"));
            Some(met_m_s)
        }
        (None, Some(Spill::NotOnItsWheels)) => {
            toll.told
                .push(format!("a {name} did not come down on its wheels"));
            Some(met_m_s.unwrap_or(0.0).max(bike.speed_m_s * SPILLS_AT_SHARE))
        }
        (None, Some(Spill::Over)) => {
            toll.told.push(format!("a {name} went over backwards"));
            Some(bike.speed_m_s * SPILLS_AT_SHARE)
        }
        (None, None) => None,
    };
    if thrown_m_s.is_none() {
        let put_down = raised_rad != 0.0 && bike.flight.raised_rad == 0.0 && !bike.flight.is_up;
        let wheel_m_s = if put_down {
            gear.stunts.falls_rad_s * rules.wheelbase_m
        } else {
            0.0
        };
        let met_m_s = met_m_s.unwrap_or(0.0);
        let energy_j = if met_m_s > LANDS_FROM_M_S {
            impact_energy_j(rules.mass_kg, met_m_s)
        } else if wheel_m_s > WHEEL_FROM_M_S {
            impact_energy_j(rules.mass_kg * ON_ONE_SHARE, wheel_m_s)
        } else {
            0.0
        };
        if energy_j > 0.0 {
            toll.heard.push((NoiseKind::SpringsLand, energy_j));
        }
    }
    if let Some(met_m_s) = thrown_m_s {
        toll.blows.push((-Vec3::Y, tick.crash(met_m_s)));
        bike.speed_m_s = bike.speed_m_s.min(DISMOUNT_SPEED_M_S * 0.5);
        bike.flight = Flight::default();
        if let Some(peer) = tick.rider {
            toll.thrown.push((peer, tick.index, met_m_s));
        }
    }
    at_m
}

/// How far a ride gets of the way it would go: light things it shoves on ahead, and at
/// anything else it stops.
fn meet(
    bike: &mut Bike,
    (feet, motion): (DVec3, DVec3),
    mass_kg: f64,
    going: &Going<'_>,
    tick: &Tick<'_>,
    toll: &mut Toll,
) -> DVec3 {
    let blocked = tick
        .around
        .sweep(feet, motion)
        .filter(|blocked| blocked.distance_m < motion.length());
    let Some(blocked) = blocked else {
        return motion;
    };
    let along = motion.normalize_or(DVec3::ZERO);
    // A loose thing much lighter than the bike is shoved
    // on ahead and the bike rides on, a little slower.
    if let Some((distance_m, prop)) =
        going.shoved(tick, (feet, motion), blocked.distance_m, mass_kg)
    {
        let shoved_kg = f64::from(prop.mass_kg);
        let sent_m_s = (bike.speed_m_s * SHOVE_AHEAD_SHARE).max(SHOVE_LEAST_M_S);
        let push = tick.around.frame.direction_to_world(along) * (sent_m_s * shoved_kg);
        toll.shoved.push((prop.body, push));
        bike.speed_m_s *= mass_kg / (mass_kg + shoved_kg);
        return along * (distance_m - STOPS_SHORT_M).max(0.0);
    }
    // Into a wall: the bike stops and the rider feels it. A horse
    // stops of itself.
    let hit = bike.speed_m_s;
    toll.blows.push((-Vec3::Z, tick.crash(hit)));
    bike.speed_m_s = 0.0;
    let is_horse = going.wheels == Wheels::Hooves;
    if let Some(peer) = tick.rider.filter(|_| hit > THROWS_RIDER_M_S && !is_horse) {
        toll.thrown.push((peer, usize::MAX, hit));
    }
    along * (blocked.distance_m - STOPS_SHORT_M).max(0.0)
}

/// Moves a horse in the middle of a jump by one tick, in which it rose by `rose_m` metres. It
/// goes on as it left the ground.
pub(super) fn leap(
    horse: &mut Bike,
    leap: &mut Leap,
    rose_m: f64,
    tick: &Tick<'_>,
) -> Option<Placed> {
    let (around, height_m) = (tick.around, tick.height_m);
    let (under, _) = surface(around, 0.0, 0.0, height_m + 1.0)?;
    let mut motion = heading_vector(horse.heading_rad) * (horse.speed_m_s * tick.dt);
    let feet = DVec3::new(0.0, height_m, 0.0);
    let blocked = around
        .sweep(feet, motion)
        .filter(|blocked| blocked.distance_m < motion.length());
    if let Some(blocked) = blocked {
        horse.speed_m_s = 0.0;
        motion = motion.normalize_or(DVec3::ZERO) * (blocked.distance_m - STOPS_SHORT_M).max(0.0);
    }
    let up_m = height_m + rose_m;
    let next =
        surface(around, motion.x, motion.z, up_m.max(under) + 0.5).map_or(under, |(next, _)| next);
    if up_m <= next {
        leap.land(&tick.gear.horse);
    }
    Some((
        DVec3::new(motion.x, up_m.max(next), motion.z),
        attitude(&around.frame, horse.heading_rad, 0.0, 0.0),
    ))
}
