//! Walls, fences and hedges, and the poles and wires that carry power.
//!
//! The map says where each runs and, now and then, how high it is. The rest is
//! put as one of its kind would have it.

use crate::bridge::{Bar, add_bar, between};
use crate::mesh::{BuiltMesh, linear};
use crate::paint::{Laid, LaidPoint, PAINT_FROM_LEVEL, Plan};
use crate::tile::{Barrier, BarrierKind, BuiltTile, GeoPoint, Pole, PoleKind, Road, RoadPoint};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// How far into the ground a barrier or a pole goes, in metres, so that none
/// floats on a slope.
const SUNK_M: f64 = 0.4;
/// How far apart the posts of a fence and of a guard rail stand, in metres.
const POSTS_M: (f64, f64) = (2.4, 3.8);
/// How wide a post is, in metres.
const POST_M: f64 = 0.1;
/// How far a post stands above the boards, in metres.
const POST_ABOVE_M: f64 = 0.06;
/// How far above the ground the boards of a fence begin, in metres.
const BOARDS_FROM_M: f64 = 0.06;
/// How deep the rail of a guard rail is, in metres.
const RAIL_M: f64 = 0.32;
/// How thick the stone along the top of a wall is, and how far it stands out,
/// in metres.
const COPING_M: (f64, f64) = (0.07, 0.03);
/// How wide a timber pole is, in metres.
const TIMBER_POLE_M: f64 = 0.28;
/// How far below the top of a pole its wires hang, in metres.
const WIRES_BELOW_TOP_M: f64 = 0.35;
/// How long the arm of a timber pole and of a lattice tower is, in metres.
const ARMS_M: (f64, f64) = (2.2, 9.0);
/// How far apart the legs of a lattice tower are at its foot, as a share of
/// its height, and how thick they are, in metres.
const TOWER_FOOT: f64 = 0.16;
const TOWER_LEG_M: f64 = 0.22;
/// How many stages of bracing a lattice tower has.
const TOWER_STAGES: usize = 5;
/// How wide a wire is drawn, in metres: wider than it is, to be seen at all.
const WIRE_M: f64 = 0.035;
/// How far a wire hangs down in the middle, as a share of the span.
const SAG: f64 = 0.02;
/// How many straight pieces a span is drawn in.
const SPAN_PIECES: usize = 6;

const STUCCO: [u8; 3] = [206, 196, 178];
const COPING: [u8; 3] = [176, 168, 154];
const CONCRETE: [u8; 3] = [158, 154, 146];
const BOARDS: [u8; 3] = [138, 108, 78];
const POSTS: [u8; 3] = [112, 88, 64];
const LEAVES: [u8; 3] = [62, 88, 48];
const ZINC: [u8; 3] = [150, 154, 158];
const POLE_TIMBER: [u8; 3] = [94, 74, 56];
const WIRE: [u8; 3] = [40, 40, 42];

impl BarrierKind {
    /// Every kind.
    pub const ALL: [Self; 5] = [
        Self::Wall,
        Self::RetainingWall,
        Self::Fence,
        Self::Hedge,
        Self::GuardRail,
    ];

    /// How thick it is, in metres.
    pub fn thick_m(self) -> f64 {
        match self {
            Self::Wall => 0.2,
            Self::RetainingWall => 0.3,
            Self::Fence => 0.05,
            Self::Hedge => 0.8,
            Self::GuardRail => 0.08,
        }
    }

    /// How high one is where the map does not say, in metres.
    pub fn usual_height_m(self) -> f64 {
        match self {
            Self::Wall | Self::Fence => 1.7,
            Self::RetainingWall => 1.2,
            Self::Hedge => 1.5,
            Self::GuardRail => 0.75,
        }
    }
}

impl PoleKind {
    /// How high one is where the map does not say, in metres.
    pub fn usual_height_m(self) -> f64 {
        match self {
            Self::Timber => 11.0,
            Self::Tower => 32.0,
        }
    }

    /// How far above its foot the wires of one so many metres high hang, in
    /// metres.
    pub fn wires_at_m(self, height_m: f64) -> f64 {
        height_m - WIRES_BELOW_TOP_M
    }
}

/// The frame a tile's shapes are measured in, and the two ways through it.
struct Ground {
    frame: LocalFrame,
}

impl Ground {
    fn local(&self, point: GeoPoint) -> Plan {
        let at = self.frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    }

