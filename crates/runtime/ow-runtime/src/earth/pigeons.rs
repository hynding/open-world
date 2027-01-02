//! Pigeons and sparrows on the pavements round the eye: they peck about by benches, litter bins
//! and picnic tables, and fly up when somebody comes at them.
//!
//! Nothing of them is sent. Which places have a flock follows from where they are, and
//! where each bird is from the clock, so that players side by side see the same birds
//! until one of them frightens some.

use super::materials::once;
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::NetId;
use ow_wildlife::{
    FLOCK_SPREADS_M, Outdoors, Pigeon, PigeonWings, flock_flies_s, flock_size, pigeon,
    pigeon_shy_m, pigeons_are_out, sparrow, sparrow_shy_m, sparrows_fly_s, sparrows_in_flock,
};
use std::collections::BTreeMap;

/// How far from the eye they are drawn, in metres, and the most flocks at one time.
pub(crate) const SEEN_WITHIN_M: f64 = 80.0;
const FLOCKS_MOST: usize = 6;
/// How often it is looked where there are some, in seconds, and how far the eye goes
/// before it is again, in metres.
const LOOKED_EVERY_S: f64 = 3.0;
const LOOKED_AFTER_M: f64 = 10.0;
/// How uneven the ground may be under a flock, in metres.
const LEVEL_WITHIN_M: f64 = 0.35;
/// The nearest a bird on the ground lets anyone stand, in metres: it steps aside.
const STEPS_ASIDE_M: f64 = 0.7;

/// How a bird is, by the seed of its flock, its number in it, the clock in seconds, and how long
/// ago the flock was frightened, in seconds, with the compass direction to fly in, in radians.
type BirdAt = fn(u64, u32, f64, Option<(f64, f64)>) -> Pigeon;

/// What one kind of bird of the pavements does and looks like.
#[derive(Debug)]
pub(crate) struct Kind {
    /// Mixed into the number of a place, so that each kind draws lots of its own.
    salt: u64,
    /// The share of the places they keep to that have a flock, and how far apart two are, in
    /// metres.
    share: f64,
    apart_m: f64,
    /// How far from a bench or a bin the middle of its flock is, in metres, on the side away
    /// from the road.
    beside_m: f64,
    /// How large one is, as a share of a pigeon.
    size: f32,
    /// What they look like: each bird wears one of these.
    coats: &'static [Coat],
    /// Gives a colour of the coat to the bird with a lot of its own between 0 and 1.
    painted: fn([f32; 3], f64) -> [f32; 3],
    /// How many a flock has, how one of them is, how near one lets somebody come, in metres, and
    /// how long a flock stays away, in seconds.
    count: fn(u64) -> u32,
    bird: BirdAt,
    shy_m: fn(f64) -> f64,
    flies_s: fn(u64) -> f64,
}

/// The pigeons.
pub(crate) const PIGEONS: Kind = Kind {
    salt: 0x7069_6765_6f6e,
    share: 0.25,
    apart_m: 22.0,
    beside_m: 2.0,
    size: 1.0,
    coats: &[PIGEON],
    painted,
    count: flock_size,
    bird: pigeon,
    shy_m: pigeon_shy_m,
    flies_s: flock_flies_s,
};

/// The house sparrows: they keep nearer to where people eat.
pub(crate) const SPARROWS: Kind = Kind {
    salt: 0x7370_6172_726f,
    share: 0.3,
    apart_m: 14.0,
    beside_m: 1.1,
    size: 0.47,
    coats: &[COCK_SPARROW, HEN_SPARROW],
    painted: |color, own| color.map(|channel| channel * (0.85 + own as f32 * 0.3)),
    count: sparrows_in_flock,
    bird: sparrow,
    shy_m: sparrow_shy_m,
    flies_s: sparrows_fly_s,
};

