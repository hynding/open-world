//! The headless check of playing together over poor connections.
//!
//! Two players on each of several kinds of line: far away, over a bad
//! wireless link, over one ordered stream that loses packets, and over a slow
//! link. One walks and talks and the other watches and listens. Measured is
//! what a person would notice: how soon they join and see themselves move,
//! how evenly the other walks on their screen, how long ago what they see was,
//! and how much of what was said they hear. Then the line carries nothing for
//! some seconds, and they go on as before without either being put out.

use super::together::{Table, table};
use super::voice::{Said, give_voice};
use super::{RATE_HZ, expect, lock, voice};
use ow_null::{LinkQuality, PlainVoiceCodec};
use ow_port_physics::PhysicsPort;
use ow_port_voice::{VoiceCodecPort, VoiceDecoder, VoiceEncoder, VoiceError, VoiceFormat};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// How long one walks and talks on each line, in seconds. A few lost packets make a tenth of a
/// short walk uneven, and how many are lost in one hangs on all that was sent before.
const WALKS_S: f64 = 24.0;
/// After how long she turns round, so as to stay within sight and hearing, and how long after
/// that is not looked at, in seconds.
const TURNS_AFTER_S: f64 = 8.0;
const TURNING_S: f64 = 1.0;
/// How long the line carries nothing, in seconds.
const DROPS_FOR_S: f64 = 5.0;

/// What is still good play over any of these lines: joining and answering a key
/// this soon, in seconds, ...
const JOINS_WITHIN_S: f64 = 6.0;
const ANSWERS_WITHIN_S: f64 = 0.2;
/// ... no jolt of one's own figure over this, in metres, ...
const OWN_STEP_M: f64 = 0.3;
/// ... others moving evenly but for this share of the time, ...
const UNEVEN_SHARE: f64 = 0.06;
/// ... seen no later than this, in seconds, ...
const BEHIND_S: f64 = 0.8;
/// ... at least this share of what is said heard as it was said, ...
const HEARD_SHARE: f64 = 0.9;
/// ... and going on this soon after the line carries again, in seconds: her controls
/// have to arrive, she has to walk some way, and all of it is shown as late as ever.
const MOVES_AGAIN_WITHIN_S: f64 = 1.5;

/// How many samples of speech go into one byte: a frame is then as long as one
/// of a real codec.
const THINNED: usize = 8;

/// The plain codec with every eighth sample, over and over.
struct ThinCodec;
struct ThinEncoder(Box<dyn VoiceEncoder>);
struct ThinDecoder(Box<dyn VoiceDecoder>);

impl VoiceEncoder for ThinEncoder {
    fn encode(&mut self, frame: &[f32]) -> Result<Vec<u8>, VoiceError> {
        let packed = self.0.encode(frame)?;
        Ok(packed.into_iter().step_by(THINNED).collect())
    }
}

impl VoiceDecoder for ThinDecoder {
    fn decode(&mut self, packed: Option<&[u8]>) -> Result<Vec<f32>, VoiceError> {
        let whole: Option<Vec<u8>> = packed.map(|packed| {
            packed
                .iter()
                .flat_map(|byte| std::iter::repeat_n(*byte, THINNED))
                .collect()
        });
        self.0.decode(whole.as_deref())
    }
}

impl VoiceCodecPort for ThinCodec {
    fn adapter_name(&self) -> String {
        "thinned mu-law".to_owned()
    }
    fn format(&self) -> VoiceFormat {
        PlainVoiceCodec.format()
    }
    fn encoder(&self) -> Result<Box<dyn VoiceEncoder>, VoiceError> {
        Ok(Box::new(ThinEncoder(PlainVoiceCodec.encoder()?)))
    }
    fn decoder(&self) -> Result<Box<dyn VoiceDecoder>, VoiceError> {
        Ok(Box::new(ThinDecoder(PlainVoiceCodec.decoder()?)))
    }
}

/// How far back what is seen of someone is held against what they did, in frames.
const LOOKS_BACK_FRAMES: usize = 60;
/// What a body may stir in a frame and still count as standing, in metres.
const STILL_M: f64 = 0.001;

/// The lines tried, by name.
const LINES: [(&str, LinkQuality); 4] = [
    (
        "far away",
        LinkQuality {
            delay_seconds: 0.15,
            jitter_seconds: 0.02,
            loss: 0.02,
            sends_again: true,
            ..LinkQuality::PERFECT
        },
    ),
    (
        "bad wireless",
        LinkQuality {
            delay_seconds: 0.04,
            jitter_seconds: 0.12,
            loss: 0.08,
            sends_again: true,
            ..LinkQuality::PERFECT
        },
    ),
    (
        "one stream",
        LinkQuality {
            delay_seconds: 0.05,
            jitter_seconds: 0.02,
            loss: 0.02,
            sends_again: true,
            in_one_stream: true,
            ..LinkQuality::PERFECT
        },
    ),
    (
        "slow",
        LinkQuality {
            delay_seconds: 0.05,
            jitter_seconds: 0.02,
            loss: 0.01,
            sends_again: true,
            bytes_per_second: 16_000.0,
            ..LinkQuality::PERFECT
        },
    ),
];

