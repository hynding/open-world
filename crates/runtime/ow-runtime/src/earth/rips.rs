//! Rip currents as they are seen: streaks of foam that run out to sea through the breakers, and
//! the sign a lifeguard puts on the sand before a strong one.
//!
//! Where they are, how fast they run and that they go by the tide is what the server has
//! swimmers carried by (`ow_ocean::RipRules`), so nothing of it is sent. The sandy water of one
//! is part of the sea's surface itself: see [`murk`].

use crate::ClientPorts;
use crate::client::SeaLaws;
use crate::earth::kelp::{Drawn, GroundM, erase, show};
use crate::earth::swash::is_open;
use crate::primitives::push_box;
use crate::sea::{patch_m, sea_map, swell_trains, waves};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Quat, SeededRng, Vec3};
use ow_ocean::{Ocean, RipRules, SwellTrain, TideNow};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, SeaDesc};
use std::f64::consts::TAU;

/// How far along the beach from the eye rips are drawn, in metres, how many at most, and from
/// how high over the sea none are.
const SEEN_WITHIN_M: f64 = 260.0;
const MOST: usize = 3;
const SEEN_FROM_M: f64 = 160.0;
/// The slowest one that is seen, in metres per second, and the one that has all its foam and
/// sand, and the least share of its foam that one has.
const SEEN_M_S: (f64, f64) = (0.4, 1.2);
const LEAST_FOAM: f64 = 0.12;
/// How far out from the eye and toward the land the water's edge is looked for, in metres, and
/// in what steps.
const LOOKED_M: f64 = 420.0;
const STEP_M: f64 = 4.0;
/// How far off a rip is heard, and how far out from the edge of the sea it is loudest, where it
/// runs against the waves, in metres.
const HEARD_WITHIN_M: f64 = 90.0;
const HEARD_OUT_M: f64 = 60.0;
/// The depths between which foam is on the way out, in metres.
const FOAM_DEPTH_M: (f64, f64) = (0.5, 6.5);
/// The ways out are looked for again once the eye has gone so far, in metres, the sea has risen
/// or fallen so far, in metres, or so long after nothing was found, in seconds.
const LOOKED_AFTER_M: f64 = 30.0;
const LOOKED_AFTER_TIDE_M: f64 = 0.1;
const LOOKED_EVERY_S: f64 = 2.0;
/// How many flecks a rip has at its strongest, how long each lasts, in seconds, and how long
/// and how wide it is from its middle to its edge, in metres.
const FLECKS: usize = 1_100;
const LASTS_S: (f64, f64) = (9.0, 24.0);
const LONG_M: (f64, f64) = (0.06, 0.3);
const WIDE_SHARE: f64 = 0.34;
/// How many lines the foam gathers in, and how far from the middle of one it lies, as shares of
/// half the width of a rip.
const LINES: usize = 5;
const OFF_LINE: f64 = 0.07;
/// How far to the side the foam goes past the breakers, where the water spreads, as a share of
/// how far out it runs.
const SPREADS: f64 = 0.45;
/// How far over the water a fleck lies, in metres, and how much nearer than it is it counts as.
const OVER_M: f64 = 0.035;
const BIAS_FRACTION: f32 = 0.004;
/// The colour of the foam, linear.
const FOAM: [f32; 4] = [0.86, 0.88, 0.84, 1.0];
/// How many corners a fleck has.
const CORNERS: u32 = 9;
/// A frame longer than this moves the foam no farther, in seconds.
const LONGEST_FRAME_S: f64 = 0.5;

/// From how fast a rip runs a sign stands before it, in metres per second, how high the sun has
/// to be for that, in radians, and how far over the still sea it stands, in metres.
const SIGN_FROM_M_S: f64 = 0.6;
const SIGN_SUN_RAD: f64 = 0.05;
const SIGN_OVER_M: f64 = 1.5;
/// How far up the beach there has to be a place for it, in metres.
const SIGN_WITHIN_M: f64 = 90.0;
/// How high and how wide each of its two boards is, and how far apart their feet are, in metres.
const BOARD_M: (f32, f32) = (1.15, 0.72);
const FEET_M: f32 = 0.62;
/// Its colours, linear.
const YELLOW: [f32; 4] = [0.82, 0.56, 0.03, 1.0];
const RED: [f32; 4] = [0.6, 0.03, 0.03, 1.0];
const WHITE: [f32; 4] = [0.85, 0.85, 0.82, 1.0];
const DARK: [f32; 4] = [0.03, 0.03, 0.04, 1.0];

