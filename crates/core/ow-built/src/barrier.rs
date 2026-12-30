//! Walls, fences and hedges, and the poles and wires that carry power.
//!
//! The map says where each runs and, now and then, how high it is. The rest is
//! put as one of its kind would have it.

use crate::bridge::{Bar, add_bar, beside, between};
use crate::cladding::{Cladding, add_clad_bar, plain_from_here};
use crate::docks::FIRST_BOAT;
use crate::mesh::{BuiltMesh, linear};
use crate::paint::{Laid, LaidPoint, PAINT_FROM_LEVEL, Plan};
use crate::tile::{Barrier, BarrierKind, BuiltTile, GeoPoint, Pole, PoleKind, Road, RoadPoint};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, length_2d};

/// The number of a tile's first panel, and of its first timber pole: past
/// those of everything else that stands in it.
const FIRST_PANEL: u32 = 3 << 20;
/// The number of a tile's first panel of wall or guard rail. They are counted
/// by themselves, so that a saved game's fences keep their numbers.
const FIRST_STRONG_PANEL: u32 = FIRST_PANEL + (1 << 19);
const FIRST_POLE: u32 = 1 << 22;
/// The longest a panel of wall, fence or hedge is, in metres.
const PANEL_M: f64 = 2.4;
/// How far into the ground a barrier or a pole goes, in metres, so that none
/// floats on a slope.
const SUNK_M: f64 = 0.4;
/// How far apart the posts of a guard rail stand, in metres: the longest a
/// panel of it is.
const POSTS_M: f64 = 3.8;
/// How wide a post is, in metres.
const POST_M: f64 = 0.1;
/// How far a post stands above the boards, in metres.
const POST_ABOVE_M: f64 = 0.06;
/// The highest fence that is an open railing, as along a pier, in metres: how thick and how
/// deep its rails are and at what shares of its height, and how wide and deep the board on
/// top is, in metres.
const RAILING_M: f64 = 1.25;
const RAILS_M: (f64, f64) = (0.05, 0.09);
const RAILS_AT: [f64; 3] = [0.2, 0.45, 0.7];
const CAP_M: (f64, f64) = (0.16, 0.05);
/// How far above the ground the boards of a fence begin, in metres.
const BOARDS_FROM_M: f64 = 0.06;
/// How deep the rail of a guard rail is, in metres.
pub const RAIL_DEEP_M: f64 = 0.32;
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
/// How near a pole's foot a wire's end is that it holds, in metres.
const HELD_WITHIN_M: f64 = 1.0;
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

/// The shortest barrier there is anything of, in metres.
const SHORTEST_M: f64 = 0.1;

impl BarrierKind {
    /// Every kind.
    pub const ALL: [Self; 5] = [
        Self::Wall,
        Self::RetainingWall,
        Self::Fence,
        Self::Hedge,
        Self::GuardRail,
    ];

    /// Whether a car that runs into it knocks it down.
    pub fn gives_way(self) -> bool {
        self != Self::RetainingWall
    }

    /// Whether it takes a car at speed to bring it down.
    fn is_strong(self) -> bool {
        matches!(self, Self::Wall | Self::GuardRail)
    }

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

/// A length of wall, fence, hedge or guard rail that comes down by itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    /// Its number among what stands in its tile, whatever else is there.
    pub number: u32,
    /// What it is a panel of.
    pub kind: BarrierKind,
    /// Where it begins and ends, with the height of the ground in metres.
    pub ends: (RoadPoint, RoadPoint),
    /// How high it stands, in metres.
    pub height_m: f32,
}

/// Gives the panels of a tile their numbers, asked for in the order they
/// stand in it.
#[derive(Default)]
struct PanelNumbers {
    light: u32,
    strong: u32,
}

impl PanelNumbers {
    fn next(&mut self, kind: BarrierKind) -> u32 {
        let (first, given) = if kind.is_strong() {
            (FIRST_STRONG_PANEL, &mut self.strong)
        } else {
            (FIRST_PANEL, &mut self.light)
        };
        *given += 1;
        first + *given - 1
    }
}

