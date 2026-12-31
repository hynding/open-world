//! What is planted in the beds along the fronts of houses: flowers, succulents, and
//! bougainvillea up the wall.
//!
//! Which kinds there are, when each flowers and how it grows is a row of one table here; how
//! often a house has a bed of which sort goes by its style. Nothing of it is solid, and
//! everybody who holds the same tile sees the same.

use crate::hedge::{Bed, LEAF_LIFT, SUNK_M};
use crate::leaves::{SOLID_UV, SPRAYS, spray_uv};
use crate::mesh::linear;
use ow_math::season::during;
use ow_math::{DVec3, SeededRng};
use std::f64::consts::TAU;

/// How often the front of a house has what, as shares of 1; what is left has nothing. The last
/// is how often something climbs its wall, whatever else there is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Garden {
    pub(crate) hedge: f64,
    pub(crate) shrubs: f64,
    pub(crate) flowers: f64,
    pub(crate) dry: f64,
    pub(crate) climber: f64,
}

/// How a small plant grows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// A round cushion with its flowers all over.
    Mound,
    /// Blades from one root, with flowers at the ends of stalks over them.
    Tuft,
    /// Thick pointed leaves from one point.
    Rosette,
}

/// A flower of a front garden that is cut and taken along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Flower {
    /// A rose.
    Rose,
    /// A daisy.
    Daisy,
    /// A geranium.
    Geranium,
    /// A sprig of lavender.
    Lavender,
    /// A lily of the Nile.
    LilyOfTheNile,
    /// A bird of paradise.
    BirdOfParadise,
}

/// A plant in a bed before a house that is in flower.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blossom {
    /// What flowers on it.
    pub flower: Flower,
    /// The colour it flowers in, as linear red, green, blue and alpha.
    pub color: [f32; 4],
    /// Which building of the tile it grows before, and which plant of that house it is.
    pub building: u32,
    /// The number of the plant among those of its house.
    pub number: u32,
    /// Where its foot is, in Earth-centred metres.
    pub foot: DVec3,
    /// The level unit direction from the wall behind it to the street.
    pub out: DVec3,
}

/// A kind of small plant.
#[derive(Debug)]
pub(crate) struct Small {
    form: Form,
    /// What is cut from it, if anything is.
    flower: Option<Flower>,
    leaf: [u8; 3],
    /// The colours its flowers may have, one to a plant, and the days they begin and end. None
    /// for what is grown for its leaf.
    blooms: &'static [[u8; 3]],
    spell: (f64, f64),
    /// From and to, in metres.
    pub(crate) high_m: (f64, f64),
    /// How wide it is against its height.
    pub(crate) wide: f64,
}

/// Roses, daisies, geraniums, lavender, lilies of the Nile and birds of paradise.
pub(crate) const FLOWERS: &[Small] = &[
    Small {
        form: Form::Mound,
        flower: Some(Flower::Rose),
        leaf: [62, 92, 50],
        blooms: &[
            [196, 36, 48],
            [230, 138, 160],
            [240, 234, 222],
            [238, 170, 116],
        ],
        spell: (75.0, 340.0),
        high_m: (0.6, 1.0),
        wide: 0.95,
    },
    Small {
        form: Form::Mound,
        flower: Some(Flower::Daisy),
        leaf: [84, 118, 62],
        blooms: &[[244, 240, 228], [246, 204, 60], [206, 90, 160]],
        spell: (10.0, 190.0),
        high_m: (0.35, 0.6),
        wide: 1.4,
    },
    Small {
        form: Form::Mound,
        flower: Some(Flower::Geranium),
        leaf: [88, 122, 58],
        blooms: &[[206, 44, 48], [222, 96, 132]],
        spell: (50.0, 350.0),
        high_m: (0.35, 0.55),
        wide: 1.3,
    },
    Small {
        form: Form::Tuft,
        flower: Some(Flower::Lavender),
        leaf: [124, 136, 112],
        blooms: &[[138, 112, 186]],
        spell: (100.0, 270.0),
        high_m: (0.5, 0.8),
        wide: 1.0,
    },
    Small {
        form: Form::Tuft,
        flower: Some(Flower::LilyOfTheNile),
        leaf: [72, 112, 52],
        blooms: &[[98, 116, 200], [98, 116, 200], [236, 236, 240]],
        spell: (145.0, 240.0),
        high_m: (0.6, 0.95),
        wide: 0.9,
    },
    Small {
        form: Form::Tuft,
        flower: Some(Flower::BirdOfParadise),
        leaf: [78, 110, 74],
        blooms: &[[238, 132, 30]],
        spell: (260.0, 165.0),
        high_m: (1.0, 1.4),
        wide: 0.8,
    },
];
/// Agaves, aloes and blue fescue, which need little water.
pub(crate) const DRY: &[Small] = &[
    Small {
        form: Form::Rosette,
        flower: None,
        leaf: [132, 152, 136],
        blooms: &[],
        spell: (0.0, 0.0),
        high_m: (0.5, 0.95),
        wide: 1.5,
    },
    Small {
        form: Form::Rosette,
        flower: None,
        leaf: [108, 136, 98],
        blooms: &[[226, 86, 40]],
        spell: (325.0, 85.0),
        high_m: (0.45, 0.8),
        wide: 1.2,
    },
    Small {
        form: Form::Tuft,
        flower: None,
        leaf: [126, 146, 148],
        blooms: &[],
        spell: (0.0, 0.0),
        high_m: (0.25, 0.4),
        wide: 1.3,
    },
];
/// From which share of its spell's height a plant has flowers on it.
const FLOWERS_FROM: f64 = 0.25;

