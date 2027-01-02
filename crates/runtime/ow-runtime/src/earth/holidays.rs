//! What houses and trees are dressed up with for a holiday: strings of lights and wreaths in
//! December, pumpkins and ghosts at the end of October, and flags and bunting round 4 July.
//!
//! None of it is sent. Which holiday it is comes from the server, and which houses keep it
//! from their numbers, so that players side by side see the same. It is looks alone.

use crate::ClientPorts;
use crate::car_mesh::push_face;
use crate::play::sound::is_heard;
use crate::primitives::{push_box, shade};
use ow_agents::{Holiday, HolidayRules};
use ow_built::{Building, GeoPoint, HouseDoor, LampFront};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_props::Prop;
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

/// How far from the eye houses and trees are dressed, in metres.
pub(crate) const HOUSES_WITHIN_M: f64 = 130.0;
pub(crate) const TREES_WITHIN_M: f64 = 70.0;
/// How far the eye goes before it is looked again which are near, in metres.
const LOOKED_AFTER_M: f64 = 15.0;
/// The most houses and trees that are dressed at once: the nearest.
const MOST_HOUSES: usize = 36;
const MOST_TREES: usize = 14;
/// What is dressed is drawn in groups by where it stands, in cubes of this edge in metres, and
/// one group is made in a frame: whoever goes along a street has a few houses dressed anew now
/// and then, not all of them every few steps.
const GROUP_M: f64 = 64.0;
/// The share of the trees of a street with lights wound round their trunks.
const TREE_SHARE: f64 = 0.4;
/// The lights are on while the sun is lower than this, in radians.
const LIT_BELOW_RAD: f64 = 0.03;
/// Mixed into a number for what a house and a tree has.
const HOUSE_SALT: u64 = 0x7772_6561_7468;
const TREE_SALT: u64 = 0x7477_696e_6b6c;

/// The shortest front of a house that anything hangs along, and the longest part of one that
/// is dressed, in metres.
const FRONT_M: (f32, f32) = (2.5, 24.0);
/// How far out from the wall and how far under its top things hang, in metres.
const HANGS_OUT_M: f32 = 0.09;
const HANGS_UNDER_M: f32 = 0.12;
/// How high over the ground they hang at most, in metres: as high as a ladder goes.
const LADDER_M: f32 = 6.5;
/// How far apart the bulbs of a string are, how large one is by day and at night, when it
/// shines, and how far the string sags between its hooks, in metres.
const BULB_EVERY_M: f32 = 0.32;
const BULB_M: (f32, f32) = (0.035, 0.06);
const SAGS_M: f32 = 0.05;
/// How far up a trunk lights are wound and how far apart the turns are, in metres.
const WOUND_M: (f32, f32) = (0.4, 3.2);
const TURNS_EVERY_M: f32 = 0.24;

const WARM: [f32; 4] = [1.0, 0.72, 0.34, 1.0];
/// The colours of a string of many, as linear red, green and blue.
const MANY: [[f32; 4]; 5] = [
    [1.0, 0.06, 0.03, 1.0],
    [0.05, 0.8, 0.1, 1.0],
    [1.0, 0.62, 0.05, 1.0],
    [0.08, 0.2, 1.0, 1.0],
    [0.9, 0.12, 0.6, 1.0],
];
const NEEDLES: [f32; 4] = [0.02, 0.1, 0.03, 1.0];
const RIBBON: [f32; 4] = [0.5, 0.01, 0.015, 1.0];
const COAL: [f32; 4] = [0.02, 0.02, 0.02, 1.0];
const PUMPKIN: [f32; 4] = [0.72, 0.2, 0.015, 1.0];
const STALK: [f32; 4] = [0.1, 0.12, 0.03, 1.0];
const CANDLE: [f32; 4] = [1.0, 0.6, 0.12, 1.0];
const WEB: [f32; 4] = [0.65, 0.65, 0.68, 1.0];
const RED: [f32; 4] = [0.45, 0.008, 0.035, 1.0];
const WHITE: [f32; 4] = [0.8, 0.8, 0.78, 1.0];
const BLUE: [f32; 4] = [0.012, 0.02, 0.12, 1.0];
const WOOD: [f32; 4] = [0.32, 0.2, 0.1, 1.0];

/// The share of the houses with things on the lawn, how far from the middle of the path to the
/// door the first is, how far apart they are and how far out from the wall, in metres.
const ON_LAWNS: f64 = 0.75;
const BESIDE_PATH_M: f32 = 1.3;
const LAWN_GAP_M: f32 = 0.35;
const LAWN_OUT_M: f32 = 2.7;

/// What stands on a lawn, from the path outwards, each with its main colour, linear.
type Lawn = &'static [(Prop, [f32; 4])];

