//! Checks for the audio, animation and interface ports.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_animation::{AnimationPort, ClipHandle, PlaybackDesc};
use ow_port_audio::{AudioBus, AudioPort, Outlet, PlayDesc, SoundHandle, Space, VoiceHandle};
use ow_port_render::InstanceHandle;
use ow_port_ui::{Anchor, PlacedWidget, UiFrame, UiPort, Widget};

/// A valid one-tenth-second WAV file of silence: 16-bit mono at 8 kHz.
fn silent_wav() -> Vec<u8> {
    let samples = 800u32;
    let data_bytes = samples * 2;
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&8000u32.to_le_bytes());
    wav.extend_from_slice(&16000u32.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    wav.resize(wav.len() + data_bytes as usize, 0);
    wav
}

/// Runs the audio checks against a freshly made adapter.
pub fn check_audio(port: &mut dyn AudioPort) -> Report {
    let mut report = Report::new("audio");

    report.check("capabilities name the adapter", || {
        ensure(!port.capabilities().adapter_name.is_empty(), || {
            "adapter_name is empty".to_owned()
        })
    });

    report.check("unknown sounds and voices are errors", || {
        ensure_err(
            port.play(SoundHandle(0xDEAD_BEEF), PlayDesc::default()),
            "playing an unknown sound",
        )?;
        ensure_err(
            port.unload_sound(SoundHandle(0xDEAD_BEEF)),
            "unloading an unknown sound",
        )?;
        ensure_err(
            port.stop(VoiceHandle(0xDEAD_BEEF), 0.0),
            "stopping an unknown voice",
        )
    });

    report.check("a looping sound plays until it is stopped", || {
        let sound = must(port.load_sound(&silent_wav()), "load_sound")?;
        port.set_listener(
            Transform::from_translation(DVec3::new(6.4e6, 0.0, 0.0)),
            Vec3::ZERO,
        );
        port.set_bus_gain(AudioBus::Effects, 0.5);
        let desc = PlayDesc {
            looped: true,
            position: Some(DVec3::new(6.4e6, 0.0, 5.0)),
            ..PlayDesc::default()
        };
        let voice = must(port.play(sound, desc), "play")?;
        ensure_eq(port.active_voices(), 1, "active voices while looping")?;
        must(
            port.update_voice(voice, PlayDesc { gain: 0.25, ..desc }),
            "update_voice",
        )?;
        must(port.stop(voice, 0.0), "stop")?;
        ensure_eq(port.active_voices(), 0, "active voices after stopping")?;
        ensure_err(port.stop(voice, 0.0), "stopping the same voice twice")?;
        must(port.unload_sound(sound), "unload_sound")?;
        ensure_err(
            port.play(sound, PlayDesc::default()),
            "playing an unloaded sound",
        )
    });

    report.check("a sound may be muffled, echo and come nearer", || {
        let sound = must(port.load_sound(&silent_wav()), "load_sound")?;
        port.set_space(Space {
            dies_s: 1.4,
            dulls: 0.3,
        });
        let near = PlayDesc {
            looped: true,
            position: Some(DVec3::new(6.4e6, 0.0, 5.0)),
            velocity: Vec3::new(0.0, 0.0, -30.0),
            ..PlayDesc::default()
        };
        let muffled = PlayDesc {
            clear_below_hz: 700.0,
            echo: 0.6,
            ..near
        };
        // From clear to muffled and back, in one voice.
        let voice = must(port.play(sound, near), "play")?;
        must(port.update_voice(voice, muffled), "muffling a voice")?;
        must(port.update_voice(voice, near), "clearing a voice")?;
        must(port.stop(voice, 0.0), "stop")?;
        let voice = must(port.play(sound, muffled), "playing a muffled sound")?;
        port.set_space(Space::default());
        must(port.stop(voice, 0.0), "stop")?;
        ensure_eq(port.active_voices(), 0, "active voices after stopping")?;
        must(port.unload_sound(sound), "unload_sound")
    });

    report.check("a stream plays what it is fed until it is stopped", || {
        let desc = PlayDesc {
            position: Some(DVec3::new(6.4e6, 0.0, 5.0)),
            bus: AudioBus::Voice,
            ..PlayDesc::default()
        };
        let stream = must(port.open_stream(24_000, desc), "open_stream")?;
        ensure_eq(port.active_voices(), 1, "active voices with a stream open")?;
        must(port.feed_stream(stream, &[0.0; 2_400]), "feed_stream")?;
        let waiting = must(
            port.stream_waiting_seconds(stream),
            "stream_waiting_seconds",
        )?;
        ensure((0.0..=0.11).contains(&waiting), || {
            format!("fed a tenth of a second, {waiting} s wait to be played")
        })?;
        must(
            port.update_voice(stream, PlayDesc { gain: 0.5, ..desc }),
            "update_voice",
        )?;
        must(port.stop(stream, 0.0), "stop")?;
        ensure_eq(port.active_voices(), 0, "active voices after stopping")?;
        ensure_err(
            port.feed_stream(stream, &[0.0]),
            "feeding a stream that was stopped",
        )?;
        ensure_err(
            port.stream_waiting_seconds(stream),
            "asking about a stream that was stopped",
        )
    });

    report.check("a stream with two channels waits half as long", || {
        let stream = must(
            port.open_wide_stream(24_000, PlayDesc::default()),
            "open_wide_stream",
        )?;
        must(port.feed_stream(stream, &[0.0; 4_800]), "feed_stream")?;
        let waiting = must(
            port.stream_waiting_seconds(stream),
            "stream_waiting_seconds",
        )?;
        ensure((0.0..=0.11).contains(&waiting), || {
            format!("fed a tenth of a second for two ears, {waiting} s wait to be played")
        })?;
        must(port.stop(stream, 0.0), "stop")
    });

    report.check("what is listened with may change while sounds play", || {
        let sound = must(port.load_sound(&silent_wav()), "load_sound")?;
        let desc = PlayDesc {
            looped: true,
            position: Some(DVec3::new(6.4e6, 3.0, 5.0)),
            ..PlayDesc::default()
        };
        let voice = must(port.play(sound, desc), "play")?;
        for outlet in [Outlet::Headphones, Outlet::Speakers, Outlet::Headphones] {
            port.set_outlet(outlet);
            must(port.update_voice(voice, desc), "update_voice")?;
        }
        let stream = must(port.open_stream(24_000, desc), "open_stream")?;
        must(port.stop(stream, 0.0), "stop")?;
        must(port.stop(voice, 0.0), "stop")?;
        port.set_outlet(Outlet::Speakers);
        must(port.unload_sound(sound), "unload_sound")
    });

    report.check("what is played is kept only when asked for", || {
        port.keep_played(true);
        let played = port.take_played();
        ensure(played.samples.iter().all(|one| one.is_finite()), || {
            "a sample played is not a number".to_owned()
        })?;
        ensure(played.rate_hz > 0 || played.samples.is_empty(), || {
            "samples were played at no rate".to_owned()
        })?;
        port.keep_played(false);
        let _ = port.take_played();
        ensure_eq(port.take_played().samples.len(), 0, "samples kept unasked")
    });

    report.check(
        "a tape has the sounds and is as long as it is wound",
        || {
            let sound = must(port.load_sound(&silent_wav()), "load_sound")?;
            let looped = PlayDesc {
                looped: true,
                ..PlayDesc::default()
            };
            if let Some(mut tape) = port.open_tape(24_000) {
                let voice = must(tape.play(sound, looped), "playing a sound of the port")?;
                for moments in [1, 1_000, 0, 24_000] {
                    let wound = tape.wind(moments);
                    ensure_eq(wound.len(), moments as usize * 2, "samples wound")?;
                    ensure(wound.iter().all(|one| one.is_finite()), || {
                        "a sample wound is not a number".to_owned()
                    })?;
                }
                ensure_eq(port.active_voices(), 0, "voices heard while a tape plays")?;
                must(tape.stop(voice, 0.0), "stopping a voice on the tape")?;
                must(tape.unload_sound(sound), "releasing a sound on the tape")?;
            }
            must(port.unload_sound(sound), "releasing the same sound here")
        },
    );

    if port.capabilities().audible {
        report.check("a sound longer than was allowed is refused", || {
            let wav = silent_wav();
            ensure_err(
                port.load_sound_within(&wav, 0.05),
                "a tenth of a second where half of that is allowed",
            )?;
            let sound = must(port.load_sound_within(&wav, 0.2), "load_sound_within")?;
            must(port.unload_sound(sound), "unload_sound")
        });

        report.check("bytes that are not audio are refused", || {
            ensure_err(port.load_sound(b"this is not audio"), "load_sound on text")
        });
    }

    report
}

