//! How boats, boards and the submersible move on and under the water.

use super::kind::Craft;
use super::step::{Placed, Tick, Toll};
use super::walls::Hull;
use super::{attitude, in_own_axes, place_of};
use crate::play::lead::{boat_controls, dinghy_controls, motor_boat_controls, sub_controls};
use crate::play::server::decks::bumps_up_to_m;
use crate::play::server::surf::{SurfMap, thick_m};
use crate::play::server::weather::wind_of;
use ow_character::Surroundings;
use ow_character::heading_vector;
use ow_math::{DVec3, Vec3};
use ow_ocean::SurfRules;
use ow_session::{Appearance, StandIn};
use ow_vehicles::{Boat, BoatControls, Dinghy, DinghyControls, Sub, SubControls};

/// How much of the slope of the water under it a boat's hull takes on.
const HULL_FOLLOWS: f64 = 0.8;
/// The share of the mast's height at which the wind counts for the sail.
const SAIL_AT_SHARE: f64 = 0.45;
/// A hull that meets something slower than this only stops or slides along
/// it, in metres per second. Faster throws whoever is at the helm about.
const HULL_BUMP_M_S: f64 = 3.0;
/// From how far to either side of level on the engine of a boat counts as tilted.
const TRIMMED_FROM: f64 = 0.3;

/// How fast the middle of the strongest waterspout turns a hull, in radians a second.
const SPOUT_TURNS_RAD_S: f64 = 2.2;
/// How often it deals a hull a blow, in seconds, and how hard, in metres per second lost at
/// once.
const SPOUT_BLOWS_S: f64 = 0.8;
const SPOUT_BLOW_M_S: f64 = 6.0;
/// How hard whoever is thrown off a light craft by one meets the sea, in metres per second.
const SPOUT_THROWS_M_S: f64 = 4.0;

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

/// The breakers a hull rides over.
pub(super) struct Breakers<'a> {
    pub(super) rules: &'a SurfRules,
    pub(super) map: &'a SurfMap,
}

/// The water under a hull.
#[derive(Clone, Copy)]
struct Water {
    /// How high its surface is and its bed, in metres.
    level_m: f64,
    bottom_m: f64,
}

/// A hull that has been moved through the water and has not met anything yet.
struct Afloat<'a> {
    boat: &'a mut Boat,
    heel_rad: f64,
    /// How high its bow stands by its own speed, in radians.
    bow_up_rad: f64,
    hull: Hull,
    draught_m: f64,
}

/// Moves what lies on the water by one tick. Nothing where the world under it has not arrived.
pub(super) fn step(
    craft: &mut Craft,
    tick: &Tick<'_>,
    breakers: &Breakers<'_>,
    look: Option<&mut Appearance>,
    toll: &mut Toll,
) -> Option<Placed> {
    let (around, surf, at) = (tick.around, breakers.rules, tick.place);
    let bottom_m = around.ground.height_m(at.latitude_rad, at.longitude_rad)?;
    // A breaker that comes in lifts it and lets it down.
    let (surf_east, surf_north) = breakers.map.of(at);
    let (along_m, _) = surf.along_across_m(surf_east, surf_north);
    let deep_m = around.ocean.level_m() - bottom_m;
    let half_m = f64::from(thick_m(surf.face_m(deep_m))) * 0.5;
    let (lifted_m, rises) = surf.lifts(along_m, deep_m, half_m, around.seconds);
    let level_m = lifted_m
        + around
            .water_m(0.0, 0.0)
            .unwrap_or_else(|| around.ocean.level_m());
    let faced_rad = craft.heading_rad();
    let is_light = !matches!(craft, Craft::Boat(_));
    let Afloat {
        boat,
        heel_rad,
        bow_up_rad,
        hull,
        draught_m,
    } = drive(craft, tick, Water { level_m, bottom_m }, look, toll)?;
    // An empty one lies to its anchor in a current.
    if tick.input.is_some() {
        boat.position += around.current_m_s(0.0, 0.0) * tick.dt;
    }
    if let Some(share) = around.inflow.in_spout(at) {
        in_a_spout(boat, tick, (share, is_light), toll);
    }
    // The middle of the hull, which sits its draught deep.
    let raised_m = hull.height_m * 0.5 - draught_m;
    let middle = DVec3::new(0.0, level_m + raised_m, 0.0);
    if hull.cannot_turn(around, middle, (faced_rad, boat.heading_rad), None) {
        boat.heading_rad = faced_rad;
    }
    let motion = DVec3::new(boat.position.x, 0.0, boat.position.z);
    if let Some(met) = hull.against_walls(around, middle, boat.heading_rad, motion, None) {
        boat.position.x = met.moved.x;
        boat.position.z = met.moved.z;
        let into_m_s = -boat.velocity().dot(met.normal);
        boat.stop_against(met.normal);
        if into_m_s > HULL_BUMP_M_S {
            toll.blows.push((
                in_own_axes(boat.heading_rad, -met.normal),
                tick.crash(into_m_s),
            ));
            toll.told
                .push(format!("a boat ran into something at {into_m_s:.0} m/s"));
            if let Some(peer) = tick.rider {
                toll.thrown.push((peer, usize::MAX, into_m_s));
            }
        }
    }
    // The hull lies on the water, which is steeper than a
    // hull that spans several metres of it.
    let (east, north) = crate::sea::sea_map(at);
    let (east, north) = around.ocean.slope_over(east, north, around.seconds, deep_m);
    let (toward_east, toward_north) = surf.toward();
    let (east, north) = (east + toward_east * rises, north + toward_north * rises);
    let (sin, cos) = boat.heading_rad.sin_cos();
    let pitch = (HULL_FOLLOWS * (east * sin + north * cos)).atan() + bow_up_rad;
    let bank = -(HULL_FOLLOWS * (east * cos - north * sin)).atan();
    Some((
        boat.position,
        attitude(&around.frame, boat.heading_rad, pitch, bank + heel_rad),
    ))
}