const GREEN: [f32; 4] = [0.02, 0.13, 0.04, 1.0];
const SCARLET: [f32; 4] = [0.6, 0.02, 0.02, 1.0];
const DECEMBER_LAWNS: [Lawn; 8] = [
    &[(Prop::ChristmasTree, GREEN)],
    &[
        (Prop::PileOfGifts, SCARLET),
        (Prop::ChristmasTree, [0.03, 0.17, 0.08, 1.0]),
    ],
    &[(Prop::Snowman, [0.8, 0.82, 0.86, 1.0])],
    &[(Prop::WireReindeer, WARM), (Prop::WireReindeer, WARM)],
    &[(Prop::CandyCanes, SCARLET), (Prop::PileOfGifts, GREEN)],
    &[(Prop::RedSleigh, SCARLET), (Prop::WireReindeer, WARM)],
    &[(Prop::ToySoldier, SCARLET), (Prop::ToySoldier, BLUE)],
    &[(Prop::HanukkahLamp, [0.03, 0.12, 0.5, 1.0])],
];
const HALLOWEEN_LAWNS: [Lawn; 6] = [
    &[(Prop::ClothGhost, [0.72, 0.72, 0.7, 1.0])],
    &[
        (Prop::ToyGravestones, [0.2, 0.2, 0.21, 1.0]),
        (Prop::ToyGravestones, [0.26, 0.25, 0.23, 1.0]),
    ],
    &[(Prop::GiantSpider, [0.02, 0.018, 0.02, 1.0])],
    &[
        (Prop::BubblingCauldron, [0.03, 0.03, 0.035, 1.0]),
        (Prop::HauntedSign, [0.2, 0.12, 0.06, 1.0]),
    ],
    &[(Prop::CornAndPumpkins, PUMPKIN)],
    &[
        (Prop::HauntedSign, [0.2, 0.12, 0.06, 1.0]),
        (Prop::ClothGhost, [0.6, 0.62, 0.6, 1.0]),
    ],
];

/// The front of a house for things to hang on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Facade {
    /// The number of the building, which the server knows it by too.
    pub(crate) house: u64,
    /// The middle of the step before its door, in Earth-centred metres.
    pub(crate) door: DVec3,
    /// The compass direction the door looks, in radians.
    faces_rad: f64,
    /// How far the wall goes to the left and to the right of the door, seen from inside, and
    /// how far it goes up from the step, in metres.
    left_m: f32,
    right_m: f32,
    high_m: f32,
    /// How light the wall is, from 0 to 1.
    light: f32,
    /// How far to the right of the door a lantern hangs, in metres, if there is one.
    lantern_m: Option<f32>,
}

impl Facade {
    /// The front of the house a door is in, if it is one of the buildings.
    pub(crate) fn of(door: &HouseDoor, buildings: &[Building]) -> Option<Self> {
        let building = buildings.get(door.building as usize)?;
        let point = |at: &GeoPoint| Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0);
        let frame = LocalFrame::at(point(&door.point));
        let (sin, cos) = door.outward_rad.sin_cos();
        let corners: Vec<(f64, f64)> = building
            .footprint
            .iter()
            .map(|corner| {
                let at = frame.to_local(point(corner).to_ecef());
                // To the right of whoever looks out of the door, and out.
                (at.x * cos + at.z * sin, at.x * sin - at.z * cos)
            })
            .collect();
        let sides = corners
            .iter()
            .zip(corners.iter().cycle().skip(1))
            .filter(|(a, b)| a.0.min(b.0) <= 0.0 && a.0.max(b.0) >= 0.0)
            .map(|(a, b)| {
                let long = b.0 - a.0;
                let out_m = if long.abs() < 1e-6 {
                    f64::MAX
                } else {
                    (a.1 - a.0 / long * (b.1 - a.1)).abs()
                };
                (out_m, a.0.min(b.0), a.0.max(b.0))
            });
        let (_, left, right) = sides
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(out_m, ..)| *out_m < 0.6)?;
        let step = Geodetic::from_degrees(
            door.point.latitude_deg,
            door.point.longitude_deg,
            door.step_m,
        );
        let top_m = f64::from(building.base_m) + f64::from(building.height_m);
        let [red, green, blue, _] = crate::earth::drives::linear(building.wall_color);
        let wall_light = 0.3 * red + 0.6 * green + 0.1 * blue;
        Some(Self {
            house: building.number(),
            door: step.to_ecef(),
            faces_rad: door.outward_rad,
            left_m: left as f32,
            right_m: right as f32,
            high_m: (top_m - door.step_m) as f32,
            light: wall_light,
            lantern_m: door.lantern_m.map(|aside_m| aside_m as f32),
        })
    }

    /// The same for the lantern beside its door, if it has one.
    pub(crate) fn lamp_front(&self) -> Option<LampFront> {
        Some(LampFront {
            house: self.house,
            door: self.door,
            faces_rad: self.faces_rad,
            wall_m: (f64::from(self.right_m), f64::from(self.left_m)),
            high_m: f64::from(self.high_m),
            light: self.light,
            lantern_m: f64::from(self.lantern_m?),
        })
    }
}

/// A tree of a street: its foot, and the radius of its trunk in metres with how much less that
/// is for each metre up.
pub(crate) type Trunk = (Geodetic, (f64, f64));

/// Houses and trees that stand near each other and what they are dressed with.
#[derive(Debug, Default)]
struct Group {
    /// The houses, each with how far the ground before it is over its step, in metres.
    houses: Vec<(Facade, f64)>,
    trees: Vec<Trunk>,
    /// How far from the eye the nearest of them was when it was looked, in metres.
    away_m: f64,
    /// Whether what is drawn is not what they are to be dressed with.
    is_stale: bool,
    /// What there is by day, and what shines.
    drawn: Vec<(MeshHandle, InstanceHandle)>,
    heard: Vec<(Prop, DVec3)>,
}