/// Runs the animation checks against a freshly made adapter.
pub fn check_animation(port: &mut dyn AnimationPort) -> Report {
    let mut report = Report::new("animation");

    report.check("capabilities name the adapter", || {
        ensure(!port.capabilities().adapter_name.is_empty(), || {
            "adapter_name is empty".to_owned()
        })
    });

    report.check("an unknown clip is an error", || {
        let ghost = ClipHandle(0xDEAD_BEEF);
        ensure_err(
            port.play(InstanceHandle(1), ghost, PlaybackDesc::default()),
            "playing an unknown clip",
        )?;
        ensure_err(
            port.stop(InstanceHandle(1), ghost, 0.0),
            "stopping an unknown clip",
        )
    });

    report.check("clips get distinct handles and advancing is safe", || {
        let first = must(port.load_clip("characters/person.glb", "walk"), "load_clip")?;
        let second = must(port.load_clip("characters/person.glb", "run"), "load_clip")?;
        ensure(first != second, || "two clips share a handle".to_owned())?;
        port.advance(1.0 / 60.0);
        port.advance(0.0);
        port.advance(f32::NAN);
        Ok(())
    });

    report
}

fn text(text: &str) -> PlacedWidget {
    PlacedWidget {
        anchor: Anchor::TopLeft,
        offset_px: [8.0, 8.0],
        widget: Widget::Text {
            text: text.to_owned(),
            size_px: 16.0,
            color: [1.0; 4],
        },
    }
}