/// What the middle of a waterspout does to a hull in a tick, as strong as `share` of the
/// strongest: turns it round, batters it and throws the rider off a light one.
fn in_a_spout(boat: &mut Boat, tick: &Tick<'_>, (share, is_light): (f64, bool), toll: &mut Toll) {
    boat.heading_rad += SPOUT_TURNS_RAD_S * share * tick.dt;
    // Once in so many seconds.
    let blows = |at_s: f64| (at_s / SPOUT_BLOWS_S).floor();
    if blows(tick.around.seconds) <= blows(tick.around.seconds - tick.dt) {
        return;
    }
    let side = if blows(tick.around.seconds) % 2.0 == 0.0 {
        1.0
    } else {
        -1.0
    };
    let blow = tick.crash(SPOUT_BLOW_M_S * share);
    toll.blows.push((Vec3::new(side, 0.0, 0.3), blow));
    let Some(peer) = tick.rider else {
        return;
    };
    if is_light {
        toll.thrown.push((peer, tick.index, SPOUT_THROWS_M_S));
        toll.told
            .push("a waterspout threw a rider off a craft".to_owned());
    } else {
        toll.said
            .push((peer, "The waterspout has the boat! Steer out of it"));
    }
}

/// Moves a hull through the water by its own rules and whoever steers it.
fn drive<'a>(
    craft: &'a mut Craft,
    tick: &Tick<'_>,
    water: Water,
    look: Option<&mut Appearance>,
    toll: &mut Toll,
) -> Option<Afloat<'a>> {
    let &Tick { dt, gear, .. } = tick;
    let input = tick.input.as_ref();
    let Water { level_m, bottom_m } = water;
    let deep_m = level_m - bottom_m;
    let from = DVec3::new(0.0, tick.height_m, 0.0);
    // Nobody holds an empty one against the wind: it
    // lies to its anchor, or its sail lies in the water.
    let wind_at = |mast_m: f64| match input {
        Some(_) => wind_of(tick.weather, mast_m * SAIL_AT_SHARE),
        None => DVec3::ZERO,
    };
    let steered = input.map_or(BoatControls::default(), boat_controls);
    let sailed = input.map_or(DinghyControls::default(), dinghy_controls);
    let is_kayak = matches!(craft, Craft::Kayak(_));
    Some(match craft {
        Craft::Dinghy(dinghy) => {
            let rules = &gear.dinghy;
            dinghy.hull.position = from;
            dinghy.step(dt, rules, &sailed, wind_at(rules.mast_m), level_m, deep_m);
            Afloat {
                boat: &mut dinghy.hull,
                heel_rad: dinghy.heel_rad,
                bow_up_rad: 0.0,
                hull: Hull {
                    length_m: rules.length_m,
                    width_m: rules.width_m,
                    height_m: rules.height_m,
                },
                draught_m: rules.draught_m,
            }
        }
        Craft::Windsurfer(surfer) => {
            let rules = &gear.windsurfer;
            surfer.board.hull.position = from;
            // The sail lies on the water until somebody pulls it up.
            if let Some(Appearance::Figure { kind, .. }) = look {
                *kind = if input.is_some() {
                    StandIn::WindBoardSailed
                } else {
                    StandIn::WindBoard
                };
            }
            surfer.step(dt, rules, &sailed, wind_at(rules.mast_m), level_m, deep_m);
            let Dinghy { hull, heel_rad } = &mut surfer.board;
            Afloat {
                boat: hull,
                heel_rad: *heel_rad,
                bow_up_rad: 0.0,
                hull: Hull {
                    length_m: rules.length_m,
                    width_m: rules.width_m,
                    height_m: rules.height_m,
                },
                draught_m: rules.draught_m,
            }
        }
        Craft::JetSki(ski) => {
            let rules = &gear.jet_ski;
            if !tick.is_dry {
                toll.power_w = ski.power_w(&steered, rules);
            }
            ski.hull.position = from;
            ski.step(dt, rules, &steered, level_m, deep_m);
            Afloat {
                boat: &mut ski.hull,
                heel_rad: ski.lean_rad,
                bow_up_rad: 0.0,
                hull: Hull {
                    length_m: rules.length_m,
                    width_m: rules.width_m,
                    height_m: rules.height_m,
                },
                draught_m: rules.draught_m,
            }
        }
        Craft::Paddleboard(board) | Craft::Kayak(board) => {
            let rules = if is_kayak {
                &gear.kayak.moving()
            } else {
                &gear.paddleboard
            };
            board.hull.position = from;
            board.step(dt, rules, &steered, level_m, deep_m);
            Afloat {
                boat: &mut board.hull,
                heel_rad: board.tips_rad,
                bow_up_rad: 0.0,
                hull: Hull {
                    length_m: rules.length_m,
                    width_m: rules.width_m,
                    height_m: rules.height_m,
                },
                draught_m: rules.draught_m,
            }
        }
        Craft::Boat(boat) => {
            let rules = &gear.boat;
            if !tick.is_dry {
                toll.power_w = boat.power_w(&steered, rules);
            }
            boat.position = from;
            let was = trim_words(boat.trim);
            if input.is_none() {
                // Whoever takes the helm next finds the engine level.
                boat.trim = 0.0;
            }
            let steered = input.map_or(BoatControls::default(), motor_boat_controls);
            boat.step(dt, rules, &steered, level_m, deep_m);
            let words = trim_words(boat.trim);
            if words != was {
                toll.said.extend(tick.rider.map(|peer| (peer, words)));
            }
            Afloat {
                bow_up_rad: boat.bow_up_rad(),
                heel_rad: boat.heel_rad,
                boat,
                hull: Hull {
                    length_m: rules.length_m,
                    width_m: rules.width_m,
                    height_m: bumps_up_to_m(tick.made),
                },
                draught_m: rules.draught_m,
            }
        }
        _ => return None,
    })
}