/// The panels of a tile's barriers, in the order they stand in it. A wall
/// that holds up the ground has none: it stays up.
pub fn panels(tile: &BuiltTile) -> Vec<Panel> {
    let ground = Ground::of(tile);
    let mut numbers = PanelNumbers::default();
    let mut found = Vec::new();
    for barrier in &tile.barriers {
        let laid = ground.laid(&barrier.points);
        for (from_m, to_m) in panels_along(barrier, &laid) {
            let number = numbers.next(barrier.kind);
            if barrier.height_m <= 0.0 {
                continue;
            }
            let (Some(from), Some(to)) = (laid.at(from_m), laid.at(to_m)) else {
                continue;
            };
            let end = |laid: LaidPoint| RoadPoint {
                point: ground.point(laid.at),
                height_m: laid.height_m as f32,
            };
            found.push(Panel {
                number,
                kind: barrier.kind,
                ends: (end(from), end(to)),
                height_m: barrier.height_m,
            });
        }
    }
    found
}

/// The timber poles of a tile with the number each has among what stands in
/// it. Towers are not among them: they stay up.
pub fn timber_poles(tile: &BuiltTile) -> impl Iterator<Item = (u32, &Pole)> {
    (FIRST_POLE..)
        .zip(&tile.poles)
        .filter(|(_, pole)| pole.kind == PoleKind::Timber)
}

/// Whether `number` is that of a panel or a pole, and not of something along
/// a street.
pub fn is_of_a_line(number: u32) -> bool {
    (FIRST_PANEL..FIRST_BOAT).contains(&number)
}

/// Where the panels of a barrier begin and end along it, in metres. Every
/// panel of a tile is counted, so all of them can be found again.
fn panels_along(barrier: &Barrier, laid: &Laid) -> Vec<(f64, f64)> {
    let total_m = laid.points.last().map_or(0.0, |last| last.along_m);
    if !barrier.kind.gives_way() || total_m < SHORTEST_M {
        return Vec::new();
    }
    let longest_m = match barrier.kind {
        BarrierKind::GuardRail => POSTS_M,
        _ => PANEL_M,
    };
    let many = (total_m / longest_m).ceil().max(1.0) as u32;
    let at = |panel: u32| total_m * f64::from(panel) / f64::from(many);
    (0..many).map(|panel| (at(panel), at(panel + 1))).collect()
}

/// The frame a tile's shapes are measured in, and the two ways through it.
struct Ground {
    frame: LocalFrame,
}

impl Ground {
    fn of(tile: &BuiltTile) -> Self {
        Self {
            frame: LocalFrame::at(tile.id.bounds().center()),
        }
    }