/// Runs the interface checks against a freshly made adapter.
pub fn check_ui(port: &mut dyn UiPort) -> Report {
    let mut report = Report::new("ui");
    let capabilities = port.capabilities();

    report.check(
        "capabilities name the adapter and allow some widgets",
        || {
            ensure(!capabilities.adapter_name.is_empty(), || {
                "adapter_name is empty".to_owned()
            })?;
            ensure(capabilities.max_widgets >= 64, || {
                format!("max_widgets is only {}", capabilities.max_widgets)
            })
        },
    );

    report.check("frames are accepted, including an empty one", || {
        let button = PlacedWidget {
            anchor: Anchor::Center,
            offset_px: [0.0, 0.0],
            widget: Widget::Button {
                id: "start".to_owned(),
                label: "Start".to_owned(),
                enabled: true,
            },
        };
        let bar = PlacedWidget {
            anchor: Anchor::BottomCenter,
            offset_px: [0.0, -24.0],
            widget: Widget::Progress {
                fraction: 0.5,
                label: "Loading".to_owned(),
            },
        };
        must(
            port.submit(UiFrame {
                widgets: vec![text("Open World Earth"), button, bar],
                ..UiFrame::default()
            }),
            "submit",
        )?;
        must(port.submit(UiFrame::default()), "submit an empty frame")
    });

    report.check("an image is accepted and a wrong-sized one refused", || {
        let image = |width_px: u32, height_px: u32, bytes: usize| PlacedWidget {
            anchor: Anchor::TopRight,
            offset_px: [-8.0, 8.0],
            widget: Widget::Image {
                width_px,
                height_px,
                revision: 1,
                rgba: vec![128; bytes].into(),
            },
        };
        must(
            port.submit(UiFrame {
                widgets: vec![image(8, 4, 8 * 4 * 4)],
                ..UiFrame::default()
            }),
            "submit an image",
        )?;
        // The same picture again, unchanged, must be fine too.
        must(
            port.submit(UiFrame {
                widgets: vec![image(8, 4, 8 * 4 * 4)],
                ..UiFrame::default()
            }),
            "submit the image again",
        )?;
        ensure_err(
            port.submit(UiFrame {
                widgets: vec![image(8, 4, 7)],
                ..UiFrame::default()
            }),
            "an image with too few bytes",
        )?;
        ensure_err(
            port.submit(UiFrame {
                widgets: vec![image(0, 4, 0)],
                ..UiFrame::default()
            }),
            "an image with no width",
        )?;
        let huge = Widget::MAX_IMAGE_SIDE_PX + 1;
        ensure_err(
            port.submit(UiFrame {
                widgets: vec![image(huge, 1, huge as usize * 4)],
                ..UiFrame::default()
            }),
            "an image wider than the limit",
        )?;
        must(port.submit(UiFrame::default()), "submit an empty frame")
    });

    if capabilities.max_widgets < 1_000_000 {
        report.check("a frame with too many widgets is refused", || {
            let widgets = vec![text("x"); capabilities.max_widgets + 1];
            ensure_err(
                port.submit(UiFrame {
                    widgets,
                    ..UiFrame::default()
                }),
                "submitting more than max_widgets",
            )
        });
    }

    report.check("no events arrive when nothing was pressed", || {
        ensure(port.poll().is_empty(), || {
            "events arrived without any input".to_owned()
        })
    });

    report
}