/// What the check measured on one line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoorLineReport {
    /// What the line is like.
    pub line: &'static str,
    /// How long the two took to join and see each other, in seconds.
    pub joined_after_s: f64,
    /// How long after pressing forward a player saw themselves move, in
    /// seconds.
    pub answered_after_s: f64,
    /// The furthest the walking player's own figure moved between two of
    /// their frames, in metres.
    pub own_largest_step_m: f64,
    /// The share of frames in which the other player, walking all the while,
    /// stood still or went more than twice as fast as they did within the
    /// second before.
    pub uneven_share: f64,
    /// How long ago what is seen of the other player was, in seconds, on
    /// average.
    pub behind_s: f64,
    /// How much of what was said was played, as a share of one, those frames
    /// that were made up left out.
    pub heard_share: f64,
    /// How long after the line carried again the other was seen to move, in
    /// seconds.
    pub moves_again_after_s: f64,
    /// What reached the watching player while the other walked, in bytes a
    /// second.
    pub bytes_per_second: f64,
}

/// Where the server has a player, in metres east and north.
fn on_server(table: &Table, seat: usize) -> Option<(f64, f64)> {
    let eyes = table.server.world().resource::<crate::Eyes>()?;
    let local = table.frame.to_local(eyes.of(table.seats[seat].peer)?);
    Some((local.x, -local.z))
}

fn apart_m(one: (f64, f64), other: (f64, f64)) -> f64 {
    (one.0 - other.0).hypot(one.1 - other.1)
}

/// Has the first player walk and talk or stop.
fn go(table: &Table, voices: &[Arc<Mutex<Said>>], goes: bool, heading_rad: f32) {
    let mut shared = lock(&table.seats[0].shared);
    shared.input.forward = if goes { 1.0 } else { 0.0 };
    shared.input.heading_rad = heading_rad;
    voice::lock(&voices[0]).talk = goes;
}

fn seen(table: &Table) -> Option<(f64, f64)> {
    table.seats[1].others(&table.frame).first().copied()
}

