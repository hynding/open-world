//! Trees as they look from the street: crowns of several clumps of leaves,
//! conifers with boughs, and palms with fronds. From further off `mesh.rs` draws each
//! as a plain solid.

use crate::leaves::{SOLID_UV, SPRAYS, bough_uv, frond_uv, leaf_uv, spray_uv};
use crate::mesh::{
    BuiltMesh, CHARRED_COLOR, FLAME_COLOR, FLAME_GLOW, LEAST_TRUNK_RADIUS_M, Site, linear,
    trunk_of, variation,
};
use crate::species::{Dress, Habit, TreeSpecies};
use crate::tile::Tree;
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use std::f64::consts::{FRAC_PI_2, TAU};

/// The share of the leaves of a burning tree that glow, and what tells one leaf from
/// the next by its tone.
const ALIGHT_SHARE: f64 = 0.4;
const LEAVES_APART: f64 = 977.0;
/// How many sides a trunk has, and how many pieces one above another.
const TRUNK_SIDES: usize = 6;
/// How high the trunk of a conifer goes into the crown, of the height of the tree, and how wide it
/// is there, of its width at the foot.
const CONIFER_TRUNK: (f64, f64) = (0.6, 0.6);
const TRUNK_PIECES: usize = 2;
/// How far the top of a trunk is from over its foot, of its height, at most.
const LEAN: f64 = 0.03;
/// One clump of leaves of a crown: which way from the trunk, in turns, how far out and how wide,
/// as shares of the crown's radius, and how far up the crown and how high, as shares of half its
/// height.
type Clump = (f64, (f64, f64), (f64, f64));
/// The clumps of a crown that is rounded, a closed dome, wide and flat, upright, and a pencil.
const ROUND: &[Clump] = &[
    (0.0, (0.0, 0.72), (1.28, 0.72)),
    (0.0, (0.5, 0.5), (0.65, 0.5)),
    (0.2, (0.46, 0.54), (1.0, 0.54)),
    (0.4, (0.52, 0.48), (0.65, 0.48)),
    (0.6, (0.48, 0.52), (0.95, 0.52)),
    (0.8, (0.5, 0.5), (0.75, 0.5)),
];
const DOME: &[Clump] = &[
    (0.0, (0.0, 0.84), (1.16, 0.84)),
    (0.0, (0.42, 0.6), (0.72, 0.6)),
    (0.2, (0.44, 0.58), (0.9, 0.64)),
    (0.4, (0.42, 0.6), (0.7, 0.6)),
    (0.6, (0.44, 0.58), (0.92, 0.62)),
    (0.8, (0.42, 0.6), (0.78, 0.6)),
];
const UMBRELLA: &[Clump] = &[
    (0.0, (0.06, 0.52), (1.5, 0.58)),
    (0.0, (0.6, 0.46), (0.98, 0.5)),
    (0.2, (0.56, 0.48), (1.24, 0.52)),
    (0.4, (0.62, 0.44), (0.92, 0.48)),
    (0.6, (0.56, 0.5), (1.2, 0.5)),
    (0.8, (0.6, 0.45), (1.0, 0.5)),
];
const UPRIGHT: &[Clump] = &[
    (0.0, (0.0, 0.42), (1.6, 0.4)),
    (0.1, (0.28, 0.54), (1.16, 0.46)),
    (0.6, (0.3, 0.52), (0.98, 0.46)),
    (0.35, (0.42, 0.58), (0.52, 0.48)),
    (0.68, (0.42, 0.56), (0.42, 0.42)),
    (0.0, (0.44, 0.56), (0.46, 0.44)),
];
const COLUMN: &[Clump] = &[
    (0.0, (0.0, 0.86), (0.36, 0.42)),
    (0.3, (0.0, 0.9), (0.84, 0.42)),
    (0.6, (0.0, 0.76), (1.26, 0.42)),
    (0.9, (0.0, 0.5), (1.66, 0.36)),
];
/// How far a clump is from its place at most, in turns and as a share of half the crown's height.
const ASTRAY: (f64, f64) = (0.03, 0.12);
/// Below which share of its leaf the dark ball in a clump is left out, so that the sky is seen
/// through the crown, and below which a tree shows its limbs to their tips.
const THIN: f64 = 0.6;
/// The share of a crown's sprays that are in flower over which all of it looks to be.
const MOSTLY: f64 = 0.65;
/// How many sides a limb has, how thick it is at its foot, as a share of the trunk there, where
/// on it its twigs grow, and how far they reach on, as shares of its length.
const LIMB_SIDES: usize = 3;
const LIMB_THICK: f64 = 0.45;
const TWIGS_FROM: f64 = 0.55;
const TWIGS_LONG: f64 = 0.55;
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
/// How many sprays stand out from a clump.
const CLUMP_SPRAYS: usize = 4;
/// How far from the middle of its clump a spray is and how far it reaches to each side, the
/// least and the most, as shares of the clump's radius.
struct Spray {
    out: f64,
    share: (f64, f64),
}
const LEAFY: Spray = Spray {
    out: 0.8,
    share: (0.8, 1.05),
};
/// A tuft of flowers before the leaves.
const TUFT: Spray = Spray {
    out: 0.85,
    share: (0.38, 0.58),
};
/// How far from the trunk a spray may be, as a share of the crown's radius.
const TWIGS_WITHIN: f64 = 1.18;
/// The turn from one of them to the next that never brings two over one another, in radians.
const GOLDEN_RAD: f64 = 2.399_963;
/// At how many heights its boughs grow, how many at each, and how far up the crown the lowest
/// grow, as a share of it.
const WHORLS: usize = 11;
const WHORL_BOUGHS: usize = 6;
const WHORL_LOWEST: f64 = 0.1;
/// How far out its boughs begin, as a share of their length.
const WHORL_ROOT: f64 = 0.12;
/// How many sides the dark inside of its crown has, and how wide it is, as a share of the crown.
const HEART_SIDES: usize = 6;
const HEART_SHARE: f64 = 0.35;
/// How much of its height the picture of leaves goes over once, in metres.
const HEART_LEAVES_M: f64 = 2.2;
/// How much darker the underside and the heart of a crown are.
const SHADED: f64 = 0.75;

