//! What lives on the rocks that the sea comes up to: mussels and barnacles where only the high
//! tide reaches, anemones and stars lower down, urchins and lobsters where it is never dry; and
//! the water that stands in the tide pools with what lives in that.
//!
//! None of it is sent. What grows on a piece of rock follows from which piece it is, so that
//! players side by side see the same. An anemone the sea has left, or somebody stands on, draws
//! its arms in.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, erase, push_piece, show};
use crate::earth::terrain::MEAN_TIDE_M;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, RenderPort};
use ow_session::NetId;
use ow_terrain::TidePool;
use std::f32::consts::TAU;

/// How far from the eye they are drawn, in metres, and how high over the sea it may be.
const SEEN_WITHIN_M: f64 = 18.0;
const SEEN_FROM_M: f64 = 14.0;
/// It is looked again what is about once the eye has gone this far, in metres, and at least
/// this often, in seconds, for the rock may not have arrived.
const LOOKED_AFTER_M: f64 = 3.0;
const LOOKED_EVERY_S: f64 = 2.0;
/// The most there are at once.
const MOST: usize = 320;
/// How far below a surface something is before it counts as under water, in metres.
const COVERED_M: f64 = 0.03;
/// How near somebody has to be for an anemone to draw its arms in, in metres.
const TOUCHED_M: f64 = 0.75;
/// Salt for the generator of a piece of rock.
const SALT: u64 = 0x7469_6465;

/// The kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A bed of mussels.
    Mussels,
    /// Barnacles, close together.
    Barnacles,
    /// A green anemone.
    Anemone,
    /// A purple urchin.
    Urchin,
    /// An ochre star, or a purple one of the same kind.
    Star,
    /// A spiny lobster.
    Lobster,
}

/// Where a kind lives.
struct Zone {
    kind: Kind,
    /// Over the sea as it stands on average, from and to, in metres.
    heights_m: (f64, f64),
    /// How many there are on a square metre of rock there.
    per_m2: f64,
    /// The same in the hollow of a tide pool, however high that is.
    in_pool_per_m2: f64,
}

const ZONES: [Zone; 6] = [
    zone(Kind::Barnacles, (0.35, 1.5), 1.5, 0.0),
    zone(Kind::Mussels, (-0.35, 0.95), 1.6, 0.2),
    zone(Kind::Anemone, (-1.3, 0.25), 0.9, 2.2),
    zone(Kind::Star, (-1.6, 0.1), 0.3, 0.35),
    zone(Kind::Urchin, (-6.0, -0.45), 0.9, 1.5),
    zone(Kind::Lobster, (-8.0, -1.3), 0.08, 0.0),
];

const fn zone(kind: Kind, heights_m: (f64, f64), per_m2: f64, in_pool_per_m2: f64) -> Zone {
    Zone {
        kind,
        heights_m,
        per_m2,
        in_pool_per_m2,
    }
}

/// How steeply a rock may fall away, as how much of its front looks up, from and to, for a star
/// or a lobster to hold on to it. The others grow on any wall.
const LOBSTER_UP: f32 = 0.55;

/// The colours, linear.
const MUSSEL: [[f32; 3]; 3] = [
    [0.018, 0.02, 0.034],
    [0.03, 0.028, 0.03],
    [0.03, 0.04, 0.075],
];
const BARNACLE: [f32; 3] = [0.5, 0.47, 0.4];
const ANEMONE: [[f32; 3]; 2] = [[0.07, 0.24, 0.1], [0.12, 0.27, 0.08]];
const ANEMONE_TIP: [f32; 3] = [0.42, 0.5, 0.3];
const ANEMONE_SHUT: [f32; 3] = [0.05, 0.085, 0.045];
const URCHIN: [[f32; 3]; 2] = [[0.11, 0.03, 0.17], [0.17, 0.035, 0.1]];
const STAR: [[f32; 3]; 3] = [[0.5, 0.17, 0.03], [0.42, 0.1, 0.03], [0.16, 0.05, 0.17]];
const LOBSTER: [f32; 3] = [0.27, 0.06, 0.025];
/// The water in a pool, with how much it hides.
const WATER: [f32; 4] = [0.03, 0.1, 0.1, 0.34];

/// One piece of rock near the eye: its corners in Earth-centred metres, and which it is.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RockPiece {
    /// Its corners, against the clock from outside.
    pub(crate) corners: [DVec3; 3],
    /// What tells it from every other.
    pub(crate) seed: u64,
}

