//! Drawing plants as triangles.

use crate::{Detail, Look, Plant, PlantForm, PlantKind, Season};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, lerp};
use std::f64::consts::{FRAC_PI_2, TAU};

/// The colours of bark, as linear red, green and blue: most trees', and a
/// sycamore's, which is nearly white.
const BARK: [f32; 3] = [0.07, 0.05, 0.035];
const PALE_BARK: [f32; 3] = [0.42, 0.39, 0.32];
/// How dark leaf is at the foot of a plant, where little light gets in,
/// against its top.
const SHADE_AT_FOOT: f32 = 0.45;
/// How far below the ground a plant starts, in metres, so that none hangs
/// over a slope.
const ROOTED_M: f64 = 0.25;
/// How high the stump of a felled tree stands, in metres, and the colour of
/// the wood where it broke.
const STUMP_M: f64 = 0.45;
const CUT_WOOD: [f32; 3] = [0.3, 0.2, 0.11];
/// Scrub with less leaf than this shows its twigs.
const TWIGGY_BELOW: f64 = 0.8;

/// The corner of the picture of leaves that has no gaps, for bark and blades.
const SOLID_UV: [f32; 2] = [0.0, 0.0];
/// How much brighter leaves are painted, for the picture takes as much away.
const LEAF_LIFT: f32 = 1.6;
/// How large the dark inside of a mass of leaf is, as a share of its outside, and how
/// bright.
const INSIDE_SHARE: f64 = 0.78;
const INSIDE_TONE: f32 = 0.55;

/// Texture coordinates a share of the way across the leaves and so many times down them.
fn leaf_uv(across: f64, down: f64) -> [f32; 2] {
    [(across * 0.5) as f32, down as f32]
}

/// How many bunches of leaves the picture has, one under another in its last quarter, and how
/// far from its middle a square with one reaches, as a share of the size it is given.
const SPRAYS: usize = 3;
const SPRAY_HALF: f64 = 0.95;

/// Texture coordinates on one of the bunches of leaves, from one side of it to the other and
/// from its top to its foot, both 0 to 1.
fn spray_uv(spray: usize, across: f64, down: f64) -> [f32; 2] {
    let within = |share: f64| 0.01 + share * 0.98;
    [
        (0.75 + 0.25 * within(across)) as f32,
        ((spray % SPRAYS) as f64 * 0.25 + 0.25 * within(down)) as f32,
    ]
}

/// How much taller a shrub is drawn far off, where it is broader too: it would be a flat
/// cushion.
const FAR_TALLER: f64 = 1.25;

/// Half the height of the rounded mass of a shrub, as a share of the height of the shrub. Its lowest
/// leaves are then at the ground or a little under it, however uneven the mass is.
const SHRUB_HALF: f64 = 0.72;

/// Shrubs that reach farther than this, in metres, are drawn close by as several masses: one that
/// has this share of the whole reach, and so many round it with that share.
const BROAD_FROM_M: f64 = 1.0;
const MAIN_LOBE: f64 = 0.75;
const SIDE_LOBE: f64 = 0.5;
const SIDE_LOBES: u32 = 3;
/// How many sides and rings one of the masses round the main one has.
const SIDE_LOBE_SIDES: (usize, usize) = (4, 1);
/// The share of the single sprays that such a shrub keeps, since its masses break its outline.
const BROAD_SPRAYS: f64 = 0.5;

/// How much of the slope of the ground the top of a shrub takes on, as a share. From near it is seen
/// to grow upward, and from afar it stands for all the brush round it. Its lowest leaves lie along
/// the whole of the slope, or daylight would show under them on the lower side.
fn lies_along(detail: Detail) -> f64 {
    match detail {
        Detail::Far => 1.0,
        Detail::Middle => 0.75,
        Detail::Near => 0.5,
    }
}

/// Triangles for the plants of a cell.
///
/// Positions are metres east, up and south of the frame they were made in.
/// Colour is carried on the vertices, so one plain material that draws both
/// faces is enough. A colour's alpha says how freely the vertex moves in
/// the wind: 0 at the foot, up to 1 at the tip of a blade.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlantMesh {
    /// Vertex positions, in metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit normals, one per vertex.
    pub normals: Vec<[f32; 3]>,
    /// Linear colours with the share of sway as alpha, one per vertex.
    pub colors: Vec<[f32; 4]>,
    /// Texture coordinates, one per vertex, on the picture of leaves that the trees
    /// of a town have: the leaves are its left half, repeated up and down, four bunches of
    /// them are its last quarter, and its first corner is whole.
    pub uvs: Vec<[f32; 2]>,
    /// Triangles as triples of vertex indices.
    pub indices: Vec<u32>,
}