/// How much brighter leaves are than their colour, for the picture of leaves
/// takes away as much again.
const LEAF_LIFT: f64 = 1.75;

/// The dead fronds that hang under a palm's crown.
const SKIRT_COLOR: [u8; 3] = [128, 104, 70];

/// How many fruits hang from a tree in full fruit. Few, for a tree may weigh no more than any
/// other.
const FRUITS: usize = 9;
/// Its outline, as so many corners on a circle.
const FRUIT_SIDES: usize = 5;
/// Smaller ones than this, in metres, are not drawn: nobody would see them.
const FRUIT_SEEN_M: f64 = 0.03;
/// Where on the spray of leaves it grows from one hangs, of half the spray, to a side at most
/// and up from its middle: in its lower half, as the weight pulls it.
const FRUIT_ASIDE: f64 = 0.45;
const FRUIT_UP: (f64, f64) = (-0.5, 0.2);
/// How far before the leaves it hangs, of its radius.
const FRUIT_BEFORE: f64 = 0.8;
/// Above this share of the crown none hangs, for nobody under the tree sees it there.
const FRUIT_BELOW: f64 = 0.7;
/// How much larger than it is one is drawn, for leaves cover half of each.
const FRUIT_LARGER: f64 = 1.3;

/// A tree in the making.
struct Growing<'a> {
    mesh: &'a mut BuiltMesh,
    site: Site,
    rng: SeededRng,
    height: f64,
    radius: f64,
    trunk_m: f64,
    species: TreeSpecies,
    dress: Dress,
    /// Whether it is on fire: then its colour is the flames'.
    burning: bool,
    /// The limbs that were torn off, one bit for each.
    torn: u8,
    /// Whether it is old enough to bear.
    is_of_age: bool,
    /// Where the corners of each spray of leaves are so far, for fruit to hang on.
    twigs: Vec<[DVec3; 4]>,
}

/// How many limbs of a tree can be torn off one by one.
pub const TREE_LIMBS: usize = 5;
/// How long the stub of a torn limb is, as a share of the way to its leaves, and the colour of
/// wood that was under bark.
const STUB: f64 = 0.4;
const TORN_WOOD: [u8; 3] = [206, 172, 124];
/// Under which share of its height the boughs of a conifer are torn off along with the others of
/// their side.
const TORN_BELOW: f64 = 0.7;