/// Something that lives there.
#[derive(Debug, Clone, Copy)]
struct Dweller {
    kind: Kind,
    /// Where it holds on, in Earth-centred metres, and which way the rock faces there.
    at: DVec3,
    faces: DVec3,
    /// How high it is, in metres above the ellipsoid, and whether it is in a tide pool.
    height_m: f64,
    in_pool: bool,
    seed: u64,
}

/// Everything that lives on the rocks round the eye.
#[derive(Debug, Default)]
pub(crate) struct TidePoolLife {
    dwellers: Vec<Dweller>,
    pools: Vec<TidePool>,
    looked: Option<(DVec3, f64)>,
    /// Which anemones had their arms out when they were last drawn.
    open: Vec<bool>,
    drawn: Option<Drawn>,
    water: Option<Drawn>,
    materials: Option<(MaterialHandle, MaterialHandle)>,
}

impl TidePoolLife {
    /// How many things live there, a bed of mussels counting as one.
    pub(crate) fn count(&self) -> usize {
        self.dwellers.len()
    }

    /// Draws them round `eye` at `seconds` of the world's clock, in a sea that stands at
    /// `level_m`. `who` is where everyone near is, and `rock` gives the rock and the pools within
    /// so many metres of the eye; it is asked now and then.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (seconds, level_m): (f64, f64),
        who: &[(NetId, DVec3)],
        rock: &dyn Fn(f64) -> (Vec<RockPiece>, Vec<TidePool>),
    ) {
        let render = ports.render.as_mut();
        let place = Geodetic::from_ecef(eye);
        if place.height_m - level_m > SEEN_FROM_M {
            if self.looked.take().is_some() {
                self.dwellers.clear();
                self.pools.clear();
                erase(render, &mut self.drawn);
                erase(render, &mut self.water);
            }
            return;
        }
        let looks = self.looked.is_none_or(|(from, at_s)| {
            from.distance(eye) > LOOKED_AFTER_M
                || !(0.0..LOOKED_EVERY_S).contains(&(seconds - at_s))
        });
        let mut is_changed = false;
        if looks {
            let (pieces, pools) = rock(SEEN_WITHIN_M);
            let dwellers = settle(&pieces, &pools, eye);
            is_changed = dwellers.len() != self.dwellers.len()
                || dwellers
                    .iter()
                    .zip(&self.dwellers)
                    .any(|(one, other)| one.seed != other.seed)
                || pools != self.pools;
            self.looked = Some((eye, seconds));
            self.dwellers = dwellers;
            self.pools = pools;
        }
        let open: Vec<bool> = (self.dwellers.iter())
            .map(|dweller| is_open(dweller, level_m, who))
            .collect();
        if !is_changed && open == self.open {
            return;
        }
        erase(render, &mut self.drawn);
        erase(render, &mut self.water);
        let frame = LocalFrame::at(Geodetic {
            height_m: level_m,
            ..place
        });
        let mut mesh = MeshData::default();
        for (dweller, is_open) in self.dwellers.iter().zip(&open) {
            let faces = frame.direction_to_local(dweller.faces).as_vec3();
            let rock = Rock::at(frame.to_local(dweller.at).as_vec3(), faces);
            push_dweller(&mut mesh, &rock, dweller, *is_open);
        }
        self.open = open;
        let mut water = MeshData::default();
        for pool in &self.pools {
            push_water(&mut water, pool, &frame);
        }
        if let Some((skin, clear)) = self.materials_in(render) {
            self.drawn = show(render, mesh, skin, &frame);
            self.water = show(render, water, clear, &frame);
        }
    }

    fn materials_in(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Option<(MaterialHandle, MaterialHandle)> {
        if self.materials.is_none() {
            let skin = render.create_material(MaterialDesc {
                roughness: 0.45,
                double_sided: true,
                ..MaterialDesc::default()
            });
            let water = render.create_material(MaterialDesc {
                roughness: 0.06,
                alpha_blend: true,
                double_sided: true,
                ..MaterialDesc::default()
            });
            self.materials = skin.ok().zip(water.ok());
        }
        self.materials
    }
}