impl PlantMesh {
    /// The number of triangles.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    fn vertex(&mut self, at: DVec3, normal: DVec3, color: [f32; 3], sway: f64) -> u32 {
        let index = self.positions.len() as u32;
        self.positions.push(at.as_vec3().to_array());
        self.normals
            .push(normal.normalize_or(DVec3::Y).as_vec3().to_array());
        let [r, g, b] = color;
        self.colors.push([r, g, b, sway.clamp(0.0, 1.0) as f32]);
        self.uvs.push(SOLID_UV);
        index
    }

    /// A vertex on the picture of leaves.
    fn leaf_vertex(
        &mut self,
        at: DVec3,
        normal: DVec3,
        color: [f32; 3],
        sway: f64,
        uv: [f32; 2],
    ) -> u32 {
        let index = self.vertex(at, normal, color.map(|channel| channel * LEAF_LIFT), sway);
        if let Some(last) = self.uvs.last_mut() {
            *last = uv;
        }
        index
    }

    fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    /// A rounded mass of leaf. From far off it is whole; nearer it is leaves with gaps
    /// between them over a dark inside.
    fn blob(&mut self, blob: &Blob, detail: Detail, look: &Paint, rng: &mut SeededRng) {
        let inside = Blob {
            radius_m: blob.radius_m * INSIDE_SHARE,
            half_m: blob.half_m * INSIDE_SHARE,
            rough: blob.rough * 0.25,
            ..*blob
        };
        let dark = Paint {
            tone: look.tone * INSIDE_TONE,
            ..*look
        };
        // The sides and rings of the leaves, and of what is inside them.
        let (leaves, core) = match detail {
            Detail::Far => return self.mass(blob, (4, 1), look, false, rng),
            Detail::Middle => ((4, 1), (4, 0)),
            Detail::Near => ((6, 2), (4, 0)),
        };
        self.mass(&inside, core, &dark, false, rng);
        self.mass(blob, leaves, look, true, rng);
    }

    /// A rounded mass, so many sides round and with so many rings, each vertex moved in
    /// or out by up to `rough` of the radius; `leafy` when it is drawn with the picture
    /// of leaves, for which its sides are even in number.
    fn mass(
        &mut self,
        blob: &Blob,
        (sides, rings): (usize, usize),
        look: &Paint,
        leafy: bool,
        rng: &mut SeededRng,
    ) {
        // The picture is as wide as one side is.
        let side_m = (TAU * blob.radius_m / sides as f64).max(0.01);
        // Down along the mass, so that leaves are no longer where it turns under.
        let round_m = (blob.radius_m + blob.half_m) * 0.5;
        let uv = |side: usize, tilt: f64| {
            let down_m = (FRAC_PI_2 - tilt) * round_m;
            leaf_uv((side % 2) as f64, 0.5 * down_m / side_m)
        };
        let middle = blob.middle;
        let turn = rng.range(0.0, TAU);
        let paint = |at: DVec3, rng: &mut SeededRng| {
            let up = ((at.y - blob.foot_m) / (blob.top_m - blob.foot_m).max(0.01)).clamp(0.0, 1.0);
            look.at(up, rng)
        };
        let mut below: Vec<u32> = Vec::new();
        for ring in 0..=rings {
            // From a little under the widest place to near the top.
            let tilt = lerp(-0.55, 1.05, ring as f64 / (rings as f64 + 0.35));
            let mut row = Vec::with_capacity(sides);
            for side in 0..sides {
                let around =
                    turn + TAU * (side as f64 + 0.5 * f64::from(ring as u32 % 2)) / sides as f64;
                let out = DVec3::new(
                    around.sin() * tilt.cos(),
                    tilt.sin(),
                    -around.cos() * tilt.cos(),
                );
                let far = 1.0 + blob.rough * rng.range(-1.0, 1.0);
                let at = middle
                    + DVec3::new(
                        out.x * blob.radius_m,
                        out.y * blob.half_m,
                        out.z * blob.radius_m,
                    ) * far;
                let color = paint(at, rng);
                let normal = out + DVec3::Y * 0.3;
                row.push(if leafy {
                    self.leaf_vertex(at, normal, color, blob.sway, uv(side, tilt))
                } else {
                    self.vertex(at, normal, color, blob.sway)
                });
            }
            if ring > 0 {
                for side in 0..sides {
                    let next = (side + 1) % sides;
                    let pick = |row: &[u32], i: usize| row.get(i).copied().unwrap_or(0);
                    let (a, b) = (pick(&below, side), pick(&below, next));
                    let (c, d) = (pick(&row, side), pick(&row, next));
                    self.triangle(a, c, b);
                    self.triangle(b, c, d);
                }
            }
            below = row;
        }
        let top = middle + DVec3::Y * blob.half_m * (1.0 + 0.5 * blob.rough * rng.range(-1.0, 1.0));
        let color = paint(top, rng);
        let tip = if leafy {
            self.leaf_vertex(top, DVec3::Y, color, blob.sway, leaf_uv(0.5, 0.0))
        } else {
            self.vertex(top, DVec3::Y, color, blob.sway)
        };
        for side in 0..sides {
            let pick = |i: usize| below.get(i).copied().unwrap_or(0);
            self.triangle(pick((side + 1) % sides), pick(side), tip);
        }
    }

    /// A triangle to be seen from both sides, lit the same on each: one made
    /// by a renderer that turns the normal round would be dark behind.
    fn both_sides(&mut self, a: u32, b: u32, c: u32) {
        self.triangle(a, b, c);
        self.triangle(a, c, b);
    }

    /// Lays what has been added from the vertex `first` on along ground that rises so many metres
    /// toward the east and the north for each metre, and has the plant's foot on it. What is
    /// `height_m` above the foot takes on only the share `top` of the slope.
    fn lay_along(
        &mut self,
        first: usize,
        (foot, height_m, top): (DVec3, f64, f64),
        rises: [f64; 2],
    ) {
        let [east, north] = rises;
        if east == 0.0 && north == 0.0 {
            return;
        }
        let (positions, normals) = (self.positions.iter_mut(), self.normals.iter_mut());
        for ([x, y, z], normal) in positions.zip(normals).skip(first) {
            let (along_x, along_z) = (f64::from(*x) - foot.x, f64::from(*z) - foot.z);
            let up = ((f64::from(*y) - foot.y) / height_m.max(0.01)).clamp(0.0, 1.0);
            let share = 1.0 + (top - 1.0) * up;
            let (east, north) = (east * share, north * share);
            *y += (along_x * east - along_z * north) as f32;
            let [nx, ny, nz] = normal.map(f64::from);
            let leans = DVec3::new(nx - east * ny, ny, nz + north * ny);
            *normal = leans.normalize_or(DVec3::Y).as_vec3().to_array();
        }
    }

    /// Bunches of leaves or flowers over a rounded mass, each a small square that stands
    /// out from it.
    fn sprinkle(
        &mut self,
        blob: &Blob,
        count: usize,
        size_m: f64,
        look: &Paint,
        rng: &mut SeededRng,
    ) {
        for _ in 0..count {
            let around = rng.range(0.0, TAU);
            let tilt: f64 = rng.range(-0.35, 1.35);
            let out = DVec3::new(
                around.sin() * tilt.cos(),
                tilt.sin(),
                -around.cos() * tilt.cos(),
            );
            let foot = blob.middle
                + DVec3::new(
                    out.x * blob.radius_m,
                    out.y * blob.half_m,
                    out.z * blob.radius_m,
                ) * rng.range(0.86, 1.02);
            let aside = out.cross(DVec3::Y).normalize_or(DVec3::X);
            // Along the mass rather than out of it, so that it is its outside
            // that is seen.
            let way = (aside.cross(out) + out * rng.range(0.3, 1.1) + aside * rng.range(-0.9, 0.9))
                .normalize_or(DVec3::Y);
            let up =
                ((foot.y - blob.foot_m) / (blob.top_m - blob.foot_m).max(0.01)).clamp(0.0, 1.0);
            let color = look.at(up, rng);
            let normal = out + DVec3::Y * 0.4;
            let half = size_m * SPRAY_HALF;
            let middle = foot + way * half;
            let picture = rng.index(SPRAYS);
            let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
            let [a, b, c, d] = corners.map(|(across, up)| {
                let at = middle + (aside * across + way * up) * half;
                let sway = if up > 0.0 { 1.4 } else { 1.0 } * blob.sway;
                let uv = spray_uv(picture, 0.5 + across * 0.5, 0.5 - up * 0.5);
                self.leaf_vertex(at, normal, color, sway.min(1.0), uv)
            });
            self.triangle(b, a, d);
            self.triangle(b, d, c);
        }
    }

    /// A round limb from one place to another, thinner at the end.
    fn limb(&mut self, from: DVec3, to: DVec3, radii_m: (f64, f64), color: [f32; 3], sides: usize) {
        let way = (to - from).normalize_or(DVec3::Y);
        let across = way.cross(DVec3::new(0.3, 0.1, 1.0)).normalize_or(DVec3::X);
        let other = way.cross(across);
        let mut ends = [Vec::new(), Vec::new()];
        for (end, (place, radius)) in ends.iter_mut().zip([(from, radii_m.0), (to, radii_m.1)]) {
            for side in 0..sides {
                let around = TAU * side as f64 / sides as f64;
                let out = across * around.cos() + other * around.sin();
                end.push(self.vertex(place + out * radius, out, color, 0.0));
            }
        }
        let [low, high] = &ends;
        for side in 0..sides {
            let next = (side + 1) % sides;
            let pick = |row: &Vec<u32>, i: usize| row.get(i).copied().unwrap_or(0);
            self.triangle(pick(low, side), pick(low, next), pick(high, next));
            self.triangle(pick(low, side), pick(high, next), pick(high, side));
        }
    }

    /// A blade from `foot`, leaning `lean` of its length outward and bending
    /// over at its tip.
    fn blade(&mut self, foot: DVec3, tip: DVec3, width_m: f64, colors: [[f32; 3]; 2], bends: bool) {
        let aside = (tip - foot).cross(DVec3::Y).normalize_or(DVec3::X) * (width_m / 2.0);
        // Lit as the ground is, not as a wall, so that a field is even.
        let normal = DVec3::Y + (tip - foot).normalize_or(DVec3::Y) * 0.3;
        let [low, high] = colors;
        let a = self.vertex(foot - aside, normal, low, 0.0);
        let b = self.vertex(foot + aside, normal, low, 0.0);
        if bends {
            let knee = foot + (tip - foot) * 0.6 + DVec3::Y * (tip.y - foot.y) * 0.18;
            let c = self.vertex(knee, normal, high, 0.5);
            let d = self.vertex(tip, normal, high, 1.0);
            self.both_sides(a, b, c);
            self.both_sides(b, d, c);
        } else {
            let c = self.vertex(tip, normal, high, 1.0);
            self.both_sides(a, b, c);
        }
    }
}

