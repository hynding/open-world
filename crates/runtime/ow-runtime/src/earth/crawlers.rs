//! The crabs on the wet sand and on the floor of the sea, and the octopus.
//!
//! None of them is sent. Which squares of sand have one follows from where they are, and where
//! each is from the clock, so that players side by side see the same ones until somebody
//! frightens some: a crab runs sideways and digs itself in, and an octopus goes dark red and
//! shoots off in a cloud of ink.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, push_piece, show};
use crate::earth::seabed::{Home, Squares, homes, rises};
use crate::tube::{Ring, Tube, push_tube};
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, RenderPort};
use ow_session::{Appearance, NetId, Snapshot};
use ow_wildlife::{
    CRAB_SHY_M, Crab, OCTOPUS_SHY_M, Octopus, Scare, crab, crab_is_calm, ink, octopus,
    octopus_is_calm, octopus_may_flee,
};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

/// How far from the eye they are drawn, in metres, and how high over the sea it may be.
const SEEN_WITHIN_M: f64 = 20.0;
const SEEN_FROM_M: f64 = 12.0;
/// It is looked again who lives about once the eye has gone this far, in metres, and at least
/// this often, in seconds, for the ground may not have arrived.
const LOOKED_AFTER_M: f64 = 4.0;
const LOOKED_EVERY_S: f64 = 2.0;
/// The squares that have at most one of each, and the share that has. A crab may live on sand
/// that is over the still sea.
const CRABS: Squares = Squares {
    side_m: 4.5,
    share: 0.3,
    salt: 0x6372_6162,
    within_m: SEEN_WITHIN_M,
};
const CRAB_DEPTH_M: (f64, f64) = (-0.7, 14.0);
const OCTOPUSES: Squares = Squares {
    side_m: 15.0,
    share: 0.3,
    salt: 0x6f63_746f,
    within_m: SEEN_WITHIN_M,
};
const OCTOPUS_DEPTH_M: (f64, f64) = (2.0, 22.0);
/// Whoever goes slower than this frightens nobody, in metres per second.
const STANDS_M_S: f64 = 0.25;
/// How wide the shell of a crab is on the sand and on the sea floor, from and to, in metres.
const SHORE_CRAB_M: (f64, f64) = (0.07, 0.11);
const ROCK_CRAB_M: (f64, f64) = (0.09, 0.16);
/// How long an octopus is from its head to the back of its mantle, in metres.
const OCTOPUS_M: (f64, f64) = (0.13, 0.21);

/// A colour: linear red, green and blue.
type Color = [f32; 3];
/// The shells of crabs: green and black, purple, and the brick red of the rock crab.
const SHELLS: [Color; 3] = [
    [0.06, 0.085, 0.045],
    [0.13, 0.05, 0.07],
    [0.42, 0.11, 0.045],
];
const STRIPES: Color = [0.27, 0.29, 0.17];
const UNDER: Color = [0.55, 0.45, 0.3];
const EYE: Color = [0.006, 0.006, 0.007];
/// An octopus at rest, like the sand it is on with darker blotches, and one that is frightened.
const AT_REST: [Color; 2] = [[0.48, 0.35, 0.22], [0.2, 0.125, 0.075]];
const FRIGHTENED: Color = [0.34, 0.045, 0.028];
/// The blue ring under each of its eyes.
const FALSE_EYE: Color = [0.03, 0.12, 0.42];
const INK: Color = [0.012, 0.009, 0.01];

/// How something lies: where its middle is, and the ways ahead, up and to the right, each as
/// long as it is large.
#[derive(Debug, Clone, Copy)]
struct Axes {
    at: Vec3,
    ahead: Vec3,
    up: Vec3,
    right: Vec3,
}

impl Axes {
    /// On ground that rises so much a metre to the east and to the north.
    fn on(at: Vec3, heading_rad: f64, (up_east, up_north): (f64, f64), large_m: f64) -> Self {
        let up = Vec3::new(-up_east as f32, 1.0, up_north as f32).normalize_or(Vec3::Y);
        let (sin, cos) = (heading_rad as f32).sin_cos();
        let ahead = Vec3::new(sin, 0.0, -cos);
        let ahead = (ahead - up * ahead.dot(up)).normalize_or(ahead);
        let large = large_m as f32;
        Self {
            at,
            ahead: ahead * large,
            up: up * large,
            right: ahead.cross(up) * large,
        }
    }

