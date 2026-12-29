//! Squirrels under the trees round the eye: they look for nuts about the foot of a tree and
//! run up it when somebody comes.
//!
//! As with the pigeons nothing of them is sent: which trees have one follows from where the
//! trees are, and where each is from the clock.

use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};
use ow_session::NetId;
use ow_wildlife::{
    Outdoors, Squirrel, squirrel, squirrel_hides_s, squirrel_shy_m, squirrels_are_out,
};
use std::collections::BTreeMap;

/// How far from the eye they are drawn, in metres, and the most of them at one time.
pub(crate) const SEEN_WITHIN_M: f64 = 60.0;
const MOST: usize = 10;
/// The share of the trees with a crown that have one.
const SHARE: f64 = 0.14;
/// How often it is looked where there are some, in seconds, and how far the eye goes before
/// it is again, in metres.
const LOOKED_EVERY_S: f64 = 4.0;
const LOOKED_AFTER_M: f64 = 10.0;
/// How far from a tree the ground is measured, in metres, and how steep it may be there, in
/// metres up for each metre along.
const MEASURED_M: f64 = 1.5;
const STEEP_MOST: f64 = 0.45;
/// Mixed into the number of a tree, so that it draws lots of its own.
const SALT: u64 = 0x7371_7569_7272;

/// Colours, linear: the back, the belly, the edge of the tail, and the eyes.
const BACK: [f32; 3] = [0.17, 0.12, 0.08];
const BELLY: [f32; 3] = [0.42, 0.24, 0.12];
const TAIL_EDGE: [f32; 3] = [0.42, 0.35, 0.27];
const DARK: [f32; 3] = [0.012, 0.01, 0.01];

/// A nut.
const NUT: [f32; 3] = [0.2, 0.1, 0.04];

/// The way along a squirrel from its rump to its nose: metres ahead of the middle of its feet
/// and up, and how thick it is there.
const BODY: [(f32, f32, f32); 8] = [
    (-0.115, 0.05, 0.012),
    (-0.085, 0.062, 0.042),
    (-0.03, 0.07, 0.048),
    (0.03, 0.068, 0.038),
    (0.07, 0.082, 0.028),
    (0.1, 0.1, 0.03),
    (0.132, 0.098, 0.021),
    (0.155, 0.09, 0.006),
];
/// The same along its tail from the rump, as it holds it on the ground: up and over.
const TAIL: [(f32, f32, f32); 7] = [
    (-0.105, 0.058, 0.014),
    (-0.15, 0.07, 0.026),
    (-0.185, 0.11, 0.036),
    (-0.19, 0.16, 0.04),
    (-0.17, 0.205, 0.038),
    (-0.185, 0.24, 0.028),
    (-0.215, 0.25, 0.005),
];
/// How many sides its body and its tail have.
const SIDES: usize = 7;

/// A tree with a squirrel.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Home {
    seed: u64,
    /// The foot of the tree, on the ground, in Earth-centred metres.
    at: DVec3,
    /// The radius of its trunk at the foot, in metres, and how much less it is for each
    /// metre up.
    trunk: (f64, f64),
    /// How the ground rises to the east and to the north, as metres up for each metre along.
    rises: (f64, f64),
}

/// The squirrels round the eye.
#[derive(Debug, Default)]
pub(crate) struct Squirrels {
    homes: Vec<Home>,
    looked: Option<(DVec3, f64)>,
    /// When each that is in hiding was frightened, in seconds, and the compass direction
    /// from its tree to who did it, in radians.
    fled: BTreeMap<u64, (f64, f64)>,
    /// Where everyone near was at the last look, and when that was, in seconds.
    seen: (BTreeMap<NetId, DVec3>, f64),
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    count: usize,
}

