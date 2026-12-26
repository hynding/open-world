//! Checks for the voice ports.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_port_voice::{
    EchoPort, MAX_PACKED_BYTES, MicrophonePort, MicrophoneState, NARRATION_PERCENT, NarratorPort,
    NarratorState, VOICE_FRAME_SAMPLES, VOICE_RATE_HZ, VoiceCodecPort,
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

/// Runs the narrator checks. They ask it to read a few words aloud, so they are
/// heard on a machine that has loudspeakers. One that has nothing to read with
/// must say so and take what it is given all the same.
pub fn check_narrator(port: &mut dyn NarratorPort) -> Report {
    let mut report = Report::new("narrator");
    report.check("it names itself and says whether it can read", || {
        ensure(!port.adapter_name().is_empty(), || {
            "adapter_name is empty".to_owned()
        })?;
        ensure(port.state() != NarratorState::Failed(String::new()), || {
            "it cannot read and gives no reason".to_owned()
        })
    });
    report.check("it is quiet at first", || {
        ensure(!port.is_speaking(), || "it speaks unasked".to_owned())
    });
    report.check("it takes any text at any speed in any language", || {
        let (slowest, fastest) = NARRATION_PERCENT;
        for (text, percent, language) in [
            ("One.", slowest, "en"),
            ("Uno.", 100, "es"),
            ("--help", fastest, "--help"),
            ("$(exit) `exit` \"; exit; ' & <b>", 100, "$(exit)"),
            ("1\n2\u{0}3", 0, "\u{0}"),
            ("", u32::MAX, ""),
        ] {
            port.say(text, percent, language);
        }
        Ok(())
    });
    report.check("told to stop, it is quiet", || {
        port.say(
            "This is stopped before it has been read to its end.",
            100,
            "en",
        );
        port.hush();
        ensure(!port.is_speaking(), || {
            "it still speaks after being told to stop".to_owned()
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

/// How long the echo check listens, in frames: six seconds.
const ECHO_FRAMES: usize = 300;
/// How much later the echo is heard than it is played, in samples: 45 ms.
const ECHO_LATER: usize = VOICE_RATE_HZ as usize * 45 / 1000;

/// How loud a stretch of sound is, as the mean of its squares.
fn power(sound: &[f32]) -> f32 {
    sound.iter().map(|one| one * one).sum::<f32>() / sound.len().max(1) as f32
}

/// Something like speech: noise in syllables, a different one for each
/// `voice`.
fn babble(voice: u32, samples: usize) -> Vec<f32> {
    let mut state = 0x9E37_79B9 ^ voice.wrapping_mul(0x85EB_CA6B);
    let (mut low, mut lower) = (0.0, 0.0);
    let syllables = 3.0 + voice as f32 * 0.7;
    (0..samples)
        .map(|at| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let noise = state as f32 / u32::MAX as f32 - 0.5;
            // Between about 200 and 1500 Hz.
            low += (noise - low) * 0.33;
            lower += (low - lower) * 0.05;
            let t = at as f32 / VOICE_RATE_HZ as f32;
            let swell = (std::f32::consts::TAU * syllables * t).sin().max(0.0);
            (low - lower) * swell * 1.2
        })
        .collect()
}

/// How the loudspeakers sound in the microphone: later, quieter and with the
/// room around them.
fn echo_of(played: &[f32]) -> Vec<f32> {
    let paths = [
        (0, 0.35),
        (31, -0.18),
        (140, 0.12),
        (410, 0.07),
        (900, 0.03),
    ];
    (0..played.len())
        .map(|at| {
            paths
                .iter()
                .filter_map(|(more, gain)| {
                    Some(played.get(at.checked_sub(ECHO_LATER + more)?)? * gain)
                })
                .sum()
        })
        .collect()
}

/// Runs the echo checks. An adapter that `takes_out` echo must make that of
/// a loudspeaker a hundred times weaker once it has heard it for a few
/// seconds, and leave the player's own voice over it.
pub fn check_echo(mut port: impl FnMut() -> Box<dyn EchoPort>, takes_out: bool) -> Report {
    let mut report = Report::new("echo");
    let mut through = |played: &[f32], heard: &[f32]| -> Result<Vec<f32>, String> {
        let mut port = port();
        ensure(!port.adapter_name().is_empty(), || {
            "adapter_name is empty".to_owned()
        })?;
        let mut clean = Vec::new();
        for (played, heard) in played
            .as_chunks::<VOICE_FRAME_SAMPLES>()
            .0
            .iter()
            .zip(heard.as_chunks::<VOICE_FRAME_SAMPLES>().0)
        {
            let frame = must(port.clean(played, heard), "cleaning a frame")?;
            ensure_eq(frame.len(), VOICE_FRAME_SAMPLES, "samples in a frame")?;
            clean.extend(frame);
        }
        ensure_err(port.clean(&played[..7], &heard[..7]), "a short frame")?;
        ensure(clean.iter().all(|sample| sample.is_finite()), || {
            "a sample is not a number".to_owned()
        })?;
        Ok(clean)
    };
    let samples = ECHO_FRAMES * VOICE_FRAME_SAMPLES;
    // What is judged is the second half, after it has had time to learn.
    let half = samples / 2;
    let silence = vec![0.0; samples];
    let own = babble(1, samples);
    let theirs = babble(2, samples);
    let echo = echo_of(&theirs);
    report.check("with nothing played, a voice comes through", || {
        let clean = through(&silence, &own)?;
        let kept = power(&clean[half..]) / power(&own[half..]);
        ensure((0.5..=1.5).contains(&kept), || {
            format!("{kept:.3} of the voice was left")
        })
    });
    if takes_out {
        report.check("what the loudspeakers play is taken out", || {
            let clean = through(&theirs, &echo)?;
            let left = power(&clean[half..]) / power(&echo[half..]);
            ensure(left < 0.01, || format!("{left:.4} of the echo was left"))
        });
        report.check("a voice over the echo is still heard", || {
            let both: Vec<f32> = own.iter().zip(&echo).map(|(a, b)| a + b).collect();
            let clean = through(&theirs, &both)?;
            // Filters may shift the parts of a voice against each other,
            // which nobody hears, so it is held against the same voice from
            // the same filters.
            let alone = through(&silence, &own)?;
            let like = likeness(&alone[half..], &clean[half..]);
            ensure(like > 0.8, || {
                format!("it is {like:.2} like the voice alone")
            })
        });
    }
    report
}
