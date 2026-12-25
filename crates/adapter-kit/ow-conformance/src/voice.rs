//! Checks for the voice ports.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_port_voice::{
    MAX_PACKED_BYTES, MicrophonePort, MicrophoneState, VOICE_FRAME_SAMPLES, VOICE_RATE_HZ,
    VoiceCodecPort,
};

/// How many frames of a tone go through a codec: a second.
const FRAMES: usize = 50;
/// The most a codec may keep speech back, in samples: 30 ms.
const LONGEST_DELAY: usize = VOICE_RATE_HZ as usize * 30 / 1000;

/// A voice-like tone: a few harmonics that swell and fade.
fn tone(at: usize) -> f32 {
    let t = at as f32 / VOICE_RATE_HZ as f32;
    let turn = std::f32::consts::TAU * 180.0 * t;
    let swell = 0.7 + 0.3 * (std::f32::consts::TAU * 3.0 * t).sin();
    (turn.sin() * 0.25 + (turn * 2.0).sin() * 0.12 + (turn * 3.0).sin() * 0.06) * swell
}

/// How alike two stretches of sound are, 1 for the same but for loudness.
fn likeness(one: &[f32], other: &[f32]) -> f32 {
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
    let size = (dot(one, one) * dot(other, other)).sqrt();
    if size > 0.0 {
        dot(one, other) / size
    } else {
        0.0
    }
}

/// Runs the microphone checks. A machine may have no microphone, and then
/// opening it must fail with a reason and give nothing.
pub fn check_microphone(port: &mut dyn MicrophonePort) -> Report {
    let mut report = Report::new("microphone");
    report.check("it names itself and starts closed", || {
        ensure(!port.adapter_name().is_empty(), || {
            "adapter_name is empty".to_owned()
        })?;
        ensure_eq(port.state(), MicrophoneState::Closed, "state at first")?;
        ensure(port.read().is_empty(), || {
            "something was heard while closed".to_owned()
        })
    });
    report.check("opened, it listens or says why it does not", || {
        port.open();
        port.open();
        match port.state() {
            MicrophoneState::Closed => Err("it is closed after being opened".to_owned()),
            MicrophoneState::Failed(why) => {
                ensure(!why.is_empty() && port.read().is_empty(), || {
                    "it failed with no reason, or heard something all the same".to_owned()
                })
            }
            MicrophoneState::Opening | MicrophoneState::Open => {
                ensure(port.read().iter().all(|sample| sample.is_finite()), || {
                    "a sample is not a number".to_owned()
                })
            }
        }
    });
    report.check("closed again, it hears nothing", || {
        port.close();
        ensure_eq(port.state(), MicrophoneState::Closed, "state once closed")?;
        ensure(port.read().is_empty(), || {
            "something was heard after closing".to_owned()
        })
    });
    report
}

/// Runs the voice codec checks.
pub fn check_voice_codec(port: &dyn VoiceCodecPort) -> Report {
    let mut report = Report::new("voice codec");
    report.check("speech survives being packed", || {
        let mut encoder = must(port.encoder(), "encoder")?;
        let mut decoder = must(port.decoder(), "decoder")?;
        let said: Vec<f32> = (0..FRAMES * VOICE_FRAME_SAMPLES).map(tone).collect();
        let mut heard = Vec::new();
        for frame in said.chunks(VOICE_FRAME_SAMPLES) {
            let packed = must(encoder.encode(frame), "encode")?;
            ensure(packed.len() <= MAX_PACKED_BYTES, || {
                format!("a frame took {} bytes", packed.len())
            })?;
            let frame = must(decoder.decode(Some(&packed)), "decode")?;
            ensure_eq(frame.len(), VOICE_FRAME_SAMPLES, "samples in a frame")?;
            heard.extend(frame);
        }
        // Once settled, what is heard is what was said, a little later.
        let part = said.len() / 2..said.len() - LONGEST_DELAY;
        let best = (0..LONGEST_DELAY)
            .map(|late| {
                likeness(
                    &said[part.clone()],
                    &heard[part.start + late..part.end + late],
                )
            })
            .fold(0.0, f32::max);
        ensure(best > 0.9, || {
            format!("what was heard is only {best:.2} like what was said")
        })
    });
    report.check("a lost frame is made up and speech goes on", || {
        let mut encoder = must(port.encoder(), "encoder")?;
        let mut decoder = must(port.decoder(), "decoder")?;
        for index in 0..10 {
            let frame: Vec<f32> = (0..VOICE_FRAME_SAMPLES)
                .map(|at| tone(index * VOICE_FRAME_SAMPLES + at))
                .collect();
            let packed = must(encoder.encode(&frame), "encode")?;
            let given = (index != 5).then_some(packed.as_slice());
            let heard = must(decoder.decode(given), "decode")?;
            ensure_eq(heard.len(), VOICE_FRAME_SAMPLES, "samples in a frame")?;
            ensure(
                heard
                    .iter()
                    .all(|sample| sample.is_finite() && sample.abs() <= 1.5),
                || "a sample is out of bounds".to_owned(),
            )?;
        }
        Ok(())
    });
    report.check("what is not a frame is refused, and nothing breaks", || {
        let mut encoder = must(port.encoder(), "encoder")?;
        ensure_err(
            encoder.encode(&[0.0; VOICE_FRAME_SAMPLES - 1]),
            "a short frame",
        )?;
        let mut decoder = must(port.decoder(), "decoder")?;
        // Strangers send these bytes. Whatever comes of them is a frame or
        // an error.
        for length in [0, 1, 7, 60, MAX_PACKED_BYTES] {
            for seed in 0..32u8 {
                let bytes: Vec<u8> = (0..length)
                    .map(|at| {
                        (at as u8)
                            .wrapping_mul(31)
                            .wrapping_add(seed.wrapping_mul(97))
                    })
                    .collect();
                if let Ok(heard) = decoder.decode(Some(&bytes)) {
                    ensure_eq(heard.len(), VOICE_FRAME_SAMPLES, "samples in a frame")?;
                    ensure(heard.iter().all(|sample| sample.is_finite()), || {
                        "a sample is not a number".to_owned()
                    })?;
                }
            }
        }
        Ok(())
    });
    report
}