/// How wide the sandy water of a rip spreads past the breakers against its way through them,
/// and between which depths, in metres.
const HEAD_WIDER: f64 = 2.4;
const HEAD_DEPTH_M: (f64, f64) = (3.0, 6.0);

/// How much of its foam and its sand a rip that runs so fast has, in metres per second: 0 to 1.
pub(super) fn shown(runs_m_s: f64) -> f64 {
    let (least, most) = SEEN_M_S;
    ((runs_m_s - least) / (most - least)).clamp(0.0, 1.0)
}

/// How much of the sandy water of a rip there is at a place where the sea is `depth_m` metres
/// deep between the tides, 0 to 1, when they run at their strongest.
pub(super) fn murk(rips: &RipRules, at: Geodetic, depth_m: f64) -> f64 {
    let surf = ow_ocean::SurfRules::default();
    let (east_m, north_m) = sea_map(at);
    let (_, across_m) = surf.along_across_m(east_m, north_m);
    let Some(middle_m) = rips.nearest_m(across_m) else {
        return 0.0;
    };
    let (from_m, to_m) = HEAD_DEPTH_M;
    let head = ((depth_m - from_m) / (to_m - from_m)).clamp(0.0, 1.0);
    let wider = 1.0 + (HEAD_WIDER - 1.0) * head;
    rips.within(middle_m + (across_m - middle_m) / wider)
}

/// The place a distance along and across the way the breakers run, at height zero.
fn place_at(laws: &SeaLaws, along_m: f64, across_m: f64) -> Geodetic {
    let (east_m, north_m) = laws.surf.place_m(along_m, across_m);
    let (patch_east_m, patch_north_m) = patch_m();
    let patch_rad = TileId::size_rad(crate::sea::PATCH_LEVEL);
    Geodetic::new(
        north_m / patch_north_m * patch_rad,
        east_m / patch_east_m * patch_rad,
        0.0,
    )
}

/// Some foam on its way out.
#[derive(Debug, Clone, Copy)]
struct Fleck {
    /// How far out from the water's edge it is, in metres.
    out_m: f64,
    /// How far to the right of the middle, in shares of half the width of the rip.
    aside: f64,
    age_s: f64,
    lasts_s: f64,
    long_m: f64,
    turned_rad: f64,
}

/// One rip near the eye.
#[derive(Debug)]
struct Rip {
    /// Its middle, along the shore, and the water's edge there, along the way the breakers run,
    /// in metres.
    middle_m: f64,
    edge_m: f64,
    /// How deep the sea is every [`STEP_M`] metres out from there, in metres, as long as it is
    /// not too deep for foam.
    depths_m: Vec<f64>,
    /// Where a sign can stand.
    sign: Option<Geodetic>,
    flecks: Vec<Fleck>,
    rng: SeededRng,
}

impl Rip {
    /// Finds the way out to sea of the rip whose middle is `middle_m` along the shore, near a
    /// place `along_m` along the way the breakers run.
    fn find(
        laws: &SeaLaws,
        (middle_m, along_m): (f64, f64),
        level_m: f64,
        dry_over_m: f64,
        ground_m: GroundM<'_>,
    ) -> Option<Self> {
        let depth_at = |along_m: f64| {
            let at = place_at(laws, along_m, middle_m);
            Some(level_m - ground_m(at.latitude_rad, at.longitude_rad)?)
        };
        let steps = (LOOKED_M / STEP_M) as i32;
        // From the land outward: the edge nearest the eye behind which it gets deep.
        let edge_m = (-steps..steps)
            .map(|step| along_m - f64::from(step) * STEP_M)
            .filter(|at_m| {
                let is_wet = |m: f64| depth_at(at_m - m).is_some_and(|deep_m| deep_m > 0.0);
                depth_at(*at_m).is_some_and(|deep_m| deep_m <= 0.0) && is_wet(STEP_M)
            })
            .filter(|at_m| {
                let shore = place_at(laws, *at_m, middle_m);
                is_open(shore, level_m, &laws.surf, ground_m)
            })
            .min_by(|a, b| (a - along_m).abs().total_cmp(&(b - along_m).abs()))?;
        let depths_m: Vec<f64> = (0..2 * steps)
            .map_while(|step| depth_at(edge_m - f64::from(step) * STEP_M))
            .take_while(|deep_m| *deep_m < FOAM_DEPTH_M.1)
            .collect();
        let sign = (1..(SIGN_WITHIN_M / STEP_M) as u32)
            .map(|step| edge_m + f64::from(step) * STEP_M)
            .find(|at_m| depth_at(*at_m).is_some_and(|deep_m| deep_m < -dry_over_m))
            .map(|at_m| Geodetic {
                height_m: 0.0,
                ..place_at(laws, at_m, middle_m)
            });
        let sign = sign.and_then(|at| {
            Some(Geodetic {
                height_m: ground_m(at.latitude_rad, at.longitude_rad)?,
                ..at
            })
        });
        (depths_m.len() > 3).then(|| Self {
            middle_m,
            edge_m,
            depths_m,
            sign,
            flecks: Vec::new(),
            rng: SeededRng::new(middle_m.to_bits() ^ 0x7269_7073),
        })
    }