/// What a bird of this build looks like. The colours are linear.
#[derive(Debug, Clone, Copy)]
pub(super) struct Coat {
    pub(super) back: [f32; 3],
    /// The large feathers of the wing between the bars.
    pub(super) wing: [f32; 3],
    pub(super) breast: [f32; 3],
    /// The shine of the two sides of the neck.
    pub(super) neck: [[f32; 3]; 2],
    pub(super) head: [f32; 3],
    /// The bars and the tips of the wings.
    pub(super) bars: [f32; 3],
    pub(super) tail: [f32; 3],
    pub(super) beak: [f32; 3],
    pub(super) feet: [f32; 3],
    /// How much longer the beak is than that of a pigeon, in metres at a pigeon's size.
    pub(super) beak_m: f32,
    /// How much longer its legs and its neck are, in metres at a pigeon's size.
    pub(super) legs_m: f32,
    pub(super) neck_m: f32,
    /// How far it leans back when it stands, in radians.
    pub(super) upright_rad: f32,
    /// How long its wings are, as a share of those of a pigeon.
    pub(super) wings: f32,
}

const PIGEON: Coat = Coat {
    back: [0.24, 0.26, 0.29],
    wing: [0.324, 0.351, 0.3915],
    breast: [0.17, 0.19, 0.23],
    neck: [[0.05, 0.2, 0.13], [0.2, 0.08, 0.2]],
    head: [0.09, 0.11, 0.15],
    bars: [0.03, 0.03, 0.035],
    tail: [0.03, 0.03, 0.035],
    beak: [0.12, 0.11, 0.1],
    feet: [0.45, 0.12, 0.1],
    beak_m: 0.0,
    legs_m: 0.0,
    neck_m: 0.0,
    upright_rad: 0.0,
    wings: 1.0,
};
/// A male has a grey crown, a black bib and a chestnut back, a female is brown all over.
const COCK_SPARROW: Coat = Coat {
    back: [0.2, 0.085, 0.035],
    wing: [0.17, 0.08, 0.035],
    breast: [0.42, 0.4, 0.36],
    neck: [[0.02, 0.018, 0.016], [0.16, 0.05, 0.02]],
    head: [0.17, 0.165, 0.155],
    bars: [0.05, 0.03, 0.02],
    tail: [0.06, 0.04, 0.028],
    beak: [0.03, 0.03, 0.03],
    feet: [0.3, 0.15, 0.1],
    beak_m: -0.012,
    legs_m: -0.012,
    neck_m: -0.02,
    upright_rad: 0.12,
    wings: 0.85,
};
const HEN_SPARROW: Coat = Coat {
    back: [0.17, 0.11, 0.06],
    wing: [0.16, 0.1, 0.055],
    breast: [0.38, 0.33, 0.25],
    neck: [[0.34, 0.29, 0.21], [0.3, 0.25, 0.18]],
    head: [0.19, 0.14, 0.085],
    beak: [0.3, 0.22, 0.12],
    ..COCK_SPARROW
};
/// How much lighter or darker than most each may be, and the share of them that are
/// nearly white and nearly black.
const PALE_SHARE: f64 = 0.08;
const DARK_SHARE: f64 = 0.16;

/// The way along a bird from its tail to its beak: metres ahead of its feet and up, how
/// thick it is there, and whether that is part of the neck and head, which move.
const ALONG: [(f32, f32, f32, bool); 8] = [
    (-0.185, 0.085, 0.012, false),
    (-0.10, 0.108, 0.028, false),
    (-0.03, 0.128, 0.052, false),
    (0.045, 0.14, 0.055, false),
    (0.085, 0.172, 0.033, true),
    (0.098, 0.215, 0.021, true),
    (0.115, 0.237, 0.019, true),
    (0.155, 0.23, 0.003, true),
];
/// How high over its feet a pigeon tips, in metres.
const LEGS_M: f32 = 0.075;
/// How many sides its body has.
const SIDES: usize = 7;
/// How far one wing reaches, in metres, and how deep it is.
const WING_M: (f32, f32) = (0.3, 0.115);

/// A flock on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Flock {
    seed: u64,
    /// The middle of it, in Earth-centred metres.
    at: DVec3,
    /// The compass direction to the road, over which there is room to fly, in radians.
    open_rad: f64,
    /// How the ground rises to the east and to the north, as metres up for each metre
    /// along.
    rises: (f64, f64),
}

/// The flocks of one kind round the eye.
#[derive(Debug)]
pub(crate) struct Pigeons {
    kind: &'static Kind,
    flocks: Vec<Flock>,
    looked: Option<(DVec3, f64)>,
    /// When each flock that is in the air was frightened, in seconds.
    flew: BTreeMap<u64, f64>,
    /// Where everyone near was at the last look, and when that was, in seconds.
    seen: (BTreeMap<NetId, DVec3>, f64),
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    count: usize,
    /// Where flocks went up since the frame before.
    rose: Vec<DVec3>,
}