/// How a crown of leaves is built up: from which share of the height of the tree up, how high the
/// trunk goes into it, of that height, how wide it is there, of its width at the foot, whether
/// its limbs are seen, and its clumps.
struct Crown {
    from: f64,
    trunk: (f64, f64),
    is_open: bool,
    clumps: &'static [Clump],
}

/// `None` for a crown of boughs or fronds.
fn crown_of(habit: Habit) -> Option<Crown> {
    let (from, trunk, is_open, clumps) = match habit {
        Habit::Round => (0.32, (0.5, 0.6), false, ROUND),
        Habit::Dome => (0.28, (0.45, 0.65), false, DOME),
        Habit::Umbrella => (0.42, (0.46, 0.7), true, UMBRELLA),
        Habit::Upright => (0.14, (0.7, 0.4), false, UPRIGHT),
        Habit::Column => (0.02, (0.4, 0.6), false, COLUMN),
        Habit::Boughs(..) | Habit::Fronds(..) => return None,
    };
    Some(Crown {
        from,
        trunk,
        is_open,
        clumps,
    })
}

/// Where somebody can sit in the crown of a tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perch {
    /// How high over its foot the branch is where it leaves the trunk, in metres.
    pub up_m: f64,
    /// How far out along the branch from the middle of the trunk they sit, in metres.
    pub out_m: f64,
    /// The colour of its bark, as linear red, green, blue and alpha.
    pub bark: [f32; 4],
}

/// The lowest branch people climb to, the highest, how slim a trunk they still trust, and how
/// far out they go, as a share of the crown and at most: all but the share in metres.
const PERCH_M: (f64, f64) = (2.2, 9.0);
const TRUSTED_TRUNK_M: f64 = 0.11;
const PERCH_OUT: (f64, f64) = (0.45, 1.5);

/// Where in a tree somebody can sit: where the limbs of its crown begin. `None` for one with
/// boughs, fronds or a narrow crown, and for one that is too small.
pub fn perch_in(tree: &Tree) -> Option<Perch> {
    if !matches!(
        tree.species.habit(),
        Habit::Round | Habit::Dome | Habit::Umbrella
    ) {
        return None;
    }
    let crown = crown_of(tree.species.habit())?;
    let (radius_m, _) = trunk_of(tree)?;
    let up_m = f64::from(tree.height_m) * crown.trunk.0.max(crown.from);
    let is_fit = radius_m >= TRUSTED_TRUNK_M && up_m >= PERCH_M.0;
    is_fit.then(|| Perch {
        up_m: up_m.min(PERCH_M.1),
        out_m: (f64::from(tree.crown_radius_m) * PERCH_OUT.0).min(PERCH_OUT.1),
        bark: linear(tree.species.bark(), 1.0),
    })
}

/// Whether a species has leaves enough on a day, counted from the turn of the year, to hide
/// whoever sits among them.
pub fn hides_climbers(species: TreeSpecies, day_of_year: f64) -> bool {
    species.dress(day_of_year).fullness() >= THIN
}

/// Where the middle of a limb of a tree is: metres out from its trunk as a share of its crown's
/// radius, and metres up as a share of its height. `limb` is under [`TREE_LIMBS`].
pub fn limb_at(tree: &Tree, limb: usize) -> (f64, f64) {
    match crown_of(tree.species.habit()) {
        Some(crown) => {
            let clump = crown.clumps.get((limb + 1) % crown.clumps.len());
            clump.map_or((0.5, 0.6), |(_, across, along)| {
                (across.0, crown.from + (1.0 - crown.from) * 0.5 * along.0)
            })
        }
        None if matches!(tree.species.habit(), Habit::Fronds(..)) => (0.4, 0.92),
        None => (0.5, 0.45),
    }
}

/// Adds a tree as it looks from near on a day, counted from the turn of the year. `torn` has a
/// bit for each of its limbs that was torn off.
pub(crate) fn add_near_tree(
    mesh: &mut BuiltMesh,
    tree: &Tree,
    (burning, torn): (bool, u8),
    day_of_year: f64,
) {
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
        trunk_m: trunk_of(tree).map_or(LEAST_TRUNK_RADIUS_M, |(radius, _)| radius),
        species: tree.species,
        dress: tree.species.dress(day_of_year),
        burning,
        torn,
        is_of_age: tree.is_of_age(),
        twigs: Vec::new(),
    };
    match tree.species.habit() {
        Habit::Boughs(from, hang) => growing.conifer(from, hang),
        Habit::Fronds(count, wide, keeps_dead) => growing.palm(count, wide, keeps_dead),
        habit => {
            if let Some(crown) = crown_of(habit) {
                growing.broadleaf(&crown);
            }
        }
    }
}

