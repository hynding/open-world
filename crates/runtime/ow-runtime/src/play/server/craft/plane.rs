//! How the aeroplane, the seaplane and the jet move, and what becomes of them when they hit something.

use super::kind::Craft;
use super::rigging::{show, shown};
use super::step::{Placed, Tick, Toll};
use super::walls::{Hull, against_walls_but};
use super::{
    PLANE_BUMP_M_S, RUNWAY_NORMAL_Y, attitude, height_above, in_own_axes, landed, surface,
};
use crate::play::lead::plane_controls;
use crate::play::server::Around;
use crate::play::server::parts::Wear;
use crate::play::server::weather::wind_of;
use ow_character::Surroundings;
use ow_entity::{Entity, World};
use ow_flight::{FlightControls, FlightReport, Flyer, PlaneMake, PlaneRules, Rigging};
use ow_math::{DVec3, Vec3};
use ow_port_physics::Shape;
use ow_session::Rigged;
use ow_sound::NoiseKind;
use ow_vehicles::{Parts, plane_part};

/// A bank steeper than this wrecks an aeroplane that lands with it, in radians.
const LANDING_BANK_RAD: f64 = 0.45;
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
const JET_TIP_UP_M: f64 = -0.2;
const TIP_HALF_M: Vec3 = Vec3::new(1.0, 0.08, 0.5);
/// What the nose of a jet is taken for when it runs into something: where its middle is, as a
/// share of the length ahead of the balance point, and half its size, in metres.
const JET_NOSE_AHEAD_SHARE: f64 = 0.4;
const JET_NOSE_HALF_M: Vec3 = Vec3::new(0.55, 0.45, 0.8);
/// How much what it meets may face up or down to be a wall.
const WALL_LEANS: f32 = 0.7;
/// The share of a car's strength that coming down on its belly costs a jet.
const BELLY_COSTS: f64 = 0.08;
/// The wheels of an aeroplane that comes down faster than the first of these and goes faster than
/// the second are heard to meet the runway, in metres per second.
const CHIRPS_FROM_M_S: (f64, f64) = (0.25, 12.0);
/// Below this speed an aeroplane that nobody flies stands, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.5;
/// How far an aeroplane without its nose wheel stands on its nose, in radians.
const ON_ITS_NOSE_RAD: f64 = 0.17;
/// How far one without the wheel under a wing leans that way, in radians.
const ON_ITS_WING_RAD: f64 = 0.14;

/// How an aeroplane came out of its flight in this tick, before it met anything.
struct Flown<'a> {
    rules: &'a PlaneRules,
    /// Where it was, in its local frame, in metres.
    from: DVec3,
    report: FlightReport,
    /// How far it was banked before, in radians.
    banked_rad: f64,
    was_flying: bool,
    /// The upward part of what the ground faces: 1 for level ground.
    level: f32,
    is_on_water: bool,
    make: PlaneMake,
    /// How high it stands on its wheels as they are, in metres.
    stands_m: f64,
    /// Whether its wheels were down far enough to stand on.
    on_wheels: bool,
}