    /// A place so far to the right, up and ahead.
    fn place(&self, (right, up, ahead): (f32, f32, f32)) -> Vec3 {
        self.at + self.right * right + self.up * up + self.ahead * ahead
    }
}

/// Where everyone is who may frighten one that is drawn round `eye`.
pub(super) fn who_is_near(snapshot: &Snapshot, eye: DVec3) -> Vec<(NetId, DVec3)> {
    let figures = snapshot.entities.iter().filter(|entity| {
        matches!(entity.appearance, Appearance::Figure { .. })
            && entity.transform.translation.distance(eye) < SEEN_WITHIN_M + OCTOPUS_SHY_M
    });
    figures
        .map(|entity| (entity.id, entity.transform.translation))
        .collect()
}

/// What lives on the ground at the edge of the sea and under it, round the eye.
#[derive(Debug, Default)]
pub(crate) struct Crawlers {
    crabs: Vec<Home>,
    octopuses: Vec<Home>,
    looked: Option<(DVec3, f64)>,
    /// What frightened each that has not forgotten it.
    scares: BTreeMap<u64, Scare>,
    /// Where everyone near was at the last look, and when that was, in seconds.
    seen: (BTreeMap<NetId, DVec3>, f64),
    materials: Option<(MaterialHandle, MaterialHandle)>,
    drawn: Option<Drawn>,
    ink: Option<Drawn>,
    count: usize,
    /// Where crabs took fright of late, in Earth-centred metres.
    fled: Vec<DVec3>,
}

impl Crawlers {
    /// How many are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Where crabs took fright since this was last asked, in Earth-centred metres.
    pub(crate) fn take_fled(&mut self) -> Vec<DVec3> {
        std::mem::take(&mut self.fled)
    }

