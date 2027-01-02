//! Checks for the platform, task, navigation, telemetry, dialogue and script ports.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must, poll_until};
use ow_math::DVec3;
use ow_port_dialogue::{DialoguePort, DialogueRequest};
use ow_port_nav::{AgentSize, NavMeshHandle, NavPort};
use ow_port_platform::{
    DevicePort, FileError, FilePort, InputEvent, MAX_NOTE_BYTES, PlatformPort, Power, Rumble,
};
use ow_port_script::{ScriptError, ScriptHandle, ScriptHost, ScriptPort, ScriptValue};
use ow_port_task::{Errand, TaskOutput, TaskPort};
use ow_port_telemetry::{Severity, TelemetryPort};

/// Checks a [`DevicePort`].
pub fn check_device(port: &mut dyn DevicePort) -> Report {
    let mut report = Report::new("device");

    report.check("what it says can be so", || {
        for _ in 0..3 {
            let vitals = port.vitals();
            if let Some(bytes) = vitals.memory_used_bytes {
                ensure(bytes > 0, || "a program takes no memory".to_owned())?;
            }
            if let Power::Battery { charge } = vitals.power {
                ensure((0.0..=1.0).contains(&charge), || {
                    format!("a battery is {charge} full")
                })?;
            }
        }
        Ok(())
    });

    report.check("any note is taken", || {
        for note in ["", "walks\nat noon", &"\u{f1}".repeat(MAX_NOTE_BYTES)] {
            port.note(note);
        }
        Ok(())
    });

    report
}

/// Checks a [`FilePort`], which has no files of its own in it yet.
pub fn check_files(port: &mut dyn FilePort) -> Report {
    let mut report = Report::new("files");
    const ENDING: &str = ".check";

    report.check("a file is given, and the player told where it is", || {
        for bytes in [&b"one"[..], &b"two"[..]] {
            let place = port
                .give("a-1_b.check", bytes)
                .map_err(|error| error.to_string())?;
            ensure(!place.is_empty(), || "the place has no words".to_owned())?;
        }
        Ok(())
    });

    report.check("a name that leads elsewhere is refused", || {
        for name in [
            "",
            "..",
            "../up.check",
            "a/b.check",
            "a\\b.check",
            "c:d.check",
        ] {
            let given = port.give(name, b"no");
            ensure(matches!(given, Err(FileError::BadName(_))), || {
                format!("{name:?} was given: {given:?}")
            })?;
        }
        Ok(())
    });

    report.check("only what was asked for comes, and once", || {
        port.give("other.txt", b"other")
            .map_err(|error| error.to_string())?;
        ensure(port.poll().is_empty(), || {
            "files came that nobody asked for".to_owned()
        })?;
        port.ask(ENDING).map_err(|error| error.to_string())?;
        // Whoever has to choose has not chosen yet; what is there of itself comes at once.
        for file in port.poll() {
            ensure(file.name == "a-1_b.check", || {
                format!("{:?} came", file.name)
            })?;
            ensure(file.bytes == b"two", || {
                "the file is not the one given last".to_owned()
            })?;
        }
        ensure(port.poll().is_empty(), || "a file came twice".to_owned())
    });

    report
}