/// The squirrel at a tree with its foot at a place and a trunk of a radius in metres that
/// gets so much less for each metre up, if it has one. `ground_m` gives the height of what one stands on.
fn home_at(
    foot: Geodetic,
    trunk: (f64, f64),
    ground_m: &dyn Fn(Geodetic) -> Option<f64>,
) -> Option<Home> {
    let whole = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
    let number = whole(foot.latitude_deg()) ^ whole(foot.longitude_deg()).rotate_left(32);
    let mut rng = SeededRng::new(number ^ SALT);
    if rng.next_f64() >= SHARE {
        return None;
    }
    let seed = rng.next_u64();
    let frame = LocalFrame::at(foot);
    let height = |east_m: f64, north_m: f64| {
        let over = Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)));
        ground_m(Geodetic {
            height_m: foot.height_m,
            ..over
        })
    };
    let middle_m = height(0.0, 0.0)?;
    let slope = |a: Option<f64>, b: Option<f64>| Some((a? - b?) / (2.0 * MEASURED_M));
    let rises = (
        slope(height(MEASURED_M, 0.0), height(-MEASURED_M, 0.0))?,
        slope(height(0.0, MEASURED_M), height(0.0, -MEASURED_M))?,
    );
    let is_near = (middle_m - foot.height_m).abs() < 1.0;
    (is_near && rises.0.hypot(rises.1) < STEEP_MOST).then(|| Home {
        seed,
        at: Geodetic {
            height_m: middle_m,
            ..foot
        }
        .to_ecef(),
        trunk,
        rises,
    })
}

/// The axes of a squirrel: the middle of its feet, ahead, up and to its right.
#[derive(Clone, Copy)]
struct Axes {
    at: Vec3,
    ahead: Vec3,
    up: Vec3,
    right: Vec3,
}

impl Axes {
    fn point(&self, ahead: f32, up: f32, right: f32) -> Vec3 {
        self.at + self.ahead * ahead + self.up * up + self.right * right
    }
}

fn push_corner(mesh: &mut MeshData, at: Vec3, normal: Vec3, [r, g, b]: [f32; 3]) {
    mesh.positions.push(at.to_array());
    mesh.normals.push(normal.to_array());
    mesh.colors.push([r, g, b, 1.0]);
}

/// Adds something round along a line of places: metres ahead and up, and how thick it is
/// there, so many times as wide. `paint` gives the colour at a place by its number and how
/// far up its side it is, -1 to 1.
fn push_round(
    mesh: &mut MeshData,
    axes: &Axes,
    line: &[(f32, f32, f32)],
    wide: f32,
    paint: impl Fn(usize, f32) -> [f32; 3],
) {
    let first = mesh.positions.len() as u32;
    let place = |number: usize| line.get(number).copied().unwrap_or_default();
    for (number, (ahead, up, thick_m)) in line.iter().enumerate() {
        let before = place(number.saturating_sub(1));
        let after = place((number + 1).min(line.len() - 1));
        let way = Vec3::new(after.0 - before.0, after.1 - before.1, 0.0).normalize_or(Vec3::X);
        for side in 0..SIDES {
            let (across, over) = (side as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
            let out = axes.ahead * (-way.y * over) + axes.up * (way.x * over) + axes.right * across;
            let at = axes.point(
                ahead - way.y * over * thick_m,
                up + way.x * over * thick_m,
                across * thick_m * wide,
            );
            let normal = out.normalize_or(axes.up);
            push_corner(mesh, at, normal, paint(number, over));
        }
    }
    let sides = SIDES as u32;
    for ring in 0..(line.len() as u32).saturating_sub(1) {
        for side in 0..sides {
            let (a, b) = (
                first + ring * sides + side,
                first + ring * sides + (side + 1) % sides,
            );
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, d, a, d, c]);
        }
    }
}