    /// Draws them round `eye` at `seconds` of the world's clock, in a sea that stands at
    /// `level_m`. `who` is where everyone near is.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (seconds, level_m): (f64, f64),
        who: &[(NetId, DVec3)],
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        erase(render, &mut self.drawn);
        erase(render, &mut self.ink);
        self.count = 0;
        let place = Geodetic::from_ecef(eye);
        if place.height_m - level_m > SEEN_FROM_M {
            self.looked = None;
            self.crabs.clear();
            self.octopuses.clear();
            self.scares.clear();
            return;
        }
        let looks = self.looked.is_none_or(|(from, at_s)| {
            from.distance(eye) > LOOKED_AFTER_M
                || !(0.0..LOOKED_EVERY_S).contains(&(seconds - at_s))
        });
        if looks {
            self.looked = Some((eye, seconds));
            self.crabs = homes(place, CRABS, (level_m, CRAB_DEPTH_M), ground_m);
            self.octopuses = homes(place, OCTOPUSES, (level_m, OCTOPUS_DEPTH_M), ground_m);
        }
        let moving = self.movers(who, seconds);
        if self.crabs.is_empty() && self.octopuses.is_empty() {
            return;
        }
        let frame = LocalFrame::at(Geodetic {
            height_m: level_m,
            ..place
        });
        let mut mesh = MeshData::default();
        let mut clouds = MeshData::default();
        let eye_at = frame.to_local(eye);
        for home in &self.crabs {
            let middle = frame.to_local(home.at.to_ecef());
            if middle.distance(eye_at) > SEEN_WITHIN_M {
                continue;
            }
            let scare = self.scares.get(&home.seed).copied();
            let scare = scare.filter(|scare| !crab_is_calm(scare, seconds));
            let now = crab(home.seed, seconds, scare.as_ref());
            let was_calm = scare.is_none();
            let scare = frightened(
                (now.at_m, middle),
                (CRAB_SHY_M, false),
                scare,
                seconds,
                &moving,
                &frame,
            );
            keep(&mut self.scares, home.seed, scare);
            let is_shore = home.at.height_m > level_m - 0.8;
            if was_calm && scare.is_some() && is_shore && now.sunk < 1.0 {
                self.fled.push(home.at.to_ecef());
            }
            if now.sunk < 1.0
                && let Some(at) = on_the_floor(home, now.at_m, &frame, ground_m)
            {
                push_crab(
                    &mut mesh,
                    at,
                    rises(home.at, ground_m),
                    &now,
                    home.seed,
                    is_shore,
                );
                self.count += 1;
            }
        }
        for home in &self.octopuses {
            let middle = frame.to_local(home.at.to_ecef());
            if middle.distance(eye_at) > SEEN_WITHIN_M {
                continue;
            }
            let scare = self.scares.get(&home.seed).copied();
            let scare = scare.filter(|scare| !octopus_is_calm(scare, seconds));
            let now = octopus(home.seed, seconds, scare.as_ref());
            let again = scare.is_some_and(|scare| octopus_may_flee(&scare, seconds));
            let how = (OCTOPUS_SHY_M, again);
            let place = (now.at_m, middle);
            let next = frightened(place, how, scare, seconds, &moving, &frame);
            keep(&mut self.scares, home.seed, next);
            let Some(at) = on_the_floor(home, now.at_m, &frame, ground_m) else {
                continue;
            };
            let slope = if now.over_m > 0.0 {
                (0.0, 0.0)
            } else {
                rises(home.at, ground_m)
            };
            push_octopus(&mut mesh, at, slope, &now, (home.seed, seconds));
            self.count += 1;
            if let (Some(ago_s), Some(scare)) = (now.inked_s, scare)
                && let Some(at) = on_the_floor(home, scare.from_m, &frame, ground_m)
            {
                push_ink(&mut clouds, at, ago_s, home.seed);
            }
        }
        if let Some((skin, cloud)) = self.materials_in(render) {
            self.drawn = show(render, mesh, skin, &frame);
            self.ink = show(render, clouds, cloud, &frame);
        }
    }

    /// Where those of `who` are that have gone on since the last look.
    fn movers(&mut self, who: &[(NetId, DVec3)], seconds: f64) -> Vec<DVec3> {
        let passed_s = seconds - self.seen.1;
        let moves = |(id, at): &(NetId, DVec3)| {
            let went_m = self.seen.0.get(id)?.distance(*at);
            (passed_s > 0.0 && went_m / passed_s > STANDS_M_S).then_some(*at)
        };
        let moving = who.iter().filter_map(moves).collect();
        self.seen = (who.iter().copied().collect(), seconds);
        moving
    }

    fn materials_in(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Option<(MaterialHandle, MaterialHandle)> {
        if self.materials.is_none() {
            let skin = MaterialDesc {
                roughness: 0.38,
                double_sided: true,
                ..MaterialDesc::default()
            };
            let cloud = MaterialDesc {
                roughness: 1.0,
                alpha_blend: true,
                ..MaterialDesc::default()
            };
            let skin = render.create_material(skin).ok()?;
            let cloud = render.create_material(cloud).ok()?;
            self.materials = Some((skin, cloud));
        }
        self.materials
    }
}

fn keep(scares: &mut BTreeMap<u64, Scare>, seed: u64, scare: Option<Scare>) {
    match scare {
        Some(scare) => {
            scares.insert(seed, scare);
        }
        None => {
            scares.remove(&seed);
        }
    }
}

/// What one that is so far east and north of `middle` is frightened by from now on: by whoever
/// of those who move comes nearer than `shy_m` metres. One that has fled already does not flee
/// anew unless it may do so `again`.
fn frightened(
    (at_m, middle): ((f64, f64), DVec3),
    (shy_m, again): (f64, bool),
    scare: Option<Scare>,
    seconds: f64,
    moving: &[DVec3],
    frame: &LocalFrame,
) -> Option<Scare> {
    let at = middle + DVec3::new(at_m.0, 0.0, -at_m.1);
    let from = moving
        .iter()
        .map(|one| at - frame.to_local(*one))
        .filter(|off| off.x.hypot(off.z) < shy_m && off.y.abs() < shy_m)
        .min_by(|a, b| a.length().total_cmp(&b.length()));
    let Some(from) = from else {
        return scare;
    };
    match scare {
        Some(scare) if !again => Some(Scare {
            last_s: seconds,
            ..scare
        }),
        _ => Some(Scare {
            since_s: seconds,
            last_s: seconds,
            from_m: at_m,
            away_rad: from.x.atan2(-from.z),
        }),
    }
}

