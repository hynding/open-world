//! The fish and jellies round a diver, drawn as one mesh each frame.
//!
//! None of them is sent. Where each is follows from the square of sea floor it keeps to and
//! from the clock (see [`BayKind`]), so that divers side by side see the same. They get out
//! of a diver's way, and nobody hunts or hurts them.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, is_kelp_at, push_piece, show};
use crate::earth::seabed::{Home, Squares, homes};
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, RenderPort};
use ow_session::{Appearance, Snapshot};
use ow_wildlife::{Afloat, BayKind, opens_m};
use std::f32::consts::TAU;

/// How far from the eye they are drawn, in metres, how much further off the place they keep
/// to may be, and how high over the sea the eye may be.
const SEEN_WITHIN_M: f64 = 27.0;
const ROAMS_M: f64 = 18.0;
const SEEN_FROM_M: f64 = 4.0;
/// How far off a fish of a school is drawn whole, in metres. Further off it has fewer
/// corners.
const WHOLE_WITHIN_M: f64 = 9.0;
/// The same for a large one, in lengths of it.
const WHOLE_LENGTHS: f64 = 11.0;
/// It is looked again who lives about once the eye has gone this far, in metres, and at least
/// this often, in seconds, for the sea floor may not have arrived.
const LOOKED_AFTER_M: f64 = 5.0;
const LOOKED_EVERY_S: f64 = 2.0;
/// How far they stay over the sea floor and under the top of the water, in metres.
const OVER_FLOOR_M: f64 = 0.22;
const UNDER_TOP_M: f64 = 0.8;
/// How far off a diver is one that fish go round, in metres.
const DIVERS_WITHIN_M: f64 = 40.0;

/// The squares that have at most one place of a kind, in metres, and the share that has.
fn squares(kind: BayKind) -> Squares {
    let (side_m, share, salt) = match kind {
        BayKind::Silverside => (34.0, 0.5, 0x7369_6c76),
        BayKind::Garibaldi => (8.0, 0.4, 0x6761_7269),
        BayKind::KelpBass => (9.0, 0.35, 0x6261_7373),
        BayKind::LeopardShark => (30.0, 0.3, 0x7368_726b),
        BayKind::BatRay => (38.0, 0.35, 0x7261_7973),
        BayKind::MoonJelly => (24.0, 0.3, 0x6a65_6c6c),
    };
    Squares {
        side_m,
        share,
        salt,
        within_m: SEEN_WITHIN_M + ROAMS_M,
    }
}

/// A ring of a fish: how far back it is from the nose, how high over the middle its back is,
/// how far under it its belly is, and how far out its side is, as shares of its length.
type Ring = (f32, f32, f32, f32);
/// A fin: its corners, how far back, up and aside, as shares of its length. One aside of the
/// middle is on both sides.
type Fin = [(f32, f32, f32); 4];
/// A colour: linear red, green and blue.
type Color = [f32; 3];

/// How a kind of fish looks.
struct Fish {
    rings: &'static [Ring],
    fins: &'static [Fin],
    back: Color,
    side: Color,
    belly: Color,
    fin: Color,
    /// The colour of its bars or blotches, how many there are along it, and whether they have a
    /// pale middle and spots between them, as the saddles of a leopard shark do.
    marks: Option<(Color, f32, bool)>,
    /// How far its tail swings to each side, as a share of its length.
    swings: f32,
}

const SILVERSIDE: Fish = Fish {
    rings: &[
        (0.0, 0.004, 0.004, 0.004),
        (0.14, 0.055, 0.06, 0.04),
        (0.38, 0.085, 0.095, 0.05),
        (0.66, 0.055, 0.06, 0.03),
        (0.86, 0.02, 0.02, 0.01),
    ],
    fins: &[
        [
            (0.84, 0.015, 0.0),
            (1.0, 0.1, 0.0),
            (0.92, 0.0, 0.0),
            (0.84, -0.015, 0.0),
        ],
        [
            (0.84, 0.015, 0.0),
            (0.92, 0.0, 0.0),
            (1.0, -0.1, 0.0),
            (0.84, -0.015, 0.0),
        ],
        [
            (0.56, 0.06, 0.0),
            (0.64, 0.12, 0.0),
            (0.7, 0.05, 0.0),
            (0.62, 0.05, 0.0),
        ],
    ],
    back: [0.07, 0.13, 0.12],
    side: [0.85, 0.9, 0.9],
    belly: [0.9, 0.92, 0.9],
    fin: [0.25, 0.3, 0.28],
    marks: None,
    swings: 0.07,
};