impl Group {
    fn is_empty(&self) -> bool {
        self.houses.is_empty() && self.trees.is_empty()
    }
}

/// The houses and trees round the eye and what they are dressed with.
#[derive(Debug, Default)]
pub(crate) struct HolidayLayer {
    looked: Option<(DVec3, u8, usize)>,
    groups: BTreeMap<[i64; 3], Group>,
    heard: Vec<(Prop, DVec3)>,
    holiday: Option<Holiday>,
    is_lit: bool,
    cloth: Option<MaterialHandle>,
    shining: Option<MaterialHandle>,
}

/// The cube that a place, in Earth-centred metres, is in.
fn cube_of(at: DVec3) -> [i64; 3] {
    [at.x, at.y, at.z].map(|along| (along / GROUP_M).floor() as i64)
}

/// Where things are put before a house: to the right of whoever looks out of its door, up from
/// the step and out from the wall, in metres.
#[derive(Clone, Copy)]
struct Before {
    origin: Vec3,
    right: Vec3,
    out: Vec3,
}

impl Before {
    fn at(&self, right: f32, up: f32, out: f32) -> Vec3 {
        self.origin + self.right * right + Vec3::Y * up + self.out * out
    }

    /// Adds a flat piece seen from both sides, by the places of its corners.
    fn sheet(&self, mesh: &mut MeshData, corners: [(f32, f32, f32); 4], color: [f32; 4]) {
        let [a, b, c, d] = corners.map(|(right, up, out)| self.at(right, up, out));
        push_face(mesh, [a, b, c, d], color);
        push_face(mesh, [d, c, b, a], color);
    }
}

/// Adds a round thing whose half sizes are `half`, with `ribs` round it, or smooth with none.
fn push_round(mesh: &mut MeshData, middle: Vec3, half: Vec3, ribs: usize, color: [f32; 4]) {
    const LAYERS: usize = 6;
    let around = if ribs == 0 { 10 } else { ribs * 2 };
    let place = |layer: usize, side: usize| {
        let (up, out) = (layer as f32 / LAYERS as f32 * PI).sin_cos();
        let (sin, cos) = (side as f32 / around as f32 * TAU).sin_cos();
        let (up, out) = (-out, up);
        let in_a_groove = ribs > 0 && !side.is_multiple_of(2);
        let out = out * if in_a_groove { 0.88 } else { 1.0 };
        Vec3::new(cos * out, up, sin * out)
    };
    let base = mesh.positions.len() as u32;
    for layer in 0..=LAYERS {
        for side in 0..around {
            let way = place(layer, side);
            let at = middle + Vec3::new(way.x * half.x, way.y * half.y, way.z * half.z);
            let normal = Vec3::new(way.x / half.x, way.y / half.y, way.z / half.z);
            mesh.positions.push(at.to_array());
            mesh.normals.push(normal.normalize_or(Vec3::Y).to_array());
            let in_a_groove = ribs > 0 && !side.is_multiple_of(2);
            mesh.colors
                .push(shade(color, if in_a_groove { 0.6 } else { 1.0 }));
        }
    }
    let around = around as u32;
    for layer in 0..LAYERS as u32 {
        for side in 0..around {
            let next = (side + 1) % around;
            let [a, b] = [side, next].map(|side| base + layer * around + side);
            let [c, d] = [b + around, a + around];
            mesh.indices.extend([a, c, b, a, d, c]);
        }
    }
}

/// What a house or a tree is dressed with: what is lit by the day, and what shines at night.
struct Dressing {
    cloth: MeshData,
    shining: MeshData,
    is_lit: bool,
    /// What of it is heard, and where its middle is.
    heard: Vec<(Prop, Vec3)>,
}

impl Dressing {
    fn bulb(&mut self, at: Vec3, color: [f32; 4]) {
        let size_m = if self.is_lit { BULB_M.1 } else { BULB_M.0 };
        let color = if self.is_lit {
            color
        } else {
            shade(color, 0.55)
        };
        let mesh = if self.is_lit {
            &mut self.shining
        } else {
            &mut self.cloth
        };
        push_box(mesh, at, Vec3::splat(size_m), color);
    }

    /// Dresses a house. `ground_m` is how far the ground before it is over its step.
    fn house(&mut self, holiday: Holiday, facade: &Facade, before: Before, ground_m: f32) {
        let mut rng = SeededRng::new(facade.house ^ HOUSE_SALT);
        let top_m = (facade.high_m - HANGS_UNDER_M).min(LADDER_M);
        let half_m = FRONT_M.1 * 0.5;
        let (left, right) = (facade.left_m.max(-half_m), facade.right_m.min(half_m));
        let has_front = right - left >= FRONT_M.0 && top_m > 2.2;
        let front = has_front.then_some((left + 0.1, right - 0.1, top_m));
        // Beside the path to the door, on the side with more room.
        let side = if right > -left { 1.0 } else { -1.0 };
        match holiday {
            Holiday::December => self.december(before, front, (side, ground_m), &mut rng),
            Holiday::Halloween => self.halloween(before, (side, ground_m), &mut rng),
            Holiday::IndependenceDay => self.fourth_of_july(before, front, side, &mut rng),
        }
    }