/// The flock of a kind at a bench or a bin, if it has one: `faces_rad` is the compass direction
/// across the road beside it, in radians.
/// `ground_m` gives the height of what one stands on.
fn flock_at(
    kind: &Kind,
    place: Geodetic,
    faces_rad: f64,
    ground_m: &dyn Fn(Geodetic) -> Option<f64>,
) -> Option<Flock> {
    let whole = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
    let number = whole(place.latitude_deg()) ^ whole(place.longitude_deg()).rotate_left(32);
    let mut rng = SeededRng::new(number ^ kind.salt);
    if rng.next_f64() >= kind.share {
        return None;
    }
    let seed = rng.next_u64();
    let frame = LocalFrame::at(place);
    let at = |east_m: f64, north_m: f64| {
        let (east_m, north_m) = (
            east_m - faces_rad.sin() * kind.beside_m,
            north_m - faces_rad.cos() * kind.beside_m,
        );
        let over = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)));
        let height_m = ground_m(Geodetic {
            height_m: place.height_m,
            ..over
        })?;
        Some(Geodetic { height_m, ..over })
    };
    let middle = at(0.0, 0.0)?;
    let around = [
        at(FLOCK_SPREADS_M, 0.0)?,
        at(-FLOCK_SPREADS_M, 0.0)?,
        at(0.0, FLOCK_SPREADS_M)?,
        at(0.0, -FLOCK_SPREADS_M)?,
    ]
    .map(|place| place.height_m);
    let is_level = around
        .iter()
        .all(|height_m| (height_m - middle.height_m).abs() < LEVEL_WITHIN_M)
        && (middle.height_m - place.height_m).abs() < LEVEL_WITHIN_M * 2.0;
    let [east, west, north, south] = around;
    is_level.then(|| Flock {
        seed,
        at: middle.to_ecef(),
        open_rad: faces_rad,
        rises: (
            (east - west) / (2.0 * FLOCK_SPREADS_M),
            (north - south) / (2.0 * FLOCK_SPREADS_M),
        ),
    })
}

/// The axes of a bird: where its feet are, ahead, up and to its right. Shorter ones make a
/// smaller bird.
#[derive(Clone, Copy)]
pub(super) struct Axes {
    pub(super) at: Vec3,
    pub(super) ahead: Vec3,
    pub(super) up: Vec3,
    pub(super) right: Vec3,
}

impl Axes {
    fn point(&self, ahead: f32, up: f32, right: f32) -> Vec3 {
        self.at + self.ahead * ahead + self.up * up + self.right * right
    }
}

fn push_corner(mesh: &mut MeshData, at: Vec3, normal: Vec3, [r, g, b]: [f32; 3]) {
    mesh.positions.push(at.to_array());
    mesh.normals.push(normal.normalize_or(Vec3::Y).to_array());
    mesh.colors.push([r, g, b, 1.0]);
}

/// Adds a flat piece by its corners in order.
fn push_flat(mesh: &mut MeshData, corners: &[(Vec3, [f32; 3])], normal: Vec3) {
    let first = mesh.positions.len() as u32;
    for (at, color) in corners {
        push_corner(mesh, *at, normal, *color);
    }
    for corner in 2..corners.len() as u32 {
        mesh.indices
            .extend([first, first + corner - 1, first + corner]);
    }
}