/// How much of the way out a mat's thick middle goes seen from near, and how many leaves
/// each of the rings of shoots round it has.
const MAT_CORE: f64 = 0.55;
const MAT_LEAVES: usize = 19;
/// How many sides and rings the low leaves of that middle have.
const MAT_SIDES: (usize, usize) = (8, 1);

/// A rounded mass of leaf.
struct Blob {
    middle: DVec3,
    radius_m: f64,
    half_m: f64,
    /// How uneven its surface is, as a share of its radius.
    rough: f64,
    /// Where the plant's own leaf starts and ends, for its shade.
    foot_m: f64,
    top_m: f64,
    sway: f64,
}

/// What a surface is painted with.
struct Paint {
    leaf: [f32; 3],
    /// What is mixed in, with how much, 0 to 1.
    speckle: ([f32; 3], f64),
    /// The plant's own shade, around 1.
    tone: f32,
}

impl Paint {
    /// The colour at a share of the way up the plant.
    fn at(&self, up: f64, rng: &mut SeededRng) -> [f32; 3] {
        let shade = SHADE_AT_FOOT + (1.0 - SHADE_AT_FOOT) * up as f32;
        let tone = self.tone * shade * rng.range(0.8, 1.2) as f32;
        let mut color = self.leaf.map(|channel| channel * tone);
        // Flowers are at the ends of the shoots: on top, in the light.
        let share = self.speckle.1 * (0.3 + 0.7 * up) * rng.range(0.5, 1.5);
        for (channel, other) in color.iter_mut().zip(self.speckle.0) {
            *channel = lerp(f64::from(*channel), f64::from(other), share.clamp(0.0, 1.0)) as f32;
        }
        color
    }
}