const GARIBALDI: Fish = Fish {
    rings: &[
        (0.0, 0.01, 0.01, 0.01),
        (0.07, 0.09, 0.08, 0.05),
        (0.2, 0.19, 0.17, 0.085),
        (0.42, 0.25, 0.23, 0.095),
        (0.62, 0.18, 0.17, 0.06),
        (0.76, 0.07, 0.07, 0.03),
        (0.82, 0.055, 0.055, 0.02),
    ],
    fins: &[
        // The tail, in two round lobes.
        [
            (0.8, 0.05, 0.0),
            (0.93, 0.16, 0.0),
            (1.0, 0.12, 0.0),
            (0.92, 0.0, 0.0),
        ],
        [
            (0.8, -0.05, 0.0),
            (0.92, 0.0, 0.0),
            (1.0, -0.12, 0.0),
            (0.93, -0.16, 0.0),
        ],
        // Along the back, and under it.
        [
            (0.22, 0.18, 0.0),
            (0.34, 0.3, 0.0),
            (0.56, 0.29, 0.0),
            (0.5, 0.2, 0.0),
        ],
        [
            (0.5, 0.2, 0.0),
            (0.56, 0.29, 0.0),
            (0.76, 0.26, 0.0),
            (0.72, 0.09, 0.0),
        ],
        [
            (0.52, -0.2, 0.0),
            (0.62, -0.3, 0.0),
            (0.76, -0.24, 0.0),
            (0.72, -0.09, 0.0),
        ],
        // Those at its sides.
        [
            (0.27, -0.02, 0.08),
            (0.38, 0.03, 0.19),
            (0.44, -0.06, 0.18),
            (0.32, -0.08, 0.08),
        ],
    ],
    back: [0.85, 0.2, 0.012],
    side: [0.95, 0.25, 0.015],
    belly: [0.95, 0.3, 0.03],
    fin: [0.85, 0.18, 0.01],
    marks: None,
    swings: 0.08,
};

const KELP_BASS: Fish = Fish {
    rings: &[
        (0.0, 0.01, 0.015, 0.012),
        (0.08, 0.055, 0.055, 0.04),
        (0.22, 0.12, 0.105, 0.07),
        (0.42, 0.15, 0.125, 0.075),
        (0.64, 0.1, 0.09, 0.05),
        (0.82, 0.05, 0.045, 0.02),
    ],
    fins: &[
        [
            (0.8, 0.045, 0.0),
            (1.0, 0.12, 0.0),
            (0.97, 0.0, 0.0),
            (0.8, -0.04, 0.0),
        ],
        [
            (0.8, 0.045, 0.0),
            (0.97, 0.0, 0.0),
            (1.0, -0.12, 0.0),
            (0.8, -0.04, 0.0),
        ],
        [
            (0.28, 0.125, 0.0),
            (0.36, 0.23, 0.0),
            (0.52, 0.19, 0.0),
            (0.52, 0.12, 0.0),
        ],
        [
            (0.52, 0.12, 0.0),
            (0.58, 0.21, 0.0),
            (0.74, 0.17, 0.0),
            (0.74, 0.06, 0.0),
        ],
        [
            (0.58, -0.1, 0.0),
            (0.66, -0.18, 0.0),
            (0.74, -0.14, 0.0),
            (0.74, -0.06, 0.0),
        ],
        [
            (0.26, -0.03, 0.065),
            (0.36, -0.02, 0.15),
            (0.4, -0.08, 0.14),
            (0.29, -0.07, 0.06),
        ],
    ],
    back: [0.07, 0.055, 0.02],
    side: [0.17, 0.135, 0.055],
    belly: [0.45, 0.4, 0.25],
    fin: [0.12, 0.09, 0.03],
    marks: Some(([0.4, 0.35, 0.2], 7.0, false)),
    swings: 0.08,
};