/// Adds a bird as it is, on its feet at `axes`, in a coat that `paint` makes lighter or darker.
pub(super) fn push_bird(
    mesh: &mut MeshData,
    axes: &Axes,
    bird: &Pigeon,
    coat: &Coat,
    paint: impl Fn([f32; 3]) -> [f32; 3],
) {
    let (pecks, nods) = (bird.pecks as f32, bird.nods as f32);
    let is_up = matches!(bird.wings, PigeonWings::Spread(_));
    // It tips over its feet to peck.
    let leans_rad = if is_up { 0.0 } else { coat.upright_rad };
    let (sin, cos) = (pecks * 0.5 - leans_rad).sin_cos();
    let legs_m = LEGS_M + coat.legs_m;
    let spine: Vec<(f32, f32, f32)> = ALONG
        .iter()
        .enumerate()
        .map(|(number, (ahead, up, thick_m, is_neck))| {
            let (mut ahead, mut up) = (*ahead, *up);
            if number + 1 == ALONG.len() {
                ahead += coat.beak_m;
            }
            if *is_neck {
                up += coat.neck_m * ((up - ALONG[3].1) / (ALONG[6].1 - ALONG[3].1)).min(1.0);
                ahead += nods * 0.014 + pecks * 0.05;
                up -= pecks * (up - 0.1) * 1.05;
                // One that holds its head up all the same as it leans back.
                (ahead, up) = (
                    ahead + leans_rad * (up - ALONG[3].1),
                    up - leans_rad * (ahead - ALONG[3].0),
                );
                if is_up {
                    // The neck is stretched out in the air.
                    (ahead, up) = (ahead + 0.035, 0.14 + (up - 0.14) * 0.25);
                }
            }
            let over = up - LEGS_M;
            (
                ahead * cos + over * sin,
                legs_m + over * cos - ahead * sin,
                *thick_m,
            )
        })
        .collect();
    let first = mesh.positions.len() as u32;
    for (number, (ahead, up, thick_m)) in spine.iter().enumerate() {
        let before = spine[number.saturating_sub(1)];
        let after = spine[(number + 1).min(spine.len() - 1)];
        let way = Vec3::new(after.0 - before.0, after.1 - before.1, 0.0).normalize_or(Vec3::X);
        // The tail is broad and flat.
        let (wide, deep) = match number {
            0 => (3.0, 0.5),
            1 => (1.35, 0.8),
            _ => (1.0, 1.0),
        };
        for side in 0..SIDES {
            let (across, over) = (side as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            let out = axes.ahead * (-way.y * over) + axes.up * (way.x * over) + axes.right * across;
            let at = axes.point(
                ahead - way.y * over * thick_m * deep,
                up + way.x * over * thick_m * deep,
                across * thick_m * wide,
            );
            let color = match number {
                0 => coat.tail,
                1..=3 if over < 0.2 => coat.breast,
                1..=3 => coat.back,
                4 | 5 => coat.neck[(number + usize::from(across > 0.0)) % 2],
                6 => coat.head,
                _ => coat.beak,
            };
            push_corner(mesh, at, out.normalize_or(axes.up), paint(color));
        }
    }
    let sides = SIDES as u32;
    for ring in 0..ALONG.len() as u32 - 1 {
        for side in 0..sides {
            let (a, b) = (
                first + ring * sides + side,
                first + ring * sides + (side + 1) % sides,
            );
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, d, a, d, c]);
        }
    }
    match bird.wings {
        PigeonWings::Folded => {
            push_folded(mesh, axes, (sin, cos), (coat, &paint));
            push_legs(mesh, axes, coat);
        }
        PigeonWings::Spread(up_rad) => {
            let raised = Axes {
                at: axes.at + axes.up * coat.legs_m,
                ..*axes
            };
            push_spread(mesh, &raised, up_rad as f32, (coat, &paint));
        }
        PigeonWings::Held(up_rad) => {
            // The wings lean back with the body, about its hips.
            let ahead = axes.ahead * cos - axes.up * sin;
            let up = axes.up * cos + axes.ahead * sin;
            let leant = Axes {
                at: axes.at + axes.up * legs_m - up * LEGS_M,
                ahead,
                up,
                right: axes.right,
            };
            push_spread(mesh, &leant, up_rad as f32, (coat, &paint));
            push_legs(mesh, axes, coat);
        }
    }
}

/// Adds the folded wings with their two bars of a bird tipped forward by an angle whose sine
/// and cosine are given.
fn push_folded(
    mesh: &mut MeshData,
    axes: &Axes,
    (sin, cos): (f32, f32),
    (coat, paint): (&Coat, &impl Fn([f32; 3]) -> [f32; 3]),
) {
    let tipped = |ahead: f32, up: f32, right: f32| {
        let over = up - LEGS_M;
        axes.point(
            ahead * cos + over * sin,
            LEGS_M + coat.legs_m + over * cos - ahead * sin,
            right,
        )
    };
    let (light, bars) = (coat.wing, coat.bars);
    for side in [-1.0_f32, 1.0] {
        let normal = (axes.right * side + axes.up * 0.5).normalize_or(axes.up);
        // From the shoulder back: grey, a bar, grey, a bar, and the dark tips.
        let at = |along: f32| {
            let ahead = 0.055 - along * 0.215;
            let out = side * (0.058 - (along - 0.25).abs() * 0.05);
            let top = 0.172 - along * 0.05;
            let low = 0.108 - along * 0.012 + (along - 0.4).abs() * 0.02;
            (
                tipped(ahead, top, out * 0.75),
                tipped(ahead, low, out * 1.08),
            )
        };
        for (from, to, color) in [
            (0.0, 0.42, light),
            (0.42, 0.49, bars),
            (0.49, 0.6, light),
            (0.6, 0.67, bars),
            (0.67, 0.78, light),
            (0.78, 1.0, bars),
        ] {
            let ((a, b), (c, d)) = (at(from), at(to));
            let color = paint(color);
            push_flat(
                mesh,
                &[(a, color), (b, color), (d, color), (c, color)],
                normal,
            );
        }
    }
}