fn try_line(
    physics: Box<dyn PhysicsPort>,
    line: &'static str,
    quality: LinkQuality,
) -> Result<PoorLineReport, String> {
    let mut table = table(physics, |_| {})?;
    table.hub.set_quality(quality);
    let mut voices = Vec::new();
    for (name, token) in [("Ann", 21), ("Ben", 22)] {
        table.sit_as(name, token);
        voices.push(give_voice(&mut table));
        if let Some(seat) = table.seats.last_mut() {
            seat.client.ports_mut().voice_codec = Box::new(ThinCodec);
        }
    }
    let joined_after_s = table.until("two players seeing each other", 60.0, |table| {
        table.everyone_sees(1)
    })?;
    table.run(2.0);
    let heard = |voices: &[Arc<Mutex<Said>>]| {
        let said = voice::lock(&voices[1]);
        (said.heard - said.made_up) as f64
    };
    let (heard_before, said_before) = (heard(&voices), voice::lock(&voices[0]).sent);
    let from = table.seats[0].own(&table.frame).ok_or("Ann is nowhere")?;
    go(&table, &voices, true, 0.0);
    let answered_after_s = table.until("Ann seeing herself move", 5.0, |table| {
        table.seats[0]
            .own(&table.frame)
            .is_some_and(|at| apart_m(at, from) > 0.05)
    })?;
    table.run(2.0);
    let carried = table.hub.carried_bytes(table.seats[1].peer);
    let frames = (WALKS_S * RATE_HZ) as u32;
    let began = on_server(&table, 0).ok_or("Ann is nowhere")?;
    let leg = (TURNS_AFTER_S * RATE_HZ) as u32;
    let mut walked_m = 0.0;
    let (mut steps, mut behind_m, mut own_largest_step_m) = (0_usize, 0.0, 0.0_f64);
    let (mut is_at, mut went) = (began, VecDeque::new());
    let mut uneven = 0_usize;
    let (mut seen_at, mut own_at) = (seen(&table), table.seats[0].own(&table.frame));
    for frame in 0..frames {
        if frame > 0 && frame % leg == 0 {
            let is_back = (frame / leg) % 2 == 1;
            let way_rad = if is_back { std::f32::consts::PI } else { 0.0 };
            go(&table, &voices, true, way_rad);
        }
        table.step();
        // Bodies that get in each other's way slow whoever walks, so what is seen is held against
        // what happened a moment before, not against an even walk.
        let is = on_server(&table, 0).ok_or("Ann is nowhere")?;
        went.push_back(apart_m(is, is_at));
        walked_m += apart_m(is, is_at);
        is_at = is;
        if went.len() > LOOKS_BACK_FRAMES {
            went.pop_front();
        }
        let least_m = went.iter().copied().fold(f64::INFINITY, f64::min);
        let most_m = went.iter().copied().fold(0.0, f64::max);
        let (sees, own) = (seen(&table), table.seats[0].own(&table.frame));
        if let (Some(at), Some(was)) = (sees, seen_at) {
            let step_m = apart_m(at, was);
            let is_turning = frame >= leg && frame % leg < (TURNING_S * RATE_HZ) as u32;
            steps += usize::from(!is_turning);
            if is_turning {
                // Whoever turns round stands still for a moment.
            } else if (least_m > STILL_M && step_m < least_m * 0.2)
                || step_m > most_m * 2.0 + STILL_M
            {
                uneven += 1;
            }
        }
        if let (Some(at), Some(was)) = (own, own_at) {
            own_largest_step_m = own_largest_step_m.max(apart_m(at, was));
        }
        if let (Some(at), Some(is)) = (sees, on_server(&table, 0)) {
            behind_m += apart_m(at, is);
        }
        (seen_at, own_at) = (sees, own);
    }
    let pace_m = walked_m / f64::from(frames);
    let bytes = table.hub.carried_bytes(table.seats[1].peer) - carried;
    go(&table, &voices, false, 0.0);
    table.run(3.0);
    let said = f64::from(voice::lock(&voices[0]).sent - said_before);
    let heard_share = (heard(&voices) - heard_before) / said.max(1.0);

    // The line drops for a while.
    go(&table, &voices, true, std::f32::consts::PI);
    table.run(1.0);
    for seat in &table.seats {
        table.hub.hold(seat.peer, DROPS_FOR_S);
    }
    table.run(1.5);
    // By now she is no longer walked on with nobody at the controls.
    let stopped = on_server(&table, 0).ok_or("Ann is nowhere")?;
    table.run(DROPS_FOR_S - 1.5);
    let walked_on_m = apart_m(on_server(&table, 0).ok_or("Ann is nowhere")?, stopped);
    expect(walked_on_m < 0.5, || {
        format!("{line}: Ann walked {walked_on_m:.1} m on while her line was down")
    })?;
    let told = table.seats[1].client.session().standing();
    expect(told.contains("Nothing arrives"), || {
        format!("{line}: while nothing came the player was told {told:?}")
    })?;
    let still = seen(&table).ok_or("Ann is not seen while the line is down")?;
    let heard_before = heard(&voices);
    let moves_again_after_s = table.until("Ann moving again", 20.0, |table| {
        seen(table).is_some_and(|at| apart_m(at, still) > 0.3)
    })?;
    table.run(4.0);
    expect(heard(&voices) > heard_before + 50.0, || {
        format!("{line}: Ann is not heard after the line dropped")
    })?;
    expect(
        table.seats.iter().all(|seat| {
            let news = seat.client.session();
            news.ended.is_none() && news.refusal.is_none()
        }),
        || format!("{line}: someone was put out"),
    )?;
    let report = PoorLineReport {
        line,
        joined_after_s,
        answered_after_s,
        own_largest_step_m,
        uneven_share: uneven as f64 / steps.max(1) as f64,
        behind_s: behind_m / f64::from(frames) / pace_m / RATE_HZ,
        heard_share,
        moves_again_after_s,
        bytes_per_second: bytes as f64 / WALKS_S,
    };
    expect(
        report.joined_after_s < JOINS_WITHIN_S
            && report.answered_after_s < ANSWERS_WITHIN_S
            && report.own_largest_step_m < OWN_STEP_M
            && report.uneven_share < UNEVEN_SHARE
            && report.behind_s < BEHIND_S
            && report.heard_share > HEARD_SHARE
            && report.moves_again_after_s < MOVES_AGAIN_WITHIN_S,
        || format!("poor play: {report:?}"),
    )?;
    Ok(report)
}

/// Plays on each kind of poor line and reports how it went, or says what went
/// wrong.
pub fn check_poor_lines(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<Vec<PoorLineReport>, String> {
    LINES
        .iter()
        .map(|(line, quality)| try_line(physics(), line, *quality))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    fn on(line: usize) {
        let (name, quality) = LINES[line];
        let report = try_line(Box::new(NullPhysics::new()), name, quality);
        assert_eq!(report.map(|report| report.line), Ok(name));
    }

    #[test]
    fn two_play_and_talk_over_a_line_from_far_away() {
        on(0);
    }

    #[test]
    fn two_play_and_talk_over_bad_wireless() {
        on(1);
    }

    #[test]
    fn two_play_and_talk_over_one_stream() {
        on(2);
    }

    #[test]
    fn two_play_and_talk_over_a_slow_line() {
        on(3);
    }
}