const LEOPARD_SHARK: Fish = Fish {
    rings: &[
        (0.0, 0.006, 0.01, 0.014),
        (0.05, 0.028, 0.02, 0.045),
        (0.14, 0.05, 0.035, 0.062),
        (0.28, 0.066, 0.05, 0.066),
        (0.45, 0.055, 0.045, 0.05),
        (0.62, 0.035, 0.03, 0.03),
        (0.78, 0.022, 0.018, 0.016),
        (0.9, 0.02, 0.008, 0.008),
        (0.99, 0.022, -0.006, 0.003),
    ],
    fins: &[
        // The long upper lobe of its tail has most of the fin under it.
        [
            (0.8, -0.015, 0.0),
            (0.84, -0.075, 0.0),
            (0.92, -0.045, 0.0),
            (0.93, -0.005, 0.0),
        ],
        [
            (0.91, -0.005, 0.0),
            (0.95, -0.04, 0.0),
            (1.0, -0.015, 0.0),
            (0.99, 0.015, 0.0),
        ],
        // Two on its back.
        [
            (0.31, 0.06, 0.0),
            (0.385, 0.15, 0.0),
            (0.43, 0.135, 0.0),
            (0.42, 0.055, 0.0),
        ],
        [
            (0.57, 0.038, 0.0),
            (0.635, 0.105, 0.0),
            (0.675, 0.09, 0.0),
            (0.66, 0.03, 0.0),
        ],
        // Under its tail.
        [
            (0.66, -0.026, 0.0),
            (0.71, -0.065, 0.0),
            (0.74, -0.05, 0.0),
            (0.73, -0.02, 0.0),
        ],
        // Those at its sides, and the small ones behind them.
        [
            (0.2, -0.025, 0.055),
            (0.31, -0.05, 0.17),
            (0.35, -0.045, 0.14),
            (0.31, -0.035, 0.05),
        ],
        [
            (0.5, -0.035, 0.03),
            (0.56, -0.05, 0.085),
            (0.59, -0.045, 0.06),
            (0.57, -0.03, 0.03),
        ],
    ],
    back: [0.2, 0.17, 0.125],
    side: [0.3, 0.265, 0.2],
    belly: [0.62, 0.6, 0.53],
    fin: [0.21, 0.18, 0.135],
    marks: Some(([0.035, 0.028, 0.022], 13.0, true)),
    swings: 0.1,
};

/// How many corners a ring of a fish has near by and further off, and how many a jelly has.
const CORNERS: (usize, usize) = (10, 4);
/// How many there are on one with marks near by, and how many rings each mark then has, or the
/// marks would fall between them.
const MARKED_CORNERS: usize = 16;
const MARK_RINGS: f32 = 6.0;
const JELLY_CORNERS: usize = 14;
/// The bell of a jelly from its top to its rim: how far out and how high, as shares of its
/// width.
const BELL: [(f32, f32); 5] = [
    (0.0, 0.2),
    (0.22, 0.17),
    (0.38, 0.08),
    (0.48, -0.04),
    (0.5, -0.09),
];
/// The colours of the bell, of the four rings in it, and of what hangs under it.
const BELL_COLOR: Color = [0.5, 0.56, 0.68];
const BELL_RINGS: Color = [0.72, 0.5, 0.62];
const HANGS_COLOR: Color = [0.66, 0.62, 0.66];
/// The wing of a bat ray from its back out to the tip: how far out, how far back its front edge
/// and its hind edge are, and how thick it is, as shares of its whole length.
const RAY_WING: [(f32, f32, f32, f32); 6] = [
    (0.0, 0.0, 0.47, 0.075),
    (0.07, 0.03, 0.47, 0.07),
    (0.17, 0.1, 0.45, 0.045),
    (0.28, 0.17, 0.41, 0.026),
    (0.39, 0.26, 0.4, 0.012),
    (0.47, 0.37, 0.41, 0.003),
];
/// The colours of its back, its belly and its tail, and how far its tips go up and down.
const RAY_BACK: Color = [0.055, 0.042, 0.03];
const RAY_BELLY: Color = [0.62, 0.6, 0.55];
const RAY_FLAPS: f32 = 0.17;
/// How bright an eye is, and how wide and how far back it is, as shares of the length.
const EYE: Color = [0.008, 0.008, 0.01];

/// The people and vessels near the eye, which the fish go round.
pub(super) fn divers(snapshot: &Snapshot, eye: DVec3) -> Vec<DVec3> {
    let figures = snapshot
        .entities
        .iter()
        .filter(|entity| matches!(entity.appearance, Appearance::Figure { .. }));
    let at = figures.map(|entity| entity.transform.translation);
    std::iter::once(eye)
        .chain(at.filter(|at| at.distance(eye) < DIVERS_WITHIN_M))
        .collect()
}