/// Adds the legs of a bird that stands.
fn push_legs(mesh: &mut MeshData, axes: &Axes, coat: &Coat) {
    let legs_m = LEGS_M + coat.legs_m;
    for side in [-1.0_f32, 1.0] {
        let foot = axes.point(0.012, 0.0, side * 0.022);
        let hip = axes.point(-0.004, legs_m + 0.02, side * 0.022);
        let (along, across) = (axes.ahead * 0.005, axes.right * 0.004);
        // One flat piece to be seen from ahead and one from the side.
        for (wide, normal) in [(across, axes.ahead), (along, axes.right)] {
            push_flat(
                mesh,
                &[
                    (hip - wide, coat.feet),
                    (hip + wide, coat.feet),
                    (foot + wide, coat.feet),
                    (foot - wide, coat.feet),
                ],
                normal,
            );
        }
        push_flat(
            mesh,
            &[
                (foot - axes.ahead * 0.015 + axes.up * 0.003, coat.feet),
                (
                    foot + axes.ahead * 0.028 - axes.right * 0.013 + axes.up * 0.003,
                    coat.feet,
                ),
                (
                    foot + axes.ahead * 0.028 + axes.right * 0.013 + axes.up * 0.003,
                    coat.feet,
                ),
            ],
            axes.up,
        );
    }
}

/// Adds wings spread and so far up from level, in radians.
fn push_spread(
    mesh: &mut MeshData,
    axes: &Axes,
    up_rad: f32,
    (coat, paint): (&Coat, &impl Fn([f32; 3]) -> [f32; 3]),
) {
    let (span_m, deep_m) = (WING_M.0 * coat.wings, WING_M.1);
    let (light, bars) = (coat.wing, coat.bars);
    for side in [-1.0_f32, 1.0] {
        // The hand lags behind the arm.
        let elbow = (up_rad.sin() * 0.45 * span_m, up_rad.cos() * 0.45 * span_m);
        let hand_rad = up_rad * 0.55;
        let tip = (
            elbow.0 + hand_rad.sin() * 0.55 * span_m,
            elbow.1 + hand_rad.cos() * 0.55 * span_m,
        );
        let at =
            |ahead: f32, (up, out): (f32, f32)| axes.point(ahead, 0.15 + up, side * (0.035 + out));
        let normal = |rad: f32| axes.up * rad.cos() - axes.right * (side * rad.sin());
        let root = (0.0, 0.0);
        let bar = |edge: f32| edge * 0.35;
        let (front, back) = (0.075, 0.075 - deep_m);
        push_flat(
            mesh,
            &[
                (at(front, root), paint(light)),
                (at(front + 0.02, elbow), paint(light)),
                (at(back + bar(front), elbow), paint(light)),
                (at(back + bar(front), root), paint(light)),
            ],
            normal(up_rad),
        );
        push_flat(
            mesh,
            &[
                (at(back + bar(front), root), paint(bars)),
                (at(back + bar(front), elbow), paint(bars)),
                (at(back, elbow), paint(light)),
                (at(back, root), paint(light)),
            ],
            normal(up_rad),
        );
        push_flat(
            mesh,
            &[
                (at(front + 0.02, elbow), paint(light)),
                (at(front - 0.05, tip), paint(bars)),
                (at(back + 0.02, tip), paint(bars)),
                (at(back, elbow), paint(light)),
            ],
            normal(hand_rad),
        );
    }
}