/// The plants as triangles, each as it looks in `season`, in the frame
/// given.
pub fn plants_mesh(
    frame: &LocalFrame,
    plants: &[Plant],
    detail: Detail,
    season: &Season,
) -> PlantMesh {
    let looks: Vec<(PlantKind, Look)> = PlantKind::ALL
        .into_iter()
        .map(|kind| (kind, kind.look(season)))
        .collect();
    let mut mesh = PlantMesh::default();
    for plant in plants {
        let Some((_, look)) = looks.iter().find(|(kind, _)| *kind == plant.kind) else {
            continue;
        };
        let foot = frame.to_local(
            Geodetic::new(plant.latitude_rad, plant.longitude_rad, plant.base_m).to_ecef(),
        );
        let mut rng = SeededRng::new(plant.own.to_bits());
        add_plant(&mut mesh, plant, foot, look, detail, &mut rng);
    }
    mesh
}

fn add_plant(
    mesh: &mut PlantMesh,
    plant: &Plant,
    foot: DVec3,
    look: &Look,
    detail: Detail,
    rng: &mut SeededRng,
) {
    let (height, radius) = (plant.height_m, plant.radius_m);
    let near = detail == Detail::Near;
    let first = mesh.positions.len();
    if plant.felled {
        if plant.kind.form() == PlantForm::Tree {
            add_stump(mesh, plant, foot);
        }
        return;
    }
    // Flowers drawn one by one near by are a tint farther off.
    let tint = if near { 0.12 } else { 0.42 };
    let paint = Paint {
        leaf: look.leaf,
        speckle: (look.bloom, look.blooming * tint),
        tone: 0.82 + 0.36 * plant.own as f32,
    };
    let flowers = Paint {
        leaf: look.bloom,
        speckle: (look.bloom, 0.0),
        tone: 1.5,
    };
    match plant.kind.form() {
        PlantForm::Tree => add_tree(mesh, plant, foot, look, (&paint, &flowers), detail, rng),
        PlantForm::Shrub => {
            let leaf = 0.55 + 0.45 * look.leafiness;
            let twigs;
            let paint = if look.leafiness < TWIGGY_BELOW {
                // Twigs show where leaf has gone.
                twigs = Paint {
                    speckle: (
                        BARK.map(|channel| channel * 1.8),
                        0.6 * (1.0 - look.leafiness),
                    ),
                    ..paint
                };
                &twigs
            } else {
                &paint
            };
            let height = if detail == Detail::Far {
                height * FAR_TALLER
            } else {
                height
            };
            let half = height * SHRUB_HALF;
            let blob = Blob {
                middle: foot + DVec3::Y * (height - half),
                radius_m: radius * leaf,
                half_m: half,
                rough: if near { 0.34 } else { 0.24 },
                foot_m: foot.y,
                top_m: foot.y + height,
                sway: 0.12,
            };
            let is_broad = near && blob.radius_m > BROAD_FROM_M;
            if is_broad {
                // A broad bush is several that have grown into one another.
                mesh.blob(
                    &Blob {
                        radius_m: blob.radius_m * MAIN_LOBE,
                        ..blob
                    },
                    detail,
                    paint,
                    rng,
                );
                let first_way = rng.range(0.0, TAU);
                for side in 0..SIDE_LOBES {
                    let way = first_way + TAU * f64::from(side) / f64::from(SIDE_LOBES);
                    let out = DVec3::new(way.sin(), 0.0, -way.cos()) * blob.radius_m;
                    let lower = rng.range(0.5, 0.85);
                    let lobe = Blob {
                        middle: foot
                            + out * (1.0 - SIDE_LOBE)
                            + DVec3::Y * (height * lower * (1.0 - SHRUB_HALF)),
                        radius_m: blob.radius_m * SIDE_LOBE,
                        half_m: half * lower,
                        ..blob
                    };
                    mesh.mass(&lobe, SIDE_LOBE_SIDES, paint, true, rng);
                }
            } else {
                mesh.blob(&blob, detail, paint, rng);
            }
            if near {
                let share = if is_broad { BROAD_SPRAYS } else { 1.0 };
                let leaves = ((20.0 * look.leafiness + 4.0) * share) as usize;
                mesh.sprinkle(
                    &blob,
                    leaves,
                    0.07 + 0.3 * radius.min(height).min(1.6),
                    paint,
                    rng,
                );
                let blooms = (14.0 * look.blooming) as usize;
                mesh.sprinkle(&blob, blooms, 0.1 + 0.03 * height, &flowers, rng);
            }
        }
        PlantForm::Mat => {
            let blob = Blob {
                middle: foot - DVec3::Y * 0.02,
                radius_m: if near { radius * MAT_CORE } else { radius },
                half_m: height,
                rough: if near { 0.45 } else { 0.25 },
                foot_m: foot.y - height,
                top_m: foot.y + height,
                sway: 0.0,
            };
            if near {
                // Low leaves with the ground between them, and a denser middle.
                for (reach, up) in [(1.0, 0.7), (0.6, 1.0)] {
                    let leaves = Blob {
                        radius_m: blob.radius_m * reach,
                        half_m: height * up,
                        rough: 0.2,
                        ..blob
                    };
                    mesh.mass(&leaves, MAT_SIDES, &paint, true, rng);
                }
                // Shoots creep out over the ground past the thick of it.
                for reach in [MAT_CORE, 0.8, 0.95] {
                    let shoots = Blob {
                        radius_m: radius * reach,
                        half_m: height * (1.25 - reach * 0.7),
                        ..blob
                    };
                    mesh.sprinkle(&shoots, MAT_LEAVES, 0.066, &paint, rng);
                }
                let blooms = (16.0 * look.blooming) as usize;
                mesh.sprinkle(&blob, blooms, 0.066, &flowers, rng);
            } else {
                mesh.blob(&blob, Detail::Far, &paint, rng);
            }
        }
        PlantForm::Tuft | PlantForm::Reed => {
            let reed = plant.kind.form() == PlantForm::Reed;
            let blades = match (detail, reed) {
                (Detail::Near, false) => 7,
                (Detail::Near, true) => 6,
                _ => 3,
            };
            let low = paint.at(0.1, rng);
            let high = paint.at(1.0, rng);
            let turn = rng.range(0.0, TAU);
            for blade in 0..blades {
                let around =
                    turn + TAU * f64::from(blade) / f64::from(blades) + rng.range(-0.3, 0.3);
                let out = DVec3::new(around.sin(), 0.0, -around.cos());
                let long = height * rng.range(0.65, 1.0);
                let lean = if reed { 0.15 } else { 0.9 } * radius * rng.range(0.5, 1.0);
                let root = foot + out * (radius * 0.18) - DVec3::Y * ROOTED_M * 0.3;
                let tip = foot + out * lean + DVec3::Y * long;
                let width = if near {
                    0.05 + 0.04 * height
                } else {
                    0.2 * radius + 0.05
                };
                mesh.blade(root, tip, width, [low, high], near && reed);
                // A flower head on every other stem.
                if near && look.blooming > 0.15 && blade % 2 == 0 {
                    let head = Blob {
                        middle: tip,
                        radius_m: 0.07 + 0.06 * height,
                        half_m: 0.07 + 0.06 * height,
                        rough: 0.2,
                        foot_m: foot.y,
                        top_m: foot.y + height,
                        sway: 1.0,
                    };
                    let count = (6.0 * look.blooming).ceil() as usize;
                    mesh.sprinkle(&head, count, 0.09, &flowers, rng);
                }
            }
        }
        PlantForm::Rosette => {
            let spikes = if near { 26 } else { 8 };
            let low = paint.at(0.2, rng);
            let high = paint.at(1.0, rng);
            for spike in 0..spikes {
                let around = TAU * f64::from(spike) * 0.618_034;
                let tilt = lerp(0.15, 1.35, f64::from(spike) / f64::from(spikes));
                let out = DVec3::new(
                    around.sin() * tilt.cos(),
                    tilt.sin(),
                    -around.cos() * tilt.cos(),
                );
                let width = if near { 0.05 } else { 0.14 };
                let tip = foot + out * radius.max(height);
                mesh.blade(foot - DVec3::Y * 0.05, tip, width, [low, high], false);
            }
            if look.blooming > 0.1 {
                // The stalk goes up in a fortnight, to twice a person's height.
                let tall = 1.0 + 2.4 * look.blooming * (0.7 + 0.6 * plant.own);
                let sides = if near { 5 } else { 3 };
                mesh.limb(foot, foot + DVec3::Y * tall, (0.04, 0.02), look.leaf, sides);
                let plume = Blob {
                    middle: foot + DVec3::Y * tall * 0.78,
                    radius_m: 0.24,
                    half_m: tall * 0.3,
                    rough: 0.2,
                    foot_m: foot.y,
                    top_m: foot.y + tall,
                    sway: 0.4,
                };
                mesh.blob(&plume, Detail::Far, &flowers, rng);
            }
        }
    }
    if matches!(plant.kind.form(), PlantForm::Shrub | PlantForm::Mat) {
        let laid = (foot, plant.height_m, lies_along(detail));
        mesh.lay_along(first, laid, plant.rises);
    }
}