/// Adds a squirrel as it is, with its feet at `axes`, so much lighter or darker than most.
fn push_squirrel(mesh: &mut MeshData, axes: &Axes, animal: &Squirrel, shade: f32) {
    let (sits, stretched) = (animal.sits as f32, animal.stretched as f32);
    let is_on_trunk = animal.climbs_rad != 0.0;
    let paint = |color: [f32; 3]| color.map(|channel| channel * shade);
    // It sits up over its hind feet, and is longer and flatter in a bound.
    let (sin, cos) = (sits * 1.1).sin_cos();
    let hind = (-0.06_f32, 0.03_f32);
    let long = 1.0 + stretched * 0.16 * (1.0 - sits);
    let raised = |(ahead, up, thick_m): (f32, f32, f32)| {
        let (ahead, up) = (ahead * long - hind.0, up * (2.0 - long) - hind.1);
        (
            hind.0 + ahead * cos - up * sin,
            hind.1 + up * cos + ahead * sin,
            thick_m,
        )
    };
    let mut body = BODY.map(raised);
    // Its head stays level when it sits up.
    let [.., neck, brow, muzzle, nose] = &mut body;
    for (part, (ahead, up)) in [
        (brow, (0.026, 0.026)),
        (muzzle, (0.055, 0.016)),
        (nose, (0.076, 0.004)),
    ] {
        part.0 += (neck.0 + ahead - part.0) * sits;
        part.1 += (neck.1 + up - part.1) * sits;
    }
    push_round(mesh, axes, &body, 0.92, |_, over| {
        paint(if over < -0.35 { BELLY } else { BACK })
    });
    // Its tail stands over its back, and streams out behind when it runs or clings.
    let flat = if is_on_trunk {
        0.9
    } else {
        (stretched.max(0.0) * 0.8).min(0.8) * (1.0 - sits)
    };
    let flick = animal.flicks as f32 * 0.018;
    let root = raised((-0.105, 0.058, 0.0));
    let tail = TAIL.map(|(ahead, up, thick_m)| {
        let (back, over) = (ahead + 0.105, up - 0.058);
        let along = back.hypot(over);
        let (ahead, up) = (
            back + (-along * 1.35 - back) * flat,
            over * (1.0 - flat) + flick * along * 8.0,
        );
        (root.0 + ahead, root.1 + up, thick_m)
    });
    push_round(mesh, axes, &tail, 1.25, |number, over| {
        let is_edge = over.abs() < 0.5 || number + 2 > TAIL.len();
        paint(if is_edge { TAIL_EDGE } else { BACK })
    });
    let [.., _, brow, muzzle, _] = body;
    for side in [-1.0_f32, 1.0] {
        // An ear and an eye.
        let mut flat_piece = |corners: [Vec3; 3], color: [f32; 3]| {
            let first = mesh.positions.len() as u32;
            let [a, b, c] = corners;
            let normal = (b - a).cross(c - a).normalize_or(axes.up);
            for corner in corners {
                push_corner(mesh, corner, normal, color);
            }
            mesh.indices.extend([first, first + 1, first + 2]);
        };
        let ear = |ahead: f32, up: f32, out: f32| {
            axes.point(brow.0 + ahead, brow.1 + brow.2 + up, side * out)
        };
        flat_piece(
            [
                ear(0.01, -0.012, 0.006),
                ear(-0.016, -0.014, 0.03),
                ear(-0.008, 0.02, 0.02),
            ],
            paint(BACK),
        );
        let eye = |ahead: f32, up: f32| {
            let out = side * (brow.2 + muzzle.2) * 0.5 * 0.93;
            axes.point(
                (brow.0 + muzzle.0) * 0.5 + ahead,
                (brow.1 + muzzle.1) * 0.5 + up,
                out,
            )
        };
        flat_piece(
            [eye(-0.006, 0.004), eye(0.006, 0.004), eye(0.0, 0.014)],
            DARK,
        );
        // Its hind leg folds at the knee under a round thigh; it holds a nut before its mouth.
        let mut leg = |line: [(f32, f32, f32); 4], out_m: f32, color: [f32; 3]| {
            let beside = Axes {
                at: axes.at + axes.right * (side * out_m),
                ..*axes
            };
            push_round(mesh, &beside, &line, 0.75, |_, _| paint(color));
        };
        let bounds = stretched * 0.045 * (1.0 - sits);
        leg(
            [
                (-0.085, 0.075, 0.012),
                (-0.05, 0.055, 0.034),
                (-0.05 - bounds, 0.02, 0.014),
                (0.0 - bounds, 0.006, 0.006),
            ],
            0.034,
            BACK,
        );
        let shoulder = raised((0.055, 0.07, 0.0));
        let hand = (
            (0.085 + bounds) * (1.0 - sits) + (muzzle.0 + 0.014) * sits,
            0.006 * (1.0 - sits) + (muzzle.1 - 0.02) * sits,
        );
        let elbow = (
            shoulder.0 * 0.6 + hand.0 * 0.4,
            shoulder.1 * 0.4 + hand.1 * 0.6,
        );
        leg(
            [
                (shoulder.0, shoulder.1, 0.018),
                (elbow.0, elbow.1, 0.011),
                (hand.0, hand.1, 0.007),
                (hand.0 + 0.012, hand.1, 0.003),
            ],
            0.026 - sits * 0.012,
            BELLY,
        );
    }
    if sits > 0.5 {
        let nut = [
            (muzzle.0 + 0.018, muzzle.1 - 0.027, 0.002),
            (muzzle.0 + 0.024, muzzle.1 - 0.02, 0.011),
            (muzzle.0 + 0.03, muzzle.1 - 0.012, 0.002),
        ];
        push_round(mesh, axes, &nut, 1.0, |_, _| NUT);
    }
}