/// Whether an anemone has its arms out: under water, with nobody by.
fn is_open(dweller: &Dweller, level_m: f64, who: &[(NetId, DVec3)]) -> bool {
    dweller.kind == Kind::Anemone
        && (dweller.in_pool || dweller.height_m < level_m - COVERED_M)
        && !who
            .iter()
            .any(|(_, at)| at.distance(dweller.at) < TOUCHED_M)
}

/// Whether a place is over the water of a tide pool, or under it.
fn is_in(pool: &TidePool, at: DVec3, height_m: f64) -> bool {
    let middle = pool.middle.to_ecef();
    let reach_m = |edge: &Geodetic| edge.to_ecef().distance(middle);
    let wide_m = pool.edge.iter().map(reach_m).fold(0.0, f64::max);
    if height_m > pool.middle.height_m - COVERED_M || at.distance(middle) > wide_m {
        return false;
    }
    // Under the rim of the rock, and not outside it.
    let up = LocalFrame::at(pool.middle).up;
    let off = at - middle;
    let flat = off - up * off.dot(up);
    pool.edge
        .iter()
        .zip(pool.edge.iter().cycle().skip(1))
        .all(|(one, next)| {
            let (one, next) = (one.to_ecef() - middle, next.to_ecef() - middle);
            (next - one).cross(flat - one).dot(up) >= 0.0
        })
}

/// What lives on some pieces of rock, no further from the eye than it is seen.
fn settle(pieces: &[RockPiece], pools: &[TidePool], eye: DVec3) -> Vec<Dweller> {
    let mut found = Vec::new();
    for piece in pieces {
        let [a, b, c] = piece.corners;
        let across = (b - a).cross(c - a);
        let area_m2 = across.length() * 0.5;
        let faces = across.normalize_or(DVec3::ZERO);
        if faces == DVec3::ZERO {
            continue;
        }
        let middle = Geodetic::from_ecef((a + b + c) / 3.0);
        let up = faces.dot(LocalFrame::at(middle).up);
        let mut rng = SeededRng::new(piece.seed ^ SALT);
        for zone in &ZONES {
            // So many on average: one more for the share that is left over.
            let most = zone.per_m2.max(zone.in_pool_per_m2) * area_m2;
            let count = (most + rng.next_f64()).floor() as usize;
            for _ in 0..count {
                let (mut one, mut two) = (rng.next_f64(), rng.next_f64());
                if one + two > 1.0 {
                    (one, two) = (1.0 - one, 1.0 - two);
                }
                let (keeps, seed) = (rng.next_f64(), rng.next_u64());
                let at = a + (b - a) * one + (c - a) * two;
                if at.distance(eye) > SEEN_WITHIN_M {
                    continue;
                }
                let height_m = Geodetic::from_ecef(at).height_m;
                let in_pool = up > 0.0 && pools.iter().any(|pool| is_in(pool, at, height_m));
                let per_m2 = if in_pool {
                    zone.in_pool_per_m2
                } else if (zone.heights_m.0..zone.heights_m.1).contains(&(height_m - MEAN_TIDE_M)) {
                    zone.per_m2
                } else {
                    0.0
                };
                let is_too_steep = zone.kind == Kind::Lobster && up < f64::from(LOBSTER_UP);
                if keeps * most < per_m2 * area_m2 && !is_too_steep {
                    found.push(Dweller {
                        kind: zone.kind,
                        at,
                        faces,
                        height_m,
                        in_pool,
                        seed,
                    });
                }
            }
        }
    }
    if found.len() > MOST {
        found.sort_by(|a, b| a.at.distance(eye).total_cmp(&b.at.distance(eye)));
        found.truncate(MOST);
    }
    found
}

/// A place on a rock: where it is, which way that faces, and two ways along it.
struct Rock {
    at: Vec3,
    out: Vec3,
    along: Vec3,
    aside: Vec3,
}

impl Rock {
    fn at(at: Vec3, out: Vec3) -> Self {
        let out = out.normalize_or(Vec3::Y);
        let help = if out.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let along = help.cross(out).normalize_or(Vec3::X);
        Self {
            at,
            out,
            along,
            aside: out.cross(along),
        }
    }

    /// The way along the rock at an angle, in radians.
    fn way(&self, angle: f32) -> Vec3 {
        self.along * angle.cos() + self.aside * angle.sin()
    }

    /// The place so far along at an angle and so far out from the rock, in metres.
    fn place(&self, angle: f32, along_m: f32, out_m: f32) -> Vec3 {
        self.at + self.way(angle) * along_m + self.out * out_m
    }
}