    /// How far out it goes, in metres.
    fn long_m(&self) -> f64 {
        self.depths_m.len() as f64 * STEP_M
    }

    fn depth_m(&self, out_m: f64) -> f64 {
        let step = (out_m / STEP_M).max(0.0) as usize;
        let last = self.depths_m.last().copied().unwrap_or(0.0);
        self.depths_m.get(step).copied().unwrap_or(last)
    }

    fn fleck(&mut self) -> Fleck {
        // Foam gathers in lines along the stream, and most of it where the waves break.
        let line = self.rng.index(LINES) as f64 / (LINES - 1) as f64 * 1.7 - 0.85;
        let far = self.rng.next_f64().powf(1.6);
        let lasts_s = self.rng.range(LASTS_S.0, LASTS_S.1);
        Fleck {
            out_m: far * self.long_m() * 0.8,
            aside: line + self.rng.range(-OFF_LINE, OFF_LINE),
            age_s: 0.0,
            lasts_s,
            long_m: LONG_M.0 + (LONG_M.1 - LONG_M.0) * self.rng.next_f64().powi(2),
            turned_rad: self.rng.range(-0.35, 0.35),
        }
    }

    /// Moves the foam on by `dt` seconds with the water and has as much of it as goes with how
    /// strong it is, 0 to 1.
    fn flows(
        &mut self,
        laws: &SeaLaws,
        (waves_m, tide): (f64, &TideNow),
        strong: f64,
        (seconds, dt): (f64, f64),
    ) {
        let long_m = self.long_m();
        let (middle_m, depths_m) = (self.middle_m, &self.depths_m);
        let last_m = depths_m.last().copied().unwrap_or(0.0);
        for fleck in &mut self.flecks {
            let step = (fleck.out_m / STEP_M).max(0.0) as usize;
            let depth_m = depths_m.get(step).copied().unwrap_or(last_m);
            let drift = laws.rips.drift(middle_m, depth_m, waves_m, seconds, tide);
            fleck.out_m += drift.out_m_s * dt;
            fleck.age_s += dt;
        }
        self.flecks
            .retain(|fleck| fleck.age_s < fleck.lasts_s && fleck.out_m < long_m);
        let wanted = (FLECKS as f64 * strong) as usize;
        let is_new = self.flecks.is_empty();
        while self.flecks.len() < wanted {
            let mut fleck = self.fleck();
            if is_new {
                fleck.age_s = self.rng.next_f64() * fleck.lasts_s;
            }
            self.flecks.push(fleck);
        }
    }

