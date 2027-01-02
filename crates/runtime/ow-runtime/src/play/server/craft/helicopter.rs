//! How the helicopter moves, and what it breaks on.

use super::kind::Craft;
use super::step::{Placed, Tick, Toll};
use super::walls::{Hull, against_walls_but};
use super::{
    PLANE_BUMP_M_S, RUNWAY_NORMAL_Y, attitude, height_above, in_own_axes, landed, surface,
};
use crate::play::lead::helicopter_controls;
use crate::play::server::Around;
use crate::play::server::parts::Wear;
use crate::play::server::weather::{whirl_of, wind_of};
use ow_character::Surroundings;
use ow_flight::{
    Helicopter, HelicopterControls, HelicopterMake, HelicopterReport, HelicopterRules,
};
use ow_math::{DVec3, Vec3};
use ow_port_physics::Shape;
use ow_session::{Appearance, StandIn};
use ow_vehicles::helicopter_part;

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

/// Half the height of what is swept for the cabin of a heavy one, in metres, half its length
/// as a share of the whole helicopter's, and how much what it meets may face up or down to be a
/// wall.
const CABIN_HALF_TALL_M: f32 = 0.8;
const CABIN_HALF_SHARE: f32 = 0.24;
const WALL_LEANS: f32 = 0.7;

/// How a helicopter came out of its flight in this tick, before it met anything.
struct Flown {
    make: HelicopterMake,
    /// Where it was, in its local frame, in metres.
    from: DVec3,
    report: HelicopterReport,
    was_flying: bool,
    /// Whether its rotor was turning.
    was_turning: bool,
    is_on_water: bool,
}

/// Moves a helicopter by one tick. Nothing while it stands still, and where the world under it
/// has not arrived.
pub(super) fn step(
    craft: &mut Craft,
    tick: &Tick<'_>,
    wear: &mut Wear,
    look: Option<&mut Appearance>,
    toll: &mut Toll,
) -> Option<Placed> {
    let Craft::Helicopter {
        machine,
        make,
        on_ground,
        wrecked,
    } = craft
    else {
        return None;
    };
    if tick.rider.is_none()
        && *on_ground
        && machine.rotor_share <= 0.0
        && machine.flyer.velocity == DVec3::ZERO
    {
        // It stands where it was left. The roof under it need
        // not be here to hold it.
        return None;
    }
    let &Tick {
        dt,
        around,
        gear,
        height_m,
        ..
    } = tick;
    let make = *make;
    let mut rules = gear.helicopter_of(make);
    // What hangs under it is lifted with it.
    rules.mass_kg += tick.slung_kg;
    let from = DVec3::new(0.0, height_m, 0.0);
    machine.flyer.position = from;
    let under = surface(around, 0.0, 0.0, height_m + 2.0);
    if under.is_none() && *on_ground {
        return None;
    }
    let water = under.and_then(|(_, water)| water);
    let rest = under.map(|(ground, water)| water.unwrap_or(ground) + rules.gear_height_m);
    let wind = wind_of(tick.weather, height_above(under, height_m));
    let mut controls = match tick.input {
        // One that has come down with nothing in its tank
        // stays down.
        Some(input) if !*wrecked && !(tick.is_dry && *on_ground) => helicopter_controls(&input),
        // Nobody at the controls: the engine stops.
        _ => HelicopterControls::default(),
    };
    gear.wear_rotors(&mut controls, *on_ground);
    let was_flying = !*on_ground;
    let was_turning = machine.rotor_share > ROTOR_TURNS_SHARE;
    let wind = if *on_ground { DVec3::ZERO } else { wind };
    let air = gear.nature.aloft(wind, height_m);
    let report = machine.step(dt, &rules, &controls, &air, rest);
    if controls.engine {
        // Running light it still turns its blades.
        toll.power_w = (report.power_share.min(1.0) * rules.power_w).max(rules.profile_power_w);
    }
    *on_ground = report.on_ground;
    if !*on_ground {
        machine.whirled(dt, whirl_of(tick.weather));
    }
    let flown = Flown {
        make,
        from,
        report,
        was_flying,
        was_turning,
        is_on_water: water.is_some(),
    };
    let broken = meet(machine, *wrecked, &flown, tick, wear, toll);
    if let Some((how, felt_m_s)) = broken.filter(|_| !*wrecked) {
        *wrecked = true;
        machine.rotor_share = 0.0;
        machine.flyer.velocity = DVec3::ZERO;
        toll.told.push(format!("a helicopter {how}"));
        if let Some(peer) = tick.rider {
            toll.thrown.push((peer, tick.index, felt_m_s));
        }
    }
    let turns = machine.rotor_share > ROTOR_TURNS_SHARE;
    if let Some(Appearance::Figure { kind, .. }) = look {
        let wanted = running(make, turns);
        if *kind != wanted {
            *kind = wanted;
        }
    }
    let flyer = &machine.flyer;
    Some((
        flyer.position,
        attitude(
            &around.frame,
            flyer.heading_rad,
            flyer.pitch_rad,
            flyer.bank_rad,
        ),
    ))
}