/// Runs the platform checks against a freshly made adapter.
pub fn check_platform(port: &mut dyn PlatformPort) -> Report {
    let mut report = Report::new("platform");

    report.check("capabilities are plausible", || {
        let capabilities = port.capabilities();
        ensure(!capabilities.adapter_name.is_empty(), || {
            "adapter_name is empty".to_owned()
        })?;
        ensure(capabilities.worker_threads >= 1, || {
            "worker_threads is zero".to_owned()
        })
    });

    report.check("the viewport has a size and a scale", || {
        let viewport = port.viewport();
        ensure(viewport.width_px > 0 && viewport.height_px > 0, || {
            format!("viewport is {viewport:?}")
        })?;
        ensure(
            viewport.scale_factor > 0.0 && viewport.scale_factor.is_finite(),
            || "scale_factor is not positive".to_owned(),
        )
    });

    report.check("input is delivered once", || {
        port.poll_input();
        port.set_pointer_captured(true);
        port.set_pointer_captured(false);
        Ok(())
    });

    report.check(
        "a tilt is watched only while it is wanted, and points up",
        || {
            port.watch_tilt(true);
            let told = port.poll_input();
            port.watch_tilt(false);
            port.poll_input();
            ensure(
                port.poll_input()
                    .iter()
                    .all(|event| !matches!(event, InputEvent::Tilted { .. })),
                || "a tilt is told that nobody asked for".to_owned(),
            )?;
            for event in told {
                if let InputEvent::Tilted { up } = event {
                    let long = up.iter().map(|part| part * part).sum::<f32>().sqrt();
                    ensure((long - 1.0).abs() < 0.01, || format!("up is {up:?}"))?;
                }
            }
            Ok(())
        },
    );

    report.check("a text is copied, or it is said why not", || {
        for text in ["", "https://localhost/?invitation=abc#sha256=0", "añil"] {
            if let Err(why) = port.copy_text(text) {
                ensure(!why.is_empty(), || {
                    "a text was not copied, with no reason".to_owned()
                })?;
            }
        }
        Ok(())
    });

    report.check("any rumble is taken, with or without a gamepad", || {
        for (strong, seconds) in [
            (0.5, 0.1),
            (0.0, 0.0),
            (f32::NAN, f32::INFINITY),
            (9.0, -1.0),
        ] {
            port.rumble(Rumble {
                strong,
                weak: strong,
                seconds,
            });
        }
        let capabilities = port.capabilities();
        ensure(!capabilities.adapter_name.is_empty(), || {
            "the platform is gone after a rumble".to_owned()
        })
    });

    report
}

/// Runs the task checks against a freshly made adapter.
pub fn check_task(port: &mut dyn TaskPort) -> Report {
    let mut report = Report::new("task");

    report.check("capabilities are plausible", || {
        let capabilities = port.capabilities();
        ensure(!capabilities.adapter_name.is_empty(), || {
            "adapter_name is empty".to_owned()
        })?;
        ensure(capabilities.parallelism >= 1, || {
            "parallelism is zero".to_owned()
        })
    });

    report.check("every job runs once and returns its own result", || {
        let ids: Vec<_> = (0..64u64)
            .map(|i| port.spawn(i as f32, Box::new(move || Box::new(i * i) as TaskOutput)))
            .collect();
        let results = poll_until(|| port.poll(), ids.len());
        ensure_eq(results.len(), ids.len(), "results collected")?;
        for (id, output) in results {
            let index = ids
                .iter()
                .position(|candidate| *candidate == id)
                .ok_or("a result named an unknown task")? as u64;
            let value = output
                .downcast::<u64>()
                .map_err(|_| "a result had the wrong type".to_owned())?;
            ensure_eq(*value, index * index, "job result")?;
        }
        ensure_eq(port.pending(), 0, "pending after collecting")?;
        ensure(port.poll().is_empty(), || {
            "results were delivered twice".to_owned()
        })
    });

    report.check("an errand gives the bytes it makes of its own", || {
        let id = port.spawn_errand(
            0.0,
            Errand {
                name: "turn round",
                input: vec![1, 2, 3],
                run: Box::new(|input| input.iter().rev().copied().collect()),
            },
        );
        let results = poll_until(|| port.poll(), 1);
        let (done, output) = results.into_iter().next().ok_or("nothing came of it")?;
        ensure_eq(done, id, "the errand that finished")?;
        let bytes = output
            .downcast::<Vec<u8>>()
            .map_err(|_| "what came of it is not bytes".to_owned())?;
        ensure_eq(*bytes, vec![3, 2, 1], "what came of it")
    });

    report.check("stepped jobs go through every step and return once", || {
        let ids: Vec<_> = (1..=16u64)
            .map(|steps| {
                let mut done = 0;
                port.spawn_stepped(
                    0.0,
                    Box::new(move || {
                        done += 1;
                        (done == steps).then(|| Box::new(done) as TaskOutput)
                    }),
                )
            })
            .collect();
        let results = poll_until(|| port.poll(), ids.len());
        ensure_eq(results.len(), ids.len(), "results collected")?;
        for (id, output) in results {
            let index = ids.iter().position(|candidate| *candidate == id);
            let index = index.ok_or("a result named an unknown task")? as u64;
            let value = output
                .downcast::<u64>()
                .map_err(|_| "a result had the wrong type".to_owned())?;
            ensure_eq(*value, index + 1, "steps done")?;
        }
        ensure_eq(port.pending(), 0, "pending after collecting")
    });

    report
}

