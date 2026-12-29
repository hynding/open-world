//! Trees as they look from the street: crowns of several clumps of leaves,
//! conifers with boughs, and palms with fronds. From further off `mesh.rs` draws each
//! as a plain solid.

use crate::leaves::{SOLID_UV, SPRAYS, bough_uv, frond_uv, leaf_uv, spray_uv};
use crate::mesh::{
    BuiltMesh, CHARRED_COLOR, FLAME_COLOR, FLAME_GLOW, LEAST_TRUNK_RADIUS_M, Site,
    TRUNK_RADIUS_SHARE, linear, trunk_of, variation,
};
use crate::tile::{Tree, TreeKind};
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use std::f64::consts::{FRAC_PI_2, TAU};

/// The share of the leaves of a burning tree that glow, and what tells one leaf from
/// the next by its tone.
const ALIGHT_SHARE: f64 = 0.4;
const LEAVES_APART: f64 = 977.0;
/// How many sides a trunk has, and how many pieces one above another.
const TRUNK_SIDES: usize = 5;
/// How high the trunk of a broadleaf tree and of a conifer goes into the crown, of the
/// height of the tree, and how wide it is there, of its width at the foot.
const BROADLEAF_TRUNK: (f64, f64) = (0.5, 0.6);
const CONIFER_TRUNK: (f64, f64) = (0.6, 0.6);
const TRUNK_PIECES: usize = 2;
/// How far the top of a trunk is from over its foot, of its height, at most.
const LEAN: f64 = 0.03;
/// How many clumps of leaves a crown has.
const CLUMPS: usize = 6;
/// How many sides a clump has, and how many rings of them between its poles.
const CLUMP_SIDES: usize = 4;
const CLUMP_RINGS: usize = 1;
/// How much a clump is lumpy: the most a corner is moved in or out, as a share
/// of the clump's radius.
const LUMPY: f64 = 0.26;
/// How big the ball of a clump is, of the clump with its sprays, and how far below its middle
/// its foot is, as a share of its half height: flat, so that it is no point from below.
const BALL_SHARE: f64 = 0.86;
const FOOT: f64 = 0.55;
/// How many sprays stand out from a clump, how far from its middle they are and how far they
/// reach to each side, the least and the most, as shares of its radius, and how far from the
/// trunk they may be, as a share of the crown's.
const CLUMP_SPRAYS: usize = 4;
const SPRAY_OUT: f64 = 0.8;
const SPRAY_SHARE: (f64, f64) = (0.8, 1.05);
const TWIGS_WITHIN: f64 = 1.18;
/// The turn from one of them to the next that never brings two over one another, in radians.
const GOLDEN_RAD: f64 = 2.399_963;
/// From which share of its height up a conifer has boughs.
const BOUGHS_FROM: f64 = 0.17;
/// At how many heights its boughs grow, how many at each, and how far up the crown the lowest
/// grow, as a share of it.
const WHORLS: usize = 11;
const WHORL_BOUGHS: usize = 6;
const WHORL_LOWEST: f64 = 0.1;
/// How far the lowest and the highest boughs hang to their tips, in metres for each metre out,
/// and how far out they begin, as a share of their length.
const BOUGHS_HANG: (f64, f64) = (0.45, 1.5);
const WHORL_ROOT: f64 = 0.12;
/// How many sides the dark inside of its crown has, and how wide it is, as a share of the crown.
const HEART_SIDES: usize = 6;
const HEART_SHARE: f64 = 0.35;
/// How much of its height the picture of leaves goes over once, in metres.
const HEART_LEAVES_M: f64 = 2.2;
/// How many fronds a palm has.
const FRONDS: usize = 12;
/// How much darker the underside and the heart of a crown are.
const SHADED: f64 = 0.75;

/// How much brighter leaves are than their colour, for the picture of leaves
/// takes away as much again.
const LEAF_LIFT: f64 = 1.75;