impl Pigeons {
    /// No flocks of a kind yet.
    pub(crate) fn new(kind: &'static Kind) -> Self {
        Self {
            kind,
            flocks: Vec::new(),
            looked: None,
            flew: BTreeMap::new(),
            seen: (BTreeMap::new(), 0.0),
            material: None,
            drawn: None,
            count: 0,
            rose: Vec::new(),
        }
    }

    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Whether it is time to look where there are some round `eye`.
    pub(crate) fn wants_a_look(&self, eye: DVec3, seconds: f64) -> bool {
        self.looked.is_none_or(|(at, when)| {
            at.distance(eye) > LOOKED_AFTER_M || !(0.0..LOOKED_EVERY_S).contains(&(seconds - when))
        })
    }

    /// Takes in the benches, bins and tables round `eye`, each with the compass direction
    /// across the road beside it, on ground as high as `ground_m` says.
    pub(crate) fn look(
        &mut self,
        eye: DVec3,
        seconds: f64,
        spots: Vec<(Geodetic, f64)>,
        ground_m: &dyn Fn(Geodetic) -> Option<f64>,
    ) {
        self.looked = Some((eye, seconds));
        let mut found: Vec<Flock> = spots
            .into_iter()
            .filter_map(|(place, faces_rad)| flock_at(self.kind, place, faces_rad, ground_m))
            .collect();
        // Of two side by side the same one always goes, wherever the eye is.
        found.sort_by_key(|flock| flock.seed);
        let mut flocks: Vec<Flock> = Vec::new();
        for flock in found {
            if flocks
                .iter()
                .all(|other| other.at.distance(flock.at) > self.kind.apart_m)
            {
                flocks.push(flock);
            }
        }
        flocks.sort_by(|a, b| a.at.distance(eye).total_cmp(&b.at.distance(eye)));
        flocks.truncate(FLOCKS_MOST);
        self.flocks = flocks;
        self.flew
            .retain(|seed, when| (0.0..(self.kind.flies_s)(*seed)).contains(&(seconds - *when)));
    }

    /// Has the flocks fly up that someone comes at: `who` is where everyone near is.
    fn frighten(&mut self, seconds: f64, who: &[(NetId, DVec3)]) {
        let passed_s = seconds - self.seen.1;
        for (id, at) in who {
            let went_m = self.seen.0.get(id).map_or(0.0, |last| last.distance(*at));
            let speed_m_s = if passed_s > 0.0 {
                went_m / passed_s
            } else {
                0.0
            };
            let shy_m = (self.kind.shy_m)(speed_m_s) + FLOCK_SPREADS_M * 0.6;
            for flock in &self.flocks {
                if flock.at.distance(*at) > shy_m || self.flew.contains_key(&flock.seed) {
                    continue;
                }
                self.flew.insert(flock.seed, seconds);
                self.rose.push(flock.at);
            }
        }
        self.seen = (who.iter().copied().collect(), seconds);
    }

    /// Where flocks went up since the frame before, in Earth-centred metres.
    pub(crate) fn rose(&self) -> &[DVec3] {
        &self.rose
    }