    fn december(
        &mut self,
        before: Before,
        front: Option<(f32, f32, f32)>,
        (side, ground_m): (f32, f32),
        rng: &mut SeededRng,
    ) {
        let is_colored = rng.chance(0.45);
        let (has_wreath, on_lawn) = (rng.chance(0.75), rng.next_f64());
        let color = |number: usize| {
            if is_colored {
                MANY[number % MANY.len()]
            } else {
                WARM
            }
        };
        if let Some((left, right, up)) = front {
            let many = ((right - left) / BULB_EVERY_M) as usize;
            for number in 0..=many {
                let along = left + number as f32 * BULB_EVERY_M;
                let sag = (along / 1.6 * PI).sin().abs() * SAGS_M;
                self.bulb(before.at(along, up - sag, HANGS_OUT_M), color(number));
            }
        }
        if has_wreath {
            const PARTS: usize = 14;
            for part in 0..PARTS {
                let (sin, cos) = (part as f32 / PARTS as f32 * TAU).sin_cos();
                let at = before.at(cos * 0.2, 1.62 + sin * 0.2, 0.08);
                let tint = shade(NEEDLES, 1.0 + (part % 3) as f32 * 0.4);
                push_round(&mut self.cloth, at, Vec3::splat(0.065), 0, tint);
            }
            let bow = before.at(0.0, 1.42, 0.14);
            push_box(&mut self.cloth, bow, Vec3::splat(0.09), RIBBON);
        }
        if on_lawn < ON_LAWNS {
            let sets = &DECEMBER_LAWNS;
            let number = (on_lawn / ON_LAWNS * sets.len() as f64) as usize;
            self.lawn(before, (side, ground_m), sets.get(number).copied());
        }
    }

    /// Puts a set of things on the lawn beside the path to a door.
    fn lawn(&mut self, before: Before, (side, ground_m): (f32, f32), set: Option<Lawn>) {
        let mut aside_m = BESIDE_PATH_M;
        for (prop, color) in set.into_iter().flatten() {
            let size = prop.size_m();
            let at = before.at(side * (aside_m + size.x * 0.5), ground_m, LAWN_OUT_M);
            self.model(before, *prop, at, *color);
            if is_heard(*prop) {
                self.heard.push((*prop, at + Vec3::Y * (size.y * 0.5)));
            }
            aside_m += size.x + LAWN_GAP_M;
        }
    }

    /// Puts a model with its foot at a place, its front the way the door looks.
    fn model(&mut self, before: Before, prop: Prop, foot: Vec3, color: [f32; 4]) {
        let solid = prop.solid(color);
        let turned = |[x, y, z]: [f32; 3]| before.right * x + Vec3::Y * y - before.out * z;
        for corners in solid.indices.as_chunks::<3>().0 {
            let face = corners.map(|corner| {
                let corner = corner as usize;
                let (at, normal) = (solid.positions.get(corner)?, solid.normals.get(corner)?);
                Some((*at, *normal, *solid.colors.get(corner)?))
            });
            let [Some(a), Some(b), Some(c)] = face else {
                continue;
            };
            let shines = self.is_lit && prop.shines(a.2, color);
            let mesh = if shines {
                &mut self.shining
            } else {
                &mut self.cloth
            };
            for (at, normal, color) in [a, b, c] {
                mesh.indices.push(mesh.positions.len() as u32);
                mesh.positions.push((foot + turned(at)).to_array());
                mesh.normals.push(turned(normal).to_array());
                mesh.colors.push(color);
            }
        }
    }

    fn halloween(&mut self, before: Before, (side, ground_m): (f32, f32), rng: &mut SeededRng) {
        let many = 1 + rng.index(3);
        for number in 0..many {
            let wide = rng.range(0.15, 0.25) as f32;
            let aside = side * (0.85 + number as f32 * 0.52);
            let out = 0.75 + rng.range(-0.15, 0.25) as f32;
            let middle = before.at(aside, ground_m + wide * 0.78, out);
            self.pumpkin(before, middle, wide, number == 0 || rng.chance(0.5));
        }
        let on_lawn = rng.next_f64();
        if on_lawn < ON_LAWNS {
            let sets = &HALLOWEEN_LAWNS;
            let number = (on_lawn / ON_LAWNS * sets.len() as f64) as usize;
            self.lawn(before, (side, ground_m), sets.get(number).copied());
        }
        if rng.chance(0.4) {
            // A web in the corner over the door.
            let corner = (-0.55 * side, 2.15);
            for thread in 0..5_u8 {
                let (sin, cos) = (f32::from(thread) / 4.0 * PI * 0.5).sin_cos();
                let end = (corner.0 + side * cos * 0.6, corner.1 - sin * 0.6);
                let (across, down) = (sin * 0.006 * side, cos * 0.006);
                before.sheet(
                    &mut self.cloth,
                    [
                        (corner.0 - across, corner.1 - down, 0.05),
                        (corner.0 + across, corner.1 + down, 0.05),
                        (end.0 + across, end.1 + down, 0.05),
                        (end.0 - across, end.1 - down, 0.05),
                    ],
                    WEB,
                );
            }
        }
    }