    /// Adds its foam, on `sea` as it is at `seconds`, to a mesh in `frame`.
    fn draw(
        &self,
        mesh: &mut MeshData,
        laws: &SeaLaws,
        frame: &LocalFrame,
        (sea, seconds): (&Ocean, f64),
    ) {
        let half_m = laws.rips.wide_m * 0.5;
        let (east, north) = laws.surf.toward();
        // Along the stream and to its right, in the frame.
        let along = DVec3::new(-east, 0.0, north).as_vec3();
        let right = DVec3::new(north, 0.0, east).as_vec3();
        for fleck in &self.flecks {
            let depth_m = self.depth_m(fleck.out_m);
            if depth_m < FOAM_DEPTH_M.0 {
                continue;
            }
            // Past the breakers the water spreads and what it carries is left behind.
            let past_m = (depth_m - laws.rips.from_depth_m).max(0.0)
                / (laws.rips.to_depth_m - laws.rips.from_depth_m).max(0.1);
            let aside_m = fleck.aside * half_m * (1.0 + SPREADS * past_m * 2.0);
            let at = place_at(laws, self.edge_m - fleck.out_m, self.middle_m + aside_m);
            let (east_m, north_m) = sea_map(at);
            let height_m = sea.height_over_m(east_m, north_m, seconds, depth_m) + OVER_M;
            let middle = frame
                .to_local(Geodetic { height_m, ..at }.to_ecef())
                .as_vec3();
            let part = fleck.age_s / fleck.lasts_s;
            let long = fleck.long_m * (4.0 * part).min(1.0) * (1.0 - part * part);
            let (sin, cos) = (fleck.turned_rad as f32).sin_cos();
            let (ahead, beside) = (along * cos + right * sin, right * cos - along * sin);
            let first = mesh.positions.len() as u32;
            for corner in 0..CORNERS {
                let turn = f64::from(corner) / f64::from(CORNERS) * TAU + fleck.turned_rad;
                let ragged = 0.62
                    + 0.38 * (f64::from(corner * corner) * 2.4 + fleck.turned_rad * 37.0).sin();
                let edge = ahead * (turn.cos() * long * ragged) as f32
                    + beside * (turn.sin() * long * ragged * WIDE_SHARE) as f32;
                mesh.positions.push((middle + edge).to_array());
                mesh.normals.push([0.0, 1.0, 0.0]);
            }
            for corner in 1..CORNERS - 1 {
                mesh.indices
                    .extend([first, first + corner, first + corner + 1]);
            }
        }
    }
}

/// The strokes of the letters of "RIP", each from one corner to the other, in shares of how wide
/// and how high a letter is.
const STROKES: [&[[f32; 4]]; 3] = [
    &[
        [0.0, 0.0, 0.24, 1.0],
        [0.0, 0.8, 1.0, 1.0],
        [0.0, 0.42, 1.0, 0.6],
        [0.76, 0.5, 1.0, 0.9],
        [0.62, 0.0, 0.9, 0.45],
    ],
    &[[0.36, 0.0, 0.64, 1.0]],
    &[
        [0.0, 0.0, 0.24, 1.0],
        [0.0, 0.8, 1.0, 1.0],
        [0.0, 0.42, 1.0, 0.6],
        [0.76, 0.5, 1.0, 0.9],
    ],
];

/// Adds what is on one board that stands upright at the origin and is read from +Z.
fn push_board(mesh: &mut MeshData) {
    let (high, wide) = BOARD_M;
    let mut plate = |[left, low, right, top]: [f32; 4], front: f32, color: [f32; 4]| {
        let middle = Vec3::new((left + right) * 0.5, (low + top) * 0.5, front * 0.5);
        push_box(
            mesh,
            middle,
            Vec3::new(right - left, top - low, 0.02 + front),
            color,
        );
    };
    let half = wide * 0.5;
    plate([-half, 0.06, half, high], 0.0, YELLOW);
    plate([-half, high * 0.6, half, high], 0.006, RED);
    let (letter_w, letter_h, apart) = (0.17, 0.3, 0.05);
    for (number, strokes) in (0_u8..).zip(STROKES) {
        let left = (f32::from(number) - 1.0) * (letter_w + apart) - letter_w * 0.5;
        let low = high * 0.8 - letter_h * 0.5;
        for [from_x, from_y, to_x, to_y] in strokes {
            let place = [
                left + from_x * letter_w,
                low + from_y * letter_h,
                left + to_x * letter_w,
                low + to_y * letter_h,
            ];
            plate(place, 0.012, WHITE);
        }
    }
    // Under it an arrow out to sea between waves.
    plate([-0.03, 0.18, 0.03, 0.5], 0.012, DARK);
    for step in 0..4_u8 {
        let (up, out) = (f32::from(step) * 0.035, f32::from(4 - step) * 0.03);
        plate([-out, 0.48 + up, out, 0.52 + up], 0.012, DARK);
    }
    for (side, up) in [
        (-1.0, 0.22),
        (1.0, 0.22),
        (-1.0, 0.34),
        (1.0, 0.34),
        (-1.0, 0.46),
        (1.0, 0.46),
    ] {
        for part in 0..3_u8 {
            let from = 0.12 + f32::from(part) * 0.07;
            let lift = if part == 1 { 0.018 } else { 0.0 };
            let (a, b) = (side * from, side * (from + 0.075));
            plate(
                [a.min(b), up + lift, a.max(b), up + lift + 0.022],
                0.012,
                DARK,
            );
        }
    }
}