/// Colours of leaves and needles, as sRGB: every tree takes one of its kind's.
const LEAVES: [[u8; 3]; 5] = [
    [66, 98, 46],
    [84, 110, 52],
    [52, 84, 48],
    [96, 108, 62],
    [74, 92, 40],
];
const NEEDLES: [[u8; 3]; 2] = [[42, 74, 48], [52, 78, 44]];
const FRONDS_COLOR: [[u8; 3]; 2] = [[82, 112, 54], [70, 104, 52]];
/// The dead fronds that hang under a palm's crown.
const SKIRT_COLOR: [u8; 3] = [128, 104, 70];
const BARK: [u8; 3] = [92, 72, 54];
const PALM_BARK: [u8; 3] = [122, 104, 84];

/// A tree in the making.
struct Growing<'a> {
    mesh: &'a mut BuiltMesh,
    site: Site,
    rng: SeededRng,
    height: f64,
    radius: f64,
    /// Whether it is on fire: then its colour is the flames'.
    burning: bool,
}

/// Adds a tree as it looks from near.
pub(crate) fn add_near_tree(mesh: &mut BuiltMesh, tree: &Tree, burning: bool) {
    let height = f64::from(tree.height_m);
    let radius = f64::from(tree.crown_radius_m);
    if !(height.is_finite() && height > 0.0 && radius.is_finite() && radius > 0.0) {
        return;
    }
    let mut growing = Growing {
        mesh,
        site: Site::at(tree.point, f64::from(tree.base_m)),
        rng: SeededRng::new((f64::from(variation(tree.point)) * 1e9) as u64),
        height,
        radius,
        burning,
    };
    match tree.kind {
        TreeKind::Broadleaf => growing.broadleaf(),
        TreeKind::Conifer => growing.conifer(),
        TreeKind::Palm => growing.palm(),
    }
}