/// The ground so far east and north of a home, with Y up.
fn on_the_floor(
    home: &Home,
    (east_m, north_m): (f64, f64),
    frame: &LocalFrame,
    ground_m: GroundM<'_>,
) -> Option<Vec3> {
    let narrow = home.at.latitude_rad.cos().max(0.01);
    let latitude = home.at.latitude_rad + north_m / MEAN_RADIUS_M;
    let longitude = home.at.longitude_rad + east_m / (MEAN_RADIUS_M * narrow);
    let height_m = ground_m(latitude, longitude)?;
    let at = Geodetic::new(latitude, longitude, height_m).to_ecef();
    Some(frame.to_local(at).as_vec3())
}

fn mixed(from: Color, to: Color, share: f32) -> Color {
    std::array::from_fn(|at| from[at] + (to[at] - from[at]) * share.clamp(0.0, 1.0))
}

fn opaque([r, g, b]: Color) -> [f32; 4] {
    [r, g, b, 1.0]
}

/// Adds a piece that faces the same side as `out`.
fn push_facing(mesh: &mut MeshData, corners: [Vec3; 4], out: Vec3, colors: [Color; 4]) {
    let [a, b, c, d] = corners;
    let normal = (c - a).cross(d - b).normalize_or(Vec3::Y);
    let [first, second, third, fourth] = colors.map(opaque);
    if normal.dot(out) >= 0.0 {
        push_piece(mesh, corners, normal, [first, second, third, fourth]);
    } else {
        push_piece(
            mesh,
            [a, d, c, b],
            normal * -1.0,
            [first, fourth, third, second],
        );
    }
}

/// Adds a limb of a crab from one joint to the next, flat like a blade and thin to its end.
fn push_blade(mesh: &mut MeshData, from: Vec3, to: Vec3, wide: (f32, f32), up: Vec3, color: Color) {
    let way = (to - from).normalize_or(Vec3::X);
    let aside = way.cross(up).normalize_or(Vec3::Z);
    let over = aside.cross(way);
    let ridge = |at: Vec3, half: f32| {
        [
            at - aside * half,
            at + over * (half * 0.9),
            at + aside * half,
        ]
    };
    let (near, far) = (ridge(from, wide.0), ridge(to, wide.1));
    let pale = mixed(color, UNDER, 0.25);
    for (one, out) in [(0, over - aside), (1, over + aside)] {
        push_facing(
            mesh,
            [near[one], near[one + 1], far[one + 1], far[one]],
            out,
            [color, color, pale, pale],
        );
    }
    push_facing(
        mesh,
        [near[0], far[0], far[2], near[2]],
        over * -1.0,
        [UNDER; 4],
    );
}

/// The edge of the shell of a crab from the middle of its front to the middle of its back, on
/// its right side: how far out and how far ahead, as shares of its width.
const SHELL: [(f32, f32); 7] = [
    (0.0, 0.34),
    (0.2, 0.35),
    (0.42, 0.24),
    (0.5, 0.08),
    (0.42, -0.14),
    (0.22, -0.32),
    (0.0, -0.36),
];