impl Squirrels {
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

    /// Takes in the trees with a crown round `eye`, each with the radius of its trunk in
    /// metres and how much less that is for each metre up, on ground as high as `ground_m` says.
    pub(crate) fn look(
        &mut self,
        eye: DVec3,
        seconds: f64,
        trees: Vec<(Geodetic, (f64, f64))>,
        ground_m: &dyn Fn(Geodetic) -> Option<f64>,
    ) {
        self.looked = Some((eye, seconds));
        let mut homes: Vec<Home> = trees
            .into_iter()
            .filter_map(|(foot, trunk)| home_at(foot, trunk, ground_m))
            .collect();
        homes.sort_by(|a, b| a.at.distance(eye).total_cmp(&b.at.distance(eye)));
        homes.truncate(MOST);
        self.homes = homes;
    }

    /// Has those run that someone comes at: `who` is where everyone near is.
    fn frighten(&mut self, seconds: f64, who: &[(NetId, DVec3)]) {
        self.fled
            .retain(|seed, (when, _)| (0.0..squirrel_hides_s(*seed)).contains(&(seconds - *when)));
        let passed_s = seconds - self.seen.1;
        for (id, at) in who {
            let went_m = self.seen.0.get(id).map_or(0.0, |last| last.distance(*at));
            let speed_m_s = if passed_s > 0.0 {
                went_m / passed_s
            } else {
                0.0
            };
            let shy_m = squirrel_shy_m(speed_m_s);
            for home in &self.homes {
                if home.at.distance(*at) > shy_m || self.fled.contains_key(&home.seed) {
                    continue;
                }
                let from = LocalFrame::at(Geodetic::from_ecef(home.at)).to_local(*at);
                self.fled
                    .insert(home.seed, (seconds, from.x.atan2(-from.z)));
            }
        }
        self.seen = (who.iter().copied().collect(), seconds);
    }

    /// Draws them as they are at `seconds` of the world's clock on a day like `day`, with
    /// the figures of `who` near.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        day: &Outdoors,
        seconds: f64,
        who: &[(NetId, DVec3)],
    ) {
        let render = ports.render.as_mut();
        self.clear(render);
        if !squirrels_are_out(day) || self.homes.is_empty() {
            return;
        }
        self.frighten(seconds, who);
        let Some(first) = self.homes.first() else {
            return;
        };
        let middle = LocalFrame::at(Geodetic::from_ecef(first.at));
        let mut mesh = MeshData::default();
        for home in &self.homes {
            let fled = self.fled.get(&home.seed);
            let fled = fled.map(|(when, from_rad)| (seconds - when, *from_rad));
            let (trunk_m, tapers) = home.trunk;
            let mut animal = squirrel(home.seed, trunk_m, seconds, fled);
            if animal.climbs_rad != 0.0 {
                let narrower = 1.0 - animal.at_m.1 * tapers / trunk_m;
                animal.at_m.0 *= narrower;
                animal.at_m.2 *= narrower;
            }
            let foot = middle.to_local(home.at).as_vec3();
            let shade = 0.75 + (home.seed % 64) as f32 / 64.0 * 0.6;
            push_squirrel(
                &mut mesh,
                &axes_of(&animal, home.rises, foot),
                &animal,
                shade,
            );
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
                self.count = self.homes.len();
            }
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }

    fn material(&mut self, render: &mut dyn RenderPort) -> Option<MaterialHandle> {
        if self.material.is_none() {
            self.material = render
                .create_material(MaterialDesc {
                    roughness: 0.95,
                    double_sided: true,
                    ..MaterialDesc::default()
                })
                .ok();
        }
        self.material
    }

    fn clear(&mut self, render: &mut dyn RenderPort) {
        self.count = 0;
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }
}