/// What swims round the eye.
#[derive(Debug, Default)]
pub(crate) struct BayLife {
    homes: Vec<(BayKind, Home)>,
    looked: Option<(DVec3, f64)>,
    material: Option<MaterialHandle>,
    drawn: Option<Drawn>,
    count: usize,
}

impl BayLife {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws them round `eye` in a sea that stands at `level_m`, `seconds` into the clock, on
    /// a day of the year. They go round each of the `divers`.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        ((seconds, level_m), day_of_year): ((f64, f64), f64),
        divers: &[DVec3],
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        erase(render, &mut self.drawn);
        self.count = 0;
        let place = Geodetic::from_ecef(eye);
        let is_seen = place.height_m - level_m < SEEN_FROM_M;
        let looks = self.looked.is_none_or(|(from, at_s)| {
            from.distance(eye) > LOOKED_AFTER_M
                || !(0.0..LOOKED_EVERY_S).contains(&(seconds - at_s))
        });
        if !is_seen {
            self.looked = None;
            self.homes.clear();
        } else if looks {
            self.looked = Some((eye, seconds));
            self.homes = living(place, (level_m, day_of_year), ground_m);
        }
        if self.homes.is_empty() {
            return;
        }
        let frame = LocalFrame::at(Geodetic {
            height_m: level_m,
            ..place
        });
        let eye_at = frame.to_local(eye);
        let divers: Vec<DVec3> = divers.iter().map(|at| frame.to_local(*at)).collect();
        let mut mesh = MeshData::default();
        for (kind, home) in &self.homes {
            let deep_m = level_m - home.at.height_m;
            let over_m = kind.over_floor_m(home.seed, deep_m);
            let middle = frame.to_local(home.at.to_ecef()) + DVec3::Y * over_m;
            if middle.distance(eye_at) > SEEN_WITHIN_M + ROAMS_M {
                continue;
            }
            for which in 0..kind.count(home.seed) {
                let is = kind.afloat(home.seed, which, seconds);
                let mut at = middle + DVec3::new(is.at_m.0, is.at_m.1, -is.at_m.2);
                for diver in &divers {
                    let from = at - *diver;
                    let out_m = opens_m((from.x, from.y, -from.z));
                    at += from.normalize_or(DVec3::Y) * out_m;
                }
                let floor_m = floor_under(home, (is.at_m.0, is.at_m.2), ground_m);
                let lowest_m = floor_m.map_or(-deep_m, |floor_m| floor_m - level_m) + OVER_FLOOR_M;
                if lowest_m > -UNDER_TOP_M {
                    continue;
                }
                at.y = at.y.clamp(lowest_m, -UNDER_TOP_M);
                let away_m = at.distance(eye_at);
                if away_m < SEEN_WITHIN_M {
                    let one = (*kind, home.seed ^ which as u64);
                    push_one(&mut mesh, one, at.as_vec3(), &is, away_m);
                    self.count += 1;
                }
            }
        }
        if let Some(material) = self.material_in(render) {
            self.drawn = show(render, mesh, material, &frame);
        }
    }

    fn material_in(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            let skin = MaterialDesc {
                roughness: 0.4,
                double_sided: true,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(skin).ok();
        }
        self.material
    }
}

/// Who lives round `eye`, in a sea that stands at `level_m`, on a day of the year.
fn living(
    eye: Geodetic,
    (level_m, day_of_year): (f64, f64),
    ground_m: GroundM<'_>,
) -> Vec<(BayKind, Home)> {
    let mut all = Vec::new();
    for kind in BayKind::ALL {
        let found = homes(eye, squares(kind), (level_m, kind.depth_m()), ground_m);
        let about = kind.about(day_of_year);
        let stays = found.into_iter().filter(|home| {
            let is_right =
                !kind.is_of_the_kelp() || is_kelp_at(home.at.latitude_rad, home.at.longitude_rad);
            is_right && SeededRng::new(home.seed).fork(0x6461).next_f64() < about
        });
        all.extend(stays.map(|home| (kind, home)));
    }
    all
}

/// The height of the sea floor so far east and north of a home, in metres.
fn floor_under(home: &Home, (east_m, north_m): (f64, f64), ground_m: GroundM<'_>) -> Option<f64> {
    let narrow = home.at.latitude_rad.cos().max(0.01);
    ground_m(
        home.at.latitude_rad + north_m / MEAN_RADIUS_M,
        home.at.longitude_rad + east_m / (MEAN_RADIUS_M * narrow),
    )
}