    fn pumpkin(&mut self, before: Before, middle: Vec3, wide: f32, is_carved: bool) {
        let half = Vec3::new(wide, wide * 0.82, wide);
        push_round(&mut self.cloth, middle, half, 8, PUMPKIN);
        let stalk = Vec3::new(wide * 0.18, wide * 0.4, wide * 0.18);
        let top = middle + Vec3::Y * (wide * 0.92);
        push_box(&mut self.cloth, top, stalk, STALK);
        if !is_carved {
            return;
        }
        let (mesh, color) = if self.is_lit {
            (&mut self.shining, CANDLE)
        } else {
            (&mut self.cloth, COAL)
        };
        let on = |aside: f32, up: f32| {
            let deep = (1.0 - aside * aside - (up / 0.82).powi(2)).max(0.0).sqrt();
            middle
                + before.right * (aside * wide)
                + Vec3::Y * (up * wide)
                + before.out * (deep * wide + 0.012)
        };
        for eye in [-0.36, 0.36] {
            push_face(
                mesh,
                [
                    on(eye + 0.17, 0.12),
                    on(eye, 0.42),
                    on(eye, 0.42),
                    on(eye - 0.17, 0.12),
                ],
                color,
            );
        }
        // A grin with teeth in it.
        for part in 0..5_u8 {
            let from = -0.55 + f32::from(part) * 0.22;
            let up = |aside: f32| -0.36 + aside * aside * 0.55;
            let high = if part % 2 == 0 { 0.17 } else { 0.08 };
            push_face(
                mesh,
                [
                    on(from + 0.22, up(from + 0.22) - high * 0.4),
                    on(from + 0.22, up(from + 0.22) + high * 0.6),
                    on(from, up(from) + high * 0.6),
                    on(from, up(from) - high * 0.4),
                ],
                color,
            );
        }
    }

    fn fourth_of_july(
        &mut self,
        before: Before,
        front: Option<(f32, f32, f32)>,
        side: f32,
        rng: &mut SeededRng,
    ) {
        if rng.chance(0.8) {
            // A flag on a pole that leans out from beside the door.
            let (aside, from_up) = (side * 0.85, 1.75);
            let along = |m: f32| (from_up + m * 0.72, 0.05 + m * 0.69);
            for part in 0..12_u8 {
                let (up, out) = along(f32::from(part) * 0.14);
                push_box(
                    &mut self.cloth,
                    before.at(aside, up, out),
                    Vec3::splat(0.05),
                    WOOD,
                );
            }
            // It hangs down from the pole, its stripes along it.
            const LONG: usize = 13;
            for stripe in 0..LONG {
                let from = 0.5 + stripe as f32 * 0.085;
                let ((up_a, out_a), (up_b, out_b)) = (along(from), along(from + 0.085));
                let color = if stripe.is_multiple_of(2) { RED } else { WHITE };
                let falls = 1.25;
                let is_field = stripe >= 6;
                let starts = if is_field { 0.45 } else { 0.0 };
                before.sheet(
                    &mut self.cloth,
                    [
                        (aside, up_a - starts, out_a),
                        (aside, up_b - starts, out_b),
                        (aside, up_b - falls, out_b),
                        (aside, up_a - falls, out_a),
                    ],
                    color,
                );
                if is_field {
                    before.sheet(
                        &mut self.cloth,
                        [
                            (aside, up_a, out_a),
                            (aside, up_b, out_b),
                            (aside, up_b - starts, out_b),
                            (aside, up_a - starts, out_a),
                        ],
                        BLUE,
                    );
                }
            }
        }
        let Some((left, right, up)) = front.filter(|_| rng.chance(0.6)) else {
            return;
        };
        // Half rounds of cloth along the top of the wall.
        const PARTS: usize = 8;
        let many = ((right - left) / 1.5).floor().max(1.0);
        let every = (right - left) / many;
        for number in 0..many as usize {
            let middle = left + (number as f32 + 0.5) * every;
            for (ring, color) in [BLUE, WHITE, RED].into_iter().enumerate() {
                let (from, to) = (ring as f32 / 3.0, (ring + 1) as f32 / 3.0);
                for part in 0..PARTS {
                    let at = |part: usize, share: f32| {
                        let (sin, cos) = (part as f32 / PARTS as f32 * PI).sin_cos();
                        let radius = share * every * 0.48;
                        // In folds.
                        let out = HANGS_OUT_M + 0.03 * f32::from(part.is_multiple_of(2));
                        (middle + cos * radius, up - sin * radius, out)
                    };
                    before.sheet(
                        &mut self.cloth,
                        [
                            at(part, from),
                            at(part, to),
                            at(part + 1, to),
                            at(part + 1, from),
                        ],
                        color,
                    );
                }
            }
        }
    }

    /// Winds lights round a trunk whose foot is at a place.
    fn tree(&mut self, foot: Vec3, (radius_m, tapers): (f64, f64)) {
        let many = ((WOUND_M.1 - WOUND_M.0) / TURNS_EVERY_M * 9.0) as usize;
        for number in 0..many {
            let up = WOUND_M.0 + number as f32 / 9.0 * TURNS_EVERY_M;
            let out = (radius_m - tapers * f64::from(up)).max(0.04) as f32 + 0.03;
            let (sin, cos) = (number as f32 / 9.0 * TAU).sin_cos();
            self.bulb(foot + Vec3::new(cos * out, up, sin * out), WARM);
        }
    }
}

impl HolidayLayer {
    /// How many houses and trees are dressed.
    pub(crate) fn count(&self) -> usize {
        let each = self.groups.values();
        each.map(|group| group.houses.len() + group.trees.len())
            .sum()
    }