/// Moves an aeroplane by one tick. Nothing where the world under it has not arrived.
pub(super) fn step(
    craft: &mut Craft,
    tick: &Tick<'_>,
    wear: &mut Wear,
    (world, entity): (&mut World, Entity),
    toll: &mut Toll,
) -> Option<Placed> {
    let Craft::Plane {
        flyer,
        make,
        rigging,
        throttle,
        on_ground,
        wrecked,
    } = craft
    else {
        return None;
    };
    let &Tick {
        dt,
        around,
        gear,
        height_m,
        ..
    } = tick;
    let make = *make;
    let plane = gear.plane_of(make);
    flyer.position = DVec3::new(0.0, height_m, 0.0);
    let under = surface(around, 0.0, 0.0, height_m + 2.0);
    if under.is_none() && *on_ground {
        // The world here has not arrived: hold still. In
        // the air it flies on over whatever comes.
        return None;
    }
    let water = under.and_then(|(_, water)| water);
    let level = around
        .ground(0.0, 0.0, height_m + 2.0)
        .map_or(1.0, |ground| ground.normal.y);
    let wind_aloft = wind_of(tick.weather, height_above(under, height_m));
    let mut controls = FlightControls::default();
    match tick.input {
        Some(input) if !*wrecked => {
            controls = plane_controls(&input, &gear.steady, throttle, dt);
        }
        _ => {
            // Nobody at the controls: the engine idles and,
            // on the ground, the brakes are on.
            *throttle = 0.0;
            controls.brake = 1.0;
        }
    }
    let airspeed_m_s = (flyer.velocity - wind_aloft).length();
    gear.rig(rigging, make, (airspeed_m_s, controls.throttle), dt);
    controls.throttle = rigging.runs;
    let stands_m = gear.stands_m(make, rigging);
    let rest = under.map(|(ground, water)| water.unwrap_or(ground) + stands_m);
    let mut wing = gear.wing_of(make, rigging, water.is_some());
    let is_flown = tick.input.is_some() && !*wrecked && !tick.is_dry;
    let rigged = Rigged {
        runs: make == PlaneMake::Jet && is_flown,
        ..shown(rigging, make)
    };
    show(world, entity, rigged);
    gear.wear_wing(&mut wing, &mut controls, *on_ground);
    toll.power_w = rigging.runs * wing.power_w;
    let banked_rad = flyer.bank_rad.abs();
    let was_flying = !*on_ground;
    // A parked aeroplane is held by its brakes; the
    // wind is felt once it flies.
    let wind = if *on_ground { DVec3::ZERO } else { wind_aloft };
    let air = gear.nature.aloft(wind, height_m);
    let report = flyer.step(dt, &wing, &controls, &air, rest);
    *on_ground = report.on_ground;
    let flown = Flown {
        rules: &plane,
        from: DVec3::new(0.0, height_m, 0.0),
        report,
        banked_rad,
        was_flying,
        level,
        is_on_water: water.is_some(),
        make,
        stands_m,
        on_wheels: rigging.carries(),
    };
    meet(flyer, rigging, wrecked, &flown, tick, toll);
    if tick.rider.is_some() && flyer.velocity.length() > TIP_FROM_M_S {
        strike_wings(flyer, &flown, tick, wear, toll);
    }
    let is_left = tick.rider.is_none()
        && *on_ground
        && !make.floats()
        && rigging.carries()
        && flyer.velocity.length() < STANDS_BELOW_M_S;
    let (dips, leans) = if is_left {
        stands_on(wear.parts())
    } else {
        (0.0, 0.0)
    };
    Some((
        flyer.position,
        attitude(
            &around.frame,
            flyer.heading_rad,
            flyer.pitch_rad + dips,
            flyer.bank_rad + leans,
        ),
    ))
}

/// Stops an aeroplane at a wall or sets it down, and wrecks it when that is more than it bears.
fn meet(
    flyer: &mut Flyer,
    rigging: &mut Rigging,
    wrecked: &mut bool,
    flown: &Flown<'_>,
    tick: &Tick<'_>,
    toll: &mut Toll,
) {
    let (plane, from, report) = (flown.rules, flown.from, &flown.report);
    // A person's body where the cabin is stands for the
    // whole aeroplane.
    let feet = from - DVec3::new(0.0, flown.stands_m, 0.0);
    let motion = flyer.position - from;
    let stopped = against_walls_but(tick.around, feet, motion, tick.light)
        .map(|met| met.moved)
        .or_else(|| nose_strikes(flyer, flown, tick, motion).then_some(DVec3::ZERO));
    if let Some(moved) = stopped {
        flyer.position = from + moved;
        let speed = flyer.velocity.length();
        let towards = in_own_axes(flyer.heading_rad, flyer.velocity);
        toll.blows.push((towards, tick.crash(speed)));
        if speed > PLANE_BUMP_M_S && !*wrecked {
            *wrecked = true;
            toll.told
                .push(format!("an aeroplane hit a wall at {speed:.0} m/s"));
            if let Some(peer) = tick.rider {
                toll.thrown.push((peer, tick.index, speed));
            }
        }
        flyer.velocity = DVec3::new(0.0, flyer.velocity.y.min(0.0), 0.0);
        return;
    }
    // Wheels may meet the ground and leave it again within one step.
    let met = report.on_ground || report.touchdown_m_s.is_some();
    if !met || *wrecked {
        return;
    }
    if let Some(sink) = report.touchdown_m_s {
        toll.blows.push(landed(sink, plane.safe_touchdown_m_s));
    }
    let hard = report
        .touchdown_m_s
        .is_some_and(|sink| sink > plane.safe_touchdown_m_s * BREAKS_UP_TIMES);
    let ditched = flown.is_on_water && !flown.make.floats();
    let sink = report.touchdown_m_s.unwrap_or(0.0);
    let speed = flyer.velocity.length();
    if !(flown.on_wheels || hard || ditched) {
        // It slides on its belly until it lies still, and whoever is in it is none the worse.
        *wrecked = true;
        rigging.wheels = false;
        toll.blows.push((-Vec3::Y, BELLY_COSTS));
        toll.told.push(format!(
            "an aeroplane came down on its belly at {speed:.0} m/s"
        ));
        return;
    }
    if flown.on_wheels && !flown.is_on_water {
        let (sinks_m_s, goes_m_s) = CHIRPS_FROM_M_S;
        if sink > sinks_m_s && speed > goes_m_s {
            toll.heard.push((NoiseKind::TyreChirp, 0.0));
        }
    }
    // The bed of the sea is not what floats come down on.
    let level = if flown.is_on_water { 1.0 } else { flown.level };
    let bad_ground =
        flown.was_flying && (flown.banked_rad > LANDING_BANK_RAD || level < RUNWAY_NORMAL_Y);
    if !(hard || ditched || bad_ground) {
        return;
    }
    *wrecked = true;
    toll.told.push(if ditched {
        format!("an aeroplane ran into the water at {speed:.0} m/s")
    } else if hard {
        format!("an aeroplane came down at {sink:.0} m/s, going {speed:.0} m/s")
    } else {
        format!("an aeroplane tipped over at {speed:.0} m/s")
    });
    // It digs in with its nose.
    toll.blows.push((-Vec3::Z, tick.crash(speed * DIGS_IN)));
    flyer.velocity = DVec3::ZERO;
    if let Some(peer) = tick.rider {
        // They feel what it loses at once, not the sliding after.
        let felt_m_s = sink.hypot(speed * DIGS_IN);
        toll.thrown
            .push((peer, tick.index, if ditched { 0.0 } else { felt_m_s }));
    }
}

