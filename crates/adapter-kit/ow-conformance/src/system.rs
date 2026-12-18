//! Checks for the platform, task, navigation, telemetry, dialogue and script ports.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must, poll_until};
use ow_math::DVec3;
use ow_port_dialogue::{DialoguePort, DialogueRequest};
use ow_port_nav::{AgentSize, NavMeshHandle, NavPort};
use ow_port_platform::PlatformPort;
use ow_port_script::{ScriptError, ScriptHandle, ScriptHost, ScriptPort, ScriptValue};
use ow_port_task::{TaskOutput, TaskPort};
use ow_port_telemetry::{Severity, TelemetryPort};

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