/// Adds a crab whose feet are on the ground at `at`.
fn push_crab(
    mesh: &mut MeshData,
    at: Vec3,
    slope: (f64, f64),
    now: &Crab,
    seed: u64,
    is_shore: bool,
) {
    let mut own = SeededRng::new(seed).fork(0x7368);
    let (sizes, kinds) = if is_shore {
        (SHORE_CRAB_M, 0..2)
    } else {
        (ROCK_CRAB_M, 1..3)
    };
    let wide_m = own.range(sizes.0, sizes.1);
    let shell = SHELLS[kinds.start + own.index(kinds.len())];
    let mut axes = Axes::on(at, now.heading_rad, slope, wide_m);
    // It goes down into the sand as it digs, a little from side to side.
    let sunk = now.sunk as f32;
    let digs = (sunk * 24.0).sin() * f32::from(u8::from(sunk > 0.0)) * 0.05;
    axes.at = axes.place((digs, -0.85 * sunk, 0.0));
    let up = axes.up.normalize_or(Vec3::Y);
    let bobs = if now.is_running {
        (now.steps as f32 * TAU).sin() * 0.025
    } else {
        0.0
    };
    let high = 0.23 + bobs;
    // The shell: a low dome with light stripes across it, and its underside.
    let edge = |index: usize, side: f32| {
        let (out, ahead) = SHELL[index];
        (out * side, ahead)
    };
    let striped = |ahead: f32| {
        let stripe = (ahead * 34.0).sin().max(0.0).powi(3);
        mixed(shell, STRIPES, if is_shore { stripe } else { stripe * 0.2 })
    };
    for side in [1.0, -1.0] {
        for index in 0..SHELL.len() - 1 {
            let (one, next) = (edge(index, side), edge(index + 1, side));
            let ring = |(out, ahead): (f32, f32), share: f32, over: f32| {
                axes.place((out * share, high + over, ahead * share))
            };
            let (rim, shoulder, top) = ((1.0, 0.0), (0.72, 0.13), (0.0, 0.19));
            let faces = up + (ring(one, 1.0, 0.0) - axes.place((0.0, high, 0.0))) * 0.2;
            let tone = |(_, ahead): (f32, f32), share: f32| striped(ahead * share);
            push_facing(
                mesh,
                [
                    ring(one, rim.0, rim.1),
                    ring(next, rim.0, rim.1),
                    ring(next, shoulder.0, shoulder.1),
                    ring(one, shoulder.0, shoulder.1),
                ],
                faces,
                [
                    mixed(shell, STRIPES, 0.35),
                    mixed(shell, STRIPES, 0.35),
                    tone(next, 0.72),
                    tone(one, 0.72),
                ],
            );
            push_facing(
                mesh,
                [
                    ring(one, shoulder.0, shoulder.1),
                    ring(next, shoulder.0, shoulder.1),
                    ring(next, top.0, top.1),
                    ring(one, top.0, top.1),
                ],
                up,
                [tone(one, 0.72), tone(next, 0.72), shell, shell],
            );
            push_facing(
                mesh,
                [
                    ring(one, 1.0, 0.0),
                    ring(next, 1.0, 0.0),
                    ring(next, 0.5, -0.12),
                    ring(one, 0.5, -0.12),
                ],
                up * -1.0,
                [UNDER; 4],
            );
        }
        // Eyes on short stalks at the front.
        let stalk = axes.place((0.17 * side, high + 0.03, 0.34));
        let eye = axes.place((0.18 * side, high + 0.13, 0.38));
        let large = axes.up.length();
        push_blade(
            mesh,
            stalk,
            eye,
            (0.02 * large, 0.03 * large),
            axes.ahead,
            EYE,
        );
        // Four walking legs, which step by turns: the first with the third on this side, as the
        // second with the fourth on the other.
        for leg in 0..4_u8 {
            let along = 0.17 - f32::from(leg) * 0.13;
            let turn =
                now.steps as f32 + f32::from(leg) * 0.5 + if side > 0.0 { 0.0 } else { 0.25 };
            let (swing, lift) = if now.is_running {
                (
                    (turn * TAU).cos() * 0.17,
                    (turn * TAU).sin().max(0.0) * 0.16,
                )
            } else {
                (0.0, 0.0)
            };
            let splay = along * 1.55;
            let hip = axes.place((0.4 * side, high - 0.04, along));
            let knee = axes.place(((0.76 + swing * 0.5) * side, high + 0.07 + lift, splay));
            let shin = axes.place(((1.04 + swing) * side, high * 0.6 + lift, splay * 1.25));
            let foot = axes.place(((1.2 + swing) * side, lift, splay * 1.35));
            let thick = |share: f32| share * large;
            push_blade(mesh, hip, knee, (thick(0.06), thick(0.068)), up, shell);
            push_blade(mesh, knee, shin, (thick(0.06), thick(0.036)), up, shell);
            push_blade(mesh, shin, foot, (thick(0.036), thick(0.008)), up, shell);
        }
        // A claw, folded before its mouth, and up at it as it eats.
        let raised = if side > 0.0 { now.claws.1 } else { now.claws.0 } as f32;
        let shoulder = axes.place((0.33 * side, high - 0.02, 0.26));
        let elbow = axes.place((0.6 * side, high + 0.02 + 0.08 * raised, 0.42));
        let wrist = axes.place((
            (0.44 - 0.14 * raised) * side,
            high - 0.08 + 0.2 * raised,
            0.62 - 0.08 * raised,
        ));
        let tip = |over: f32| {
            axes.place((
                (0.14 - 0.06 * raised) * side,
                high - 0.12 + 0.24 * raised + over,
                0.68 - 0.2 * raised,
            ))
        };
        let red = mixed(shell, [0.3, 0.07, 0.035], 0.55);
        let thick = |share: f32| share * large;
        push_blade(
            mesh,
            shoulder,
            elbow,
            (thick(0.06), thick(0.075)),
            up,
            shell,
        );
        push_blade(mesh, elbow, wrist, (thick(0.095), thick(0.14)), up, red);
        push_blade(mesh, wrist, tip(0.07), (thick(0.12), thick(0.014)), up, red);
        push_blade(
            mesh,
            wrist,
            tip(-0.05),
            (thick(0.08), thick(0.01)),
            up,
            UNDER,
        );
    }
}