fn opaque([r, g, b]: [f32; 3], light: f32) -> [f32; 4] {
    [r * light, g * light, b * light, 1.0]
}

/// Adds a piece whose front looks the way of `out`.
fn push_out(mesh: &mut MeshData, corners: [Vec3; 4], out: Vec3, colors: [[f32; 4]; 4]) {
    let [a, b, c, d] = corners;
    if (c - a).cross(d - b).dot(out) >= 0.0 {
        push_piece(mesh, corners, out, colors);
    } else {
        let [one, two, three, four] = colors;
        push_piece(mesh, [a, d, c, b], out, [one, four, three, two]);
    }
}

/// Adds a round thing with half axes `long`, `wide` and `high` round `at`: only the half on the
/// side of `high`, for it sits on the rock.
fn push_dome(
    mesh: &mut MeshData,
    at: Vec3,
    [long, wide, high]: [Vec3; 3],
    rounds: usize,
    color: [f32; 3],
) {
    let turn = |index: usize| TAU * index as f32 / rounds as f32;
    let ring = |angle: f32, up: f32| {
        let (sin, cos) = angle.sin_cos();
        let round = (1.0 - up * up).max(0.0).sqrt();
        at + (long * cos + wide * sin) * round + high * up
    };
    for index in 0..rounds {
        let (one, next) = (turn(index), turn(index + 1));
        for (low, top) in [(0.0, 0.6), (0.6, 1.0)] {
            let corners = [
                ring(one, low),
                ring(next, low),
                ring(next, top),
                ring(one, top),
            ];
            let middle = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
            let out = (middle - at).normalize_or(Vec3::Y);
            let (dark, light) = (
                opaque(color, 0.7 + low * 0.4),
                opaque(color, 0.9 + top * 0.3),
            );
            push_out(mesh, corners, out, [dark, dark, light, light]);
        }
    }
}

/// Adds an arm from `from` to `to`, so wide at its foot, that comes to a point.
fn push_arm(
    mesh: &mut MeshData,
    [from, to]: [Vec3; 2],
    (wide_m, out): (f32, Vec3),
    [foot, tip]: [[f32; 3]; 2],
) {
    let side = (to - from).cross(out).normalize_or(Vec3::X) * (wide_m * 0.5);
    let (foot, tip) = (opaque(foot, 1.0), opaque(tip, 1.0));
    push_out(
        mesh,
        [from - side, from + side, to + side * 0.3, to - side * 0.3],
        out,
        [foot, foot, tip, tip],
    );
}

fn push_dweller(mesh: &mut MeshData, rock: &Rock, dweller: &Dweller, is_open: bool) {
    let mut rng = SeededRng::new(dweller.seed);
    match dweller.kind {
        Kind::Mussels => push_mussels(mesh, rock, &mut rng),
        Kind::Barnacles => push_barnacles(mesh, rock, &mut rng),
        Kind::Anemone => push_anemone(mesh, rock, &mut rng, is_open),
        Kind::Urchin => push_urchin(mesh, rock, &mut rng),
        Kind::Star => push_star(mesh, rock, &mut rng),
        Kind::Lobster => push_lobster(mesh, rock, &mut rng),
    }
}

/// A place within a round patch, evenly spread over it: an angle and how far out, in metres.
fn within(rng: &mut SeededRng, wide_m: f64) -> (f32, f32) {
    let angle = rng.range(0.0, f64::from(TAU));
    (angle as f32, (rng.next_f64().sqrt() * wide_m) as f32)
}

/// Mussels stand on their narrow end, close together.
fn push_mussels(mesh: &mut MeshData, rock: &Rock, rng: &mut SeededRng) {
    let (count, wide_m) = (rng.range(9.0, 20.0) as usize, rng.range(0.1, 0.2));
    for _ in 0..count {
        let (angle, along_m) = within(rng, wide_m);
        let half_m = rng.range(0.022, 0.04) as f32;
        let way = rock.way(rng.range(0.0, f64::from(TAU)) as f32);
        let leans = (rock.out + way * rng.range(-0.7, 0.7) as f32).normalize_or(rock.out);
        let flat = leans.cross(way).normalize_or(rock.aside);
        let color = MUSSEL[rng.index(MUSSEL.len())];
        let at = rock.place(angle, along_m, 0.0);
        let axes = [
            way * half_m * 0.62,
            flat * half_m * 0.42,
            leans * half_m * 1.7,
        ];
        push_dome(mesh, at, axes, 6, color);
    }
}