    fn world(&self, at: Plan, height_m: f64) -> DVec3 {
        let foot = Geodetic::from_ecef(self.frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        Geodetic { height_m, ..foot }.to_ecef()
    }

    fn laid(&self, points: &[RoadPoint]) -> Laid {
        let line: Vec<Plan> = points.iter().map(|point| self.local(point.point)).collect();
        let road = Road {
            points: points.to_vec(),
            ..Road::default()
        };
        Laid::new(&road, &line)
    }
}

/// A bar as wide as `thick_m` metres with its middle on the line.
fn middle_bar(thick_m: f64, low_m: f64, high_m: f64) -> Bar {
    Bar {
        right_m: -thick_m * 0.5,
        left_m: thick_m * 0.5,
        low_m,
        high_m,
    }
}

fn add_barrier(mesh: &mut BuiltMesh, ground: &Ground, barrier: &Barrier) {
    let laid = ground.laid(&barrier.points);
    let (Some(first), Some(last)) = (laid.points.first(), laid.points.last()) else {
        return;
    };
    let total_m = last.along_m;
    if total_m < 0.1 || first.along_m != 0.0 {
        return;
    }
    let world = |at: Plan, height_m: f64| ground.world(at, height_m);
    let high_m = f64::from(barrier.height_m);
    let thick_m = barrier.kind.thick_m();
    let along: &[LaidPoint] = &laid.points;
    let mut bar = |low_m: f64, high_m: f64, thick_m: f64, color: [u8; 3]| {
        let bar = middle_bar(thick_m, low_m, high_m);
        add_bar(mesh, &world, along, &bar, linear(color, 1.0));
    };
    let posts_m = match barrier.kind {
        BarrierKind::Wall => {
            bar(-SUNK_M, high_m - COPING_M.0, thick_m, STUCCO);
            bar(
                high_m - COPING_M.0,
                high_m,
                thick_m + COPING_M.1 * 2.0,
                COPING,
            );
            return;
        }
        BarrierKind::RetainingWall => {
            bar(-SUNK_M, high_m, thick_m, CONCRETE);
            return;
        }
        BarrierKind::Hedge => {
            bar(-SUNK_M, high_m, thick_m, LEAVES);
            return;
        }
        BarrierKind::Fence => {
            bar(BOARDS_FROM_M, high_m, thick_m, BOARDS);
            POSTS_M.0
        }
        BarrierKind::GuardRail => {
            bar(high_m - RAIL_M, high_m, thick_m, ZINC);
            POSTS_M.1
        }
    };
    let (color, above_m) = match barrier.kind {
        BarrierKind::Fence => (POSTS, POST_ABOVE_M),
        _ => (ZINC, 0.0),
    };
    let gaps = (total_m / posts_m).ceil().max(1.0) as u32;
    for post in 0..=gaps {
        let at_m = total_m * f64::from(post) / f64::from(gaps);
        let from_m = (at_m - POST_M * 0.5).clamp(0.0, (total_m - POST_M).max(0.0));
        let along = between(&laid, from_m, from_m + POST_M);
        let bar = middle_bar(POST_M, -SUNK_M, high_m + above_m);
        add_bar(mesh, &world, &along, &bar, linear(color, 1.0));
    }
}

/// A straight beam with four flat sides from one place to another, each in
/// metres east, north and up.
fn add_beam(
    mesh: &mut BuiltMesh,
    ground: &Ground,
    (from, to): ((f64, f64, f64), (f64, f64, f64)),
    thick_m: f64,
    color: [f32; 4],
) {
    let (from, to) = (
        DVec3::new(from.0, from.1, from.2),
        DVec3::new(to.0, to.1, to.2),
    );
    let way = (to - from).normalize_or(DVec3::Z);
    // Across it on the level, and square to both. Straight up, east will do.
    let across = way.cross(DVec3::Z).normalize_or(DVec3::X) * (thick_m * 0.5);
    let over = across.cross(way).normalize_or(DVec3::Y) * (thick_m * 0.5);
    let ring = |end: DVec3| {
        [
            end + across + over,
            end - across + over,
            end - across - over,
            end + across - over,
        ]
        .map(|corner| ground.world((corner.x, corner.y), corner.z))
    };
    let (low, high) = (ring(from), ring(to));
    for side in 0..4 {
        let next = (side + 1) % 4;
        mesh.quad([low[side], high[side], high[next], low[next]], color);
    }
    mesh.quad(low, color);
    mesh.quad([high[3], high[2], high[1], high[0]], color);
}

/// The way the wires at a pole run, one metre long, if any come to it.
fn wires_run(tile: &BuiltTile, ground: &Ground, at: Plan) -> Option<Plan> {
    tile.wires.iter().find_map(|wire| {
        let line: Vec<Plan> = wire.iter().map(|point| ground.local(point.point)).collect();
        let here = line
            .iter()
            .position(|there| (there.0 - at.0).hypot(there.1 - at.1) < 1.0)?;
        let from = line.get(here.saturating_sub(1))?;
        let to = line.get(here + 1).or(line.get(here))?;
        let way = (to.0 - from.0, to.1 - from.1);
        let length_m = way.0.hypot(way.1);
        (length_m > 1e-3).then(|| (way.0 / length_m, way.1 / length_m))
    })
}

fn add_pole(mesh: &mut BuiltMesh, tile: &BuiltTile, ground: &Ground, pole: &Pole) {
    let at = ground.local(pole.point);
    let base_m = f64::from(pole.base_m);
    let high_m = f64::from(pole.height_m);
    let way = wires_run(tile, ground, at).unwrap_or((0.0, 1.0));
    let across = (way.1, -way.0);
    let place = |along: f64, aside: f64, up_m: f64| {
        (
            at.0 + way.0 * along + across.0 * aside,
            at.1 + way.1 * along + across.1 * aside,
            base_m + up_m,
        )
    };
    let mut beam = |from, to, thick_m: f64, color: [u8; 3]| {
        add_beam(mesh, ground, (from, to), thick_m, linear(color, 1.0));
    };
    match pole.kind {
        PoleKind::Timber => {
            let top = place(0.0, 0.0, high_m);
            beam(place(0.0, 0.0, -SUNK_M), top, TIMBER_POLE_M, POLE_TIMBER);
            let arm_m = high_m - WIRES_BELOW_TOP_M;
            beam(
                place(0.0, -ARMS_M.0 * 0.5, arm_m),
                place(0.0, ARMS_M.0 * 0.5, arm_m),
                0.12,
                POLE_TIMBER,
            );
        }
        PoleKind::Tower => {
            let half_m = |up_m: f64| {
                let share = (up_m / high_m.max(1.0)).clamp(0.0, 1.0);
                high_m * TOWER_FOOT * 0.5 * (1.0 - share * 0.85)
            };
            let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
            let corner = |(along, aside): (f64, f64), up_m: f64| {
                place(along * half_m(up_m), aside * half_m(up_m), up_m)
            };
            for leg in corners {
                beam(corner(leg, -SUNK_M), corner(leg, high_m), TOWER_LEG_M, ZINC);
            }
            for stage in 0..TOWER_STAGES {
                let up_m = |stage: usize| high_m * stage as f64 / TOWER_STAGES as f64;
                for (a, b) in corners.into_iter().zip(corners.into_iter().cycle().skip(1)) {
                    let (low, high) = (up_m(stage), up_m(stage + 1));
                    beam(corner(a, low), corner(b, high), 0.1, ZINC);
                    beam(corner(b, low), corner(a, high), 0.1, ZINC);
                }
            }
            let arm_m = high_m - WIRES_BELOW_TOP_M;
            for down_m in [0.0, 4.0, 8.0] {
                beam(
                    place(0.0, -ARMS_M.1 * 0.5, arm_m - down_m),
                    place(0.0, ARMS_M.1 * 0.5, arm_m - down_m),
                    0.2,
                    ZINC,
                );
            }
        }
    }
}

/// Adds the wires of a tile, three side by side, hanging between where they
/// are held.
fn add_wires(mesh: &mut BuiltMesh, tile: &BuiltTile, ground: &Ground) {
    let color = linear(WIRE, 1.0);
    for wire in &tile.wires {
        for pair in wire.windows(2) {
            let [a, b] = pair else { continue };
            let (from, to) = (ground.local(a.point), ground.local(b.point));
            let way = (to.0 - from.0, to.1 - from.1);
            let span_m = way.0.hypot(way.1);
            if span_m < 0.5 {
                continue;
            }
            let across = (way.1 / span_m, -way.0 / span_m);
            for aside_m in [-ARMS_M.0 * 0.45, 0.0, ARMS_M.0 * 0.45] {
                let place = |piece: usize| {
                    let share = piece as f64 / SPAN_PIECES as f64;
                    let hangs_m = span_m * SAG * 4.0 * share * (1.0 - share);
                    let (low, high) = (f64::from(a.height_m), f64::from(b.height_m));
                    (
                        from.0 + way.0 * share + across.0 * aside_m,
                        from.1 + way.1 * share + across.1 * aside_m,
                        low + (high - low) * share - hangs_m,
                    )
                };
                for piece in 0..SPAN_PIECES {
                    let ends = (place(piece), place(piece + 1));
                    add_beam(mesh, ground, ends, WIRE_M, color);
                }
            }
        }
    }
}

fn add_solid(mesh: &mut BuiltMesh, tile: &BuiltTile, ground: &Ground) {
    for barrier in &tile.barriers {
        add_barrier(mesh, ground, barrier);
    }
    for pole in &tile.poles {
        add_pole(mesh, tile, ground, pole);
    }
}

/// The barriers, poles and wires of a tile as they are drawn. A tile
/// coarser than level 15 shows none.
pub fn barriers_mesh_with_wires(tile: &BuiltTile) -> BuiltMesh {
    if tile.id.level < PAINT_FROM_LEVEL {
        return BuiltMesh::new(tile);
    }
    let mut mesh = barriers_mesh(tile);
    let ground = Ground {
        frame: LocalFrame::at(tile.id.bounds().center()),
    };
    add_wires(&mut mesh, tile, &ground);
    mesh
}

/// The barriers and poles of a tile as something solid. Whoever flies
/// passes through the wires, which are left out.
pub fn barriers_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    let ground = Ground {
        frame: LocalFrame::at(tile.id.bounds().center()),
    };
    add_solid(&mut mesh, tile, &ground);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample_id;