/// The mantle and head of an octopus from the back to the front, as shares of how long it is:
/// how high the middle of a ring is, how far behind the middle, and half its width and depth.
const MANTLE: [Ring; 8] = [
    (0.34, 0.86, 0.06, 0.05),
    (0.36, 0.78, 0.19, 0.16),
    (0.37, 0.6, 0.29, 0.25),
    (0.34, 0.38, 0.31, 0.27),
    (0.29, 0.18, 0.24, 0.21),
    (0.27, 0.04, 0.19, 0.17),
    (0.25, -0.12, 0.22, 0.18),
    (0.16, -0.28, 0.17, 0.12),
];
const ARMS: u8 = 8;
const ARM_RINGS: u8 = 11;
const ARM_SIDES: u8 = 6;

/// Adds an octopus on or over the ground at `at`.
fn push_octopus(
    mesh: &mut MeshData,
    at: Vec3,
    slope: (f64, f64),
    now: &Octopus,
    (seed, seconds): (u64, f64),
) {
    let mut own = SeededRng::new(seed).fork(0x6f63);
    let long_m = own.range(OCTOPUS_M.0, OCTOPUS_M.1);
    let from = own.range(0.0, 1.0) as f32;
    let axes = Axes::on(
        at + Vec3::Y * now.over_m as f32,
        now.heading_rad,
        slope,
        long_m,
    );
    let large = long_m as f32;
    let clock = (seconds.rem_euclid(600.0)) as f32;
    let (jets, flush) = (now.jets as f32, now.flush as f32);
    // The skin is sand with blotches at rest, and red all over when it is frightened.
    let skin = |place: Vec3| {
        let blotch = ((place.x * 9.0 + from * 7.0).sin() * (place.z * 11.0).sin()
            + (place.y * 17.0 + place.x * 5.0).sin() * 0.6)
            * 0.7;
        let rest = mixed(AT_REST[0], AT_REST[1], blotch.clamp(0.0, 1.0));
        opaque(mixed(rest, FRIGHTENED, flush))
    };
    let world = |mesh: &mut MeshData, first: usize| {
        let turned = |way: [f32; 3]| axes.right * way[0] + axes.up * way[1] - axes.ahead * way[2];
        for index in first..mesh.positions.len() {
            mesh.positions[index] = (axes.at + turned(mesh.positions[index])).to_array();
            mesh.normals[index] = turned(mesh.normals[index]).normalize_or(Vec3::Y).to_array();
        }
    };
    let first = mesh.positions.len();
    // It breathes, and draws its mantle together as it shoots off.
    let breath = 1.0 + 0.06 * (clock * 1.9 + from * TAU).sin() - 0.18 * jets;
    let mantle = MANTLE.map(|(high, behind, wide, deep)| {
        let swells = if behind > 0.1 { breath } else { 1.0 };
        (high, behind, wide * swells, deep * swells)
    });
    let tube = Tube {
        rings: &mantle,
        sides: 14,
        moved: Vec3::ZERO,
    };
    push_tube(mesh, tube, |place, _| skin(place));
    for side in [1.0, -1.0] {
        // Eyes that stand out at the top of its head, and a blue ring under each.
        for (place, wide, color) in [
            (Vec3::new(0.13 * side, 0.41, -0.08), 0.062, None),
            (Vec3::new(0.172 * side, 0.43, -0.08), 0.034, Some(EYE)),
            (Vec3::new(0.205 * side, 0.25, -0.13), 0.036, Some(FALSE_EYE)),
        ] {
            let rings = [
                (place.y, place.z - wide * 0.8, wide * 0.5, wide * 0.5),
                (place.y, place.z, wide, wide),
                (place.y, place.z + wide * 0.8, wide * 0.5, wide * 0.5),
            ];
            let ball = Tube {
                rings: &rings,
                sides: 8,
                moved: Vec3::X * place.x,
            };
            push_tube(mesh, ball, |place, _| color.map_or(skin(place), opaque));
        }
    }
    world(mesh, first);
    for arm in 0..ARMS {
        let turn = (f32::from(arm) + 0.5) / f32::from(ARMS);
        let bends = own.range(0.0, 1.0) as f32;
        push_arm(mesh, &axes, (turn, bends, clock), (jets, large), &skin);
    }
}