/// Barnacles are small rough cones, open at the top.
fn push_barnacles(mesh: &mut MeshData, rock: &Rock, rng: &mut SeededRng) {
    let (count, wide_m) = (rng.range(14.0, 34.0) as usize, rng.range(0.1, 0.24));
    for _ in 0..count {
        let (angle, along_m) = within(rng, wide_m);
        let half_m = rng.range(0.006, 0.014) as f32;
        let at = rock.place(angle, along_m, 0.0);
        let light = rng.range(0.7, 1.1) as f32;
        let corner = |step: usize, share: f32, up: f32| {
            at + rock.way(TAU * step as f32 / 5.0) * (half_m * share) + rock.out * (half_m * up)
        };
        let (rim, foot) = (opaque(BARNACLE, light), opaque(BARNACLE, light * 0.6));
        for step in 0..5 {
            let corners = [
                corner(step, 1.0, 0.0),
                corner(step + 1, 1.0, 0.0),
                corner(step + 1, 0.45, 0.95),
                corner(step, 0.45, 0.95),
            ];
            let out = rock.way(TAU * (step as f32 + 0.5) / 5.0) + rock.out * 0.6;
            push_out(
                mesh,
                corners,
                out.normalize_or(rock.out),
                [foot, foot, rim, rim],
            );
        }
    }
}

/// An anemone is a green disc with arms all round it, or a dull knob once it has drawn them in.
fn push_anemone(mesh: &mut MeshData, rock: &Rock, rng: &mut SeededRng, is_open: bool) {
    let half_m = rng.range(0.04, 0.085) as f32;
    let color = ANEMONE[rng.index(ANEMONE.len())];
    let body = if is_open { color } else { ANEMONE_SHUT };
    let stout = if is_open { 0.55 } else { 0.62 };
    let axes = [
        rock.along * half_m * stout,
        rock.aside * half_m * stout,
        rock.out * half_m * if is_open { 0.5 } else { 0.55 },
    ];
    push_dome(mesh, rock.at, axes, 8, body);
    if !is_open {
        return;
    }
    for (count, reach, up, from) in [(17, 1.0, 0.42, 0.5), (12, 0.72, 0.7, 0.32)] {
        let first = rng.range(0.0, 1.0) as f32;
        for arm in 0..count {
            let angle = TAU * (arm as f32 + first) / count as f32;
            let longer = rng.range(0.85, 1.1) as f32;
            let ends = [
                rock.place(angle, half_m * from, half_m * 0.45),
                rock.place(angle, half_m * reach * longer, half_m * up),
            ];
            push_arm(mesh, ends, (half_m * 0.16, rock.out), [color, ANEMONE_TIP]);
        }
    }
}

/// An urchin is a ball with spines all over it.
fn push_urchin(mesh: &mut MeshData, rock: &Rock, rng: &mut SeededRng) {
    let half_m = rng.range(0.022, 0.036) as f32;
    let color = URCHIN[rng.index(URCHIN.len())];
    let dark = color.map(|part| part * 0.6);
    let axes = [
        rock.along * half_m,
        rock.aside * half_m,
        rock.out * half_m * 1.1,
    ];
    push_dome(mesh, rock.at, axes, 7, dark);
    for _ in 0..46 {
        let (angle, up) = (rng.range(0.0, f64::from(TAU)) as f32, rng.next_f64() as f32);
        let round = (1.0 - up * up).sqrt();
        let way = rock.way(angle) * round + rock.out * up;
        let side = way.cross(rock.way(angle + 1.0)).normalize_or(rock.out);
        let ends = [rock.at + way * half_m * 0.8, rock.at + way * half_m * 2.3];
        push_arm(
            mesh,
            ends,
            (half_m * 0.14, side),
            [color, color.map(|part| part * 1.5)],
        );
    }
}