    /// What stands on the lawns of the houses that are dressed and is heard, and where, in
    /// Earth-centred metres.
    pub(crate) fn heard(&self) -> &[(Prop, DVec3)] {
        &self.heard
    }

    /// Whether it is time to look which are near `eye`, when it is so near a holiday and so many
    /// `tiles` of the map are there.
    pub(crate) fn wants_a_look(&self, eye: DVec3, holiday: Option<Holiday>, tiles: usize) -> bool {
        let number = holiday.map_or(0, Holiday::number);
        self.looked.is_none_or(|(at, was, had)| {
            was != number || (number != 0 && (at.distance(eye) > LOOKED_AFTER_M || had != tiles))
        })
    }

    /// Takes in the houses and trees near `eye`, of which this share is dressed, on ground as
    /// high as `ground_m` says.
    pub(crate) fn look(
        &mut self,
        eye: DVec3,
        (holiday, share): (Option<Holiday>, f64),
        tiles: usize,
        (facades, trees): (Vec<Facade>, Vec<Trunk>),
        ground_m: &dyn Fn(Geodetic) -> Option<f64>,
    ) {
        self.looked = Some((eye, holiday.map_or(0, Holiday::number), tiles));
        let mut near: Vec<(f64, Facade, f64)> = facades
            .into_iter()
            .filter(|_| holiday.is_some())
            .filter(|facade| HolidayRules::is_decorated(share, facade.house))
            .map(|facade| (facade.door.distance(eye), facade))
            .filter(|(away_m, _)| *away_m < HOUSES_WITHIN_M)
            .filter_map(|(away_m, facade)| {
                let (sin, cos) = facade.faces_rad.sin_cos();
                let door = Geodetic::from_ecef(facade.door);
                let out = DVec3::new(sin, 0.0, -cos) * 1.6;
                let before = Geodetic::from_ecef(LocalFrame::at(door).to_world(out));
                let over_m = ground_m(before)? - door.height_m;
                Some((away_m, facade, over_m))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(MOST_HOUSES);
        let mut trunks: Vec<(f64, Trunk)> = trees
            .into_iter()
            .filter(|_| holiday == Some(Holiday::December))
            .filter(|(foot, _)| {
                let whole = |radians: f64| (radians * 1e8).round() as i64 as u64;
                let number = whole(foot.latitude_rad).rotate_left(32) ^ whole(foot.longitude_rad);
                SeededRng::new(number ^ TREE_SALT).next_f64() < TREE_SHARE
            })
            .map(|tree| (tree.0.to_ecef().distance(eye), tree))
            .filter(|(away_m, _)| *away_m < TREES_WITHIN_M)
            .collect();
        trunks.sort_by(|a, b| a.0.total_cmp(&b.0));
        trunks.truncate(MOST_TREES);
        let mut wanted: BTreeMap<[i64; 3], Group> = BTreeMap::new();
        let mut group_at = |at: DVec3, away_m: f64, add: &mut dyn FnMut(&mut Group)| {
            let group = wanted.entry(cube_of(at)).or_insert_with(|| Group {
                away_m,
                ..Group::default()
            });
            group.away_m = group.away_m.min(away_m);
            add(group);
        };
        for (away_m, facade, over_m) in near {
            group_at(facade.door, away_m, &mut |group| {
                group.houses.push((facade, over_m));
            });
        }
        for (away_m, tree) in trunks {
            group_at(tree.0.to_ecef(), away_m, &mut |group| {
                group.trees.push(tree)
            });
        }
        let is_other = holiday != self.holiday;
        self.holiday = holiday;
        for (cube, group) in &mut self.groups {
            if !wanted.contains_key(cube) && !group.is_empty() {
                group.houses.clear();
                group.trees.clear();
                group.is_stale = true;
            }
        }
        for (cube, mut group) in wanted {
            // In an order that does not change as the eye goes by.
            group.houses.sort_by_key(|(facade, _)| facade.house);
            let place = |(foot, _): &Trunk| (foot.latitude_rad, foot.longitude_rad);
            group.trees.sort_by(|a, b| {
                let ((a, along_a), (b, along_b)) = (place(a), place(b));
                a.total_cmp(&b).then(along_a.total_cmp(&along_b))
            });
            let known = self.groups.entry(cube).or_default();
            known.away_m = group.away_m;
            let is_as_it_was = known.houses == group.houses && known.trees == group.trees;
            known.is_stale |= is_other || !is_as_it_was;
            (known.houses, known.trees) = (group.houses, group.trees);
        }
    }

    /// Draws them with the sun so high, in radians, and the power on or off: the nearest of the
    /// groups that are not as they are to be, one each time.
    pub(crate) fn update(&mut self, ports: &mut ClientPorts, sun_rad: f64, power_on: bool) {
        let is_lit = sun_rad < LIT_BELOW_RAD && power_on;
        if is_lit != self.is_lit {
            self.is_lit = is_lit;
            for group in self.groups.values_mut() {
                group.is_stale = true;
            }
        }
        let render = ports.render.as_mut();
        // What is to go takes no time.
        self.groups.retain(|_, group| {
            let is_over = group.is_empty();
            if is_over {
                clear(group, render);
            }
            !is_over
        });
        let stale = self.groups.iter().filter(|(_, group)| group.is_stale);
        let nearest = stale.min_by(|(_, a), (_, b)| a.away_m.total_cmp(&b.away_m));
        let next = nearest.map(|(cube, _)| *cube);
        if let Some(mut group) = next.and_then(|cube| self.groups.remove(&cube)) {
            clear(&mut group, render);
            self.dress(&mut group, render);
            group.is_stale = false;
            self.groups.extend(next.map(|cube| (cube, group)));
        }
        let heard = self.groups.values().flat_map(|group| &group.heard);
        self.heard.clear();
        self.heard.extend(heard.copied());
    }

    /// Makes what a group is dressed with and has it drawn.
    fn dress(&mut self, group: &mut Group, render: &mut dyn RenderPort) {
        let house = group.houses.first().map(|(facade, _)| facade.door);
        let first = house.or_else(|| group.trees.first().map(|(foot, _)| foot.to_ecef()));
        let (Some(first), Some(holiday)) = (first, self.holiday) else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first));
        let mut dressing = Dressing {
            cloth: MeshData::default(),
            shining: MeshData::default(),
            is_lit: self.is_lit,
            heard: Vec::new(),
        };
        for (facade, ground_m) in &group.houses {
            let (sin, cos) = facade.faces_rad.sin_cos();
            let before = Before {
                origin: middle.to_local(facade.door).as_vec3(),
                right: Vec3::new(cos as f32, 0.0, sin as f32),
                out: Vec3::new(sin as f32, 0.0, -cos as f32),
            };
            dressing.house(holiday, facade, before, *ground_m as f32);
        }
        for (foot, trunk) in &group.trees {
            dressing.tree(middle.to_local(foot.to_ecef()).as_vec3(), *trunk);
        }
        let heard = dressing.heard.into_iter();
        group.heard = heard
            .map(|(prop, at)| (prop, middle.to_world(at.as_dvec3())))
            .collect();
        let at = Transform::from_translation(middle.origin)
            .with_rotation(middle.orientation().as_quat());
        for (mesh, shines) in [(dressing.cloth, false), (dressing.shining, true)] {
            if mesh.indices.is_empty() {
                continue;
            }
            let Some(material) = self.material(shines, render) else {
                continue;
            };
            let Ok(mesh) = render.create_mesh(mesh) else {
                continue;
            };
            let mut desc = InstanceDesc::new(mesh, material, at);
            desc.casts_shadows = !shines;
            match render.spawn_instance(desc) {
                Ok(instance) => group.drawn.push((mesh, instance)),
                Err(_) => {
                    let _ = render.destroy_mesh(mesh);
                }
            }
        }
    }