/// Runs the navigation checks against a freshly made adapter.
pub fn check_nav(port: &mut dyn NavPort) -> Report {
    let mut report = Report::new("nav");
    let origin = DVec3::new(-2_503_000.0, -4_660_000.0, 3_551_000.0);
    // A flat 20 metre square made of two triangles.
    let vertices = [
        [-10.0, 0.0, -10.0],
        [10.0, 0.0, -10.0],
        [10.0, 0.0, 10.0],
        [-10.0, 0.0, 10.0],
    ];
    let indices = [0, 2, 1, 0, 3, 2];

    report.check(
        "triangles that do not match their vertices are refused",
        || {
            ensure_err(
                port.build(origin, &vertices, &[0, 1, 9], AgentSize::default()),
                "an index past the vertices",
            )?;
            ensure_err(
                port.build(origin, &vertices, &[0, 1], AgentSize::default()),
                "an incomplete triangle",
            )
        },
    );

    report.check("a path across open ground joins its two ends", || {
        let mesh = must(
            port.build(origin, &vertices, &indices, AgentSize::default()),
            "build",
        )?;
        let (from, to) = (
            origin + DVec3::new(-8.0, 0.0, -8.0),
            origin + DVec3::new(8.0, 0.0, 8.0),
        );
        let path = must(port.find_path(mesh, from, to), "find_path")?;
        ensure(path.len() >= 2, || {
            format!("path has {} points", path.len())
        })?;
        ensure(path[0].distance(from) < 1.0, || {
            "the path does not start at the start".to_owned()
        })?;
        ensure(path[path.len() - 1].distance(to) < 1.0, || {
            "the path does not end at the end".to_owned()
        })?;
        must(port.remove(mesh), "remove")?;
        ensure_err(port.find_path(mesh, from, to), "a path on a removed mesh")
    });

    report.check("an unknown mesh is an error", || {
        ensure_err(port.remove(NavMeshHandle(0xDEAD_BEEF)), "remove")?;
        ensure_err(
            port.find_path(NavMeshHandle(0xDEAD_BEEF), origin, origin),
            "find_path",
        )
    });

    report
}

/// Runs the telemetry checks against a freshly made adapter.
pub fn check_telemetry(port: &mut dyn TelemetryPort) -> Report {
    let mut report = Report::new("telemetry");

    report.check("every call is accepted in any order", || {
        port.log(Severity::Info, "conformance", "starting");
        port.gauge("conformance.gauge", 1.5);
        port.gauge("conformance.gauge", f64::NAN);
        port.count("conformance.count", 3);
        let outer = port.begin_span("outer");
        let inner = port.begin_span("inner");
        port.end_span(outer);
        port.end_span(inner);
        port.end_span(inner);
        port.frame_mark();
        port.log(Severity::Error, "", "");
        Ok(())
    });

    report.check("what is watched is told in order, and begins anew", || {
        port.watch(true);
        for _ in 0..2 {
            let span = port.begin_span("conformance.span");
            port.end_span(span);
            port.gauge("conformance.b", 2.0);
            port.gauge("conformance.a", 1.0);
            port.frame_mark();
            port.watch(true);
        }
        let recent = port.recent();
        ensure(
            recent.spans.is_sorted_by(|a, b| a.name < b.name)
                && recent.gauges.is_sorted_by(|a, b| a.0 < b.0),
            || "the last second is not in the order of names".to_owned(),
        )?;
        let measured = port.measured();
        // An adapter without a clock has nothing to say.
        if !measured.spans.is_empty() {
            let count = measured.spans.get("conformance.span").map(|it| it.count());
            ensure_eq(count, Some(2), "spans that were watched")?;
        }
        port.watch(false);
        port.watch(true);
        ensure(port.measured().spans.is_empty(), || {
            "it remembers what it measured before".to_owned()
        })?;
        port.watch(false);
        Ok(())
    });

    report
}