/// The radius of a tree's trunk, in metres.
fn trunk_m(height_m: f64) -> f64 {
    (height_m * 0.034).max(0.09)
}

/// What is left of a tree that was brought down.
fn add_stump(mesh: &mut PlantMesh, plant: &Plant, foot: DVec3) {
    let radius_m = trunk_m(plant.height_m);
    mesh.limb(
        foot - DVec3::Y * ROOTED_M * 2.0,
        foot + DVec3::Y * STUMP_M,
        (radius_m * 1.25, radius_m * 1.1),
        CUT_WOOD,
        7,
    );
}

/// How far up into its crown the trunk of a tree far away goes, as a share of how high the crown
/// is.
const INTO_LEAVES: f64 = 0.35;

fn add_tree(
    mesh: &mut PlantMesh,
    plant: &Plant,
    foot: DVec3,
    look: &Look,
    (paint, _flowers): (&Paint, &Paint),
    detail: Detail,
    rng: &mut SeededRng,
) {
    let (height, radius) = (plant.height_m, plant.radius_m);
    let bark = if plant.kind == PlantKind::Sycamore {
        PALE_BARK
    } else {
        BARK
    };
    // An oak branches low and spreads; a sycamore goes up first.
    let fork_m = height
        * match plant.kind {
            PlantKind::Sycamore => 0.36,
            PlantKind::Willow => 0.14,
            _ => 0.24,
        };
    let trunk_m = trunk_m(height);
    let lean = DVec3::new(rng.range(-1.0, 1.0), 0.0, rng.range(-1.0, 1.0)) * (height * 0.05);
    let fork = foot + lean + DVec3::Y * fork_m;
    let sides = if detail == Detail::Near { 7 } else { 3 };
    // From far away no limbs are drawn, so the trunk itself goes up into the leaves.
    let trunk_top = if detail == Detail::Far {
        fork + DVec3::Y * ((height - fork_m) * INTO_LEAVES)
    } else {
        fork
    };
    mesh.limb(
        foot - DVec3::Y * ROOTED_M * 2.0,
        trunk_top,
        (trunk_m * 1.25, trunk_m * 0.85),
        bark,
        sides,
    );

    let bare = look.leafiness < 0.3;
    let lobes = match detail {
        Detail::Far => 1,
        Detail::Middle => 3,
        Detail::Near => 6,
    };
    let crown_foot = foot.y + fork_m * 0.8;
    let turn = rng.range(0.0, TAU);
    // Limbs are drawn but from far away, where the trunk does for them: without any, the leaves
    // would hang in the air. They are drawn there too where there is no leaf.
    let limbs = if detail == Detail::Far { 3 } else { lobes };
    for limb in 0..limbs.max(lobes) {
        let around =
            turn + TAU * f64::from(limb) / f64::from(limbs.max(lobes)) + rng.range(-0.3, 0.3);
        let last = limb + 1 == lobes;
        // One lobe on top, the rest around it.
        let (out_share, up_share, size) = if lobes == 1 {
            (0.0, 0.5, 1.0)
        } else if last {
            (0.08, 0.74, 0.62)
        } else {
            (0.52, rng.range(0.34, 0.6), 0.56)
        };
        let out = DVec3::new(around.sin(), 0.0, -around.cos());
        let crown_m = height - fork_m;
        let spread = if lobes == 1 { 0.5 } else { out_share };
        let end = fork + out * (radius * spread) + DVec3::Y * crown_m * up_share.max(0.45);
        if (detail != Detail::Far || bare) && limb < limbs {
            mesh.limb(
                fork - DVec3::Y * 0.1,
                end,
                (trunk_m * 0.62, trunk_m * 0.2),
                bark,
                sides.min(5),
            );
            if bare {
                // Twigs, as a few long thin blades.
                let twigs = if detail == Detail::Near { 9 } else { 4 };
                for _ in 0..twigs {
                    let way = DVec3::new(
                        rng.range(-1.0, 1.0),
                        rng.range(0.1, 1.2),
                        rng.range(-1.0, 1.0),
                    );
                    let from = fork + (end - fork) * rng.range(0.4, 1.0);
                    let width = if detail == Detail::Near { 0.05 } else { 0.14 };
                    mesh.blade(
                        from,
                        from + way * (radius * 0.42),
                        width,
                        [bark, bark],
                        false,
                    );
                }
            }
        }
        if limb >= lobes || look.leafiness <= 0.02 {
            continue;
        }
        let leaf = 0.5 + 0.5 * look.leafiness;
        let blob = Blob {
            middle: fork + out * (radius * out_share) + DVec3::Y * crown_m * up_share,
            radius_m: radius * size * leaf,
            half_m: if lobes == 1 {
                crown_m * 0.52
            } else {
                crown_m * 0.36
            } * leaf,
            rough: 0.16,
            foot_m: crown_foot,
            top_m: foot.y + height,
            sway: 0.25,
        };
        mesh.blob(&blob, detail, paint, rng);
        if detail == Detail::Near {
            let leaves = (16.0 * look.leafiness) as usize;
            mesh.sprinkle(&blob, leaves, 0.2 + 0.3 * blob.radius_m, paint, rng);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CELL_LEVEL, Ground, Growth, plants_in};
    use ow_geo::TileId;
    use ow_math::Vec3;

    fn frame() -> LocalFrame {
        LocalFrame::at(Geodetic::from_degrees(34.05, -118.53, 0.0))
    }

    fn one(kind: PlantKind) -> Plant {
        let (_, height_m) = kind.height_m();
        let at = Geodetic::from_ecef(frame().origin);
        Plant {
            kind,
            latitude_rad: at.latitude_rad,
            longitude_rad: at.longitude_rad,
            base_m: 0.0,
            height_m,
            radius_m: height_m * kind.spread(),
            rises: [0.0; 2],
            own: 0.4,
            number: 0,
            felled: false,
        }
    }

    #[test]
    fn a_felled_tree_is_a_stump_and_a_felled_bush_is_nothing() {
        let season = Season {
            day_of_year: 100.0,
            growth: Growth::SPRING,
        };
        let felled = |kind| {
            let plant = Plant {
                felled: true,
                ..one(kind)
            };
            plants_mesh(&frame(), &[plant], Detail::Near, &season)
        };
        let stump = felled(PlantKind::LiveOak);
        assert!(!stump.indices.is_empty());
        assert!(stump.positions.iter().all(|at| at[1] < 0.6), "{stump:?}");
        assert!(felled(PlantKind::Chamise).indices.is_empty());
    }

    const DETAILS: [Detail; 3] = [Detail::Far, Detail::Middle, Detail::Near];

    #[test]
    fn masses_of_leaf_and_trunks_face_outward() {
        let mut mesh = PlantMesh::default();
        let blob = Blob {
            middle: DVec3::ZERO,
            radius_m: 1.0,
            half_m: 1.0,
            rough: 0.1,
            foot_m: -1.0,
            top_m: 1.0,
            sway: 0.0,
        };
        let paint = Paint {
            leaf: [0.5; 3],
            speckle: ([0.5; 3], 0.0),
            tone: 1.0,
        };
        let mut rng = SeededRng::new(5);
        mesh.blob(&blob, Detail::Near, &paint, &mut rng);
        mesh.sprinkle(&blob, 50, 0.1, &paint, &mut rng);
        mesh.limb(-DVec3::Y, DVec3::Y, (0.3, 0.2), [0.5; 3], 6);
        for corners in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|corner| {
                let at = mesh.positions[corners[corner] as usize];
                DVec3::new(f64::from(at[0]), f64::from(at[1]), f64::from(at[2]))
            });
            let faces = (b - a).cross(c - a);
            let out = a + b + c;
            assert!(faces.dot(out) > 0.0, "{a:?} {b:?} {c:?} faces inward");
        }
    }

    #[test]
    fn every_plant_is_sound_all_year_and_about_its_size() {
        for kind in PlantKind::ALL {
            let plant = one(kind);
            for detail in DETAILS {
                for day in [15.0, 100.0, 200.0, 330.0] {
                    let season = Season {
                        day_of_year: day,
                        growth: Growth::SPRING,
                    };
                    let mesh = plants_mesh(&frame(), &[plant], detail, &season);
                    assert!(mesh.triangle_count() > 0, "{kind:?} {detail:?}");
                    assert_eq!(mesh.positions.len(), mesh.normals.len());
                    assert_eq!(mesh.positions.len(), mesh.colors.len());
                    assert!(
                        mesh.indices
                            .iter()
                            .all(|i| (*i as usize) < mesh.positions.len())
                    );
                    for normal in &mesh.normals {
                        assert!((Vec3::from_array(*normal).length() - 1.0).abs() < 1e-3);
                    }
                    let top = mesh.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
                    let tall = f64::from(top) / plant.height_m;
                    let stalk = kind == PlantKind::Yucca;
                    assert!(
                        (0.6..1.45).contains(&tall) || stalk,
                        "{kind:?} {detail:?} on day {day} stands {tall} of its height"
                    );
                }
            }
        }
    }

    #[test]
    fn the_crown_of_a_tree_never_hangs_in_the_air() {
        let trees = PlantKind::ALL
            .into_iter()
            .filter(|kind| kind.form() == PlantForm::Tree);
        for kind in trees {
            for (detail, number) in DETAILS
                .into_iter()
                .flat_map(|it| (0..20).map(move |n| (it, n)))
            {
                let plant = Plant {
                    own: f64::from(number) / 20.0,
                    ..one(kind)
                };
                let mesh = plants_mesh(&frame(), &[plant], detail, &Season::SPRING);
                // Wood does not sway, and leaves do.
                let heights = |leaves: bool| {
                    (mesh.positions.iter().zip(&mesh.colors))
                        .filter(move |(_, color)| (color[3] > 0.0) == leaves)
                        .map(|(at, _)| at[1])
                };
                let wood_m = heights(false).fold(f32::MIN, f32::max);
                let leaves_m = heights(true).fold(f32::MAX, f32::min);
                assert!(
                    wood_m > leaves_m,
                    "{kind:?} {detail:?}: {wood_m} {leaves_m}"
                );
            }
        }
    }

    #[test]
    fn plants_cost_less_the_farther_they_are() {
        for kind in PlantKind::ALL {
            let cost = DETAILS.map(|detail| {
                plants_mesh(&frame(), &[one(kind)], detail, &Season::SPRING).triangle_count()
            });
            assert!(
                cost[0] <= cost[1] && cost[1] <= cost[2],
                "{kind:?} {cost:?}"
            );
            assert!(cost[0] <= 40 && cost[2] <= 900, "{kind:?} {cost:?}");
        }
    }

    #[test]
    fn a_bare_tree_shows_its_limbs_and_the_foot_never_sways() {
        let winter = Season {
            day_of_year: 15.0,
            growth: Growth::SPRING,
        };
        let mesh = plants_mesh(&frame(), &[one(PlantKind::Sycamore)], Detail::Near, &winter);
        assert!(
            mesh.colors.iter().all(|color| color[0] >= color[1]),
            "no green"
        );
        let grass = plants_mesh(&frame(), &[one(PlantKind::WildOats)], Detail::Near, &winter);
        for (position, color) in grass.positions.iter().zip(&grass.colors) {
            assert!(position[1] > 0.1 || color[3] == 0.0);
        }
    }

    #[test]
    fn a_shrub_lies_along_the_slope_it_grows_on() {
        let level = one(PlantKind::Sagebrush);
        let sloping = Plant {
            rises: [0.5, -0.25],
            ..level
        };
        let season = Season {
            day_of_year: 100.0,
            growth: Growth::SPRING,
        };
        for detail in DETAILS {
            let [flat, laid] =
                [level, sloping].map(|plant| plants_mesh(&frame(), &[plant], detail, &season));
            assert_eq!(flat.indices, laid.indices);
            let foot = frame().to_local(
                Geodetic::new(level.latitude_rad, level.longitude_rad, level.base_m).to_ecef(),
            );
            let foot_m = foot.y as f32;
            for (was, now) in flat.positions.iter().zip(&laid.positions) {
                let high = ((was[1] - foot_m) / level.height_m as f32).clamp(0.0, 1.0);
                let share = 1.0 + (lies_along(detail) as f32 - 1.0) * high;
                let up = was[1] + (was[0] * 0.5 + was[2] * 0.25) * share;
                assert!((now[1] - up).abs() < 0.02, "{was:?} {now:?}");
            }
            for normal in &laid.normals {
                let [x, y, z] = *normal;
                assert!(((x * x + y * y + z * z) - 1.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn a_whole_cell_stays_within_its_budget() {
        let cell = TileId::containing(CELL_LEVEL, 0.594_6, -2.068_7);
        for (hollow_m, slope_rad) in [(0.0, 0.4), (0.0, 0.05), (6.0, 0.4), (15.0, 0.1)] {
            let ground = Ground {
                height_m: 350.0,
                slope_rad,
                north: 0.0,
                east: 0.0,
                hollow_m,
                coast_m: 5_000.0,
                soil_m: Ground::DEEP_SOIL_M,
                is_clay: false,
            };
            let cost = DETAILS.map(|detail| {
                let plants = plants_in(cell, detail, 1.0, 0.0, &|_, _| Some(ground));
                plants_mesh(&frame(), &plants, detail, &Season::SPRING).triangle_count()
            });
            assert!(cost[0] < 3_000, "far {cost:?}");
            assert!(cost[1] < 36_000, "middle {cost:?}");
            assert!(cost[2] < 215_000, "near {cost:?}");
        }
    }
}