    /// Draws them as they are at `seconds` of the world's clock on a day like `day`, with
    /// the figures of `who` near.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        day: &Outdoors,
        seconds: f64,
        who: Vec<(NetId, DVec3)>,
    ) {
        let render = ports.render.as_mut();
        self.clear(render);
        self.rose.clear();
        if !pigeons_are_out(day) || self.flocks.is_empty() {
            return;
        }
        self.frighten(seconds, &who);
        self.flew
            .retain(|seed, when| (0.0..(self.kind.flies_s)(*seed)).contains(&(seconds - *when)));
        let Some(first) = self.flocks.first() else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        let near: Vec<Vec3> = who
            .iter()
            .map(|(_, at)| middle.to_local(*at).as_vec3())
            .collect();
        let mut mesh = MeshData::default();
        let mut count = 0;
        let size = self.kind.size;
        for flock in &self.flocks {
            let home = middle.to_local(flock.at).as_vec3();
            let flew = self.flew.get(&flock.seed);
            let flew = flew.map(|when| (seconds - when, flock.open_rad));
            for number in 0..(self.kind.count)(flock.seed) {
                let bird = (self.kind.bird)(flock.seed, number, seconds, flew);
                let (mut east, up, mut north) = bird.at_m;
                if bird.wings == PigeonWings::Folded {
                    (east, north) = stepped_aside((east, north), home, &near);
                }
                let up = up + flock.rises.0 * east + flock.rises.1 * north;
                let (sin, cos) = (bird.heading_rad as f32).sin_cos();
                let axes = Axes {
                    at: home + Vec3::new(east as f32, up as f32, -north as f32),
                    ahead: Vec3::new(sin, 0.0, -cos) * size,
                    up: Vec3::Y * size,
                    right: Vec3::new(cos, 0.0, sin) * size,
                };
                let own = SeededRng::new(flock.seed)
                    .fork(u64::from(number))
                    .next_f64();
                let paint = |color: [f32; 3]| (self.kind.painted)(color, own);
                let coats = self.kind.coats;
                let Some(coat) = coats.get(number as usize % coats.len().max(1)) else {
                    continue;
                };
                push_bird(&mut mesh, &axes, &bird, coat, paint);
                count += 1;
            }
        }
        let Some(material) = self.material(render) else {
            return;
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        let at = Transform::from_translation(middle.origin)
            .with_rotation(middle.orientation().as_quat());
        match render.spawn_instance(InstanceDesc::new(mesh, material, at)) {
            Ok(instance) => {
                self.drawn = Some((mesh, instance));
                self.count = count;
            }
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        once(
            &mut self.material,
            render,
            MaterialDesc {
                roughness: 0.7,
                double_sided: true,
                ..MaterialDesc::default()
            },
        )
    }

    fn clear(&mut self, render: &mut dyn RenderPort) {
        self.count = 0;
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }
}

/// A colour as the bird with a lot of its own between 0 and 1 has it.
fn painted(color: [f32; 3], own: f64) -> [f32; 3] {
    if own < PALE_SHARE {
        return color.map(|channel| 0.45 + channel * 0.8);
    }
    let times = if own < PALE_SHARE + DARK_SHARE {
        0.45
    } else {
        0.8 + own as f32 * 0.45
    };
    color.map(|channel| channel * times)
}

/// Where a bird stands, metres east and north of the middle of its flock at `home`, once
/// it has made way for whoever stands there.
fn stepped_aside((east, north): (f64, f64), home: Vec3, near: &[Vec3]) -> (f64, f64) {
    let (mut east, mut north) = (east, north);
    for who in near {
        let (from_east, from_north) = (
            f64::from(home.x) + east - f64::from(who.x),
            -f64::from(home.z) + north + f64::from(who.z),
        );
        let away_m = from_east.hypot(from_north);
        if away_m < STEPS_ASIDE_M && away_m > 1e-3 {
            let by = STEPS_ASIDE_M / away_m - 1.0;
            east += from_east * by;
            north += from_north * by;
        }
    }
    (east, north)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON: Outdoors = Outdoors {
        air_c: 20.0,
        wind_m_s: 2.0,
        rain_mm_h: 0.0,
        sun_rad: 0.9,
        day_of_year: 150.0,
    };

    /// Benches 25 m apart to the east of a place.
    fn benches() -> Vec<(Geodetic, f64)> {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.01, -118.49, 20.0));
        (0..200)
            .map(|number| {
                let at = frame.to_world(DVec3::new(f64::from(number) * 25.0, 0.0, 0.0));
                let place = Geodetic::from_ecef(at);
                (
                    Geodetic {
                        height_m: 20.0,
                        ..place
                    },
                    0.0,
                )
            })
            .collect()
    }

    #[test]
    fn some_benches_have_a_flock_that_flies_up_when_someone_runs_at_it() {
        let mut ports = ClientPorts::null();
        let mut pigeons = Pigeons::new(&PIGEONS);
        let ground = |_: Geodetic| Some(20.1);
        let eye = benches()[0].0.to_ecef();
        assert!(pigeons.wants_a_look(eye, 0.0));
        pigeons.look(eye, 0.0, benches(), &ground);
        assert!(!pigeons.wants_a_look(eye, 1.0));
        assert_eq!(pigeons.flocks.len(), FLOCKS_MOST);
        pigeons.update(&mut ports, &NOON, 0.0, Vec::new());
        assert!(pigeons.count() >= FLOCKS_MOST * 5);

        let flock = pigeons.flocks[0];
        let north = LocalFrame::at(Geodetic::from_ecef(flock.at));
        let beside = |north_m: f64| north.to_world(DVec3::new(0.0, 0.0, -north_m));
        // Someone who stands a little way off is let be.
        for tick in 0..20 {
            let who = vec![(NetId(1), beside(2.5))];
            pigeons.update(&mut ports, &NOON, f64::from(tick) * 0.1, who);
        }
        assert!(pigeons.flew.is_empty());
        // Someone who runs is not.
        let mut ran_m = 12.0;
        for tick in 20..40 {
            ran_m -= 0.5;
            let who = vec![(NetId(1), beside(ran_m))];
            pigeons.update(&mut ports, &NOON, f64::from(tick) * 0.1, who);
        }
        assert!(pigeons.flew.contains_key(&flock.seed));
        pigeons.update(&mut ports, &NOON, 30.0, Vec::new());
        assert!(pigeons.flew.is_empty(), "they came down again");
        let night = Outdoors {
            sun_rad: -0.4,
            ..NOON
        };
        pigeons.update(&mut ports, &night, 31.0, Vec::new());
        assert_eq!(pigeons.count(), 0);
    }

    #[test]
    fn sparrows_keep_to_places_of_their_own_and_are_small() {
        let mut ports = ClientPorts::null();
        let mut sparrows = Pigeons::new(&SPARROWS);
        let eye = benches()[0].0.to_ecef();
        sparrows.look(eye, 0.0, benches(), &|_| Some(20.1));
        sparrows.update(&mut ports, &NOON, 0.0, Vec::new());
        assert!(sparrows.count() >= FLOCKS_MOST * 3);
        let places = |kind: &Kind| -> Vec<bool> {
            let found = |(at, faces)| flock_at(kind, at, faces, &|_| Some(20.1)).is_some();
            benches().into_iter().map(found).collect()
        };
        assert_ne!(places(&PIGEONS), places(&SPARROWS));
        // Someone who walks at them has them gone.
        let flock = sparrows.flocks[0];
        for tick in 0..30 {
            let off = DVec3::new(0.0, 0.0, 5.0 - f64::from(tick) * 0.15);
            let who = vec![(NetId(1), flock.at + off)];
            sparrows.update(&mut ports, &NOON, f64::from(tick) * 0.1, who);
        }
        assert!(sparrows.flew.contains_key(&flock.seed));
    }

    #[test]
    fn a_pigeon_is_drawn_whole_on_its_feet_and_in_the_air() {
        for (pecks, wings) in [
            (0.0, PigeonWings::Folded),
            (1.0, PigeonWings::Folded),
            (0.0, PigeonWings::Spread(0.8)),
        ] {
            let bird = Pigeon {
                at_m: (0.0, 0.0, 0.0),
                heading_rad: 0.0,
                pecks,
                nods: 0.0,
                wings,
            };
            let axes = Axes {
                at: Vec3::ZERO,
                ahead: Vec3::new(0.0, 0.0, -1.0),
                up: Vec3::Y,
                right: Vec3::X,
            };
            let mut mesh = MeshData::default();
            push_bird(&mut mesh, &axes, &bird, &PIGEON, |color| color);
            assert!(mesh.validate().is_ok());
            let of = |axis: usize| {
                let along = mesh.positions.iter().map(|at| at[axis]);
                (
                    along.clone().fold(f32::MAX, f32::min),
                    along.fold(f32::MIN, f32::max),
                )
            };
            let (low, high) = of(1);
            assert!(low > -0.03, "{bird:?} goes {low} m under the ground");
            assert!((0.16..0.45).contains(&high), "{bird:?} is {high} m high");
            let wide_m = of(0).1 - of(0).0;
            let is_wide = wide_m > 0.35;
            assert_eq!(is_wide, wings != PigeonWings::Folded, "{wide_m}");
        }
    }

    #[test]
    fn a_bird_makes_way_for_who_stands_there() {
        let near = [Vec3::new(10.0, 0.0, -5.0)];
        let (east, north) = stepped_aside((0.2, 0.0), Vec3::new(10.0, 0.0, -5.0), &near);
        assert!((east - STEPS_ASIDE_M).abs() < 1e-6 && north.abs() < 1e-6);
        let far = stepped_aside((3.0, 1.0), Vec3::new(10.0, 0.0, -5.0), &near);
        assert_eq!(far, (3.0, 1.0));
    }
}