/// Adds an arm of an octopus that leaves its head at `turn` of the way round from behind on its
/// left: spread and curling over the ground, or trailing with the others as it `jets`.
fn push_arm(
    mesh: &mut MeshData,
    axes: &Axes,
    (turn, bends, clock): (f32, f32, f32),
    (jets, large): (f32, f32),
    skin: &impl Fn(Vec3) -> [f32; 4],
) {
    let (sin, cos) = ((turn - 0.5) * TAU * 0.82).sin_cos();
    let place = |share: f32| {
        // It bends one way and then the other, more towards its tip, and slowly changes.
        let wave = (share * 4.4 + bends * TAU + clock * 0.42).sin();
        let bent = share * share * (0.55 * wave + 0.6 * (bends - 0.5));
        let out = 0.12 + share * 1.65 * (1.0 - 0.22 * share);
        let level = (0.17 - share * 0.5).max(0.0) + 0.045 * (1.0 - share);
        let tip_up = 0.09 * share.powi(3) * (clock * 0.6 + bends * 9.0).sin().max(0.0);
        let spread = Vec3::new(
            sin * out + cos * bent,
            level + tip_up,
            -(cos * out - sin * bent) - 0.12,
        );
        let trails = Vec3::new(
            sin * 0.11 * (1.0 - share * 0.5),
            0.2 + 0.05 * cos,
            -0.2 - share * 1.9,
        );
        spread + (trails - spread) * jets
    };
    let first = mesh.positions.len() as u32;
    for ring in 0..ARM_RINGS {
        let share = f32::from(ring) / f32::from(ARM_RINGS - 1);
        let middle = place(share);
        let way = (place(share + 0.02) - place(share - 0.02)).normalize_or(Vec3::X);
        let aside = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let over = aside.cross(way);
        let half = 0.085 * (1.0 - share).powf(0.8) + 0.008;
        for corner in 0..ARM_SIDES {
            let (up, right) = (f32::from(corner) / f32::from(ARM_SIDES) * TAU).sin_cos();
            let out = aside * right + over * up;
            let own = middle + out * half + Vec3::Y * half * 0.6;
            let turned = |way: Vec3| axes.right * way.x + axes.up * way.y - axes.ahead * way.z;
            mesh.positions.push((axes.at + turned(own)).to_array());
            mesh.normals.push(
                (turned(out) * (1.0 / large))
                    .normalize_or(Vec3::Y)
                    .to_array(),
            );
            // Its suckers are pale.
            let color = skin(own);
            let [r, g, b, _] = color;
            let under = mixed([r, g, b], UNDER, if up < -0.5 { 0.6 } else { 0.0 });
            mesh.colors.push(opaque(under));
        }
    }
    let sides = u32::from(ARM_SIDES);
    for ring in 0..u32::from(ARM_RINGS) - 1 {
        for corner in 0..sides {
            let next = (corner + 1) % sides;
            let (a, b) = (first + ring * sides + corner, first + ring * sides + next);
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
}

/// Adds the ink an octopus left at a place so many seconds ago: puffs that spread and thin.
fn push_ink(mesh: &mut MeshData, at: Vec3, ago_s: f64, seed: u64) {
    const PUFFS: usize = 5;
    let (wide_m, hides) = ink(ago_s);
    let mut own = SeededRng::new(seed).fork(0x696e);
    for _ in 0..PUFFS {
        let aside = Vec3::new(
            own.range(-1.0, 1.0) as f32,
            own.range(0.0, 1.0) as f32,
            own.range(-1.0, 1.0) as f32,
        );
        let wide = (wide_m * own.range(0.45, 0.8)) as f32;
        let middle = at + aside * (wide_m as f32 * 0.6) + Vec3::Y * (0.12 + wide * 0.5);
        let rings: [Ring; 7] = std::array::from_fn(|ring| {
            let (sin, cos) = ((ring as f32 + 0.35) / 6.7 * TAU * 0.5).sin_cos();
            (0.0, -cos * wide, sin * wide, sin * wide * 0.85)
        });
        let tube = Tube {
            rings: &rings,
            sides: 10,
            moved: middle,
        };
        let [r, g, b] = INK;
        push_tube(mesh, tube, |_, _| [r, g, b, (hides * 0.55) as f32]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECONDS: f64 = 1_000.0;

    /// The life round an eye that goes along a shore whose ground is so high, with somebody
    /// beside it or nobody.
    fn along(ground_m: f64, eye_m: f64) -> usize {
        let mut ports = ClientPorts::null();
        let mut life = Crawlers::default();
        (0..30)
            .map(|step| {
                let eye = Geodetic::from_degrees(34.0, -118.52 - f64::from(step) * 4e-4, eye_m);
                let ground = |_, _| Some(ground_m);
                life.update(&mut ports, eye.to_ecef(), (SECONDS, 0.0), &[], &ground);
                life.count()
            })
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn they_live_on_the_wet_sand_and_under_water_and_nowhere_else() {
        assert!((5..60).contains(&along(0.3, 2.0)), "{}", along(0.3, 2.0));
        assert!((5..60).contains(&along(-6.0, -4.0)));
        assert_eq!(along(4.0, 6.0), 0, "up the beach");
        assert_eq!(along(-60.0, -4.0), 0, "far out");
        assert_eq!(along(0.3, 40.0), 0, "from high up");
    }

    #[test]
    fn a_crab_hides_from_somebody_who_comes_and_not_from_one_who_stands() {
        let mut ports = ClientPorts::null();
        let mut life = Crawlers::default();
        let eye = Geodetic::from_degrees(34.0, -118.52, 1.5).to_ecef();
        let ground = |_, _| Some(0.3);
        life.update(&mut ports, eye, (SECONDS, 0.0), &[], &ground);
        let home = life.crabs[0];
        let eye = home.at.to_ecef();
        let near = |east_m: f64| {
            let at = LocalFrame::at(home.at);
            vec![(NetId(1), at.to_world(DVec3::new(east_m, 1.0, 0.0)))]
        };
        for tick in 0..60 {
            let now = SECONDS + f64::from(tick) * 0.1;
            life.update(&mut ports, eye, (now, 0.0), &near(1.0), &ground);
        }
        assert!(!life.scares.contains_key(&home.seed));
        for tick in 0..30 {
            let now = SECONDS + 6.0 + f64::from(tick) * 0.1;
            let who = near(1.0 + f64::from(tick) * 0.1);
            life.update(&mut ports, eye, (now, 0.0), &who, &ground);
        }
        let scare = life.scares[&home.seed];
        assert_eq!(crab(home.seed, SECONDS + 9.0, Some(&scare)).sunk, 1.0);
    }

    #[test]
    fn each_is_whole_and_as_large_as_it_should_be() {
        let mut mesh = MeshData::default();
        let still = crab(4, SECONDS, None);
        push_crab(&mut mesh, Vec3::ZERO, (0.0, 0.0), &still, 4, true);
        assert_eq!(mesh.validate(), Ok(()));
        let reach = |mesh: &MeshData, axis: usize| {
            let all = mesh.positions.iter().map(|at| at[axis]);
            let least = all.clone().fold(f32::MAX, f32::min);
            (least, all.fold(f32::MIN, f32::max))
        };
        let (low, high) = reach(&mesh, 1);
        assert!(
            low.abs() < 0.004 && (0.02..0.08).contains(&high),
            "{low} {high}"
        );
        let mut mesh = MeshData::default();
        let still = octopus(4, SECONDS, None);
        push_octopus(&mut mesh, Vec3::ZERO, (0.0, 0.0), &still, (4, SECONDS));
        assert_eq!(mesh.validate(), Ok(()));
        let ((west, east), (low, high)) = (reach(&mesh, 0), reach(&mesh, 1));
        assert!((0.25..0.9).contains(&(east - west)), "{west} {east}");
        assert!(low > -0.03 && high < 0.2, "{low} {high}");
        let mut mesh = MeshData::default();
        push_ink(&mut mesh, Vec3::ZERO, 2.0, 4);
        assert_eq!(mesh.validate(), Ok(()));
    }
}