impl Growing<'_> {
    /// Whether a limb was torn off.
    fn is_torn(&self, limb: usize) -> bool {
        limb < TREE_LIMBS && self.torn >> limb & 1 == 1
    }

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

    /// The colour of its leaf today: every tree takes one of its species'.
    fn green(&mut self) -> [u8; 3] {
        let leaves = self.species.leaves();
        let green = leaves.get(self.rng.index(leaves.len())).copied();
        self.dress.leaf(green.unwrap_or_default())
    }

    fn vertex(
        &mut self,
        (east, north, up): (f64, f64, f64),
        normal: (f64, f64, f64),
        color: [f32; 4],
        uv: [f32; 2],
    ) -> Option<u32> {
        // Low clumps end at the ground.
        let up = up.max(0.0);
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

    /// The colour of its bark, so much brighter or darker.
    fn bark(&self, tone: f64) -> [f32; 4] {
        let color = if self.burning {
            CHARRED_COLOR
        } else {
            self.species.bark()
        };
        linear(color, tone as f32)
    }

    /// The trunk up to a height, in metres. Gives where its top is, in metres
    /// east and north of its foot.
    fn trunk(&mut self, top_m: f64, taper: f64) -> (f64, f64) {
        let color = self.bark(self.rng.clone().range(0.85, 1.15));
        self.rng.next_u64();
        let radius = self.trunk_m;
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
        let fullness = self.dress.fullness();
        let in_flower = self.dress.blooming.0;
        // Flowers all over the crown take the place of leaves. Fewer stand in tufts before them:
        // a spray of leaves is so large that two red ones would paint a whole clump.
        let is_covered = in_flower > fullness * MOSTLY;
        for number in 0..CLUMP_SPRAYS {
            // Each has its own draws, so that the tree keeps its shape through the year.
            let mut own = self.rng.fork(number as u64);
            let hangs = own.next_f64() < fullness * 1.05;
            let flowers = own.next_f64() * fullness < in_flower;
            if hangs {
                let color = if flowers {
                    self.dress.blooming.1
                } else {
                    color
                };
                let kept = std::mem::replace(&mut self.rng, own);
                let sprays = if flowers && !is_covered {
                    &TUFT
                } else {
                    &LEAFY
                };
                self.spray(at, (wide, high), (number, sprays), (color, tone), crown_m);
                self.rng = kept;
            }
        }
        if fullness < THIN && !self.burning {
            return;
        }
        // What shows between the sprays is leaf, and flowers stand out before it, unless nearly all
        // of the crown is in flower: a whole ball of red among green ones looks painted.
        let color = if is_covered {
            self.dress.blooming.1
        } else {
            color
        };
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
    }

    /// The fruit of a tree that bears some, as many as are ripe today, on the outermost
    /// of its leaves. Its crown starts at `foot_m`.
    fn fruits(&mut self, foot_m: f64) {
        let Some(fruit) = self.species.fruit() else {
            return;
        };
        if fruit.radius_m.1 < FRUIT_SEEN_M || !self.is_of_age {
            return;
        }
        let ripe = self.dress.fruiting;
        // The outermost sprays, one fruit to each: others would hang inside the crown.
        let half_up_m = (foot_m + self.height) * 0.5;
        let most_m = foot_m + (self.height - foot_m) * FRUIT_BELOW;
        let mut twigs: Vec<(f64, [DVec3; 4], DVec3)> = std::mem::take(&mut self.twigs)
            .into_iter()
            .filter_map(|corners| {
                let [a, b, c, d] = corners;
                let middle = (a + b + c + d) * 0.25;
                let away = middle - DVec3::new(0.0, 0.0, half_up_m);
                let faces = (b - a).cross(d - a).normalize_or(DVec3::Z);
                let faces = if faces.dot(away) < 0.0 { -faces } else { faces };
                (middle.z < most_m).then(|| (faces.dot(away), corners, faces))
            })
            .collect();
        twigs.sort_by(|one, other| other.0.total_cmp(&one.0));
        for (number, (_, [a, b, c, d], faces)) in twigs.into_iter().take(FRUITS).enumerate() {
            // Each has its own draws, so that one stays where it is while others ripen.
            let mut own = self.rng.fork(number as u64);
            if own.next_f64() >= ripe {
                continue;
            }
            let aside = own.range(-FRUIT_ASIDE, FRUIT_ASIDE);
            let up = own.range(FRUIT_UP.0, FRUIT_UP.1);
            let radius_m = own.range(fruit.radius_m.0, fruit.radius_m.1) * FRUIT_LARGER;
            let on_leaf = (a + b + c + d) * 0.25 + (b - a) * 0.5 * aside + (d - a) * 0.5 * up;
            let hangs = on_leaf + faces * radius_m * FRUIT_BEFORE;
            let middle = (
                hangs.x,
                hangs.y,
                hangs.z.min(self.height - radius_m).max(radius_m),
            );
            // A round face, turned as its leaves are and darker toward its foot.
            let right = faces.cross(DVec3::Z).normalize_or(DVec3::X);
            let rise = right.cross(faces);
            let tone = own.range(0.85, 1.1);
            let mut corners = [None; FRUIT_SIDES];
            for (side, corner) in corners.iter_mut().enumerate() {
                let (sin, cos) = (TAU * (side as f64 + 0.5) / FRUIT_SIDES as f64).sin_cos();
                let off = (right * cos + rise * sin) * radius_m;
                let lit = tone * (0.75 + 0.25 * sin);
                let color = linear(fruit.color, lit as f32);
                let normal = (faces + right * cos * 0.6 + rise * sin * 0.6).normalize_or(faces);
                *corner = self.vertex(
                    (middle.0 + off.x, middle.1 + off.y, middle.2 + off.z),
                    (normal.x, normal.y, normal.z),
                    color,
                    SOLID_UV,
                );
            }
            let [first, rest @ ..] = corners;
            for pair in rest.windows(2) {
                if let [one, next] = pair {
                    self.outward([first, *one, *next]);
                }
            }
        }
    }

    /// A bunch of leaves on a twig that stands out from a clump: a square that leans one way
    /// or another, so that the clump's edge against the sky is one of leaves.
    fn spray(
        &mut self,
        at: (f64, f64, f64),
        (wide, high): (f64, f64),
        (number, kind): (usize, &Spray),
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
        let half = wide.min(self.radius * 0.6) * self.rng.range(kind.share.0, kind.share.1);
        let middle = DVec3::new(
            at.0 + out.x * wide * kind.out,
            at.1 + out.y * wide * kind.out,
            at.2 + out.z * high * kind.out,
        );
        let picture = self.rng.index(SPRAYS);
        let mut ends = [DVec3::ZERO; 4];
        let mut end = ends.iter_mut();
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(across, high)| {
            let corner = middle + (right * across + rise * high) * half;
            let far = hypot(corner.x, corner.y) / (self.radius * TWIGS_WITHIN);
            let far = far.max(1.0);
            let height = corner.z.min(self.height);
            let lit = ((height - crown_m.0) / (crown_m.1 - crown_m.0).max(0.1)).clamp(0.0, 1.0);
            let color = self.leaf(color, tone * (SHADED + (1.2 - SHADED) * lit));
            if let Some(end) = end.next() {
                *end = DVec3::new(corner.x / far, corner.y / far, height);
            }
            self.vertex(
                (corner.x / far, corner.y / far, height),
                (out.x, out.y, out.z),
                color,
                spray_uv(picture, 0.5 + across * 0.5, 0.5 - high * 0.5),
            )
        });
        self.twigs.push(ends);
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

    fn broadleaf(&mut self, crown: &Crown) {
        let (height, radius) = (self.height, self.radius);
        let color = self.green();
        let (top_m, taper) = (height * crown.trunk.0, crown.trunk.1);
        let top = self.trunk(top_m, taper);
        let span = (height * crown.from, height);
        let thick = (span.1 - span.0) * 0.5;
        let turn = self.rng.next_f64();
        let is_bare = self.dress.fullness() < THIN;
        for (number, (way, across, along)) in crown.clumps.iter().enumerate() {
            let angle = TAU * (turn + way + self.rng.range(-ASTRAY.0, ASTRAY.0));
            let up = span.0 + thick * (along.0 + self.rng.range(-ASTRAY.1, ASTRAY.1));
            let at = (
                top.0 + angle.cos() * radius * across.0,
                top.1 + angle.sin() * radius * across.0,
                up,
            );
            let torn = number > 0 && self.is_torn(number - 1);
            let before = (self.mesh.positions.len(), self.mesh.indices.len());
            let twigs = self.twigs.len();
            let from = (top.0, top.1, top_m * 0.97);
            let thick_m = self.trunk_m * taper * LIMB_THICK;
            if (crown.is_open || is_bare) && !self.burning {
                self.limb(from, at, thick_m, is_bare, number as u64);
            }
            let size = (radius * across.1, thick * along.1);
            self.clump(at, size, color, span);
            if torn {
                // It was drawn and is taken away again, so that the others are as they were.
                self.mesh.positions.truncate(before.0);
                self.mesh.normals.truncate(before.0);
                self.mesh.colors.truncate(before.0);
                self.mesh.uvs.truncate(before.0);
                self.mesh.indices.truncate(before.1);
                self.twigs.truncate(twigs);
                self.stub(from, at, thick_m);
            }
        }
        if !self.burning {
            self.fruits(span.0);
        }
    }

    /// What is left on the trunk of a limb that was torn off, pale where it broke.
    fn stub(&mut self, from: (f64, f64, f64), to: (f64, f64, f64), thick_m: f64) {
        let a = DVec3::new(from.0, from.1, from.2);
        let b = a + (DVec3::new(to.0, to.1, to.2) - a) * STUB;
        self.spike(a, b, thick_m * 1.15, linear(TORN_WOOD, 1.0));
    }

    /// A limb from the top of the trunk to a place in the crown, with a few twigs that go on from
    /// it where there is no leaf to hide them.
    fn limb(
        &mut self,
        from: (f64, f64, f64),
        to: (f64, f64, f64),
        thick_m: f64,
        has_twigs: bool,
        number: u64,
    ) {
        let (a, b) = (
            DVec3::new(from.0, from.1, from.2),
            DVec3::new(to.0, to.1, to.2),
        );
        let color = self.bark(0.92);
        self.spike(a, b, thick_m, color);
        if !has_twigs {
            return;
        }
        let long = b.distance(a);
        let mut rng = self.rng.fork(100 + number);
        for side in [-1.0, 1.0] {
            let root = a + (b - a) * (TWIGS_FROM + rng.range(-0.1, 0.1));
            let on = (b - a).normalize_or(DVec3::Z);
            let aside = on.cross(DVec3::Z).normalize_or(DVec3::X) * side;
            let way = on + aside * rng.range(0.5, 0.9) + DVec3::Z * rng.range(0.1, 0.6);
            let mut tip = root + way.normalize_or(DVec3::Z) * long * TWIGS_LONG;
            let far = (hypot(tip.x, tip.y) / self.radius).max(1.0);
            (tip.x, tip.y, tip.z) = (tip.x / far, tip.y / far, tip.z.min(self.height));
            self.spike(root, tip, thick_m * 0.5, color);
        }
    }

    /// A thin cone of wood from one place to another.
    fn spike(&mut self, from: DVec3, to: DVec3, thick_m: f64, color: [f32; 4]) {
        let along = (to - from).normalize_or(DVec3::Z);
        let right = along
            .cross(DVec3::new(0.3, 0.2, 1.0))
            .normalize_or(DVec3::X);
        let up = right.cross(along);
        let foot: Vec<Option<u32>> = (0..LIMB_SIDES)
            .map(|side| {
                let (sin, cos) = (TAU * side as f64 / LIMB_SIDES as f64).sin_cos();
                let out = right * cos + up * sin;
                let at = from + out * thick_m;
                self.vertex((at.x, at.y, at.z), (out.x, out.y, out.z), color, SOLID_UV)
            })
            .collect();
        let tip = self.vertex(
            (to.x, to.y, to.z),
            (along.x, along.y, along.z),
            color,
            SOLID_UV,
        );
        for side in 0..LIMB_SIDES {
            let pick = |side: usize| foot.get(side % LIMB_SIDES).copied().flatten();
            self.outward([pick(side), pick(side + 1), tip]);
        }
    }

    /// `boughs_from` is the share of its height from which it has boughs, and `hang` how far the
    /// lowest and the highest hang, in metres for each metre out.
    fn conifer(&mut self, boughs_from: f64, hang: (f64, f64)) {
        let (height, radius) = (self.height, self.radius);
        let color = self.green();
        let turn = self.rng.range(0.0, TAU);
        let top = self.trunk(height * CONIFER_TRUNK.0, CONIFER_TRUNK.1);
        let low = height * boughs_from;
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
            let hangs = hang.0 + (hang.1 - hang.0) * share;
            self.whorl(within(share), (up, long, angle, hangs), (color, tone));
        }
    }

    /// The boughs of a conifer that grow from one height, `up` metres up: sprays of needles side
    /// by side round the trunk, `long` metres out, that hang `hangs` metres to
    /// their tips for each metre out.
    fn whorl(
        &mut self,
        from: (f64, f64),
        (up, long, turn, hangs): (f64, f64, f64, f64),
        (color, tone): ([u8; 3], f64),
    ) {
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
            let part = (turn / TAU + side as f64 / WHORL_BOUGHS as f64).fract();
            if up < self.height * TORN_BELOW && self.is_torn((part * TREE_LIMBS as f64) as usize) {
                continue;
            }
            let pick = |side: usize| ring.get(side % WHORL_BOUGHS).copied().unwrap_or_default();
            let ([a, d], [b, c]) = (pick(side), pick(side + 1));
            self.mesh.join([a, d, c]);
            self.mesh.join([a, c, b]);
        }
    }

    /// `count` is how many fronds it has, `wide` how wide each is, as a share of its length, and
    /// `keeps_dead` whether the dead ones stay on under them.
    fn palm(&mut self, count: usize, wide: f64, keeps_dead: bool) {
        let (height, radius) = (self.height, self.radius);
        let color = self.green();
        // Room for the fronds that stand up, of the crown's own size.
        let rise = (radius * 0.55).min(height * 0.3);
        let heart = height - rise;
        let top = self.trunk(heart, 0.62);
        if keeps_dead {
            self.skirt(top, heart);
        }
        let turn = self.rng.range(0.0, TAU);
        for frond in 0..count {
            // From one that stands up to those that hang.
            let share = frond as f64 / (count - 1).max(1) as f64;
            let angle = turn + frond as f64 * 2.4;
            let steep = 1.1 - 1.5 * share;
            let tone = self.rng.range(0.85, 1.15) * (1.1 - 0.35 * share);
            if self.is_torn(frond % (TREE_LIMBS + 1)) {
                continue;
            }
            self.frond(
                (top.0, top.1, heart),
                angle,
                steep,
                (radius, rise, wide),
                (color, tone),
            );
        }
    }

    /// The dead fronds that hang round the top of the trunk of a palm, `heart` metres up.
    fn skirt(&mut self, top: (f64, f64), heart: f64) {
        let skirt = self.leaf(SKIRT_COLOR, 0.9);
        let dark = self.leaf(SKIRT_COLOR, 0.6);
        let (wide, long) = (self.radius * 0.3, (self.radius * 0.9).min(heart * 0.4));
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
    }

    /// One frond: a strip folded along its middle that bends down to its tip.
    /// `steep` is how it starts out, in radians above the level.
    fn frond(
        &mut self,
        from: (f64, f64, f64),
        angle: f64,
        steep: f64,
        (length, rise, wide): (f64, f64, f64),
        (color, tone): ([u8; 3], f64),
    ) {
        let (sin, cos) = angle.sin_cos();
        let wide = length * wide;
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
    let (top, taper) = match tree.species.habit() {
        Habit::Boughs(..) => CONIFER_TRUNK,
        habit => crown_of(habit)?.trunk,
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
    fn a_torn_limb_is_gone_and_all_others_stay_as_they_were() {
        for species in TreeSpecies::ALL {
            let mut tile = sample();
            tile.trees.truncate(1);
            tile.buildings.clear();
            let tree = &mut tile.trees[0];
            tree.species = species;
            (tree.height_m, tree.crown_radius_m) = (9.0, 3.0);
            let whole = trees_look_as(&tile, &|_| TreeLook::Standing, 157.0);
            assert_eq!(
                whole,
                trees_look_as(&tile, &|_| TreeLook::Torn(0), 157.0),
                "{species:?}"
            );
            let torn = trees_look_as(&tile, &|_| TreeLook::Torn(0b101), 157.0);
            assert!(torn.indices.len() < whole.indices.len(), "{species:?}");
            // Nothing is where nothing was, but for the two stubs of four corners.
            let new = (torn.positions.iter()).filter(|at| !whole.positions.contains(at));
            let other = if species.fruit().is_some() { 60 } else { 8 };
            assert!(new.count() <= other, "{species:?}");
            let (out, up) = limb_at(&tile.trees[0], 2);
            assert!((0.0..1.0).contains(&out) && (0.1..1.0).contains(&up));
        }
    }

    #[test]
    fn a_young_tree_bears_nothing_and_is_slim() {
        let mut tree = sample().trees[0];
        tree.species = TreeSpecies::Lemon;
        let mut fruit = [0.9_f32, 3.0].map(|height_m| {
            tree.height_m = height_m;
            tree.crown_radius_m = height_m * 0.4;
            let mut mesh = BuiltMesh::new(&sample());
            add_near_tree(&mut mesh, &tree, (false, 0), 20.0);
            (mesh.positions.len(), trunk_of(&tree).unwrap().0)
        });
        fruit.sort_by_key(|(count, _)| *count);
        let [young, old] = fruit;
        assert!(old.0 > young.0 + 20 && young.1 < 0.05 && old.1 >= 0.12);
    }

    #[test]
    fn each_kind_stands_on_its_base_and_ends_at_its_height_within_its_crown() {
        let days = [20.0, 100.0, 157.0, 220.0, 335.0];
        let all = TreeSpecies::ALL.into_iter();
        for (kind, day) in all.flat_map(|kind| days.map(|day| (kind, day))) {
            for (height, radius) in [(14.0_f32, 1.8_f32), (4.0, 2.4), (22.0, 6.0)] {
                let mut tile = sample();
                let tree = &mut tile.trees[0];
                (tree.species, tree.height_m, tree.crown_radius_m) = (kind, height, radius);
                let tree = *tree;
                let mesh = trees_look_as(&tile, &|_| TreeLook::Standing, day);
                assert!(
                    mesh.positions.len() < 200,
                    "{kind:?} {}",
                    mesh.positions.len()
                );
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
                // Twigs with no leaf on them end lower.
                let least = 0.75 + 0.15 * kind.dress(day).fullness();
                assert!(
                    high <= height + 0.02 && high > height * least - 0.1,
                    "{kind:?} of {height} ends at {high}"
                );
                assert!(
                    wide < radius * 1.25 + height * LEAN
                        && wide > radius * (0.4 + 0.2 * kind.dress(day).fullness()),
                    "{kind:?} of {radius} is {wide} wide"
                );
                let place = Geodetic::from_ecef(foot);
                assert!((place.height_m - f64::from(tree.base_m)).abs() < 0.01);
            }
        }
    }

    #[test]
    fn people_sit_in_trees_that_spread_and_bear_them() {
        let of = |species, height_m, crown_radius_m| {
            let mut tree = sample().trees[0];
            (tree.species, tree.height_m, tree.crown_radius_m) =
                (species, height_m, crown_radius_m);
            perch_in(&tree)
        };
        let oak = of(TreeSpecies::Broadleaf, 10.0, 4.0).unwrap();
        assert!((3.0..6.0).contains(&oak.up_m), "{oak:?}");
        assert!((0.8..1.6).contains(&oak.out_m), "{oak:?}");
        assert_eq!(of(TreeSpecies::Broadleaf, 3.0, 1.5), None);
        for species in TreeSpecies::ALL {
            let perch = of(species, 12.0, 4.0);
            let spreads = matches!(
                species.habit(),
                Habit::Round | Habit::Dome | Habit::Umbrella
            );
            assert!(spreads || perch.is_none(), "{species:?}");
        }
        assert!(hides_climbers(TreeSpecies::Broadleaf, 200.0));
    }

    #[test]
    fn a_crown_faces_outward_and_burns_in_the_same_shape() {
        let mut tile = sample();
        tile.trees[0].species = TreeSpecies::Broadleaf;
        let whole = trees_look_as(&tile, &|_| TreeLook::Standing, 200.0);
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
        let alight = trees_look_as(&tile, &|_| TreeLook::Burning, 200.0);
        assert_eq!(alight.positions, whole.positions);
        assert!(alight.colors.iter().any(|color| color[0] > 1.0));
    }
}