/// Moves the submersible by one tick. Nothing where the world under it has not arrived.
pub(super) fn dive(sub: &mut Sub, tick: &Tick<'_>, toll: &mut Toll) -> Option<Placed> {
    let (around, at, rules) = (tick.around, tick.place, &tick.gear.sub);
    sub.position = DVec3::new(0.0, tick.height_m, 0.0);
    let bottom = around.ground.height_m(at.latitude_rad, at.longitude_rad)?;
    let level = around.ocean.level_m();
    let controls = tick
        .input
        .as_ref()
        .map_or(SubControls::default(), sub_controls);
    // The floor ahead, so it does not nose into a slope.
    let ahead = heading_vector(sub.heading_rad) * (rules.length_m * 0.5);
    let nose = place_of(&around.frame, DVec3::new(ahead.x, 0.0, ahead.z));
    let floor = around
        .ground
        .height_m(nose.latitude_rad, nose.longitude_rad)
        .map_or(bottom, |ahead| ahead.max(bottom));
    let (was_down, was_up) = (sub.on_bottom, sub.surfaced);
    let faced_rad = sub.heading_rad;
    sub.step(tick.dt, rules, &controls, level, floor);
    let hull = Hull {
        length_m: rules.length_m,
        width_m: rules.width_m,
        height_m: rules.height_m,
    };
    let middle = DVec3::new(0.0, sub.position.y, 0.0);
    if hull.cannot_turn(around, middle, (faced_rad, sub.heading_rad), None) {
        sub.heading_rad = faced_rad;
    }
    let motion = DVec3::new(sub.position.x, 0.0, sub.position.z);
    if let Some(met) = hull.against_walls(around, middle, sub.heading_rad, motion, None) {
        sub.position.x = met.moved.x;
        sub.position.z = met.moved.z;
        sub.stop_against(met.normal);
    }
    if sub.on_bottom && !was_down && !sub.surfaced {
        toll.told.push(format!(
            "the submersible settled on the sea floor, {:.0} m down",
            sub.depth_m(level)
        ));
    } else if sub.surfaced && !was_up {
        toll.told
            .push("the submersible came up to the surface".to_owned());
    }
    Some((
        sub.position,
        attitude(&around.frame, sub.heading_rad, 0.0, 0.0),
    ))
}