/// Adds one of a kind at a place, `away_m` from the eye.
fn push_one(mesh: &mut MeshData, (kind, seed): (BayKind, u64), at: Vec3, is: &Afloat, away_m: f64) {
    let (from, to) = kind.long_m();
    let long_m = SeededRng::new(seed).fork(0x6c6f).range(from, to) as f32;
    let fish = match kind {
        BayKind::Silverside => &SILVERSIDE,
        BayKind::Garibaldi => &GARIBALDI,
        BayKind::KelpBass => &KELP_BASS,
        BayKind::LeopardShark => &LEOPARD_SHARK,
        BayKind::BatRay => {
            push_ray(mesh, at, long_m, is);
            return;
        }
        BayKind::MoonJelly => {
            push_jelly(mesh, at, long_m, is);
            return;
        }
    };
    let whole = away_m < WHOLE_WITHIN_M.max(WHOLE_LENGTHS * f64::from(long_m));
    push_fish(mesh, fish, at, long_m, is, whole);
}

/// The rings a fish is drawn with: near by, one with marks has more between its own.
fn rings_of(fish: &Fish, whole: bool) -> Vec<Ring> {
    let apart = match fish.marks {
        Some((_, times, _)) if whole => 1.0 / (times * MARK_RINGS),
        _ => 1.0,
    };
    let mut rings = Vec::new();
    for pair in fish.rings.windows(2) {
        let &[from, to] = pair else {
            continue;
        };
        let count = ((to.0 - from.0) / apart).ceil().max(1.0);
        rings.extend((0..count as usize).map(|step| {
            let share = step as f32 / count;
            let at = |from: f32, to: f32| from + (to - from) * share;
            (
                at(from.0, to.0),
                at(from.1, to.1),
                at(from.2, to.2),
                at(from.3, to.3),
            )
        }));
    }
    rings.extend(fish.rings.last().copied());
    rings
}