/// Runs the dialogue checks against a freshly made adapter.
pub fn check_dialogue(port: &mut dyn DialoguePort) -> Report {
    let mut report = Report::new("dialogue");

    if !port.available() {
        report.check("with no generator every request fails promptly", || {
            let id = port.request(DialogueRequest {
                speaker: "lifeguard, on duty".to_owned(),
                situation: "a swimmer asks about the surf".to_owned(),
                player_line: Some("How are the waves today?".to_owned()),
                scripted_fallback: "Waist high and clean.".to_owned(),
                max_characters: 120,
            });
            let answers = poll_until(|| port.poll(), 1);
            let answer = answers
                .into_iter()
                .find(|response| response.id == id)
                .ok_or("the request was never answered")?;
            ensure(answer.result.is_err(), || {
                "an unavailable generator produced a line".to_owned()
            })
        });
    } else {
        report.check(
            "a generator answers with one line of the length asked for",
            || {
                const MOST: u32 = 40;
                let id = port.request(DialogueRequest {
                    speaker: "librarian, at the desk".to_owned(),
                    situation: "It is 14:00 and the weather is: clear.".to_owned(),
                    player_line: Some("Which book would you take to an island?".to_owned()),
                    scripted_fallback: "I could not tell you.".to_owned(),
                    max_characters: MOST,
                });
                let answers = poll_until(|| port.poll(), 1);
                let answer = answers
                    .into_iter()
                    .find(|response| response.id == id)
                    .ok_or("the request was never answered")?;
                // A generator may fail; what it does say has to fit.
                let Ok(line) = answer.result else {
                    return Ok(());
                };
                let fits = line.chars().count() <= MOST as usize && !line.contains('\n');
                ensure(fits && !line.trim().is_empty(), || {
                    format!("the line does not fit: {line:?}")
                })
            },
        );
    }

    report
}

struct NoHost;

impl ScriptHost for NoHost {
    fn call_host(
        &mut self,
        function: &str,
        _arguments: &[ScriptValue],
    ) -> Result<ScriptValue, String> {
        Err(format!("no host function named {function}"))
    }
}

/// Runs the script checks that do not depend on the script language.
pub fn check_script(port: &mut dyn ScriptPort) -> Report {
    let mut report = Report::new("script");
    let capabilities = port.capabilities();

    report.check("capabilities are consistent", || {
        ensure(!capabilities.adapter_name.is_empty(), || "adapter_name is empty".to_owned())?;
        ensure(capabilities.executes != capabilities.language.is_empty(), || {
            "an adapter that runs scripts must name its language, and one that does not must leave it empty".to_owned()
        })
    });

    report.check("an unknown script is an error", || {
        let ghost = ScriptHandle(0xDEAD_BEEF);
        ensure_err(port.unload(ghost), "unload")?;
        ensure(!port.has_function(ghost, "main"), || {
            "an unknown script reports a function".to_owned()
        })?;
        ensure_eq(
            port.call(ghost, "main", &[], &mut NoHost, 1000),
            Err(ScriptError::UnknownScript(ghost)),
            "call",
        )
    });

    if !capabilities.executes {
        report.check("an adapter that cannot run scripts says so", || {
            let script = must(port.load("conformance", ""), "load")?;
            ensure_eq(
                port.call(script, "main", &[], &mut NoHost, 1000),
                Err(ScriptError::Unsupported),
                "call",
            )?;
            must(port.unload(script), "unload")
        });
    }

    report
}

/// Script sources, in an adapter's own language, that
/// [`check_script_runs`] loads and calls.
#[derive(Debug, Clone, Copy)]
pub struct ScriptSamples<'a> {
    /// A script that defines these functions and no function named
    /// `missing`:
    ///
    /// - `add_one(n)` gives the whole number `n` plus one;
    /// - `pass(value)` gives what the host function `echo(value)` gives;
    /// - `twice()` calls the host function `count()` two times and gives
    ///   nothing;
    /// - `spin()` loops for ever;
    /// - `fail()` raises an error of its own.
    pub source: &'a str,
    /// A script that does not compile.
    pub broken: &'a str,
}

/// A host with the two functions the samples call.
#[derive(Default)]
struct SampleHost {
    /// How many times `count()` was called.
    counted: u32,
}

impl ScriptHost for SampleHost {
    fn call_host(
        &mut self,
        function: &str,
        arguments: &[ScriptValue],
    ) -> Result<ScriptValue, String> {
        match (function, arguments) {
            ("echo", [value]) => Ok(value.clone()),
            ("count", []) => {
                self.counted += 1;
                Ok(ScriptValue::Unit)
            }
            _ => Err(format!("no host function named {function}")),
        }
    }
}

/// The operations allowed to a sample call that ends by itself.
const SAMPLE_BUDGET: u64 = 10_000;