/// A star holds on with five stout arms.
fn push_star(mesh: &mut MeshData, rock: &Rock, rng: &mut SeededRng) {
    let long_m = rng.range(0.08, 0.15) as f32;
    let from = rng.range(0.0, f64::from(TAU)) as f32;
    let color = STAR[rng.index(STAR.len())];
    let (ridge, edge) = (opaque(color, 1.25), opaque(color, 0.7));
    for arm in 0..5 {
        let turn = from + TAU * arm as f32 / 5.0;
        let bends = turn + rng.range(-0.16, 0.16) as f32;
        let top = rock.place(turn, 0.0, long_m * 0.24);
        let tip = rock.place(bends, long_m, long_m * 0.05);
        let shoulder = |side: f32| rock.place(turn + side * TAU / 10.0, long_m * 0.36, 0.0);
        for side in [-1.0, 1.0] {
            let out = (rock.out + rock.way(turn + side * TAU / 6.0) * 0.45).normalize_or(rock.out);
            let ridge_at = rock.place(turn, long_m * 0.5, long_m * 0.17);
            push_out(
                mesh,
                [top, shoulder(side), tip, ridge_at],
                out,
                [ridge, edge, edge, ridge],
            );
        }
    }
}

/// A lobster stands on its rock with its long feelers out.
fn push_lobster(mesh: &mut MeshData, rock: &Rock, rng: &mut SeededRng) {
    let long_m = rng.range(0.24, 0.36) as f32;
    let angle = rng.range(0.0, f64::from(TAU)) as f32;
    let (ahead, side) = (rock.way(angle), rock.way(angle + TAU * 0.25));
    let at = |ahead_by: f32, side_by: f32, up_by: f32| {
        rock.at + (ahead * ahead_by + side * side_by + rock.out * up_by) * long_m
    };
    // Its shell, and the tail in rings, each a little smaller.
    let mut part = |ahead_by: f32, half: (f32, f32, f32)| {
        let axes = [
            ahead * half.0 * long_m,
            side * half.1 * long_m,
            rock.out * half.2 * long_m,
        ];
        push_dome(mesh, at(ahead_by, 0.0, 0.05), axes, 8, LOBSTER);
    };
    part(0.2, (0.24, 0.115, 0.15));
    for ring in 0..5 {
        let back = ring as f32;
        let small = 1.0 - back * 0.1;
        part(-0.06 - back * 0.095, (0.075, 0.1 * small, 0.115 * small));
    }
    let pale = LOBSTER.map(|part| part * 1.8);
    for fin in -2..=2 {
        let out = fin as f32;
        let ends = [at(-0.5, out * 0.02, 0.05), at(-0.68, out * 0.075, 0.04)];
        push_arm(mesh, ends, (long_m * 0.07, rock.out), [LOBSTER, pale]);
    }
    for side_by in [-1.0, 1.0] {
        let spread = rng.range(0.25, 0.6) as f32;
        let ends = [
            at(0.42, side_by * 0.05, 0.13),
            at(1.25, side_by * spread, 0.36),
        ];
        push_arm(mesh, ends, (long_m * 0.035, rock.out), [LOBSTER, pale]);
        for leg in 0..5 {
            let along = 0.34 - leg as f32 * 0.075;
            let knee = at(along, side_by * 0.2, 0.13);
            let color = [LOBSTER, LOBSTER];
            push_arm(
                mesh,
                [at(along, side_by * 0.08, 0.08), knee],
                (long_m * 0.03, rock.out),
                color,
            );
            push_arm(
                mesh,
                [knee, at(along, side_by * 0.3, 0.0)],
                (long_m * 0.03, rock.out),
                color,
            );
        }
    }
}

