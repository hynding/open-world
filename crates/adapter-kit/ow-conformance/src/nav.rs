//! Checks for the navigation port.

use crate::report::{Report, ensure, ensure_err, must};
use ow_math::DVec3;
use ow_port_nav::{AgentSize, NavError, NavMeshHandle, NavPort};

/// How far a path may leave the floor, in metres: what a library rounds its floor to.
const OFF_THE_FLOOR_M: f64 = 0.3;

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

    if port.capabilities().avoids_obstacles {
        check_obstacles(port, &mut report);
    }

    report
}

/// Squares of a floor, 4 metres wide, each at a column and a row and with the heights of its
/// edges at the lesser and the greater x, in metres. Squares side by side share their corners.
fn floor(squares: &[(i8, i8, f32, f32)]) -> (Vec<[f32; 3]>, Vec<u32>) {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut indices = Vec::new();
    for (column, row, left, right) in squares {
        let (x, z) = (f32::from(*column) * 4.0, f32::from(*row) * 4.0);
        let corners = [
            [x, *left, z],
            [x + 4.0, *right, z],
            [x + 4.0, *right, z + 4.0],
            [x, *left, z + 4.0],
        ]
        .map(|corner| {
            let known = vertices.iter().position(|it| *it == corner);
            known.unwrap_or_else(|| {
                vertices.push(corner);
                vertices.len() - 1
            }) as u32
        });
        indices.extend([0, 2, 1, 0, 3, 2].map(|at: usize| corners[at]));
    }
    (vertices, indices)
}

/// What only an adapter promises that says it goes round obstacles.
fn check_obstacles(port: &mut dyn NavPort, report: &mut Report) {
    let origin = DVec3::new(-2_503_000.0, -4_660_000.0, 3_551_000.0);
    let middle = |column: f64, row: f64, height: f64| {
        origin + DVec3::new(column * 4.0 + 2.0, height, row * 4.0 + 2.0)
    };

    report.check("a path goes round a hole in the floor", || {
        // A ring of eight squares about one that is missing.
        let ring: Vec<_> = (0..9)
            .filter(|at| *at != 4)
            .map(|at| (at % 3, at / 3, 0.0, 0.0))
            .collect();
        let (vertices, indices) = floor(&ring);
        let mesh = must(
            port.build(origin, &vertices, &indices, AgentSize::default()),
            "build",
        )?;
        let (from, to) = (middle(0.0, 1.0, 0.0), middle(2.0, 1.0, 0.0));
        let path = must(port.find_path(mesh, from, to), "find_path")?;
        let ends = path.first().zip(path.last());
        let (first, last) = ends.ok_or("the path is empty")?;
        ensure(
            first.distance(from) < 1.0 && last.distance(to) < 1.0,
            || "the path does not join its two ends".to_owned(),
        )?;
        for leg in path.windows(2) {
            for part in 0..=40 {
                let at = leg[0] + (leg[1] - leg[0]) * (f64::from(part) / 40.0) - origin;
                let inside = |along: f64, least: f64, most: f64| {
                    (least + OFF_THE_FLOOR_M..most - OFF_THE_FLOOR_M).contains(&along)
                };
                ensure(!(inside(at.x, 4.0, 8.0) && inside(at.z, 4.0, 8.0)), || {
                    format!("the path crosses the hole at {:.2}, {:.2}", at.x, at.z)
                })?;
                ensure(
                    inside(at.x, -2.0 * OFF_THE_FLOOR_M, 12.0 + 2.0 * OFF_THE_FLOOR_M)
                        && inside(at.z, -2.0 * OFF_THE_FLOOR_M, 12.0 + 2.0 * OFF_THE_FLOOR_M),
                    || format!("the path leaves the floor at {:.2}, {:.2}", at.x, at.z),
                )?;
            }
        }
        must(port.remove(mesh), "remove")
    });

    report.check("no path joins two floors that do not touch", || {
        let (vertices, indices) = floor(&[(0, 0, 0.0, 0.0), (3, 0, 0.0, 0.0)]);
        let mesh = must(
            port.build(origin, &vertices, &indices, AgentSize::default()),
            "build",
        )?;
        let path = port.find_path(mesh, middle(0.0, 0.0, 0.0), middle(3.0, 0.0, 0.0));
        ensure(path == Err(NavError::NoPath), || {
            format!("got {path:?} over a gap of eight metres")
        })?;
        must(port.remove(mesh), "remove")
    });

    report.check("only who can climb a slope is sent up it", || {
        // A floor, a slope of 45 degrees and a floor four metres higher.
        let (vertices, indices) = floor(&[(0, 0, 0.0, 0.0), (1, 0, 0.0, 4.0), (2, 0, 4.0, 4.0)]);
        for (climbs_deg, gets_up) in [(60.0_f32, true), (30.0, false)] {
            let agent = AgentSize {
                max_slope_rad: climbs_deg.to_radians(),
                ..AgentSize::default()
            };
            let mesh = must(port.build(origin, &vertices, &indices, agent), "build")?;
            let path = port.find_path(mesh, middle(0.0, 0.0, 0.0), middle(2.0, 0.0, 4.0));
            ensure(path.is_ok() == gets_up, || {
                format!("who climbs {climbs_deg} degrees got {path:?}")
            })?;
            must(port.remove(mesh), "remove")?;
        }
        Ok(())
    });
}