/// Adds a sign with two boards that lean on each other, seen from the land and from the sea.
/// `toward_sea` is a level unit vector.
fn push_sign(mesh: &mut MeshData, foot: Vec3, toward_sea: Vec3) {
    let mut board = MeshData::default();
    push_board(&mut board);
    let lean = (FEET_M * 0.5 / BOARD_M.0).asin();
    let faces = toward_sea.x.atan2(toward_sea.z);
    for turned in [0.0, std::f32::consts::PI] {
        let turn = Quat::from_rotation_y(faces + turned);
        let tilt = Quat::from_rotation_x(-lean);
        let base = mesh.positions.len() as u32;
        for (position, normal) in board.positions.iter().zip(&board.normals) {
            let own = tilt.rotate(Vec3::from_array(*position)) + Vec3::Z * (FEET_M * 0.5);
            mesh.positions
                .push((foot + turn.rotate(own) - Vec3::Y * 0.05).to_array());
            let normal = turn.rotate(tilt.rotate(Vec3::from_array(*normal)));
            mesh.normals.push(normal.to_array());
        }
        mesh.colors.extend(&board.colors);
        mesh.indices
            .extend(board.indices.iter().map(|corner| base + corner));
    }
}

/// How the sea is that rips are drawn on.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SeaNow<'a> {
    /// The rules of the world's sea.
    pub laws: &'a SeaLaws,
    /// Its waves and its clock.
    pub sea: &'a SeaDesc,
    /// Where it stands without waves, in metres above the ellipsoid.
    pub level_m: f64,
    /// How the tide is.
    pub tide: TideNow,
    /// How high the sun is, in radians.
    pub sun_rad: f64,
}

/// The rip currents near the eye.
#[derive(Debug, Default)]
pub(crate) struct RipLayer {
    /// Where the eye was, when and how high the sea stood when they were last looked for.
    looked: Option<(DVec3, f64, f64)>,
    rips: Vec<Rip>,
    trains: Vec<SwellTrain>,
    /// What the foam and the signs are made of.
    materials: Option<(MaterialHandle, MaterialHandle)>,
    foam: Option<Drawn>,
    signs: Option<Drawn>,
    signs_shown: usize,
    /// Whether the signs have to be drawn anew.
    stale_signs: bool,
    /// The place of a rip that is nearest to the eye, in Earth-centred metres, and how strong
    /// the rips are, 0 to 1.
    nearest: Option<(DVec3, f32)>,
}

impl RipLayer {
    /// How many rips are drawn, and how many signs.
    pub(crate) fn count(&self) -> (usize, usize) {
        (self.rips.len(), self.signs_shown)
    }

    /// The place of a rip that is nearest to the eye, in Earth-centred metres, and how strong it
    /// is, 0 to 1, if there is one near enough to be heard at `ear`.
    pub(crate) fn heard(&self, ear: DVec3) -> Option<(DVec3, f32)> {
        self.nearest
            .filter(|(at, _)| at.distance(ear) < HEARD_WITHIN_M)
    }