/// How many sprays of flowers a cushion has, how many blades a tuft and a rosette have, and how
/// many stalks with flowers.
const SPRAYS_OF_FLOWERS: usize = 3;
const BLADES: usize = 7;
const THICK_LEAVES: usize = 9;
const STALKS: usize = 3;
/// How wide the foot of a blade and of a thick leaf is, against the height of the plant.
const BLADE_WIDE: f64 = 0.09;
const THICK_WIDE: f64 = 0.2;
/// How much bigger a head of flowers is than a stalk is thick, in metres.
const HEAD_M: f64 = 0.07;

/// How deep a bed is from the wall, how high its edge is, in metres, and the colours of bark
/// and of crushed stone.
const BED_DEEP_M: f64 = 1.15;
const EDGE_M: f64 = 0.07;
const BARK: [u8; 3] = [104, 78, 58];
const STONE: [u8; 3] = [176, 162, 136];

/// The leaf of bougainvillea, the colours it flowers in, and the days it does.
const CLIMBER_LEAF: [u8; 3] = [78, 112, 54];
const CLIMBER_BLOOMS: [[u8; 3]; 4] = [
    [204, 40, 128],
    [176, 40, 156],
    [214, 58, 74],
    [232, 118, 60],
];
const CLIMBER_SPELL: (f64, f64) = (45.0, 355.0);
/// The shares of it that are in flower outside of that and at its height.
const CLIMBER_FLOWERS: (f64, f64) = (0.25, 0.85);
/// How much of the wall it needs at its foot, how high it goes and how far along from there, in
/// metres, how far apart its bunches are, and how big each is.
pub(crate) const CLIMBER_FOOT_M: f64 = 0.9;
const CLIMBER_HIGH_M: f64 = 3.0;
const UNDER_EAVES_M: f64 = 0.35;
const CLIMBER_LONG_M: (f64, f64) = (2.0, 4.0);
const BUNCH_EVERY_M: f64 = 0.3;
const BUNCH_M: (f64, f64) = (0.34, 0.6);
/// How far from the wall its bunches are, in metres.
const BUNCH_OUT_M: (f64, f64) = (0.1, 0.28);
/// How near to the wall leaves come, in metres: rooms can be seen into and walked in, and
/// nothing grows through their walls.
const AGAINST_WALL_M: f64 = 0.03;
/// How far over the ground the lowest of them are, in metres.
const CLIMBER_FROM_M: f64 = 0.4;

/// Whether gardens look the same on two days, to anybody who does not measure it.
pub fn gardens_look_alike(a: f64, b: f64) -> bool {
    let is_out = |spell: (f64, f64), day: f64| during(day, spell.0, spell.1) > FLOWERS_FROM;
    let mut small = FLOWERS.iter().chain(DRY);
    let climbs = |day: f64| during(day, CLIMBER_SPELL.0, CLIMBER_SPELL.1);
    small.all(|small| is_out(small.spell, a) == is_out(small.spell, b))
        && (climbs(a) - climbs(b)).abs() < 0.25
}