impl Growing<'_> {
    /// A leaf colour, so much brighter or darker.
    fn leaf(&self, color: [u8; 3], tone: f64) -> [f32; 4] {
        if self.burning {
            // Most leaves are black already; the others are brighter than anything
            // the sun lights, so the tree glows at night.
            if (tone * LEAVES_APART).fract() > ALIGHT_SHARE {
                return linear(CHARRED_COLOR, 1.0);
            }
            let [r, g, b, a] = linear(FLAME_COLOR, tone.clamp(0.7, 1.2) as f32);
            return [r * FLAME_GLOW, g * FLAME_GLOW, b * FLAME_GLOW, a];
        }
        linear(color, (tone * LEAF_LIFT) as f32)
    }

    fn one_of<const N: usize>(&mut self, colors: &[[u8; 3]; N]) -> [u8; 3] {
        let index = (self.rng.range(0.0, 1.0) * N as f64) as usize;
        colors.get(index).copied().unwrap_or(BARK)
    }

    fn vertex(
        &mut self,
        (east, north, up): (f64, f64, f64),
        normal: (f64, f64, f64),
        color: [f32; 4],
        uv: [f32; 2],
    ) -> Option<u32> {
        let at = self.site.world(east, north, up);
        let normal = self
            .site
            .world(east + normal.0, north + normal.1, up + normal.2)
            - at;
        let vertex = self.mesh.vertex(at, normal, color)?;
        self.mesh.uvs.resize(vertex as usize, SOLID_UV);
        self.mesh.uvs.push(uv);
        Some(vertex)
    }

    /// The trunk up to a height, in metres. Gives where its top is, in metres
    /// east and north of its foot.
    fn trunk(&mut self, top_m: f64, taper: f64, color: [u8; 3]) -> (f64, f64) {
        let color = if self.burning { CHARRED_COLOR } else { color };
        let color = linear(color, self.rng.range(0.85, 1.15) as f32);
        let radius = (self.height * TRUNK_RADIUS_SHARE).max(LEAST_TRUNK_RADIUS_M);
        let way = self.rng.range(0.0, TAU);
        let far = self.rng.range(0.0, LEAN) * self.height;
        let mut below: Option<Vec<Option<u32>>> = None;
        for piece in 0..=TRUNK_PIECES {
            let share = piece as f64 / TRUNK_PIECES as f64;
            // It leans more the higher it is.
            let off = far * share * share;
            let wide = radius * (1.0 - (1.0 - taper) * share);
            let ring: Vec<Option<u32>> = (0..TRUNK_SIDES)
                .map(|side| {
                    let (sin, cos) = (way + TAU * side as f64 / TRUNK_SIDES as f64).sin_cos();
                    self.vertex(
                        (
                            way.cos() * off + cos * wide,
                            way.sin() * off + sin * wide,
                            top_m * share,
                        ),
                        (cos, sin, 0.0),
                        color,
                        SOLID_UV,
                    )
                })
                .collect();
            if let Some(below) = &below {
                self.sew(below, &ring);
            }
            below = Some(ring);
        }
        (way.cos() * far, way.sin() * far)
    }

    /// Joins two rings of as many vertices, the second above the first.
    fn sew(&mut self, low: &[Option<u32>], high: &[Option<u32>]) {
        let count = low.len().min(high.len());
        let pick = |ring: &[Option<u32>], index: usize| ring.get(index % count).copied().flatten();
        for index in 0..count {
            let (a, b) = (pick(low, index), pick(low, index + 1));
            let (c, d) = (pick(high, index + 1), pick(high, index));
            self.mesh.join([a, b, c]);
            self.mesh.join([a, c, d]);
        }
    }

    /// A lumpy ball of leaves. `middle` is the crown's, from which its light
    /// and dark are measured; nothing of it is higher than the tree.
    fn clump(
        &mut self,
        at: (f64, f64, f64),
        (wide, high): (f64, f64),
        color: [u8; 3],
        crown_m: (f64, f64),
    ) {
        let turn = self.rng.range(0.0, TAU);
        let tone = self.rng.range(0.85, 1.15);
        let top_m = self.height;
        let place = |growing: &mut Self, (out, up): (f64, f64), angle: f64, across: f64| {
            let bump = 1.0 + growing.rng.range(-LUMPY, LUMPY);
            let (sin, cos) = angle.sin_cos();
            let normal = (cos * out, sin * out, up);
            let height = (at.2 + up * high * BALL_SHARE * bump).min(top_m);
            let lit = ((height - crown_m.0) / (crown_m.1 - crown_m.0).max(0.1)).clamp(0.0, 1.0);
            let color = growing.leaf(color, tone * (SHADED + (1.15 - SHADED) * lit));
            growing.vertex(
                (
                    at.0 + cos * out * wide * BALL_SHARE * bump,
                    at.1 + sin * out * wide * BALL_SHARE * bump,
                    height,
                ),
                normal,
                color,
                leaf_uv(across, 0.5 * (1.0 - up) * high / wide),
            )
        };
        let foot = place(self, (0.0, -FOOT), 0.0, 0.5);
        let rings: Vec<Vec<Option<u32>>> = (1..=CLUMP_RINGS)
            .map(|ring| {
                let tilt = FRAC_PI_2 * (2.0 * ring as f64 / (CLUMP_RINGS + 1) as f64 - 1.0);
                (0..CLUMP_SIDES)
                    .map(|side| {
                        let half = ring as f64 * 0.5;
                        let angle = turn + TAU * (side as f64 + half) / CLUMP_SIDES as f64;
                        // The picture is turned round at every side, so that it
                        // closes round the clump.
                        let across = (side % 2) as f64;
                        place(self, (tilt.cos(), tilt.sin()), angle, across)
                    })
                    .collect()
            })
            .collect();
        let top = place(self, (0.0, 1.0), 0.0, 0.5);
        for pair in rings.windows(2) {
            if let [low, high] = pair {
                self.sew(low, high);
            }
        }
        for side in 0..CLUMP_SIDES {
            let next = (side + 1) % CLUMP_SIDES;
            let pick = |ring: Option<&Vec<Option<u32>>>, index: usize| {
                ring.and_then(|ring| ring.get(index)).copied().flatten()
            };
            self.mesh
                .join([pick(rings.first(), next), pick(rings.first(), side), foot]);
            self.mesh
                .join([pick(rings.last(), side), pick(rings.last(), next), top]);
        }
        for number in 0..CLUMP_SPRAYS {
            self.spray(at, (wide, high), number, (color, tone), crown_m);
        }
    }

    /// A bunch of leaves on a twig that stands out from a clump: a square that leans one way
    /// or another, so that the clump's edge against the sky is one of leaves.
    fn spray(
        &mut self,
        at: (f64, f64, f64),
        (wide, high): (f64, f64),
        number: usize,
        (color, tone): ([u8; 3], f64),
        crown_m: (f64, f64),
    ) {
        // Evenly round the clump and down it, with fewer below than above.
        let share = (number as f64 + self.rng.range(0.2, 0.8)) / CLUMP_SPRAYS as f64;
        let up = 1.0 - 1.6 * share;
        let level = (1.0 - up * up).max(0.0).sqrt();
        let angle = number as f64 * GOLDEN_RAD + at.0 * 3.0 + self.rng.range(-0.4, 0.4);
        let (sin, cos) = angle.sin_cos();
        let out = DVec3::new(cos * level, sin * level, up);
        // It faces somewhere between away from the clump and to a side.
        let lean = DVec3::new(
            self.rng.range(-1.0, 1.0),
            self.rng.range(-1.0, 1.0),
            self.rng.range(-0.4, 0.8),
        );
        let faces = (out + lean * 0.7).normalize_or(DVec3::Z);
        let right = faces.cross(DVec3::Z).normalize_or(DVec3::X);
        let rise = right.cross(faces);
        let half = wide.min(self.radius * 0.6) * self.rng.range(SPRAY_SHARE.0, SPRAY_SHARE.1);
        let middle = DVec3::new(
            at.0 + out.x * wide * SPRAY_OUT,
            at.1 + out.y * wide * SPRAY_OUT,
            at.2 + out.z * high * SPRAY_OUT,
        );
        let picture = self.rng.index(SPRAYS);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(across, high)| {
            let corner = middle + (right * across + rise * high) * half;
            let far = hypot(corner.x, corner.y) / (self.radius * TWIGS_WITHIN);
            let far = far.max(1.0);
            let height = corner.z.min(self.height);
            let lit = ((height - crown_m.0) / (crown_m.1 - crown_m.0).max(0.1)).clamp(0.0, 1.0);
            let color = self.leaf(color, tone * (SHADED + (1.2 - SHADED) * lit));
            self.vertex(
                (corner.x / far, corner.y / far, height),
                (out.x, out.y, out.z),
                color,
                spray_uv(picture, 0.5 + across * 0.5, 0.5 - high * 0.5),
            )
        });
        let [a, b, c, d] = corners;
        self.outward([a, b, c]);
        self.outward([a, c, d]);
    }

    /// Joins three vertices the way round that faces as they do.
    fn outward(&mut self, corners: [Option<u32>; 3]) {
        let [Some(a), Some(b), Some(c)] = corners else {
            return;
        };
        let read = |of: &[[f32; 3]], index: u32| {
            of.get(index as usize)
                .copied()
                .map_or(Vec3::ZERO, Vec3::from_array)
        };
        let [at, normals] = [&self.mesh.positions, &self.mesh.normals];
        let face = (read(at, b) - read(at, a)).cross(read(at, c) - read(at, a));
        let faces = read(normals, a) + read(normals, b) + read(normals, c);
        if face.dot(faces) >= 0.0 {
            self.mesh.join(corners);
        } else {
            self.mesh.join([Some(a), Some(c), Some(b)]);
        }
    }

    fn broadleaf(&mut self) {
        let (height, radius) = (self.height, self.radius);
        let color = self.one_of(&LEAVES);
        let top = self.trunk(height * BROADLEAF_TRUNK.0, BROADLEAF_TRUNK.1, BARK);
        // The crown is from a third of the way up to the top.
        let crown = (height * 0.32, height);
        let thick = (crown.1 - crown.0) * 0.5;
        let turn = self.rng.range(0.0, TAU);
        self.clump(
            (top.0, top.1, crown.1 - thick * 0.72),
            (radius * 0.72, thick * 0.72),
            color,
            crown,
        );
        for clump in 1..CLUMPS {
            let angle = turn + TAU * clump as f64 / (CLUMPS - 1) as f64;
            let share = self.rng.range(0.42, 0.58);
            let out = radius * (1.0 - share);
            // By turns lower and higher round the one in the middle.
            let level = if clump % 2 == 0 { 0.85 } else { 0.5 };
            let up = crown.0 + thick * (level + self.rng.range(0.0, 0.3));
            self.clump(
                (top.0 + angle.cos() * out, top.1 + angle.sin() * out, up),
                (radius * share, thick * share),
                color,
                crown,
            );
        }
    }

    fn conifer(&mut self) {
        let (height, radius) = (self.height, self.radius);
        let color = self.one_of(&NEEDLES);
        let turn = self.rng.range(0.0, TAU);
        let top = self.trunk(height * CONIFER_TRUNK.0, CONIFER_TRUNK.1, BARK);
        let low = height * BOUGHS_FROM;
        // The dark inside of the crown, that no light comes through.
        let heart = self.leaf(color, 0.42);
        let within = |share: f64| (top.0 * share, top.1 * share);
        let foot: Vec<Option<u32>> = (0..HEART_SIDES)
            .map(|side| {
                let (sin, cos) = (turn + TAU * side as f64 / HEART_SIDES as f64).sin_cos();
                let out = radius * HEART_SHARE * self.rng.range(0.8, 1.1);
                let at = (within(0.3).0 + cos * out, within(0.3).1 + sin * out);
                let uv = leaf_uv((side % 2) as f64, height / HEART_LEAVES_M);
                let up = low + height * self.rng.range(0.02, 0.1);
                self.vertex((at.0, at.1, up), (cos, sin, 0.2), heart, uv)
            })
            .collect();
        let tip = self.vertex(
            (top.0, top.1, height * 0.93),
            (0.0, 0.0, 1.0),
            heart,
            leaf_uv(0.5, 0.0),
        );
        for side in 0..HEART_SIDES {
            let pick = |index: usize| foot.get(index % HEART_SIDES).copied().flatten();
            self.mesh.join([pick(side), pick(side + 1), tip]);
        }
        for whorl in 0..WHORLS {
            let share = whorl as f64 / (WHORLS - 1) as f64;
            // Closer together towards the top, where they are short.
            let up = low + (height - low) * (1.0 - (1.0 - share).powf(1.2) * (1.0 - WHORL_LOWEST));
            let shape = (1.0 - share).powf(0.8) * (0.8 + 0.2 * (share * 6.0).min(1.0));
            let long = (radius * (0.1 + 0.9 * shape)).max(height * 0.05);
            let angle = turn + whorl as f64 * GOLDEN_RAD;
            let tone = self.rng.range(0.85, 1.12) * (0.75 + 0.4 * share);
            self.whorl(within(share), (up, long, angle, share), (color, tone));
        }
    }

    /// The boughs of a conifer that grow from one height, `up` metres up: sprays of needles side
    /// by side round the trunk, `long` metres out, that hang to their tips.
    fn whorl(
        &mut self,
        from: (f64, f64),
        (up, long, turn, share): (f64, f64, f64, f64),
        (color, tone): ([u8; 3], f64),
    ) {
        let hangs = BOUGHS_HANG.0 + (BOUGHS_HANG.1 - BOUGHS_HANG.0) * share;
        let (inner, outer) = (self.leaf(color, tone * 0.7), self.leaf(color, tone * 1.35));
        let ring: Vec<[Option<u32>; 2]> = (0..WHORL_BOUGHS)
            .map(|side| {
                let angle = turn + TAU * side as f64 / WHORL_BOUGHS as f64;
                let (sin, cos) = (angle + self.rng.range(-0.15, 0.15)).sin_cos();
                let far = long * self.rng.range(0.8, 1.0);
                let down = far * hangs * self.rng.range(0.8, 1.2);
                // The picture is turned round at every side, so that one bough meets the next.
                let across = (side % 2) as f64;
                let normal = (cos * 0.65, sin * 0.65, 0.75);
                let mut at = |out: f64, down: f64, color, along| {
                    let place = (from.0 + cos * out, from.1 + sin * out, (up - down).max(0.0));
                    self.vertex(place, normal, color, bough_uv(across, along))
                };
                [
                    at(far * WHORL_ROOT, 0.0, inner, 0.0),
                    at(far, down, outer, 1.0),
                ]
            })
            .collect();
        for side in 0..WHORL_BOUGHS {
            let pick = |side: usize| ring.get(side % WHORL_BOUGHS).copied().unwrap_or_default();
            let ([a, d], [b, c]) = (pick(side), pick(side + 1));
            self.mesh.join([a, d, c]);
            self.mesh.join([a, c, b]);
        }
    }

    fn palm(&mut self) {
        let (height, radius) = (self.height, self.radius);
        let color = self.one_of(&FRONDS_COLOR);
        // Room for the fronds that stand up, of the crown's own size.
        let rise = (radius * 0.55).min(height * 0.3);
        let heart = height - rise;
        let top = self.trunk(heart, 0.62, PALM_BARK);
        // Dead fronds hang round the top of the trunk.
        let skirt = self.leaf(SKIRT_COLOR, 0.9);
        let dark = self.leaf(SKIRT_COLOR, 0.6);
        let (wide, long) = (radius * 0.3, (radius * 0.9).min(heart * 0.4));
        let ring = |growing: &mut Self, out: f64, up: f64, color: [f32; 4]| -> Vec<Option<u32>> {
            let down = (heart - up) / long;
            (0..CLUMP_SIDES)
                .map(|side| {
                    let (sin, cos) = (TAU * side as f64 / CLUMP_SIDES as f64).sin_cos();
                    growing.vertex(
                        (top.0 + cos * out, top.1 + sin * out, up),
                        (cos, sin, 0.2),
                        color,
                        leaf_uv((side % 2) as f64, down),
                    )
                })
                .collect()
        };
        let low = ring(self, wide, heart - long, dark);
        let high = ring(self, wide * 0.6, heart, skirt);
        self.sew(&low, &high);
        let turn = self.rng.range(0.0, TAU);
        for frond in 0..FRONDS {
            // From one that stands up to those that hang.
            let share = frond as f64 / (FRONDS - 1) as f64;
            let angle = turn + frond as f64 * 2.4;
            let steep = 1.1 - 1.5 * share;
            let tone = self.rng.range(0.85, 1.15) * (1.1 - 0.35 * share);
            self.frond(
                (top.0, top.1, heart),
                angle,
                steep,
                (radius, rise),
                (color, tone),
            );
        }
    }

    /// One frond: a strip folded along its middle that bends down to its tip.
    /// `steep` is how it starts out, in radians above the level.
    fn frond(
        &mut self,
        from: (f64, f64, f64),
        angle: f64,
        steep: f64,
        (length, rise): (f64, f64),
        (color, tone): ([u8; 3], f64),
    ) {
        let (sin, cos) = angle.sin_cos();
        let wide = length * 0.21;
        let top_m = self.height;
        let at = |out: f64, up: f64, aside: f64| {
            (
                from.0 + cos * out - sin * aside,
                from.1 + sin * out + cos * aside,
                (from.2 + up).min(top_m),
            )
        };
        // How far out and up the bend and the tip are.
        let bend = (
            length * 0.55 * steep.cos(),
            (length * 0.55 * steep.sin()).min(rise),
        );
        let tip = (
            (bend.0 + length * 0.42).min(length),
            bend.1 - length * (0.42 - 0.12 * steep),
        );
        let normal = (-cos * steep.sin(), -sin * steep.sin(), steep.cos().max(0.3));
        let bright = self.leaf(color, tone);
        let dull = self.leaf(color, tone * 0.72);
        let root = self.vertex(from, normal, dull, frond_uv(0.5, 0.0));
        let spine = self.vertex(at(bend.0, bend.1, 0.0), normal, bright, frond_uv(0.5, 0.55));
        let left = self.vertex(
            at(bend.0, bend.1 - wide * 0.5, wide),
            normal,
            dull,
            frond_uv(1.0, 0.55),
        );
        let right = self.vertex(
            at(bend.0, bend.1 - wide * 0.5, -wide),
            normal,
            dull,
            frond_uv(0.0, 0.55),
        );
        let end = self.vertex(at(tip.0, tip.1, 0.0), normal, bright, frond_uv(0.5, 1.0));
        for corners in [
            [root, spine, left],
            [root, right, spine],
            [left, spine, end],
            [spine, right, end],
        ] {
            self.mesh.join(corners);
        }
    }
}