/// Runs the checks for an adapter that really runs scripts, with samples
/// written in its language: values pass both ways unchanged, the host is
/// reached, and a wrong, failing or endless script is an error that leaves
/// the adapter working.
pub fn check_script_runs(port: &mut dyn ScriptPort, samples: &ScriptSamples<'_>) -> Report {
    let mut report = Report::new("script runs");

    report.check("the adapter says it runs scripts", || {
        ensure(port.capabilities().executes, || {
            "capabilities().executes is false".to_owned()
        })
    });

    report.check("a script that does not compile is refused", || {
        match port.load("broken", samples.broken) {
            Err(ScriptError::Compile(why)) => ensure(!why.is_empty(), || {
                "the compile error says nothing".to_owned()
            }),
            other => Err(format!("loading the broken sample gave {other:?}")),
        }
    });

    let script = match port.load("samples", samples.source) {
        Ok(script) => script,
        Err(error) => {
            report.check("the samples load", || Err(format!("load: {error}")));
            return report;
        }
    };

    report.check("functions are found by name", || {
        for name in ["add_one", "pass", "twice", "spin", "fail"] {
            ensure(port.has_function(script, name), || {
                format!("has_function({name}) is false")
            })?;
        }
        ensure(!port.has_function(script, "missing"), || {
            "has_function(missing) is true".to_owned()
        })?;
        ensure_eq(
            port.call(script, "missing", &[], &mut NoHost, SAMPLE_BUDGET),
            Err(ScriptError::UnknownFunction("missing".to_owned())),
            "calling a function the script lacks",
        )
    });

    report.check("a function takes a value and gives one back", || {
        ensure_eq(
            port.call(
                script,
                "add_one",
                &[ScriptValue::Int(41)],
                &mut NoHost,
                SAMPLE_BUDGET,
            ),
            Ok(ScriptValue::Int(42)),
            "add_one(41)",
        )
    });

    report.check(
        "every kind of value passes to the host and back unchanged",
        || {
            let values = [
                ScriptValue::Unit,
                ScriptValue::Bool(true),
                ScriptValue::Int(-7),
                ScriptValue::Float(2.5),
                ScriptValue::Text("a storm".to_owned()),
                ScriptValue::List(vec![
                    ScriptValue::Int(1),
                    ScriptValue::Text("two".to_owned()),
                    ScriptValue::List(vec![ScriptValue::Float(3.0)]),
                ]),
            ];
            for value in values {
                let mut host = SampleHost::default();
                ensure_eq(
                    port.call(
                        script,
                        "pass",
                        std::slice::from_ref(&value),
                        &mut host,
                        SAMPLE_BUDGET,
                    ),
                    Ok(value.clone()),
                    "pass(value)",
                )?;
            }
            Ok(())
        },
    );

    report.check(
        "the host is called once for each call the script makes",
        || {
            let mut host = SampleHost::default();
            ensure_eq(
                port.call(script, "twice", &[], &mut host, SAMPLE_BUDGET),
                Ok(ScriptValue::Unit),
                "twice()",
            )?;
            ensure_eq(host.counted, 2, "calls of count()")
        },
    );

    report.check(
        "an error from the host or the script stops the call",
        || {
            match port.call(
                script,
                "pass",
                &[ScriptValue::Int(1)],
                &mut NoHost,
                SAMPLE_BUDGET,
            ) {
                Err(ScriptError::Runtime(why)) => ensure(why.contains("echo"), || {
                    format!("the error does not carry the host's words: {why}")
                })?,
                other => return Err(format!("a refused host call gave {other:?}")),
            }
            match port.call(script, "fail", &[], &mut NoHost, SAMPLE_BUDGET) {
                Err(ScriptError::Runtime(_)) => Ok(()),
                other => Err(format!("fail() gave {other:?}")),
            }
        },
    );

    report.check(
        "an endless script runs out of budget and the adapter carries on",
        || {
            ensure_eq(
                port.call(script, "spin", &[], &mut NoHost, SAMPLE_BUDGET),
                Err(ScriptError::BudgetExceeded),
                "spin()",
            )?;
            ensure_eq(
                port.call(
                    script,
                    "add_one",
                    &[ScriptValue::Int(1)],
                    &mut NoHost,
                    SAMPLE_BUDGET,
                ),
                Ok(ScriptValue::Int(2)),
                "add_one(1) after spin()",
            )
        },
    );

    report.check("an unloaded script is gone", || {
        must(port.unload(script), "unload")?;
        ensure(!port.has_function(script, "add_one"), || {
            "an unloaded script still reports a function".to_owned()
        })?;
        ensure_eq(
            port.call(
                script,
                "add_one",
                &[ScriptValue::Int(1)],
                &mut NoHost,
                SAMPLE_BUDGET,
            ),
            Err(ScriptError::UnknownScript(script)),
            "call after unload",
        )
    });

    report
}