    /// Draws the rips round `eye`, `dt` seconds after the last time.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        now: &SeaNow<'_>,
        dt: f64,
        ground_m: GroundM<'_>,
    ) {
        let render = ports.render.as_mut();
        erase(render, &mut self.foam);
        self.nearest = None;
        let waves_m = f64::from(now.sea.swell_m);
        let strongest_m_s = now.laws.rips.strongest_m_s(waves_m, &now.tide);
        let place = Geodetic::from_ecef(eye);
        let is_seen = strongest_m_s >= SEEN_M_S.0 && place.height_m - now.level_m < SEEN_FROM_M;
        if !is_seen {
            erase(render, &mut self.signs);
            (self.signs_shown, self.looked) = (0, None);
            self.rips.clear();
            return;
        }
        self.look(place, eye, now, ground_m);
        let wants_signs = strongest_m_s >= SIGN_FROM_M_S && now.sun_rad > SIGN_SUN_RAD;
        if !wants_signs || self.rips.is_empty() || std::mem::take(&mut self.stale_signs) {
            erase(render, &mut self.signs);
            self.signs_shown = 0;
        }
        if self.rips.is_empty() {
            return;
        }
        if self.materials.is_none() {
            let foam = MaterialDesc {
                base_color: FOAM,
                roughness: 1.0,
                double_sided: true,
                depth_bias_fraction: BIAS_FRACTION,
                ..MaterialDesc::default()
            };
            let sign = MaterialDesc {
                roughness: 0.6,
                double_sided: true,
                ..MaterialDesc::default()
            };
            let mut make = |desc| render.create_material(desc).ok();
            self.materials = make(foam).zip(make(sign));
        }
        let Some((foam, sign)) = self.materials else {
            return;
        };
        let frame = LocalFrame::at(Geodetic {
            height_m: now.level_m,
            ..place
        });
        if wants_signs && self.signs.is_none() {
            let (east, north) = now.laws.surf.toward();
            let toward_sea = DVec3::new(-east, 0.0, north).as_vec3();
            let mut mesh = MeshData::default();
            self.signs_shown = 0;
            for at in self.rips.iter().filter_map(|rip| rip.sign) {
                let foot = frame.to_local(at.to_ecef()).as_vec3();
                push_sign(&mut mesh, foot, toward_sea);
                self.signs_shown += 1;
            }
            self.signs = show(render, mesh, sign, &frame);
        }
        if self.trains.is_empty() {
            self.trains = swell_trains();
        }
        let mut ocean = Ocean::calm(now.level_m);
        ocean.waves = waves(&self.trains, waves_m);
        let strong = shown(strongest_m_s).max(LEAST_FOAM);
        let seconds = now.sea.seconds;
        let mut mesh = MeshData::default();
        for rip in &mut self.rips {
            let moved = (seconds, dt.clamp(0.0, LONGEST_FRAME_S));
            rip.flows(now.laws, (waves_m, &now.tide), strong, moved);
            rip.draw(&mut mesh, now.laws, &frame, (&ocean, seconds));
        }
        self.foam = show(render, mesh, foam, &frame);
        let along = |rip: &Rip| {
            let (edge_m, middle_m) = (rip.edge_m, rip.middle_m);
            let steps = (HEARD_OUT_M.min(rip.long_m()) / STEP_M) as u32;
            (0..=steps).map(move |step| {
                let out_m = f64::from(step) * STEP_M;
                let at = place_at(now.laws, edge_m - out_m, middle_m);
                let height_m = now.level_m;
                Geodetic { height_m, ..at }.to_ecef()
            })
        };
        let places = self.rips.iter().flat_map(along);
        let nearest = places.min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)));
        self.nearest = nearest.map(|at| (at, strong as f32));
    }

    /// Looks for the rips round a place, if that was not done near there just before.
    fn look(&mut self, place: Geodetic, eye: DVec3, now: &SeaNow<'_>, ground_m: GroundM<'_>) {
        let seconds = now.sea.seconds;
        let is_known = self.looked.is_some_and(|(from, at_s, level_m)| {
            let is_fresh = (0.0..LOOKED_EVERY_S).contains(&(seconds - at_s));
            from.distance(eye) < LOOKED_AFTER_M
                && (now.level_m - level_m).abs() < LOOKED_AFTER_TIDE_M
                && (is_fresh || !self.rips.is_empty())
        });
        if is_known {
            return;
        }
        self.looked = Some((eye, seconds, now.level_m));
        let (east_m, north_m) = sea_map(place);
        let (along_m, across_m) = now.laws.surf.along_across_m(east_m, north_m);
        let mut middles = now.laws.rips.middles_m(across_m, SEEN_WITHIN_M);
        middles.sort_by(|a, b| (a - across_m).abs().total_cmp(&(b - across_m).abs()));
        middles.truncate(MOST);
        let mut before = std::mem::take(&mut self.rips);
        for middle_m in middles {
            let near = (middle_m, along_m);
            let Some(mut rip) = Rip::find(now.laws, near, now.level_m, SIGN_OVER_M, ground_m)
            else {
                continue;
            };
            // One that was there keeps its foam.
            if let Some(was) = before.iter_mut().find(|was| was.middle_m == middle_m) {
                rip.flecks = std::mem::take(&mut was.flecks);
                rip.rng = was.rng.clone();
                let moved_m = was.edge_m - rip.edge_m;
                for fleck in &mut rip.flecks {
                    fleck.out_m -= moved_m;
                }
                // A sign stays where it was put while the tide goes out.
                rip.sign = was.sign.or(rip.sign);
            }
            self.rips.push(rip);
        }
        self.stale_signs = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sea floor that falls away from a beach the way the breakers come from, one metre in
    /// thirty.
    fn slope(edge: Geodetic) -> impl Fn(f64, f64) -> Option<f64> {
        let surf = ow_ocean::SurfRules::default();
        let along = move |latitude, longitude| {
            let (east_m, north_m) = sea_map(Geodetic::new(latitude, longitude, 0.0));
            surf.along_across_m(east_m, north_m).0
        };
        let edge_m = along(edge.latitude_rad, edge.longitude_rad);
        move |latitude, longitude| Some((along(latitude, longitude) - edge_m) / 30.0)
    }

    fn at_low_water(laws: &SeaLaws, over_mean_m: f64) -> (SeaDesc, TideNow, f64) {
        let sea = SeaDesc {
            swell_m: 0.8,
            seconds: 100.0,
            ..SeaDesc::default()
        };
        let tide = TideNow {
            over_mean_m,
            rises_m_h: 0.0,
        };
        (sea, tide, laws.rips.strongest_m_s(0.8, &tide))
    }

    #[test]
    fn foam_runs_out_to_sea_at_low_water_and_a_sign_stands_by_day() {
        let laws = SeaLaws::default();
        let edge = Geodetic::from_degrees(34.0085, -118.4995, 0.0);
        let ground = slope(edge);
        let mut ports = ClientPorts::null();
        let mut layer = RipLayer::default();
        let eye = Geodetic {
            height_m: 2.0,
            ..edge
        }
        .to_ecef();
        let mut look = |layer: &mut RipLayer, over_mean_m: f64, sun_rad: f64, dt: f64| {
            let (sea, tide, _) = at_low_water(&laws, over_mean_m);
            let now = SeaNow {
                laws: &laws,
                sea: &sea,
                level_m: 0.0,
                tide,
                sun_rad,
            };
            layer.update(&mut ports, eye, &now, dt, &ground);
        };
        look(&mut layer, -0.8, 0.8, 0.1);
        let (rips, signs) = layer.count();
        assert!(rips > 0 && signs == rips, "{rips} rips and {signs} signs");
        assert!(layer.foam.is_some());
        // It is heard near by and not from far off.
        assert!(layer.heard(eye).is_some_and(|(_, strong)| strong > 0.0));
        assert_eq!(layer.heard(eye * 1.0001), None);
        let out_m = |layer: &RipLayer| {
            let rip = &layer.rips[0];
            let young = rip.flecks.iter().filter(|fleck| fleck.age_s < 5.0);
            let far: Vec<f64> = young.map(|fleck| fleck.out_m).collect();
            (far.len(), rip.flecks[0].out_m)
        };
        let (_, before) = out_m(&layer);
        look(&mut layer, -0.8, 0.8, 0.3);
        assert!(out_m(&layer).1 >= before, "it runs out, never in");
        // At night nobody has put a sign there, and at high water there is no rip to see.
        look(&mut layer, -0.8, -0.4, 0.1);
        assert_eq!(layer.count().1, 0);
        look(&mut layer, 0.8, 0.8, 0.1);
        assert_eq!(layer.count(), (0, 0));
        assert!(layer.foam.is_none() && layer.signs.is_none());
    }

    #[test]
    fn the_sandy_water_is_where_swimmers_are_carried() {
        let laws = SeaLaws::default();
        let at = Geodetic::from_degrees(34.0085, -118.4995, 0.0);
        let (east_m, north_m) = sea_map(at);
        let (along_m, across_m) = laws.surf.along_across_m(east_m, north_m);
        let middle_m = laws.rips.nearest_m(across_m).unwrap();
        let murk_at = |off_m: f64, depth_m: f64| {
            let place = place_at(&laws, along_m, middle_m + off_m);
            murk(&laws.rips, place, depth_m)
        };
        assert!(murk_at(0.0, 1.5) > 0.99);
        assert!(murk_at(18.0, 1.5) < 0.01);
        // Past the breakers it spreads.
        assert!(murk_at(18.0, 6.0) > 0.7);
    }
}