/// How much narrower the trunk of a tree with a crown gets, as metres of its radius for each
/// metre up. `None` for a palm, and for a tree with no size.
pub fn trunk_tapers(tree: &Tree) -> Option<f64> {
    let (radius_m, _) = trunk_of(tree)?;
    let (top, taper) = match tree.kind {
        TreeKind::Broadleaf => BROADLEAF_TRUNK,
        TreeKind::Conifer => CONIFER_TRUNK,
        TreeKind::Palm => return None,
    };
    Some(radius_m * (1.0 - taper) / (top * f64::from(tree.height_m)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::{TreeLook, trees_look_as};
    use ow_geo::Geodetic;

    #[test]
    fn each_kind_stands_on_its_base_and_ends_at_its_height_within_its_crown() {
        for kind in [TreeKind::Broadleaf, TreeKind::Conifer, TreeKind::Palm] {
            for (height, radius) in [(14.0_f32, 1.8_f32), (4.0, 2.4), (22.0, 6.0)] {
                let mut tile = sample();
                let tree = &mut tile.trees[0];
                (tree.kind, tree.height_m, tree.crown_radius_m) = (kind, height, radius);
                let tree = *tree;
                let mesh = trees_look_as(&tile, &|_| TreeLook::Standing);
                assert!(mesh.positions.len() < 160, "{}", mesh.positions.len());
                let site = Site::at(tree.point, f64::from(tree.base_m));
                let foot = site.world(0.0, 0.0, 0.0);
                let up = (site.world(0.0, 0.0, 1.0) - foot).normalize_or(DVec3::Y);
                let (mut low, mut high, mut wide) = (f64::MAX, f64::MIN, 0.0_f64);
                for at in &mesh.positions {
                    let at = mesh.center + Vec3::from_array(*at).as_dvec3() - foot;
                    let above = at.dot(up);
                    (low, high) = (low.min(above), high.max(above));
                    wide = wide.max((at - up * above).length());
                }
                let (height, radius) = (f64::from(height), f64::from(radius));
                assert!(low.abs() < 0.02, "{kind:?} starts at {low}");
                assert!(
                    high <= height + 0.02 && high > height * 0.9 - 0.1,
                    "{kind:?} of {height} ends at {high}"
                );
                assert!(
                    wide < radius * 1.25 + height * LEAN && wide > radius * 0.6,
                    "{kind:?} of {radius} is {wide} wide"
                );
                let place = Geodetic::from_ecef(foot);
                assert!((place.height_m - f64::from(tree.base_m)).abs() < 0.01);
            }
        }
    }

    #[test]
    fn a_crown_faces_outward_and_burns_in_the_same_shape() {
        let mut tile = sample();
        tile.trees[0].kind = TreeKind::Broadleaf;
        let whole = trees_look_as(&tile, &|_| TreeLook::Standing);
        for triangle in whole.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| {
                let index = triangle[i] as usize;
                (
                    Vec3::from_array(whole.positions[index]),
                    Vec3::from_array(whole.normals[index]),
                )
            });
            let face = (b.0 - a.0).cross(c.0 - a.0);
            assert!(face.dot(a.1 + b.1 + c.1) > 0.0);
        }
        let alight = trees_look_as(&tile, &|_| TreeLook::Burning);
        assert_eq!(alight.positions, whole.positions);
        assert!(alight.colors.iter().any(|color| color[0] > 1.0));
    }
}