/// Tears off a wing that an aeroplane puts into something.
fn strike_wings(
    flyer: &mut Flyer,
    flown: &Flown<'_>,
    tick: &Tick<'_>,
    wear: &mut Wear,
    toll: &mut Toll,
) {
    let from = flown.from;
    let motion = flyer.position - from;
    for (part, side) in [(plane_part::LEFT_WING, -1.0), (plane_part::RIGHT_WING, 1.0)] {
        let is_on = !wear.parts().is_off(part);
        if is_on && tip_strikes(tick.around, flown, flyer, side, motion) {
            wear.torn(part, &tick.gear.parts, &mut toll.off);
            // It is swung round and held back by that wing.
            flyer.heading_rad += side * TIP_SWINGS_RAD;
            flyer.velocity *= 1.0 - TIP_SLOWS;
            toll.told
                .push("an aeroplane struck something with a wing".to_owned());
        }
    }
}

/// Whether the outer piece of a wing, the right one for a `side` of 1 and the left one for
/// -1, meets something solid as the aeroplane moves by `motion`.
fn tip_strikes(
    around: &Around<'_>,
    flown: &Flown<'_>,
    flyer: &Flyer,
    side: f64,
    motion: DVec3,
) -> bool {
    let (_, top, right) = flyer.axes();
    let up_m = if flown.make == PlaneMake::Jet {
        JET_TIP_UP_M
    } else {
        TIP_UP_M
    };
    let out_m = flown.rules.span_m * 0.5 * TIP_OUT_SHARE;
    let tip = flown.from + right * (side * out_m) + top * up_m;
    let shape = Shape::Cuboid {
        half_extents_m: TIP_HALF_M,
    };
    let rotation = Hull::rotation(&around.frame, flyer.heading_rad);
    around
        .sweep_shape(&shape, tip, rotation, motion)
        .is_some_and(|(met, _)| motion.dot(met.normal.as_dvec3()) < 0.0)
}

/// Whether the nose of a jet, which is far ahead of the rest of it, meets something solid.
fn nose_strikes(flyer: &Flyer, flown: &Flown<'_>, tick: &Tick<'_>, motion: DVec3) -> bool {
    if flown.make != PlaneMake::Jet || motion.length() < tick.dt {
        return false;
    }
    let (ahead, ..) = flyer.axes();
    let nose = flown.from + ahead * (flown.rules.length_m * JET_NOSE_AHEAD_SHARE);
    let shape = Shape::Cuboid {
        half_extents_m: JET_NOSE_HALF_M,
    };
    let rotation = Hull::rotation(&tick.around.frame, flyer.heading_rad);
    tick.around
        .sweep_shape(&shape, nose, rotation, motion)
        .is_some_and(|(met, body)| {
            !tick.light.contains(&body)
                && motion.dot(met.normal.as_dvec3()) < 0.0
                && met.normal.y.abs() < WALL_LEANS
        })
}

/// How far an aeroplane that stands on what is left of its wheels is pitched and banked, in
/// radians.
fn stands_on(parts: Parts) -> (f64, f64) {
    let gone = |part: usize| f64::from(u8::from(parts.is_off(part)));
    (
        -ON_ITS_NOSE_RAD * gone(plane_part::NOSE_GEAR),
        ON_ITS_WING_RAD * (gone(plane_part::RIGHT_GEAR) - gone(plane_part::LEFT_GEAR)),
    )
}
