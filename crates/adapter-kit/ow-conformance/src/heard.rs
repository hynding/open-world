//! Checks of what an audio adapter is heard to play.
//!
//! [`crate::check_audio`] judges what an adapter answers, which one that plays
//! nothing passes too. These judge the sound itself, from a tape, so that
//! another library can take the place of the first without anyone hearing it.

use crate::report::{Report, ensure, ensure_eq, must};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_audio::{
    AudioBus, AudioPort, AudioTape, Outlet, PlayDesc, SoundHandle, Space, VoiceHandle,
};

/// Moments a second of the tapes the checks listen to.
const RATE_HZ: u32 = 24_000;
/// Samples a second of the sounds the checks load.
const SOUND_HZ: u32 = 8_000;
/// How long those last, in seconds: whole turns of the tone, to go round without a click.
const SOUND_S: f64 = 0.1;
/// The pitch of the tone.
const TONE_HZ: f64 = 440.0;
/// How far the tone swings either way.
const TONE_SIZE: f64 = 0.36;
/// What an adapter may take to follow a change, in moments: a fifth of a second.
const SETTLES: u32 = RATE_HZ / 5;
/// How many of each sound play at once in a crowd.
const CROWD: usize = 12;

/// A sound of one channel as the bytes of a WAV file.
fn wav(samples: impl Iterator<Item = f64>) -> Vec<u8> {
    let data: Vec<u8> = samples
        .flat_map(|one| ((one * f64::from(i16::MAX)) as i16).to_le_bytes())
        .collect();
    let long = data.len() as u32;
    let mut file = b"RIFF".to_vec();
    file.extend((36 + long).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    file.extend([1_u16, 1].map(u16::to_le_bytes).concat());
    file.extend([SOUND_HZ, SOUND_HZ * 2].map(u32::to_le_bytes).concat());
    file.extend([2_u16, 16].map(u16::to_le_bytes).concat());
    file.extend(b"data");
    file.extend(long.to_le_bytes());
    file.extend(data);
    file
}

fn moments_of_a_sound() -> impl Iterator<Item = u32> {
    0..(SOUND_S * f64::from(SOUND_HZ)) as u32
}

fn tone() -> Vec<u8> {
    let turn = TONE_HZ * std::f64::consts::TAU / f64::from(SOUND_HZ);
    wav(moments_of_a_sound().map(|at| (f64::from(at) * turn).sin() * TONE_SIZE))
}

/// Every pitch at once.
fn hiss() -> Vec<u8> {
    wav(moments_of_a_sound().map(|at| {
        let mixed = at.wrapping_mul(2_654_435_761) ^ (at.wrapping_mul(40_503) >> 3);
        (f64::from(mixed >> 16) / 65_536.0 - 0.5) * TONE_SIZE
    }))
}

/// Somewhere on the real Earth, seen from its middle.
fn here() -> DVec3 {
    DVec3::new(-2_503_000.0, -4_660_000.0, 3_551_000.0)
}

fn looped() -> PlayDesc {
    PlayDesc {
        looped: true,
        ..PlayDesc::default()
    }
}

/// A sound that goes on, so far from the listener, and as loud there as it was recorded.
fn at(offset: DVec3) -> PlayDesc {
    PlayDesc {
        position: Some(here() + offset),
        reference_distance_m: 100.0,
        max_distance_m: 10_000.0,
        ..looped()
    }
}

/// What was played for a while, a channel for each ear.
struct Heard {
    ears: [Vec<f32>; 2],
}

impl Heard {
    /// The size of what one ear hears: the root of its mean square.
    fn size(&self, ear: usize) -> f64 {
        let samples = &self.ears[ear];
        let sum: f64 = samples.iter().map(|one| f64::from(*one).powi(2)).sum();
        (sum / samples.len().max(1) as f64).sqrt()
    }

    fn both(&self) -> f64 {
        (self.size(0).powi(2) + self.size(1).powi(2)).sqrt()
    }

    /// How often a second the left ear's goes up through nothing.
    fn pitch_hz(&self) -> f64 {
        let left = &self.ears[0];
        let ups = left.windows(2).filter(|two| two[0] < 0.0 && two[1] >= 0.0);
        ups.count() as f64 * f64::from(RATE_HZ) / left.len().max(1) as f64
    }
}

/// A tape with a tone and a hiss to play on it, and a listener who looks north and hears
/// from [`here`].
struct Studio {
    tape: Box<dyn AudioTape>,
    tone: SoundHandle,
    hiss: SoundHandle,
}

impl Studio {
    fn open(port: &mut dyn AudioPort) -> Result<Self, String> {
        let tone = must(port.load_sound(&tone()), "loading a tone")?;
        let hiss = must(port.load_sound(&hiss()), "loading a hiss")?;
        let tape = port.open_tape(RATE_HZ);
        must(port.unload_sound(tone), "unloading the tone")?;
        must(port.unload_sound(hiss), "unloading the hiss")?;
        let mut tape = tape.ok_or("the adapter has no tape to be heard by")?;
        tape.set_listener(Transform::from_translation(here()), Vec3::ZERO);
        Ok(Self { tape, tone, hiss })
    }

    fn play(&mut self, sound: SoundHandle, desc: PlayDesc) -> Result<VoiceHandle, String> {
        must(self.tape.play(sound, desc), "play")
    }

    fn hear(&mut self, moments: u32) -> Heard {
        let wound = self.tape.wind(moments);
        Heard {
            ears: [0, 1].map(|ear| wound.iter().skip(ear).step_by(2).copied().collect()),
        }
    }

    /// Half a second of it, once the adapter has settled.
    fn settled(&mut self) -> Heard {
        self.hear(SETTLES);
        self.hear(RATE_HZ / 2)
    }
}

/// What half a second of one sound that goes on is like.
fn heard_of(port: &mut dyn AudioPort, desc: PlayDesc) -> Result<Heard, String> {
    let mut studio = Studio::open(port)?;
    studio.play(studio.tone, desc)?;
    Ok(studio.settled())
}

/// Fails unless a number is as it should be, to a share of that.
fn ensure_near(is: f64, should_be: f64, within: f64, what: &str) -> Result<(), String> {
    ensure((is - should_be).abs() <= should_be.abs() * within, || {
        format!("{what}: {is:.4} where {should_be:.4} was meant")
    })
}

/// Listens to an audio adapter through a tape: whether sounds have the loudness, the pitch,
/// the side and the echo that the core asks for.
pub fn check_heard(port: &mut dyn AudioPort) -> Report {
    let mut report = Report::new("audio, as it is heard,");
    check_plain(port, &mut report);
    check_placed(port, &mut report);
    check_surroundings(port, &mut report);
    check_streams(port, &mut report);
    report
}

/// Sounds that come from nowhere in the world.
fn check_plain(port: &mut dyn AudioPort, report: &mut Report) {
    report.check("a sound is as loud and as high as it was recorded", || {
        let heard = heard_of(port, looped())?;
        ensure_near(heard.pitch_hz(), TONE_HZ, 0.02, "its pitch")?;
        let size = TONE_SIZE / std::f64::consts::SQRT_2;
        ensure_near(heard.size(0), size, 0.05, "its size on the left")?;
        ensure_near(heard.size(1), size, 0.05, "its size on the right")
    });

    report.check("gains and pitch are shares of what was recorded", || {
        let plain = heard_of(port, looped())?;
        let mut studio = Studio::open(port)?;
        studio.tape.set_bus_gain(AudioBus::Music, 0.5);
        let desc = PlayDesc {
            gain: 0.5,
            pitch: 2.0,
            bus: AudioBus::Music,
            ..looped()
        };
        let voice = studio.play(studio.tone, desc)?;
        let heard = studio.settled();
        ensure_near(heard.size(0), plain.size(0) / 4.0, 0.05, "half of a half")?;
        ensure_near(heard.pitch_hz(), TONE_HZ * 2.0, 0.02, "twice the pitch")?;
        studio.tape.set_bus_gain(AudioBus::Music, 1.0);
        let heard = studio.settled();
        ensure_near(heard.size(0), plain.size(0) / 2.0, 0.05, "its group louder")?;
        let whole = PlayDesc { gain: 1.0, ..desc };
        must(studio.tape.update_voice(voice, whole), "update_voice")?;
        let heard = studio.settled();
        ensure_near(heard.size(0), plain.size(0), 0.05, "made louder")?;
        studio.tape.set_bus_gain(AudioBus::Music, 0.0);
        ensure(studio.settled().both() < 1e-4, || {
            "a group at no gain is heard".to_owned()
        })
    });

    report.check(
        "a sound ends by itself, and one that goes round not",
        || {
            let mut studio = Studio::open(port)?;
            studio.play(studio.tone, PlayDesc::default())?;
            ensure(studio.hear(SETTLES / 4).both() > 0.0, || {
                "nothing is heard of it".to_owned()
            })?;
            studio.hear(SETTLES);
            ensure(studio.hear(SETTLES).both() < 1e-4, || {
                "it is heard after its end".to_owned()
            })?;
            ensure_eq(studio.tape.active_voices(), 0, "voices after the end")?;
            studio.play(studio.tone, looped())?;
            studio.hear(RATE_HZ);
            ensure_eq(studio.tape.active_voices(), 1, "voices that go round")
        },
    );

    report.check("a sound fades out when it is stopped so", || {
        let mut studio = Studio::open(port)?;
        let voice = studio.play(studio.tone, looped())?;
        let full = studio.settled().both();
        must(studio.tape.stop(voice, 1.0), "stop")?;
        let [early, late] = [0, 1].map(|_| studio.hear(RATE_HZ * 2 / 5).both());
        ensure(early < full && late < early * 0.8 && late > 0.0, || {
            format!("{full:.3} became {early:.3} and then {late:.3}")
        })?;
        studio.hear(RATE_HZ / 2);
        ensure(studio.hear(SETTLES).both() < 1e-4, || {
            "it is heard after it has faded".to_owned()
        })
    });

    report.check("a crowd of loud sounds stays within what there is", || {
        let mut studio = Studio::open(port)?;
        for _ in 0..CROWD {
            studio.play(studio.tone, looped())?;
        }
        let heard = studio.settled();
        let most = (heard.ears.iter().flatten()).fold(0.0, |most: f32, one| most.max(one.abs()));
        ensure(most > 0.5 && most <= 1.0, || {
            format!("the loudest sample is {most}")
        })
    });
}

/// Sounds that come from somewhere.
fn check_placed(port: &mut dyn AudioPort, report: &mut Report) {
    report.check("a sound is softer by as much as it is farther", || {
        let ahead = |metres: f64| PlayDesc {
            reference_distance_m: 2.0,
            max_distance_m: 1_000.0,
            ..at(DVec3::new(0.0, 0.0, -metres))
        };
        let [near, far, beyond] = [
            heard_of(port, ahead(1.0))?.both(),
            heard_of(port, ahead(10.0))?.both(),
            heard_of(port, ahead(1_001.0))?.both(),
        ];
        ensure_near(far, near / 5.0, 0.1, "at five times the distance")?;
        ensure(beyond < 1e-4, || {
            format!("{beyond} is heard from beyond the most")
        })
    });

    report.check("a sound comes from its side, however one faces", || {
        let (left, right, ahead) = (-DVec3::X * 20.0, DVec3::X * 20.0, -DVec3::Z * 20.0);
        let [left, right, ahead] = [
            heard_of(port, at(left))?,
            heard_of(port, at(right))?,
            heard_of(port, at(ahead))?,
        ];
        ensure(left.size(0) > left.size(1) * 1.5, || {
            "what is on the left is not louder there".to_owned()
        })?;
        ensure_near(right.size(1), left.size(0), 0.02, "the right as the left")?;
        ensure_near(
            ahead.size(0),
            ahead.size(1),
            0.02,
            "the ears for what is ahead",
        )?;
        let mut studio = Studio::open(port)?;
        let east = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
        let turned = Transform::from_translation(here()).with_rotation(east);
        studio.tape.set_listener(turned, Vec3::ZERO);
        studio.play(studio.tone, at(-DVec3::Z * 20.0))?;
        let heard = studio.settled();
        ensure(heard.size(0) > heard.size(1) * 1.5, || {
            "what was ahead is not on the left of who turned right".to_owned()
        })
    });

    report.check("headphones tell what is behind from what is ahead", || {
        let mut heard = |outlet: Outlet, z: f64| {
            let mut studio = Studio::open(port)?;
            studio.tape.set_outlet(outlet);
            studio.play(studio.hiss, at(DVec3::Z * z))?;
            Ok::<f64, String>(studio.settled().both())
        };
        let [ahead, behind] = [
            heard(Outlet::Speakers, -5.0)?,
            heard(Outlet::Speakers, 5.0)?,
        ];
        ensure_near(ahead, behind, 0.02, "loudspeakers, ahead and behind")?;
        let [ahead, behind] = [
            heard(Outlet::Headphones, -5.0)?,
            heard(Outlet::Headphones, 5.0)?,
        ];
        ensure(behind < ahead * 0.9, || {
            format!("{behind:.4} behind and {ahead:.4} ahead")
        })
    });

    report.check(
        "what comes nearer is higher and what leaves is lower",
        || {
            // A tenth of how fast sound goes.
            let fast = 34.3;
            let mut heard = |speed: f32, follows: f32| {
                let mut studio = Studio::open(port)?;
                let listener = Transform::from_translation(here());
                studio.tape.set_listener(listener, Vec3::X * follows);
                let desc = PlayDesc {
                    velocity: Vec3::X * speed,
                    ..at(DVec3::X * 10.0)
                };
                studio.play(studio.tone, desc)?;
                // For long enough to count its turns. It does not move but as it is told to.
                studio.hear(SETTLES);
                Ok::<f64, String>(studio.hear(RATE_HZ * 2).pitch_hz())
            };
            ensure_near(heard(-fast, 0.0)?, TONE_HZ / 0.9, 0.02, "coming")?;
            ensure_near(heard(fast, 0.0)?, TONE_HZ / 1.1, 0.02, "leaving")?;
            ensure_near(heard(fast, fast)?, TONE_HZ, 0.01, "side by side")
        },
    );
}

/// What lies between a sound and its listener, and what is around both.
fn check_surroundings(port: &mut dyn AudioPort, report: &mut Report) {
    report.check(
        "a muffled sound loses what is high, and gets it back",
        || {
            let mut studio = Studio::open(port)?;
            let voice = studio.play(studio.tone, looped())?;
            let clear = studio.settled().both();
            let muffled = PlayDesc {
                clear_below_hz: 110.0,
                ..looped()
            };
            must(studio.tape.update_voice(voice, muffled), "update_voice")?;
            studio.hear(RATE_HZ);
            let left = studio.settled().both() / clear;
            ensure(left < 0.25, || {
                format!("{left:.2} of a tone is left two octaves over the edge")
            })?;
            must(studio.tape.update_voice(voice, looped()), "update_voice")?;
            studio.hear(RATE_HZ);
            ensure_near(studio.settled().both(), clear, 0.05, "cleared again")
        },
    );

    report.check("an echo goes on after its sound, and dies away", || {
        let mut after = |echo: f32| {
            let mut studio = Studio::open(port)?;
            studio.tape.set_space(Space {
                dies_s: 1.0,
                dulls: 0.2,
            });
            let desc = PlayDesc {
                echo,
                ..PlayDesc::default()
            };
            studio.play(studio.tone, desc)?;
            let sounding = studio.hear(SETTLES).both();
            let soon = studio.hear(SETTLES).both();
            studio.hear(RATE_HZ * 2);
            Ok::<_, String>((sounding, soon, studio.hear(SETTLES).both()))
        };
        let (_, soon, _) = after(0.0)?;
        ensure(soon < 1e-4, || "an echo nobody asked for".to_owned())?;
        let (sounding, soon, late) = after(1.0)?;
        ensure(soon > sounding * 0.02 && soon < sounding, || {
            format!("{soon:.4} after a sound of {sounding:.4}")
        })?;
        ensure(late < soon * 0.05, || {
            format!("{late:.4} is left of {soon:.4} after twice its time")
        })
    });
}

/// Sounds that are made as they go.
fn check_streams(port: &mut dyn AudioPort, report: &mut Report) {
    report.check(
        "a stream is heard as it was fed, and is silent after",
        || {
            let mut studio = Studio::open(port)?;
            let stream = must(
                studio.tape.open_stream(RATE_HZ, PlayDesc::default()),
                "open_stream",
            )?;
            ensure(studio.hear(SETTLES).both() < 1e-4, || {
                "it is heard before it was fed".to_owned()
            })?;
            for level in [0.5, -0.25] {
                let fed = vec![level; RATE_HZ as usize / 2];
                must(studio.tape.feed_stream(stream, &fed), "feed_stream")?;
            }
            let waiting = |studio: &Studio| {
                let waits = studio.tape.stream_waiting_seconds(stream);
                must(waits, "stream_waiting_seconds")
            };
            ensure_near(waiting(&studio)?, 1.0, 0.1, "waiting when fed")?;
            let first = studio.hear(RATE_HZ / 2);
            ensure_near(waiting(&studio)?, 0.5, 0.2, "waiting when half is played")?;
            let second = studio.hear(RATE_HZ / 2);
            let middle = |heard: &Heard| f64::from(heard.ears[0][RATE_HZ as usize / 4]);
            ensure_near(middle(&first), 0.5, 0.05, "what was fed first")?;
            ensure_near(middle(&second), -0.25, 0.05, "what was fed next")?;
            studio.hear(SETTLES);
            ensure(studio.hear(SETTLES).both() < 1e-3, || {
                "it goes on after what it was fed".to_owned()
            })?;
            ensure_eq(studio.tape.active_voices(), 1, "a stream that ran out")
        },
    );

    report.check("a stream with two channels keeps them apart", || {
        let mut studio = Studio::open(port)?;
        let stream = must(
            studio.tape.open_wide_stream(RATE_HZ, PlayDesc::default()),
            "open_wide_stream",
        )?;
        let fed = [0.5, -0.25].repeat(RATE_HZ as usize / 2);
        must(studio.tape.feed_stream(stream, &fed), "feed_stream")?;
        let heard = studio.hear(RATE_HZ / 2);
        let [left, right] = [0, 1].map(|ear| f64::from(heard.ears[ear][RATE_HZ as usize / 4]));
        ensure_near(left, 0.5, 0.05, "the left one")?;
        ensure_near(right, -0.25, 0.05, "the right one")
    });
}