    fn at(east_m: f64, north_m: f64) -> GeoPoint {
        GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0)
    }

    fn point(east_m: f64, north_m: f64, height_m: f32) -> RoadPoint {
        RoadPoint {
            point: at(east_m, north_m),
            height_m,
        }
    }

    /// The lowest and highest corners of a mesh, in metres above the
    /// ellipsoid.
    fn heights(mesh: &BuiltMesh) -> (f64, f64) {
        mesh.positions
            .iter()
            .map(|corner| {
                let [x, y, z] = corner.map(f64::from);
                Geodetic::from_ecef(mesh.center + DVec3::new(x, y, z)).height_m
            })
            .fold((f64::MAX, f64::MIN), |(low, high), height| {
                (low.min(height), high.max(height))
            })
    }

    #[test]
    fn each_kind_of_barrier_stands_on_its_ground_as_high_as_it_says() {
        for kind in BarrierKind::ALL {
            let mut tile = BuiltTile::empty(sample_id());
            tile.barriers.push(Barrier {
                kind,
                points: vec![point(0.0, 0.0, 10.0), point(12.0, 0.0, 10.0)],
                height_m: 1.5,
            });
            let mesh = barriers_mesh(&tile);
            let (low, high) = heights(&mesh);
            assert!((9.5..10.0).contains(&low), "{kind:?} {low}");
            assert!((11.4..11.7).contains(&high), "{kind:?} {high}");
        }
    }

    #[test]
    fn wires_hang_between_poles_and_are_not_solid() {
        let mut tile = BuiltTile::empty(sample_id());
        for east_m in [0.0, 40.0] {
            tile.poles.push(Pole {
                kind: PoleKind::Timber,
                point: at(east_m, 0.0),
                base_m: 10.0,
                height_m: 11.0,
            });
        }
        let solid = barriers_mesh(&tile);
        let wires_at = 10.0 + PoleKind::Timber.wires_at_m(11.0) as f32;
        tile.wires
            .push(vec![point(0.0, 0.0, wires_at), point(40.0, 0.0, wires_at)]);
        assert_eq!(barriers_mesh(&tile).indices.len(), solid.indices.len());
        let drawn = barriers_mesh_with_wires(&tile);
        assert!(drawn.indices.len() > solid.indices.len());
        let mut wires = BuiltMesh::new(&tile);
        let frame = LocalFrame::at(tile.id.bounds().center());
        add_wires(&mut wires, &tile, &Ground { frame });
        let (low, high) = heights(&wires);
        // Forty metres of wire hang 0.8 m.
        assert!((f64::from(wires_at) - low - 0.8).abs() < 0.05, "{low}");
        assert!((high - f64::from(wires_at)).abs() < 0.05, "{high}");
    }

    #[test]
    fn a_tower_is_as_high_as_it_says() {
        let mut tile = BuiltTile::empty(sample_id());
        tile.poles.push(Pole {
            kind: PoleKind::Tower,
            point: at(0.0, 0.0),
            base_m: 100.0,
            height_m: 32.0,
        });
        let (low, high) = heights(&barriers_mesh(&tile));
        assert!((99.0..100.0).contains(&low) && (131.9..132.4).contains(&high));
    }
}