/// The axes of a squirrel whose tree has its foot at `foot`, on ground that rises so much to
/// the east and to the north.
fn axes_of(animal: &Squirrel, rises: (f64, f64), foot: Vec3) -> Axes {
    let (east, up, north) = animal.at_m;
    let slopes_m = if animal.climbs_rad == 0.0 {
        rises.0 * east + rises.1 * north
    } else {
        0.0
    };
    let (sin, cos) = (animal.heading_rad as f32).sin_cos();
    let (flat, right) = (Vec3::new(sin, 0.0, -cos), Vec3::new(cos, 0.0, sin));
    let (steep, level) = (animal.climbs_rad as f32).sin_cos();
    // On a trunk what is ahead of it is up or down, and its back is away from the trunk.
    let ahead = flat * level + Vec3::Y * steep;
    let back = if animal.climbs_rad == 0.0 {
        Vec3::Y
    } else {
        flat * -1.0 * steep.abs() + Vec3::Y * level
    };
    let right = if animal.climbs_rad < 0.0 {
        right * -1.0
    } else {
        right
    };
    Axes {
        at: foot + Vec3::new(east as f32, (up + slopes_m) as f32, -north as f32),
        ahead,
        up: back,
        right,
    }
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

    #[test]
    fn some_trees_have_a_squirrel_that_runs_up_when_someone_comes() {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.01, -118.49, 20.0));
        let trees: Vec<(Geodetic, (f64, f64))> = (0..200)
            .map(|number| {
                let at = frame.to_world(DVec3::new(f64::from(number) * 12.0, 0.0, 0.0));
                let foot = Geodetic {
                    height_m: 20.0,
                    ..Geodetic::from_ecef(at)
                };
                (foot, (0.2, 0.02))
            })
            .collect();
        let eye = trees[0].0.to_ecef();
        let mut ports = ClientPorts::null();
        let mut squirrels = Squirrels::default();
        squirrels.look(eye, 0.0, trees, &|_| Some(20.1));
        assert_eq!(squirrels.homes.len(), MOST);
        squirrels.update(&mut ports, &NOON, 0.0, &[]);
        assert_eq!(squirrels.count(), MOST);
        let home = squirrels.homes[0];
        let near = LocalFrame::at(Geodetic::from_ecef(home.at));
        let beside = |north_m: f64| near.to_world(DVec3::new(0.0, 0.0, -north_m));
        squirrels.update(&mut ports, &NOON, 0.1, &[(NetId(1), beside(5.0))]);
        assert!(squirrels.fled.is_empty());
        squirrels.update(&mut ports, &NOON, 1.0, &[(NetId(1), beside(1.8))]);
        let (_, from_rad) = squirrels.fled[&home.seed];
        assert!(from_rad.abs() < 1e-6, "it comes from the north: {from_rad}");
        let night = Outdoors {
            sun_rad: -0.4,
            ..NOON
        };
        squirrels.update(&mut ports, &night, 2.0, &[]);
        assert_eq!(squirrels.count(), 0);
    }

    #[test]
    fn a_squirrel_is_drawn_whole_on_the_ground_and_on_a_trunk() {
        let animal = |sits: f64, climbs_rad: f64| Squirrel {
            at_m: (0.0, 0.0, 0.0),
            heading_rad: 0.4,
            climbs_rad,
            sits,
            stretched: 0.3,
            flicks: 0.5,
        };
        let quarter = std::f64::consts::FRAC_PI_2;
        for (sits, climbs_rad, high) in [
            (0.0, 0.0, 0.2..0.38),
            (1.0, 0.0, 0.2..0.4),
            (0.0, quarter, 0.14..0.2),
            (0.0, -quarter, 0.2..0.45),
        ] {
            let animal = animal(sits, climbs_rad);
            let mut mesh = MeshData::default();
            let axes = axes_of(&animal, (0.0, 0.0), Vec3::ZERO);
            assert!(
                (axes.ahead.cross(axes.up) - axes.right).length() < 1e-5,
                "{animal:?}"
            );
            push_squirrel(&mut mesh, &axes, &animal, 1.0);
            assert!(mesh.validate().is_ok());
            let top = mesh
                .positions
                .iter()
                .map(|at| at[1])
                .fold(f32::MIN, f32::max);
            assert!(high.contains(&top), "{animal:?} reaches {top} m up");
        }
    }
}
