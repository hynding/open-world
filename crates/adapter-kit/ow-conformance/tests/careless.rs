#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! A check that nothing can fail proves nothing. Here adapters that promise more than they do
//! are caught, and a small true one passes where no outside library is used yet.

use ow_conformance::{Report, TileSamples, check_heard, check_nav, check_pictures, check_tiles};
use ow_math::DVec3;
use ow_null::{NullAudio, NullCodec, NullGeodata, NullNav};
use ow_port_geodata::TileAddress;
use ow_port_nav::{AgentSize, NavCapabilities, NavError, NavMeshHandle, NavPort};
use std::collections::{BTreeMap, VecDeque};

fn failed(report: &Report) -> Vec<&'static str> {
    report.failures().iter().map(|it| it.name).collect()
}

#[test]
fn adapters_that_do_nothing_are_not_taken_for_real_ones() {
    assert!(!failed(&check_heard(&mut NullAudio::new())).is_empty());
    assert!(!failed(&check_pictures(&NullCodec)).is_empty());
    let samples = TileSamples {
        address: TileAddress {
            layer: "terrain".to_owned(),
            state: "base".to_owned(),
            level: 1,
            x: 0,
            y: 1,
        },
        tile: vec![1],
        index: vec![2],
    };
    assert!(!failed(&check_tiles(&mut NullGeodata::new(), &samples)).is_empty());
}

/// Walks straight on, and says that it goes round things.
struct Boaster(NullNav);

impl NavPort for Boaster {
    fn capabilities(&self) -> NavCapabilities {
        NavCapabilities {
            avoids_obstacles: true,
            ..self.0.capabilities()
        }
    }
    fn build(
        &mut self,
        origin: DVec3,
        vertices: &[[f32; 3]],
        indices: &[u32],
        agent: AgentSize,
    ) -> Result<NavMeshHandle, NavError> {
        self.0.build(origin, vertices, indices, agent)
    }
    fn remove(&mut self, mesh: NavMeshHandle) -> Result<(), NavError> {
        self.0.remove(mesh)
    }
    fn find_path(
        &self,
        mesh: NavMeshHandle,
        from: DVec3,
        to: DVec3,
    ) -> Result<Vec<DVec3>, NavError> {
        self.0.find_path(mesh, from, to)
    }
}

#[test]
fn a_walker_that_says_it_goes_round_things_has_to() {
    let report = check_nav(&mut Boaster(NullNav::new()));
    assert_eq!(failed(&report).len(), 3, "{report:?}");
}

/// Goes from triangle to triangle through the middles of the edges they share.
#[derive(Default)]
struct TriangleWalker {
    made: u64,
    meshes: BTreeMap<NavMeshHandle, Vec<[DVec3; 3]>>,
}

/// Whether a place is above or below a triangle.
fn holds(triangle: &[DVec3; 3], at: DVec3) -> bool {
    let side = |from: DVec3, to: DVec3| {
        (to.x - from.x) * (at.z - from.z) - (to.z - from.z) * (at.x - from.x)
    };
    let [a, b, c] = *triangle;
    let sides = [side(a, b), side(b, c), side(c, a)];
    sides.iter().all(|it| *it <= 0.0) || sides.iter().all(|it| *it >= 0.0)
}

/// The middle of the edge that two triangles share.
fn door(one: &[DVec3; 3], other: &[DVec3; 3]) -> Option<DVec3> {
    let shared: Vec<_> = one.iter().filter(|it| other.contains(it)).collect();
    (shared.len() == 2).then(|| (*shared[0] + *shared[1]) * 0.5)
}

impl NavPort for TriangleWalker {
    fn capabilities(&self) -> NavCapabilities {
        NavCapabilities {
            adapter_name: "triangles".to_owned(),
            avoids_obstacles: true,
        }
    }

    fn build(
        &mut self,
        origin: DVec3,
        vertices: &[[f32; 3]],
        indices: &[u32],
        agent: AgentSize,
    ) -> Result<NavMeshHandle, NavError> {
        let corner = |at: &u32| {
            let it = vertices.get(*at as usize);
            it.map(|[x, y, z]| origin + DVec3::new(f64::from(*x), f64::from(*y), f64::from(*z)))
        };
        let mut floor = Vec::new();
        for triangle in indices.chunks(3) {
            let corners: Option<Vec<_>> = triangle.iter().map(corner).collect();
            let Some([a, b, c]) = corners.as_deref() else {
                return Err(NavError::BuildFailed("not triangles".to_owned()));
            };
            let up = (*b - *a).cross(*c - *a).normalize_or(DVec3::ZERO);
            if up.y.abs() >= f64::from(agent.max_slope_rad).cos() {
                floor.push([*a, *b, *c]);
            }
        }
        self.made += 1;
        self.meshes.insert(NavMeshHandle(self.made), floor);
        Ok(NavMeshHandle(self.made))
    }

    fn remove(&mut self, mesh: NavMeshHandle) -> Result<(), NavError> {
        let gone = self.meshes.remove(&mesh);
        gone.map(|_| ()).ok_or(NavError::UnknownMesh(mesh))
    }

    fn find_path(
        &self,
        mesh: NavMeshHandle,
        from: DVec3,
        to: DVec3,
    ) -> Result<Vec<DVec3>, NavError> {
        let floor = self.meshes.get(&mesh).ok_or(NavError::UnknownMesh(mesh))?;
        let under = |at| floor.iter().position(|it| holds(it, at));
        let start = under(from).ok_or(NavError::NoPath)?;
        let end = under(to).ok_or(NavError::NoPath)?;
        // Looked for from the end, so that following it back leads forwards.
        let mut next: BTreeMap<usize, (usize, DVec3)> = BTreeMap::new();
        let mut waiting = VecDeque::from([end]);
        while let Some(at) = waiting.pop_front() {
            for (beside, triangle) in floor.iter().enumerate() {
                if beside == end || next.contains_key(&beside) {
                    continue;
                }
                if let Some(middle) = door(triangle, &floor[at]) {
                    next.insert(beside, (at, middle));
                    waiting.push_back(beside);
                }
            }
        }
        let (mut at, mut path) = (start, vec![from]);
        while at != end {
            let (on, middle) = next.get(&at).ok_or(NavError::NoPath)?;
            path.push(*middle);
            at = *on;
        }
        path.push(to);
        Ok(path)
    }
}

#[test]
fn a_walker_that_goes_round_things_passes() {
    check_nav(&mut TriangleWalker::default())
        .into_result()
        .unwrap();
}
