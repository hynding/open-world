//! The headless check of the currents in the sea.
//!
//! A swimmer off the made-up beach lies still in a rip current: they are told, and are
//! carried out to sea until it ends past the breakers. With the currents switched off they
//! stay where they are. On a day with a great tide the same swimmer is carried faster at low
//! water than at high water, and farther out, where there are no breakers, the sea carries them
//! up the coast while it rises and down the coast while it falls.

use super::{Coast, Session, coast_height_m, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::Swimming;
use ow_sky::WorldTime;

/// Where the swimmer starts, in metres north of the start: in water some 2 m deep.
const SWIMS_AT_NORTH_M: f64 = -80.0;
/// How long they lie still, in seconds.
const DRIFTS_S: f64 = 25.0;
/// How long they do on the day with the great tide.
const TIDE_DRIFTS_S: f64 = 12.0;
/// How wide the rip is made, in metres, so that the swimmer is in it wherever the beach has
/// one.
const WIDE_M: f64 = 4_000.0;
/// How high the waves are, trough to crest, in metres.
const WAVES_M: f64 = 1.2;
/// The highest tide of 2022 in Santa Monica, 23 December: at which hours of universal time it
/// stood high and low and rose and fell fastest, and how high the sea stood then, in metres.
const HIGH: (u32, f64) = (16, 2.1);
const LOW: (u32, f64) = (23, -0.55);
const RISES_UTC_H: u32 = 12;
const FALLS_UTC_H: u32 = 20;
/// How deep the sea is where the swimmer lies in the rip at high and at low water, in metres.
const DEEP_M: f64 = 2.0;
/// How many times as fast the tide runs along the coast as it does, so that seconds tell.
const STREAM_TIMES: f64 = 6.0;
/// Where the swimmer lies in it, in metres north of the start.
const STREAM_NORTH_M: f64 = -130.0;

/// What the check of the currents measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RipReport {
    /// How far the rip carried the swimmer out, in metres.
    pub carried_out_m: f64,
    /// How far the swimmer moved without it, in metres.
    pub without_m: f64,
    /// How far it carried them out at low and at high water, in metres.
    pub low_and_high_m: (f64, f64),
    /// How far up the coast the tide carried them while it rose and while it fell, in metres.
    pub flood_and_ebb_m: (f64, f64),
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Lies still in the water. Returns how far south that took the swimmer, in metres,
/// whether they were told of a rip, and how many frames it took.
fn lies_still(physics: Box<dyn PhysicsPort>, has_rips: bool) -> Result<(f64, bool, u32), String> {
    let coast = Coast::new()?;
    let start = coast.place(0.0, SWIMS_AT_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        for (rule, value) in [
            ("rip.enabled", if has_rips { 1.0 } else { 0.0 }),
            ("rip.share", 1.0),
            ("rip.wide_m", WIDE_M),
            ("sea.waves", 1.0),
            ("sea.swell_m", WAVES_M),
            ("weather.wind_scale", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let afloat = session.until("afloat", 20.0, |m| m.activity == Swimming)?;
    session.run("lying still", 1.0)?;
    let is_told = session.status().prompt.starts_with("A rip current");
    let after = session.run("drifting", DRIFTS_S)?;
    Ok((afloat.north_m - after.north_m, is_told, session.frames))
}

/// Lies still in the water `north_m` metres north of the start at an hour of the day with the
/// great tide. Returns how far that took the swimmer south and west, in metres, and how many
/// frames it took.
fn lies_at(
    physics: Box<dyn PhysicsPort>,
    (utc_h, north_m): (u32, f64),
    waves_m: f64,
) -> Result<(f64, f64, u32), String> {
    let coast = Coast::new()?;
    let start = coast.place(0.0, north_m);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        config.start_time = WorldTime::from_utc(2022, 12, 23, utc_h, 0, 0.0);
        let stream = ow_ocean::StreamRules::default();
        for (rule, value) in [
            ("tide.enabled", 1.0),
            ("rip.share", 1.0),
            ("rip.wide_m", WIDE_M),
            (
                "tidal_stream.m_s_per_m_h",
                stream.m_s_per_m_h * STREAM_TIMES,
            ),
            ("sea.waves", if waves_m > 0.0 { 1.0 } else { 0.0 }),
            ("sea.swell_m", waves_m),
            ("weather.wind_scale", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("afloat", 20.0, |m| m.activity == Swimming)?;
    let afloat = session.run("lying still", 1.0)?;
    let after = session.run("drifting", TIDE_DRIFTS_S)?;
    Ok((
        afloat.north_m - after.north_m,
        afloat.east_m - after.east_m,
        session.frames,
    ))
}

/// Where the made-up beach lies so low that the sea is [`DEEP_M`] metres deep while it stands
/// at `level_m`, in metres north of the start.
fn deep_enough(level_m: f64) -> Result<f64, String> {
    (0..400)
        .map(|step| -f64::from(step) * 0.5)
        .find(|north_m| level_m - coast_height_m(*north_m) >= DEEP_M)
        .ok_or_else(|| format!("no water {DEEP_M} m deep off the beach"))
}

/// Has a swimmer lie still in the currents of the sea on `physics` and reports how it went, or says
/// what went wrong.
pub fn check_rip(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RipReport, String> {
    let (without_m, told_without, frames) = lies_still(physics(), false)?;
    let (carried_out_m, is_told, more) = lies_still(physics(), true)?;
    expect(is_told && !told_without, || {
        format!("told of a rip: {is_told}, and without one: {told_without}; {carried_out_m:.1} m")
    })?;
    expect(carried_out_m > 4.0 && without_m.abs() < 1.0, || {
        format!("carried {carried_out_m:.1} m out, and {without_m:.1} m without a rip")
    })?;
    let mut frames = frames + more;
    let mut in_rip = |(utc_h, level_m): (u32, f64)| {
        let (out_m, _, more) = lies_at(physics(), (utc_h, deep_enough(level_m)?), WAVES_M)?;
        frames += more;
        Ok::<_, String>(out_m)
    };
    let (low_m, high_m) = (in_rip(LOW)?, in_rip(HIGH)?);
    expect(low_m > 2.0 * high_m.max(0.5), || {
        format!("carried {low_m:.1} m out at low water and {high_m:.1} m at high water")
    })?;
    let mut in_stream = |utc_h: u32| {
        let (_, west_m, more) = lies_at(physics(), (utc_h, STREAM_NORTH_M), 0.0)?;
        frames += more;
        Ok::<_, String>(west_m)
    };
    let (flood_m, ebb_m) = (in_stream(RISES_UTC_H)?, in_stream(FALLS_UTC_H)?);
    expect(flood_m > 1.0 && ebb_m < -1.0, || {
        format!("carried {flood_m:.1} m up the coast by the flood and {ebb_m:.1} m by the ebb")
    })?;
    Ok(RipReport {
        carried_out_m,
        without_m,
        low_and_high_m: (low_m, high_m),
        flood_and_ebb_m: (flood_m, ebb_m),
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rip_current_carries_a_swimmer_out() {
        check_rip(|| Box::new(ow_null::NullPhysics::new())).unwrap();
    }
}