    fn material(&mut self, shines: bool, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        let kept = if shines {
            &mut self.shining
        } else {
            &mut self.cloth
        };
        if kept.is_none() {
            *kept = render
                .create_material(MaterialDesc {
                    roughness: 0.75,
                    unlit: shines,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        *kept
    }
}

/// Takes away what a group is dressed with.
fn clear(group: &mut Group, render: &mut dyn RenderPort) {
    group.heard.clear();
    for (mesh, instance) in group.drawn.drain(..) {
        let _ = render.despawn_instance(instance);
        let _ = render.destroy_mesh(mesh);
    }
}

#[cfg(test)]
mod tests {
    const SNOWY: [f32; 4] = [0.8, 0.8, 0.8, 1.0];
    use super::*;

    /// A row of houses 9 m wide that face north, each with a door in the middle.
    fn street() -> (Vec<Building>, Vec<HouseDoor>) {
        let origin = Geodetic::from_degrees(34.03, -118.5, 0.0);
        let frame = LocalFrame::at(origin);
        let point = |east: f64, north: f64| {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            GeoPoint::new(at.longitude_deg(), at.latitude_deg())
        };
        (0..12_u32)
            .map(|number| {
                let east = f64::from(number) * 14.0 - 80.0;
                let building = Building {
                    footprint: vec![
                        point(east, 0.0),
                        point(east + 9.0, 0.0),
                        point(east + 9.0, -8.0),
                        point(east, -8.0),
                    ],
                    base_m: 20.0,
                    height_m: 3.4,
                    roof: ow_built::Roof::Flat,
                    roof_height_m: 0.0,
                    wall_color: [200; 3],
                    roof_color: [90; 3],
                    purpose: ow_built::Purpose::Other,
                    style: ow_built::Style::Plain,
                    ground_m: Vec::new(),
                    courts: Vec::new(),
                    stilts: None,
                };
                let door = HouseDoor {
                    building: number,
                    point: point(east + 4.0, 0.0),
                    step_m: 20.2,
                    outward_rad: 0.0,
                    floor_m2: 72.0,
                    rises_m: 0.0,
                    lantern_m: Some(0.77),
                };
                (building, door)
            })
            .unzip()
    }

    #[test]
    fn a_front_reaches_from_corner_to_corner_of_its_wall() {
        let (buildings, doors) = street();
        let facade = Facade::of(&doors[3], &buildings).unwrap();
        // The door looks north, so its right is to the east.
        assert!((facade.left_m + 4.0).abs() < 0.02, "{facade:?}");
        assert!((facade.right_m - 5.0).abs() < 0.02, "{facade:?}");
        assert!((facade.high_m - 3.2).abs() < 0.01, "{facade:?}");
    }

    #[test]
    fn a_street_is_dressed_for_each_holiday_and_for_none_between() {
        let (buildings, doors) = street();
        let facades = || {
            let each = doors.iter().map(|door| Facade::of(door, &buildings));
            each.collect::<Option<Vec<_>>>().unwrap()
        };
        let foot = Geodetic::from_degrees(34.0301, -118.5, 20.0);
        let trees = vec![(foot, (0.2, 0.01)); 1];
        let eye = foot.to_ecef();
        let mut ports = ClientPorts::null();
        let mut layer = HolidayLayer::default();
        for holiday in [
            Holiday::IndependenceDay,
            Holiday::Halloween,
            Holiday::December,
        ] {
            assert!(layer.wants_a_look(eye, Some(holiday), 1));
            let near = (facades(), trees.clone());
            layer.look(eye, (Some(holiday), 1.0), 1, near, &|_| Some(20.0));
            assert!(!layer.wants_a_look(eye, Some(holiday), 1));
            assert!(layer.count() >= 12, "{}", layer.count());
            let groups = layer.groups.len();
            assert!((3..=6).contains(&groups), "{groups}");
            let mut drawn = |sun_rad: f64, power_on: bool| {
                for _ in 0..groups {
                    layer.update(&mut ports, sun_rad, power_on);
                }
                let each = layer.groups.values();
                each.map(|group| group.drawn.len()).sum::<usize>()
            };
            assert_eq!(drawn(0.8, true), groups, "nothing shines by day");
            let shines = usize::from(holiday != Holiday::IndependenceDay);
            assert!(drawn(-0.3, true) > groups * shines, "{holiday:?} at night");
            assert_eq!(drawn(-0.3, false), groups, "the power is out");
        }
        layer.look(eye, (None, 1.0), 1, (facades(), trees), &|_| Some(20.0));
        layer.update(&mut ports, 0.8, true);
        assert!(layer.groups.is_empty() && layer.count() == 0);
    }

    #[test]
    fn whoever_walks_along_a_street_has_few_houses_dressed_anew() {
        let (buildings, doors) = street();
        let each = doors.iter().map(|door| Facade::of(door, &buildings));
        let facades = each.collect::<Option<Vec<_>>>().unwrap();
        let (mut ports, mut layer) = (ClientPorts::null(), HolidayLayer::default());
        let see = |layer: &mut HolidayLayer, eye: DVec3| {
            let near = (facades.clone(), Vec::new());
            layer.look(eye, (Some(Holiday::December), 1.0), 1, near, &|_| {
                Some(20.0)
            });
            let stale = layer.groups.values().filter(|group| group.is_stale);
            stale.count()
        };
        let all = see(&mut layer, facades[5].door);
        assert!(all > 1);
        for left in (0..all).rev() {
            layer.update(&mut ports, -0.3, true);
            let stale = layer.groups.values().filter(|group| group.is_stale);
            assert_eq!(stale.count(), left, "more than one group in a frame");
        }
        // Others are the nearest now, and all are still there.
        assert_eq!(see(&mut layer, facades[7].door), 0);
        // From here the first of them is too far off.
        let ahead = facades[11].door + (facades[11].door - facades[10].door);
        assert!((1..all).contains(&see(&mut layer, ahead)));
    }

    #[test]
    fn what_there_is_faces_outwards() {
        let mut mesh = MeshData::default();
        push_round(&mut mesh, Vec3::ZERO, Vec3::new(0.3, 0.2, 0.3), 8, PUMPKIN);
        assert_eq!(mesh.validate(), Ok(()));
        let mut volume = 0.0;
        for triangle in mesh.indices.chunks(3) {
            let [a, b, c] =
                [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
            let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            let face = (b - a).cross(c - a);
            assert!(face.length() < 1e-6 || face.dot(normal) > 0.0);
            volume += a.dot(b.cross(c)) / 6.0;
        }
        assert!((0.04..0.08).contains(&volume), "{volume}");
    }

    #[test]
    fn what_is_on_a_lawn_looks_the_way_the_door_does() {
        let before = Before {
            origin: Vec3::ZERO,
            right: -Vec3::Z,
            out: -Vec3::X,
        };
        let mut dressing = Dressing {
            cloth: MeshData::default(),
            shining: MeshData::default(),
            is_lit: true,
            heard: Vec::new(),
        };
        for set in DECEMBER_LAWNS.iter().chain(&HALLOWEEN_LAWNS) {
            dressing.lawn(before, (1.0, 0.0), Some(set));
        }
        for mesh in [&dressing.cloth, &dressing.shining] {
            assert_eq!(mesh.validate(), Ok(()));
            assert!(!mesh.indices.is_empty());
            // Nothing stands in the path or against the wall.
            let is_clear = |at: &[f32; 3]| at[2] < -BESIDE_PATH_M + 0.3 && at[0] < -0.8;
            assert!(mesh.positions.iter().all(is_clear));
        }
        // A ghost has its eyes in front.
        dressing.cloth = MeshData::default();
        let solid = Prop::ClothGhost.solid(SNOWY);
        dressing.model(before, Prop::ClothGhost, Vec3::ZERO, SNOWY);
        let front = |at: f32| (at * 1e3).round();
        let theirs = solid
            .positions
            .iter()
            .map(|at| front(at[2]))
            .fold(0.0, f32::min);
        let ours = dressing.cloth.positions.iter().map(|at| front(at[0]));
        assert!((ours.fold(0.0, f32::min) - theirs).abs() < 2.0);
    }
}