    fn point(&self, at: Plan) -> GeoPoint {
        let place = Geodetic::from_ecef(self.frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        GeoPoint::new(
            place.longitude_rad.to_degrees(),
            place.latitude_rad.to_degrees(),
        )
    }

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

/// Adds a barrier that nothing knocks down. The rest is drawn panel by
/// panel, by [`add_panels`].
fn add_barrier(mesh: &mut BuiltMesh, ground: &Ground, barrier: &Barrier) {
    let laid = ground.laid(&barrier.points);
    let long_m = laid.points.last().map_or(0.0, |last| last.along_m);
    if barrier.kind.gives_way() || long_m < SHORTEST_M {
        return;
    }
    let world = |at: Plan, height_m: f64| ground.world(at, height_m);
    let bar = middle_bar(barrier.kind.thick_m(), -SUNK_M, f64::from(barrier.height_m));
    let look = (linear(CONCRETE, 1.0), Cladding::Plaster);
    add_clad_bar(mesh, &world, &laid.points, &bar, look);
}

/// What a panel is drawn as. Colours are sRGB.
struct Made {
    /// The bars it is made up of, each with its colour and what covers it.
    bars: Vec<(Bar, [u8; 3], Option<Cladding>)>,
    /// How high its posts stand in metres and their colour, if it has any.
    posts: Option<(f64, [u8; 3])>,
}

/// What a panel so high is made of.
fn made_of(kind: BarrierKind, high_m: f64) -> Made {
    let thick_m = kind.thick_m();
    let one = |low_m: f64, color: [u8; 3], cladding: Option<Cladding>| Made {
        bars: vec![(middle_bar(thick_m, low_m, high_m), color, cladding)],
        posts: None,
    };
    match kind {
        BarrierKind::Wall => {
            let stone_from_m = high_m - COPING_M.0;
            let stone = middle_bar(thick_m + COPING_M.1 * 2.0, stone_from_m, high_m);
            let wall = middle_bar(thick_m, -SUNK_M, stone_from_m);
            Made {
                bars: vec![
                    (wall, STUCCO, Some(Cladding::Plaster)),
                    (stone, COPING, None),
                ],
                posts: None,
            }
        }
        BarrierKind::RetainingWall => one(-SUNK_M, CONCRETE, Some(Cladding::Plaster)),
        BarrierKind::Hedge => one(-SUNK_M, LEAVES, Some(Cladding::Leaves)),
        BarrierKind::Fence if high_m <= RAILING_M => {
            let thick_m = RAILS_M.0;
            let rails = RAILS_AT.map(|share| {
                let middle_m = high_m * share;
                let half_m = RAILS_M.1 * 0.5;
                let rail = middle_bar(thick_m, middle_m - half_m, middle_m + half_m);
                (rail, BOARDS, None)
            });
            let cap = middle_bar(CAP_M.0, high_m - CAP_M.1, high_m);
            Made {
                bars: rails.into_iter().chain([(cap, BOARDS, None)]).collect(),
                posts: Some((high_m - CAP_M.1, POSTS)),
            }
        }
        BarrierKind::Fence => Made {
            posts: Some((high_m + POST_ABOVE_M, POSTS)),
            ..one(BOARDS_FROM_M, BOARDS, Some(Cladding::Boards))
        },
        BarrierKind::GuardRail => Made {
            posts: Some((high_m, ZINC)),
            ..one(high_m - RAIL_DEEP_M, ZINC, None)
        },
    }
}

/// A post on a barrier's line, `at_m` metres along it.
fn add_post(
    mesh: &mut BuiltMesh,
    ground: &Ground,
    laid: &Laid,
    at_m: f64,
    high_m: f64,
    color: [u8; 3],
) {
    let total_m = laid.points.last().map_or(0.0, |last| last.along_m);
    let from_m = (at_m - POST_M * 0.5).clamp(0.0, (total_m - POST_M).max(0.0));
    let (Some(from), Some(to)) = (laid.at(from_m), laid.at(from_m + POST_M)) else {
        return;
    };
    // A street has hundreds: the sides share their corners, and nobody sees the foot.
    let half_m = POST_M * 0.5;
    let middle = ground.world(beside(&from, 0.0), from.height_m);
    let rings = [-SUNK_M, high_m].map(|up_m| {
        [
            (&from, -half_m),
            (&to, -half_m),
            (&to, half_m),
            (&from, half_m),
        ]
        .map(|(end, out_m)| {
            let at = ground.world(beside(end, out_m), from.height_m);
            let top = ground.world(beside(end, out_m), from.height_m + up_m);
            mesh.vertex(top, at - middle, linear(color, 1.0))
        })
    });
    let [foot, top] = rings;
    for side in 0..4 {
        let next = (side + 1) % 4;
        mesh.join([foot[side], foot[next], top[next]]);
        mesh.join([foot[side], top[next], top[side]]);
    }
    mesh.join([top[0], top[1], top[2]]);
    mesh.join([top[0], top[2], top[3]]);
}

/// Adds the panels for whose numbers `stands` says so.
fn add_panels(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    ground: &Ground,
    stands: &dyn Fn(u32) -> bool,
) {
    let world = |at: Plan, height_m: f64| ground.world(at, height_m);
    let mut numbers = PanelNumbers::default();
    for barrier in &tile.barriers {
        let laid = ground.laid(&barrier.points);
        let Made { bars, posts } = made_of(barrier.kind, f64::from(barrier.height_m));
        // How far the post at the end of the last panel is along.
        let mut posted_m = f64::NEG_INFINITY;
        // Panels that stand side by side are drawn as one, without the ends nobody sees.
        let mut runs: Vec<(f64, f64)> = Vec::new();
        let mut goes_on = false;
        for (from_m, to_m) in panels_along(barrier, &laid) {
            if !stands(numbers.next(barrier.kind)) || barrier.height_m <= 0.0 {
                goes_on = false;
                continue;
            }
            match runs.last_mut().filter(|_| goes_on) {
                Some(run) => run.1 = to_m,
                None => runs.push((from_m, to_m)),
            }
            goes_on = true;
            if let Some((high_m, color)) = posts {
                for at_m in [from_m, to_m] {
                    if at_m > posted_m {
                        add_post(mesh, ground, &laid, at_m, high_m, color);
                        posted_m = at_m;
                    }
                }
            }
        }
        for (from_m, to_m) in runs {
            let along = between(&laid, from_m, to_m);
            for (bar, color, cladding) in &bars {
                let color = linear(*color, 1.0);
                match cladding {
                    Some(cladding) => {
                        add_clad_bar(mesh, &world, &along, bar, (color, *cladding));
                    }
                    None => add_bar(mesh, &world, &along, bar, color),
                }
            }
        }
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
            .position(|there| length_2d(there.0 - at.0, there.1 - at.1) < HELD_WITHIN_M)?;
        let from = line.get(here.saturating_sub(1))?;
        let to = line.get(here + 1).or(line.get(here))?;
        let way = (to.0 - from.0, to.1 - from.1);
        let length_m = length_2d(way.0, way.1);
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
/// are held. Those that hung from a pole that is `down` are left out.
fn add_wires(mesh: &mut BuiltMesh, tile: &BuiltTile, ground: &Ground, down: &[&Pole]) {
    let color = linear(WIRE, 1.0);
    for wire in &tile.wires {
        for pair in wire.windows(2) {
            let [a, b] = pair else { continue };
            if is_loose(ground, a.point, down) || is_loose(ground, b.point, down) {
                continue;
            }
            let (from, to) = (ground.local(a.point), ground.local(b.point));
            let way = (to.0 - from.0, to.1 - from.1);
            let span_m = length_2d(way.0, way.1);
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

/// Whether the end of a wire is where a pole that is `down` held it.
fn is_loose(ground: &Ground, wire_end: GeoPoint, down: &[&Pole]) -> bool {
    let at = ground.local(wire_end);
    down.iter().any(|pole| {
        let foot = ground.local(pole.point);
        length_2d(foot.0 - at.0, foot.1 - at.1) < HELD_WITHIN_M
    })
}

/// The barriers, poles and wires of a tile as they are drawn, with those
/// that can come down only where `stands` says of their numbers that they are
/// up. A wire goes with the pole it hangs from. A tile coarser than level 15
/// shows none.
pub fn barriers_mesh_as(tile: &BuiltTile, stands: &dyn Fn(u32) -> bool) -> BuiltMesh {
    if tile.id.level < PAINT_FROM_LEVEL {
        return BuiltMesh::new(tile);
    }
    let mut mesh = barriers_mesh(tile);
    let ground = Ground::of(tile);
    add_panels(&mut mesh, tile, &ground, stands);
    let (up, down): (Vec<_>, Vec<_>) = timber_poles(tile).partition(|(number, _)| stands(*number));
    for (_, pole) in up {
        add_pole(&mut mesh, tile, &ground, pole);
    }
    let down: Vec<&Pole> = down.into_iter().map(|(_, pole)| pole).collect();
    add_wires(&mut mesh, tile, &ground, &down);
    plain_from_here(&mut mesh);
    mesh
}

/// The barriers and towers of a tile that nothing knocks down, as something
/// solid. The rest is solid thing by thing, by [`panels`] and
/// [`timber_poles`]. Whoever flies passes through the wires.
pub fn barriers_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    let ground = Ground::of(tile);
    for barrier in &tile.barriers {
        add_barrier(&mut mesh, &ground, barrier);
    }
    for pole in &tile.poles {
        if pole.kind == PoleKind::Tower {
            add_pole(&mut mesh, tile, &ground, pole);
        }
    }
    plain_from_here(&mut mesh);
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
            let mesh = barriers_mesh_as(&tile, &|_| true);
            // What gives way is solid panel by panel.
            assert_eq!(barriers_mesh(&tile).is_empty(), kind.gives_way());
            assert_eq!(panels(&tile).is_empty(), !kind.gives_way());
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
        let bare = barriers_mesh_as(&tile, &|_| true);
        let wires_at = 10.0 + PoleKind::Timber.wires_at_m(11.0) as f32;
        tile.wires
            .push(vec![point(0.0, 0.0, wires_at), point(40.0, 0.0, wires_at)]);
        assert!(barriers_mesh(&tile).is_empty());
        let drawn = barriers_mesh_as(&tile, &|_| true);
        assert!(drawn.indices.len() > bare.indices.len());
        // With one pole down its wires are gone and the other pole stands.
        let first = timber_poles(&tile).next().unwrap().0;
        let after = barriers_mesh_as(&tile, &|number| number != first);
        assert_eq!(after.indices.len() * 2, bare.indices.len());
        let mut wires = BuiltMesh::new(&tile);
        let frame = LocalFrame::at(tile.id.bounds().center());
        add_wires(&mut wires, &tile, &Ground { frame }, &[]);
        let (low, high) = heights(&wires);
        // Forty metres of wire hang 0.8 m.
        assert!((f64::from(wires_at) - low - 0.8).abs() < 0.05, "{low}");
        assert!((high - f64::from(wires_at)).abs() < 0.05, "{high}");
    }

    /// How many bars there are in a mesh, and how many posts, by their corners and triangles.
    fn bars_and_posts(mesh: &BuiltMesh) -> (usize, usize) {
        let (corners, triangles) = (mesh.positions.len(), mesh.indices.len() / 3);
        // 24 corners and 12 triangles a bar, 8 and 10 a post.
        let posts = (triangles - corners / 2) / 6;
        let bars = (corners - posts * 8) / 24;
        assert_eq!(
            (bars * 24 + posts * 8, bars * 12 + posts * 10),
            (corners, triangles)
        );
        (bars, posts)
    }

    #[test]
    fn a_fence_is_panels_and_a_gap_is_left_where_one_is_down() {
        let mut tile = BuiltTile::empty(sample_id());
        for (kind, north_m) in [(BarrierKind::Fence, 0.0), (BarrierKind::Hedge, 20.0)] {
            tile.barriers.push(Barrier {
                kind,
                points: vec![point(0.0, north_m, 10.0), point(9.0, north_m, 12.0)],
                height_m: 1.5,
            });
        }
        let all = panels(&tile);
        assert_eq!(all.len(), 8);
        let numbers: Vec<u32> = all.iter().map(|panel| panel.number).collect();
        assert_eq!(numbers, (FIRST_PANEL..FIRST_PANEL + 8).collect::<Vec<_>>());
        let second = all[1];
        assert!((second.ends.0.height_m - 10.5).abs() < 0.02, "{second:?}");
        assert!((second.ends.1.height_m - 11.0).abs() < 0.02, "{second:?}");
        assert_eq!(all[2].ends.0, second.ends.1);
        // One run of panels and five posts of fence, and one of hedge.
        assert_eq!(bars_and_posts(&barriers_mesh_as(&tile, &|_| true)), (2, 5));
        // A panel that is down leaves the posts of those beside it.
        let gap = barriers_mesh_as(&tile, &|number| number != second.number);
        let mut without = tile.clone();
        assert_eq!(without.leave_out_fences(at(0.0, 0.0), 0.1), 0);
        assert!(without.leave_out_fences(at(0.0, 0.0), 1_000.0) > 0);
        assert!(panels(&without).is_empty());
        assert_eq!(
            bars_and_posts(&barriers_mesh_as(&without, &|_| true)),
            (0, 0)
        );
        assert_eq!(bars_and_posts(&gap), (3, 5));
        let end = barriers_mesh_as(&tile, &|number| number != FIRST_PANEL);
        assert_eq!(bars_and_posts(&end), (2, 4));
    }

    #[test]
    fn walls_and_rails_are_numbered_apart_from_fences() {
        let mut tile = BuiltTile::empty(sample_id());
        for (kind, north_m) in [
            (BarrierKind::Wall, 0.0),
            (BarrierKind::Fence, 20.0),
            (BarrierKind::GuardRail, 40.0),
        ] {
            tile.barriers.push(Barrier {
                kind,
                points: vec![point(0.0, north_m, 10.0), point(9.0, north_m, 10.0)],
                height_m: 1.5,
            });
        }
        let numbers = |wanted: BarrierKind| -> Vec<u32> {
            panels(&tile)
                .iter()
                .filter(|panel| panel.kind == wanted)
                .map(|panel| panel.number)
                .collect()
        };
        let from = |first: u32, many: u32| (first..first + many).collect::<Vec<_>>();
        assert_eq!(numbers(BarrierKind::Fence), from(FIRST_PANEL, 4));
        assert_eq!(numbers(BarrierKind::Wall), from(FIRST_STRONG_PANEL, 4));
        assert_eq!(
            numbers(BarrierKind::GuardRail),
            from(FIRST_STRONG_PANEL + 4, 3)
        );
        // Wall and stone, fence as before, and a rail on four posts. A gap leaves two runs.
        let all = barriers_mesh_as(&tile, &|_| true);
        assert_eq!(bars_and_posts(&all), (4, 9));
        let gap = barriers_mesh_as(&tile, &|number| number != FIRST_STRONG_PANEL + 1);
        assert_eq!(bars_and_posts(&gap), (6, 9));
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