/// Adds a fish whose middle is at `at`, with Y up.
fn push_fish(mesh: &mut MeshData, fish: &Fish, at: Vec3, long_m: f32, is: &Afloat, whole: bool) {
    let (sin, cos) = (is.heading_rad.sin() as f32, is.heading_rad.cos() as f32);
    let (ahead, right) = (Vec3::new(sin, 0.0, -cos), Vec3::new(cos, 0.0, sin));
    let beat = is.beat as f32;
    let place = |back: f32, up: f32, aside: f32| {
        // Its head swings a little against its tail.
        let bent = beat * fish.swings * ((back - 0.25).max(0.0).powi(2) * 1.8 - 0.05);
        at + (ahead * (0.45 - back) + Vec3::Y * up + right * (aside + bent)) * long_m
    };
    let corners = match (whole, fish.marks) {
        (true, Some(_)) => MARKED_CORNERS,
        (true, None) => CORNERS.0,
        (false, _) => CORNERS.1,
    };
    let rings = rings_of(fish, whole);
    let first = mesh.positions.len() as u32;
    for &(back, high, low, wide) in &rings {
        for corner in 0..corners {
            // From the top round by its right side.
            let (out, up) = (corner as f32 / corners as f32 * TAU).sin_cos();
            let height = if up > 0.0 { up * high } else { up * low };
            mesh.positions
                .push(place(back, height, out * wide).to_array());
            let normal = (right * out + Vec3::Y * up * 0.6 + ahead * (0.2 - back) * 0.5)
                .normalize_or(Vec3::Y);
            mesh.normals.push(normal.to_array());
            mesh.colors.push(painted(fish, back, up, whole));
        }
    }
    let around = corners as u32;
    for ring in 0..(rings.len() as u32).saturating_sub(1) {
        for corner in 0..around {
            let next = (corner + 1) % around;
            let (a, b) = (first + ring * around + corner, first + ring * around + next);
            let (c, d) = (a + around, b + around);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    let [r, g, b] = fish.fin;
    for fin in fish.fins {
        let is_aside = fin.iter().any(|(_, _, aside)| *aside > 0.0);
        for side in if is_aside { &[1.0, -1.0][..] } else { &[1.0] } {
            let corners = fin.map(|(back, up, aside)| place(back, up, aside * side));
            let normal = if is_aside { Vec3::Y } else { right };
            push_piece(mesh, corners, normal, [[r, g, b, 1.0]; 4]);
        }
    }
    if whole {
        push_eyes(mesh, fish, long_m, &place, right);
    }
}

/// Adds the eyes of a fish, as small dark pieces on the sides of its head.
fn push_eyes(
    mesh: &mut MeshData,
    fish: &Fish,
    long_m: f32,
    place: &impl Fn(f32, f32, f32) -> Vec3,
    right: Vec3,
) {
    let [Some(near), Some(next)] = [fish.rings.get(1), fish.rings.get(2)] else {
        return;
    };
    let (back, up) = (near.0 * 1.15, near.1 * 0.35);
    let share = (back - near.0) / (next.0 - near.0);
    let wide = near.3 + (next.3 - near.3) * share + 0.002;
    let half = (near.1 * 0.24).max(0.003 / long_m);
    let [r, g, b] = EYE;
    for side in [1.0, -1.0] {
        let corners = [(-half, 0.0), (0.0, half), (half, 0.0), (0.0, -half)]
            .map(|(along, over)| place(back + along, up + over, wide * side));
        push_piece(mesh, corners, right * side, [[r, g, b, 1.0]; 4]);
    }
}

/// The colour of a fish so far back along it, and so far up its side, from -1 to 1.
/// From afar its marks run into one another.
fn painted(fish: &Fish, back: f32, up: f32, whole: bool) -> [f32; 4] {
    let mix = |a: Color, b: Color, share: f32| {
        let mut mixed = a;
        for (is, to) in mixed.iter_mut().zip(b) {
            *is += (to - *is) * share.clamp(0.0, 1.0);
        }
        mixed
    };
    let mut color = if up > 0.0 {
        mix(fish.side, fish.back, up * 1.6 - 0.3)
    } else {
        mix(fish.side, fish.belly, -up * 1.8 - 0.2)
    };
    if let Some((mark, times, saddled)) = fish.marks.filter(|_| whole) {
        // They cross its back and end half way down its side.
        let bar = ((back * times + up * 0.25) * TAU).sin();
        let pale = if saddled {
            ((bar - 0.75) * 2.4).max(0.0) * (1.3 - up)
        } else {
            0.0
        };
        color = mix(color, mark, (bar * 2.0).min(up * 1.5 + 0.7) - pale);
        if saddled {
            let low = 1.0 - ((up + 0.05) / 0.3).powi(2);
            color = mix(color, mark, (-bar - 0.35) * 2.0 * low);
        }
    } else if let Some((mark, ..)) = fish.marks {
        color = mix(color, mark, 0.3 * (up * 1.5 + 0.7).min(1.0));
    }
    let [r, g, b] = color;
    [r, g, b, 1.0]
}

/// Adds a bat ray whose middle is at `at`, with Y up.
fn push_ray(mesh: &mut MeshData, at: Vec3, long_m: f32, is: &Afloat) {
    let (sin, cos) = (is.heading_rad.sin() as f32, is.heading_rad.cos() as f32);
    let (ahead, right) = (Vec3::new(sin, 0.0, -cos), Vec3::new(cos, 0.0, sin));
    let beat = is.beat as f32;
    let place = |back: f32, up: f32, aside: f32| {
        at + (ahead * (0.45 - back) + Vec3::Y * up + right * aside) * long_m
    };
    let opaque = |[r, g, b]: Color| [[r, g, b, 1.0]; 4];
    let out_m = RAY_WING.last().map_or(1.0, |tip| tip.0);
    for side in [1.0, -1.0] {
        // Its front edge, the ridge between them and its hind edge, over and under.
        let section = |(out, front, hind, thick): (f32, f32, f32, f32)| {
            let share = out / out_m;
            let up = beat * RAY_FLAPS * share * share;
            let ridge = front + (hind - front) * 0.42;
            let aside = out * side;
            [
                place(front, up, aside),
                place(ridge, up + thick * 0.6, aside),
                place(hind, up, aside),
                place(ridge, up - thick * 0.4, aside),
            ]
        };
        for two in RAY_WING.windows(2) {
            let [one, next] = two else { continue };
            let (near, far) = (section(*one), section(*next));
            for (from, to, color) in [
                (0, 1, RAY_BACK),
                (1, 2, RAY_BACK),
                (2, 3, RAY_BELLY),
                (3, 0, RAY_BELLY),
            ] {
                let normal = if from < 2 { Vec3::Y } else { -Vec3::Y };
                let mut corners = [near[from], near[to], far[to], far[from]];
                let faces = (corners[2] - corners[0]).cross(corners[3] - corners[1]);
                if faces.dot(normal) < 0.0 {
                    corners.reverse();
                }
                push_piece(mesh, corners, normal, opaque(color));
            }
        }
        // Its raised head has an eye at each side.
        let [front, eye] = [0.055, 0.075].map(|back| place(back, 0.045, 0.052 * side));
        let [under, behind] = [
            place(0.065, 0.028, 0.056 * side),
            place(0.095, 0.036, 0.055 * side),
        ];
        push_piece(mesh, [front, eye, behind, under], right * side, opaque(EYE));
    }
    // The tail, a whip that trails its way.
    let tail = [(0.44, 0.02), (0.6, 0.011), (0.8, 0.006), (1.0, 0.0)];
    for two in tail.windows(2) {
        let [(from, wide), (to, thin)] = two else {
            continue;
        };
        let sways = |back: f32| beat * 0.05 * (back - 0.44);
        for (across, over) in [(1.0, 0.0), (0.0, 1.0)] {
            let edge = |back: f32, half: f32| place(back, sways(back) + half * over, half * across);
            let corners = [
                edge(*from, -wide),
                edge(*from, *wide),
                edge(*to, *thin),
                edge(*to, -thin),
            ];
            let normal = if over > 0.0 { right } else { Vec3::Y };
            push_piece(mesh, corners, normal, opaque(RAY_BACK));
        }
    }
}

/// Adds a jelly whose bell is at `at`, with Y up.
fn push_jelly(mesh: &mut MeshData, at: Vec3, wide_m: f32, is: &Afloat) {
    // Its rim draws in and its bell stands higher as it pulses.
    let pulse = is.beat.max(-0.4) as f32;
    let turned = is.heading_rad as f32;
    let place = |turn: f32, out: f32, up: f32| {
        let (sin, cos) = (turned + turn * TAU).sin_cos();
        let drawn_in = 1.0 - pulse * 0.32 * (out * 2.0).powi(3);
        let up = up * (1.0 + pulse * 0.35);
        at + Vec3::new(sin * out * drawn_in, up, cos * out * drawn_in) * wide_m
    };
    let first = mesh.positions.len() as u32;
    let around = JELLY_CORNERS as u32;
    for (out, up) in BELL {
        for corner in 0..around {
            let turn = corner as f32 / around as f32;
            let (sin, cos) = (turned + turn * TAU).sin_cos();
            mesh.positions.push(place(turn, out, up).to_array());
            let normal = Vec3::new(sin * out * 2.0, 1.2 - out * 2.0, cos * out * 2.0);
            mesh.normals.push(normal.normalize_or(Vec3::Y).to_array());
            // Four rings show through it, and its rim is pale.
            let ringed = (turn * 4.0 * TAU).cos().max(0.0) * f32::from(out > 0.1 && out < 0.3);
            let rim = 1.0 + f32::from(out > 0.45) * 0.35;
            let [r, g, b] = std::array::from_fn(|index| {
                (BELL_COLOR[index] + (BELL_RINGS[index] - BELL_COLOR[index]) * ringed) * rim
            });
            mesh.colors.push([r, g, b, 1.0]);
        }
    }
    for ring in 0..BELL.len() as u32 - 1 {
        for corner in 0..around {
            let next = (corner + 1) % around;
            let (a, b) = (first + ring * around + corner, first + ring * around + next);
            let (c, d) = (a + around, b + around);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    let [r, g, b] = HANGS_COLOR;
    for arm in 0..4 {
        let turn = arm as f32 / 4.0;
        let trails = |down: f32| 0.05 + down * (0.1 - pulse * 0.05);
        let hang = |side: f32, down: f32| place(turn + side, trails(down), 0.02 - down * 0.5);
        for (from, to) in [(0.0, 0.5), (0.5, 1.0)] {
            let wide = |down: f32| 0.09 * (1.0 - down * 0.8);
            let corners = [
                hang(-wide(from), from),
                hang(wide(from), from),
                hang(wide(to), to),
                hang(-wide(to), to),
            ];
            push_piece(mesh, corners, Vec3::Y, [[r, g, b, 1.0]; 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON_S: f64 = 1_000.0;
    const AUGUST: f64 = 227.0;

    fn round(eye_m: f64, floor_m: f64, day: f64) -> (BayLife, usize) {
        let mut ports = ClientPorts::null();
        let mut life = BayLife::default();
        let mut most = 0;
        // Some places have more than others: along two kilometres of shore.
        for step in 0..60 {
            let eye = Geodetic::from_degrees(34.0, -118.52 - f64::from(step) * 4e-4, eye_m);
            let eye = eye.to_ecef();
            life.update(&mut ports, eye, ((NOON_S, 0.0), day), &[eye], &|_, _| {
                Some(floor_m)
            });
            most = most.max(life.count());
        }
        (life, most)
    }

    #[test]
    fn a_diver_sees_them_and_nobody_ashore_does() {
        let (_, below) = round(-6.0, -10.0, AUGUST);
        assert!((60..1_500).contains(&below), "{below} at most");
        assert_eq!(round(12.0, -10.0, AUGUST).1, 0);
        assert_eq!(round(1.0, 0.5, AUGUST).1, 0, "none on the beach");
    }

    #[test]
    fn the_fish_of_the_kelp_live_where_it_grows() {
        let eye = Geodetic::from_degrees(34.0, -118.52, -6.0);
        let mut kinds = Vec::new();
        for step in 0..40 {
            let longitude_rad = eye.longitude_rad - f64::from(step) * 1e-5;
            let place = Geodetic {
                longitude_rad,
                ..eye
            };
            for (kind, home) in living(place, (0.0, AUGUST), &|_, _| Some(-10.0)) {
                let is_kelp = is_kelp_at(home.at.latitude_rad, home.at.longitude_rad);
                assert!(is_kelp || !kind.is_of_the_kelp());
                kinds.push(kind);
            }
        }
        for kind in BayKind::ALL {
            let lives_so_deep = (kind.depth_m().0..kind.depth_m().1).contains(&10.0);
            assert_eq!(kinds.contains(&kind), lives_so_deep, "{kind:?}");
        }
    }

    #[test]
    fn each_is_as_long_as_it_says_and_faces_the_way_it_swims() {
        for kind in BayKind::ALL {
            let is = Afloat {
                at_m: (0.0, 0.0, 0.0),
                heading_rad: 0.0,
                beat: 0.0,
            };
            for away_m in [2.0, 20.0] {
                let mut mesh = MeshData::default();
                push_one(&mut mesh, (kind, 4), Vec3::ZERO, &is, away_m);
                assert_eq!(mesh.validate(), Ok(()), "{kind:?}");
                let reach = |axis: usize| {
                    let all = mesh.positions.iter().map(|at| at[axis]);
                    let least = all.clone().fold(f32::MAX, f32::min);
                    (least, all.fold(f32::MIN, f32::max))
                };
                let (north, south) = reach(2);
                let (from, to) = kind.long_m();
                let long_m = f64::from(south - north);
                assert!(long_m > from * 0.95 && long_m < to * 1.05, "{kind:?}");
                if kind != BayKind::MoonJelly {
                    // Its nose is to the north, and as much is on its left as on its right.
                    assert!(-north < south, "{kind:?} {north} {south}");
                    let (left, right) = reach(0);
                    assert!((left + right).abs() < 0.02, "{kind:?} {left} {right}");
                }
            }
        }
    }

    #[test]
    fn the_body_of_a_fish_is_seen_from_outside() {
        for fish in [&SILVERSIDE, &GARIBALDI, &KELP_BASS, &LEOPARD_SHARK] {
            let is = Afloat {
                at_m: (0.0, 0.0, 0.0),
                heading_rad: 0.7,
                beat: 0.0,
            };
            let mut mesh = MeshData::default();
            push_fish(&mut mesh, fish, Vec3::ZERO, 1.0, &is, true);
            let body = (fish.rings.len() - 1) * CORNERS.0 * 6;
            let mut outward = 0;
            for corners in mesh.indices[..body].as_chunks::<3>().0 {
                let [a, b, c] = corners.map(|at| Vec3::from_array(mesh.positions[at as usize]));
                let normal = Vec3::from_array(mesh.normals[corners[0] as usize]);
                outward += usize::from((b - a).cross(c - a).dot(normal) >= -1e-7);
            }
            assert!(outward * 100 >= body / 3 * 95, "{outward} of {}", body / 3);
        }
    }
}