/// Stops a helicopter at a wall or sets it down. Says how it broke, if it did, and how fast
/// what its rider feels of that is, in metres per second.
fn meet(
    machine: &mut Helicopter,
    wrecked: bool,
    flown: &Flown,
    tick: &Tick<'_>,
    wear: &mut Wear,
    toll: &mut Toll,
) -> Option<(String, f64)> {
    let (around, rules) = (tick.around, &tick.gear.helicopter_of(flown.make));
    let (from, report) = (flown.from, &flown.report);
    let motion = machine.flyer.position - from;
    let feet = from - DVec3::new(0.0, rules.gear_height_m, 0.0);
    let speed = machine.flyer.velocity.length();
    let heading_rad = machine.flyer.heading_rad;
    let mut broken = None;
    let stopped = against_walls_but(around, feet, motion, tick.light)
        .map(|met| met.moved)
        .or_else(|| {
            let strikes = flown.make == HelicopterMake::Heavy
                && cabin_strikes(tick, rules, from, heading_rad, motion);
            strikes.then_some(DVec3::ZERO)
        });
    if let Some(moved) = stopped {
        let towards = in_own_axes(heading_rad, machine.flyer.velocity);
        toll.blows.push((towards, tick.crash(speed)));
        machine.flyer.position = from + moved;
        machine.flyer.velocity = DVec3::new(0.0, machine.flyer.velocity.y.min(0.0), 0.0);
        if speed > PLANE_BUMP_M_S {
            broken = Some((format!("hit a wall at {speed:.0} m/s"), speed));
        }
    }
    if flown.was_turning && !wrecked && rotor_strikes(around, rules, from, heading_rad, motion) {
        machine.flyer.position = from;
        machine.flyer.velocity = DVec3::ZERO;
        wear.torn(helicopter_part::ROTOR, &tick.gear.parts, &mut toll.off);
        broken = Some((
            "put its rotor into something".to_owned(),
            speed.max(ROTOR_STRUCK_M_S),
        ));
    }
    if let Some(sink) = report.touchdown_m_s.filter(|_| !wrecked) {
        toll.blows.push(landed(sink, rules.safe_touchdown_m_s));
    }
    if report.on_ground && broken.is_none() {
        let level = around
            .ground(0.0, 0.0, tick.height_m + 2.0)
            .map_or(1.0, |ground| ground.normal.y);
        if flown.is_on_water {
            broken = Some(("came down in the water".to_owned(), 0.0));
        } else if let Some(sink) = report
            .touchdown_m_s
            .filter(|sink| *sink > rules.safe_touchdown_m_s)
        {
            broken = Some((format!("came down at {sink:.0} m/s"), sink));
        } else if flown.was_flying && level < RUNWAY_NORMAL_Y {
            broken = Some(("tipped over on a slope".to_owned(), speed));
        }
    }
    broken
}

/// The figure of a helicopter whose rotor turns, or stands still.
pub(in crate::play::server) fn running(make: HelicopterMake, turns: bool) -> StandIn {
    match (make, turns) {
        (HelicopterMake::Light, true) => StandIn::HelicopterRunning,
        (HelicopterMake::Light, false) => StandIn::Helicopter,
        (HelicopterMake::Heavy, true) => StandIn::HeavyHelicopterRunning,
        (HelicopterMake::Heavy, false) => StandIn::HeavyHelicopter,
    }
}

/// Whether the cabin of a heavy helicopter, which is much wider and longer than a person,
/// meets something solid as it moves by `motion`.
fn cabin_strikes(
    tick: &Tick<'_>,
    rules: &HelicopterRules,
    from: DVec3,
    heading_rad: f64,
    motion: DVec3,
) -> bool {
    if motion.length() < tick.dt {
        return false;
    }
    let cabin = Shape::Cuboid {
        half_extents_m: Vec3::new(
            rules.width_m as f32 * 0.45,
            CABIN_HALF_TALL_M,
            rules.length_m as f32 * CABIN_HALF_SHARE,
        ),
    };
    let rotation = Hull::rotation(&tick.around.frame, heading_rad);
    tick.around
        .sweep_shape(&cabin, from, rotation, motion)
        .is_some_and(|(met, body)| {
            !tick.light.contains(&body)
                && motion.dot(met.normal.as_dvec3()) < 0.0
                && met.normal.y.abs() < WALL_LEANS
        })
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