/// The water of a tide pool: a flat sheet from its middle to under the rim.
fn push_water(mesh: &mut MeshData, pool: &TidePool, frame: &LocalFrame) {
    let place = |at: &Geodetic| frame.to_local(at.to_ecef()).as_vec3();
    let middle = place(&pool.middle);
    let first = mesh.positions.len() as u32;
    let count = pool.edge.len() as u32;
    for at in std::iter::once(middle).chain(pool.edge.iter().map(place)) {
        mesh.positions.push(at.to_array());
        mesh.normals.push(Vec3::Y.to_array());
        mesh.colors.push(WATER);
    }
    for step in 0..count {
        let next = (step + 1) % count;
        mesh.indices
            .extend([first, first + 1 + step, first + 1 + next]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slab of rock 6 m across, so high over the mean sea, that faces up, in pieces.
    fn slab(over_m: f64) -> (LocalFrame, Vec<RockPiece>) {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.04, -118.56, MEAN_TIDE_M + over_m));
        let place = |east: f64, north: f64| frame.to_world(DVec3::new(east, 0.0, -north));
        let pieces = (0..36).flat_map(|index| {
            let (east, north) = (f64::from(index % 6) - 3.0, f64::from(index / 6) - 3.0);
            let [a, b, c, d] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .map(|(x, y)| place(east + x, north + y));
            let seed = index as u64 * 2;
            [([a, b, c], seed), ([a, c, d], seed + 1)]
                .map(|(corners, seed)| RockPiece { corners, seed })
        });
        (frame, pieces.collect())
    }

    fn kinds(over_m: f64, pools: &[TidePool]) -> Vec<Kind> {
        let (frame, pieces) = slab(over_m);
        let found = settle(&pieces, pools, frame.to_world(DVec3::Y));
        found.into_iter().map(|dweller| dweller.kind).collect()
    }

    #[test]
    fn each_kind_lives_as_high_on_the_rock_as_it_can_bear() {
        let count = |over_m: f64, kind| {
            let all = kinds(over_m, &[]);
            all.iter().filter(|one| **one == kind).count()
        };
        assert!((25..90).contains(&count(0.6, Kind::Mussels)));
        assert!(count(1.2, Kind::Barnacles) > 25 && count(1.2, Kind::Mussels) == 0);
        assert!(count(-0.2, Kind::Anemone) > 12 && count(-0.2, Kind::Urchin) == 0);
        assert!(count(-2.0, Kind::Urchin) > 12 && count(-2.0, Kind::Lobster) > 0);
        assert!(
            kinds(4.0, &[]).is_empty(),
            "nothing lives over the highest tide"
        );
    }

    #[test]
    fn what_needs_the_sea_lives_in_a_pool_high_on_the_shore() {
        let (frame, _) = slab(1.6);
        let at = |(east, north): (f64, f64)| {
            Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.3, -north)))
        };
        let pool = TidePool {
            middle: at((0.0, 0.0)),
            edge: [(1.5, 0.0), (0.0, 1.5), (-1.5, 0.0), (0.0, -1.5)]
                .map(at)
                .to_vec(),
        };
        let there = kinds(1.6, &[pool]);
        assert!(
            there.contains(&Kind::Anemone) && there.contains(&Kind::Urchin),
            "{there:?}"
        );
        assert!(!there.contains(&Kind::Barnacles));
    }

    #[test]
    fn an_anemone_shuts_when_the_tide_goes_out_or_somebody_comes_near() {
        let (frame, pieces) = slab(0.0);
        let found = settle(&pieces, &[], frame.to_world(DVec3::Y));
        let one = found.iter().find(|one| one.kind == Kind::Anemone).unwrap();
        assert!(is_open(one, MEAN_TIDE_M + 0.5, &[]));
        assert!(!is_open(one, MEAN_TIDE_M - 0.5, &[]));
        let near = [(NetId(7), one.at + frame.up * 0.3)];
        assert!(!is_open(one, MEAN_TIDE_M + 0.5, &near));
    }

    #[test]
    fn each_is_drawn_whole_on_its_rock_and_no_larger_than_it_is() {
        for (kind, most_m) in [
            (Kind::Mussels, 0.32),
            (Kind::Barnacles, 0.27),
            (Kind::Anemone, 0.11),
            (Kind::Urchin, 0.1),
            (Kind::Star, 0.17),
            (Kind::Lobster, 0.55),
        ] {
            for seed in 0..12 {
                let dweller = Dweller {
                    kind,
                    at: DVec3::ZERO,
                    faces: DVec3::Y,
                    height_m: 0.0,
                    in_pool: false,
                    seed,
                };
                let mut mesh = MeshData::default();
                let rock = Rock::at(Vec3::ZERO, Vec3::new(0.3, 0.9, 0.1));
                push_dweller(&mut mesh, &rock, &dweller, true);
                assert_eq!(mesh.validate(), Ok(()));
                let far = mesh
                    .positions
                    .iter()
                    .map(|at| Vec3::from_array(*at).length());
                let far_m = far.fold(0.0, f32::max);
                assert!((0.02..most_m).contains(&far_m), "{kind:?}: {far_m}");
                let sunk = mesh
                    .positions
                    .iter()
                    .map(|at| Vec3::from_array(*at).dot(rock.out));
                assert!(sunk.fold(0.0, f32::min) > -0.05, "{kind:?} is in the rock");
            }
        }
    }
}