impl Bed<'_> {
    /// The earth of a bed from one place along the wall to another, with a low edge.
    pub(crate) fn earth(&mut self, (from, to): (f64, f64), is_dry: bool) {
        let color = linear(if is_dry { STONE } else { BARK }, 1.0);
        let (near, far) = (0.02, BED_DEEP_M);
        let low = -SUNK_M;
        let face = |bed: &mut Self, corners: [(f64, f64, f64); 4]| {
            let corners = corners.map(|(along, out, up)| bed.at(along, out, up));
            let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]);
            let [a, b, c, d] = corners.map(|at| bed.vertex(at, normal, color, SOLID_UV));
            bed.mesh.join([a, b, c]);
            bed.mesh.join([a, c, d]);
        };
        face(
            self,
            [
                (from, far, low),
                (to, far, low),
                (to, far, EDGE_M),
                (from, far, EDGE_M),
            ],
        );
        face(
            self,
            [
                (from, far, EDGE_M),
                (to, far, EDGE_M),
                (to, near, EDGE_M),
                (from, near, EDGE_M),
            ],
        );
        for (at, a, b) in [(from, near, far), (to, far, near)] {
            face(
                self,
                [(at, a, low), (at, b, low), (at, b, EDGE_M), (at, a, EDGE_M)],
            );
        }
    }

    /// One small plant so far along the wall and out from it, as it is on a day of the year.
    pub(crate) fn small(
        &mut self,
        (along_m, out_m): (f64, f64),
        kind: &Small,
        (wide_m, high_m): (f64, f64),
        day_of_year: f64,
        rng: &mut SeededRng,
    ) {
        let flower = kind.blooms.get(rng.index(kind.blooms.len().max(1)));
        let is_out = during(day_of_year, kind.spell.0, kind.spell.1) > FLOWERS_FROM;
        let flower = flower.filter(|_| is_out).copied();
        if let (Some(flower), Some(color)) = (kind.flower, flower) {
            let foot = self.at(along_m, out_m, 0.0);
            let out = self.way((0.0, 1.0, 0.0)).normalize_or(DVec3::ZERO);
            self.blossoms.push(Blossom {
                flower,
                color: linear(color, 1.0),
                building: 0,
                number: self.blossoms.len() as u32,
                foot,
                out,
            });
        }
        // The rest has draws of its own, so that it is the same plant all year.
        let mut rng = rng.fork(along_m.to_bits());
        match kind.form {
            Form::Mound => {
                self.shrub_at((along_m, out_m), (wide_m, high_m), kind.leaf, &mut rng);
                for number in 0..SPRAYS_OF_FLOWERS {
                    let Some(color) = flower else { break };
                    let angle = TAU * (number as f64 + rng.range(0.0, 0.6)) / 3.0;
                    let (sin, cos) = angle.sin_cos();
                    let at = (
                        along_m + cos * wide_m * 0.24,
                        out_m + sin * wide_m * 0.24,
                        high_m * rng.range(0.72, 0.86),
                    );
                    let faces = (cos * 0.6, sin * 0.6 + 0.35, 0.8);
                    self.spray(at, faces, wide_m * 0.36, color, &mut rng);
                }
            }
            Form::Tuft => {
                self.blades(
                    (along_m, out_m),
                    (wide_m, high_m * 0.75),
                    (BLADES, BLADE_WIDE),
                    kind.leaf,
                    &mut rng,
                );
                self.stalks(
                    (along_m, out_m),
                    (wide_m, high_m),
                    kind.leaf,
                    flower,
                    &mut rng,
                );
            }
            Form::Rosette => {
                self.blades(
                    (along_m, out_m),
                    (wide_m, high_m * 0.8),
                    (THICK_LEAVES, THICK_WIDE),
                    kind.leaf,
                    &mut rng,
                );
                self.stalks(
                    (along_m, out_m),
                    (wide_m * 0.4, high_m * 1.25),
                    kind.leaf,
                    flower,
                    &mut rng,
                );
            }
        }
    }

    /// Blades from one root that lean outward, each one a triangle.
    fn blades(
        &mut self,
        (along_m, out_m): (f64, f64),
        (wide_m, high_m): (f64, f64),
        (count, blade): (usize, f64),
        color: [u8; 3],
        rng: &mut SeededRng,
    ) {
        let (dark, bright) = (linear(color, 0.55), linear(color, 1.1));
        for number in 0..count {
            let (sin, cos) = (TAU * (number as f64 + rng.range(0.0, 0.5)) / count as f64).sin_cos();
            // By turns steeper and flatter.
            let flat = if number % 2 == 0 { 1.0 } else { 0.55 };
            let reach = wide_m * 0.5 * flat * rng.range(0.85, 1.1);
            let up = high_m * (1.15 - 0.5 * flat) * rng.range(0.9, 1.1);
            let half = high_m * blade * 0.5;
            let foot = |side: f64| {
                self.at(
                    along_m + cos * reach * 0.15 - sin * half * side,
                    out_m + sin * reach * 0.15 + cos * half * side,
                    0.0,
                )
            };
            let (a, b) = (foot(-1.0), foot(1.0));
            let tip = self.at(along_m + cos * reach, out_m + sin * reach, up);
            self.face_up([a, b, tip], [dark, dark, bright]);
        }
    }

    /// Stalks with a head of flowers on each, if it is in flower.
    fn stalks(
        &mut self,
        (along_m, out_m): (f64, f64),
        (wide_m, high_m): (f64, f64),
        leaf: [u8; 3],
        flower: Option<[u8; 3]>,
        rng: &mut SeededRng,
    ) {
        let Some(flower) = flower else { return };
        let (stalk, head) = (linear(leaf, 0.8), linear(flower, 1.15));
        for _ in 0..STALKS {
            let (east, south) = (rng.range(-0.3, 0.3) * wide_m, rng.range(-0.3, 0.3) * wide_m);
            let up = high_m * rng.range(0.85, 1.0);
            let (along, out) = (along_m + east, out_m + south);
            let (a, b) = (
                self.at(along - 0.012, out, 0.0),
                self.at(along + 0.012, out, 0.0),
            );
            self.face_up([a, b, self.at(along, out, up)], [stalk; 3]);
            // Two triangles across one another, wide above and pointed below.
            for (x, y) in [(HEAD_M, 0.0), (0.0, HEAD_M)] {
                let low = self.at(along, out, up - HEAD_M * 1.6);
                let (left, right) = (
                    self.at(along - x, out - y, up + HEAD_M * 0.6),
                    self.at(along + x, out + y, up + HEAD_M * 0.6),
                );
                self.face_up([low, right, left], [head; 3]);
            }
        }
    }

    /// A triangle that is lit as something that looks up and away from the wall.
    fn face_up(&mut self, corners: [DVec3; 3], colors: [[f32; 4]; 3]) {
        let open = self.way((0.0, 0.5, 1.0)).normalize_or(DVec3::Y);
        let face = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        let face = face.normalize_or(open);
        let is_turned = face.dot(open) < 0.0;
        let normal = open + face * if is_turned { -0.4 } else { 0.4 };
        let mut ring = [0, 1, 2].map(|i| self.vertex(corners[i], normal, colors[i], SOLID_UV));
        if is_turned {
            ring.swap(1, 2);
        }
        self.mesh.join(ring);
    }

    /// A bunch of leaves or flowers `half_m` metres to each side of its middle, that faces a
    /// way given along the wall, out from it and up.
    pub(crate) fn spray(
        &mut self,
        (along_m, out_m, up_m): (f64, f64, f64),
        faces: (f64, f64, f64),
        half_m: f64,
        color: [u8; 3],
        rng: &mut SeededRng,
    ) {
        let middle = self.at(along_m, out_m, up_m);
        let normal = self.way(faces).normalize_or(DVec3::Y);
        let right = self.way((1.0, 0.0, 0.0));
        let right = (right - normal * right.dot(normal)).normalize_or(DVec3::X);
        let rise = normal.cross(right);
        let (sin, cos) = rng.range(0.0, TAU).sin_cos();
        let (right, rise) = (right * cos + rise * sin, rise * cos - right * sin);
        let away = self.way((0.0, 1.0, 0.0));
        let picture = rng.index(SPRAYS);
        let color = linear(color, (LEAF_LIFT * rng.range(0.85, 1.1)) as f32);
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let [a, b, c, d] = corners.map(|(x, y)| {
            let aside = (right * x + rise * y) * half_m;
            // What would go through the wall lies against it.
            let short_m = (AGAINST_WALL_M - out_m - aside.dot(away)).max(0.0);
            self.vertex(
                middle + aside + away * short_m,
                normal,
                color,
                spray_uv(picture, 0.5 + x * 0.5, 0.5 - y * 0.5),
            )
        });
        self.mesh.join([a, b, c]);
        self.mesh.join([a, c, d]);
    }

    /// A branch along the wall from one place on it to another, each given along the wall and
    /// up from the ground, `wide_m` metres wide where it begins and half that where it ends.
    fn branch(&mut self, from: (f64, f64), to: (f64, f64), wide_m: f64, out_m: f64) {
        let bark = linear([112, 92, 72], 0.8);
        let (along, up) = (to.0 - from.0, to.1 - from.1);
        let long_m = along.hypot(up).max(1e-6);
        let aside = (-up / long_m, along / long_m);
        let corner = |of: (f64, f64), half_m: f64| {
            self.at(of.0 + aside.0 * half_m, out_m, of.1 + aside.1 * half_m)
        };
        let [a, b] = [wide_m * 0.5, wide_m * -0.5].map(|half_m| corner(from, half_m));
        let [c, d] = [wide_m * -0.25, wide_m * 0.25].map(|half_m| corner(to, half_m));
        self.face_up([a, b, c], [bark; 3]);
        self.face_up([a, c, d], [bark; 3]);
    }

    /// Bougainvillea that grows from a place along the wall, goes up it and then along over the
    /// windows, on toward the end of the wall if `way` is 1 and toward its beginning if it is
    /// -1, for `room_m` metres at most. The wall is `wall_m` metres long and high.
    pub(crate) fn climber(
        &mut self,
        (from_m, way, room_m): (f64, f64, f64),
        wall_m: (f64, f64),
        day_of_year: f64,
        rng: &mut SeededRng,
    ) {
        let bloom = CLIMBER_BLOOMS[rng.index(CLIMBER_BLOOMS.len())];
        let out = during(day_of_year, CLIMBER_SPELL.0, CLIMBER_SPELL.1);
        let flowers = CLIMBER_FLOWERS.0 + (CLIMBER_FLOWERS.1 - CLIMBER_FLOWERS.0) * out;
        let top_m = (wall_m.1 - UNDER_EAVES_M).min(CLIMBER_HIGH_M);
        let long_m = rng
            .range(CLIMBER_LONG_M.0, CLIMBER_LONG_M.1)
            .min(room_m)
            .max(0.0);
        // Two stems that lean on each other, and the branch they end in.
        let up_m = top_m - CLIMBER_FROM_M;
        let bend_m = rng.range(-0.18, 0.18);
        let half_way = (from_m + bend_m, top_m * 0.5);
        self.branch((from_m, -0.1), half_way, 0.1, 0.09);
        self.branch(half_way, (from_m, top_m * 0.95), 0.07, 0.09);
        self.branch((from_m + 0.12, -0.1), (from_m, top_m * 0.7), 0.06, 0.12);
        let along_to = (from_m + long_m * way, top_m - 0.05 * long_m);
        self.branch((from_m, top_m * 0.95), along_to, 0.06, 0.09);
        let bunches = ((up_m + long_m) / BUNCH_EVERY_M) as usize;
        for number in 0..=bunches {
            let gone_m = number as f64 * BUNCH_EVERY_M;
            let half_m = rng.range(BUNCH_M.0, BUNCH_M.1);
            let (along, up, half_m) = if gone_m < up_m {
                // Fuller the higher up it is.
                let share = 0.7 + 0.3 * gone_m / up_m;
                (0.0, CLIMBER_FROM_M + gone_m, half_m * share)
            } else {
                // It hangs a little lower the farther out it is, and thins out.
                let on_m = gone_m - up_m;
                let share = 1.0 - 0.35 * on_m / long_m.max(0.1);
                let half_m = half_m * share;
                (on_m * way, top_m - half_m * 0.6 - 0.05 * on_m, half_m)
            };
            let along = from_m + along + rng.range(-0.12, 0.12);
            // Leaves close to the wall, and the flowers before them.
            let blooms = rng.next_f64() < flowers;
            let layers = [(CLIMBER_LEAF, 0.0, true), (bloom, 0.12, blooms)];
            for (color, before_m, _) in layers.into_iter().filter(|(.., grows)| *grows) {
                let along = along + rng.range(-0.1, 0.1);
                if !(half_m * 0.6..wall_m.0 - half_m * 0.6).contains(&along) {
                    continue;
                }
                let out_m = before_m + rng.range(BUNCH_OUT_M.0, BUNCH_OUT_M.1);
                let faces = (rng.range(-0.4, 0.4), 1.0, rng.range(0.0, 0.6));
                self.spray((along, out_m, up), faces, half_m, color, rng);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gardens_change_with_the_season_and_not_from_one_day_to_the_next() {
        assert!(gardens_look_alike(200.0, 201.0));
        assert!(!gardens_look_alike(200.0, 20.0));
        for small in FLOWERS {
            assert!(!small.blooms.is_empty());
            let days = (0..365)
                .filter(|day| during(f64::from(*day), small.spell.0, small.spell.1) > FLOWERS_FROM);
            assert!((60..300).contains(&days.count()));
        }
    }
}
