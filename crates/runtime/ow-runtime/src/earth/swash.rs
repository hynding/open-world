//! The sea on the sand: each breaker runs up the beach as a thin sheet with foam at its
//! edge, slides back, and leaves the sand dark and shining.
//!
//! Where the water is follows from the place and the clock ([`Swash`]), and comes with the
//! breakers the server shows. Nothing of it is sent, and it moves nobody.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, show};
use crate::sea::sea_map;
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DVec3, SeededRng, Vec3, smoothstep};
use ow_ocean::{Strand, SurfRules, Swash};
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData, RenderPort, TextureData};
use ow_port_render::{TextureFormat, TextureHandle};
use ow_session::{Appearance, Snapshot, StandIn};
use std::collections::BTreeMap;

/// How far from the eye it is drawn, in metres, over how much of the end of that it fades,
/// and how high over the sea the eye may be.
const SEEN_WITHIN_M: f64 = 150.0;
const FADES_OVER_M: f64 = 40.0;
const SEEN_FROM_M: f64 = 90.0;
/// The sides of the squares it is made of, in metres: large ones, and near the eye as many
/// small ones a side in each.
const SQUARE_M: f64 = 3.0;
const FINER: i64 = 3;
const FINE_WITHIN_M: f64 = 36.0;
/// It is looked again where the sand is once the eye has gone this far, in metres, the sea
/// stands so much higher or lower, in metres, or so many seconds have gone by, for the
/// ground may not have come yet.
const LOOKED_AFTER_M: f64 = 6.0;
const LOOKED_AFTER_TIDE_M: f64 = 0.04;
const LOOKED_EVERY_S: f64 = 3.0;
/// The sand it is drawn over: from so far under the still sea, in metres, and no steeper
/// than this, in metres up for each metre along.
const FROM_UNDER_M: f64 = 0.4;
const STEEPEST: f64 = 0.4;
/// Waves come in where the sea is this deep at so many metres out, both in metres: not in a
/// harbour or on a pond.
const OPEN_DEPTH_M: f64 = 0.5;
const OPEN_OUT_M: [f64; 5] = [70.0, 130.0, 210.0, 400.0, 800.0];
/// How high over the sand the sheet lies at its edge, in metres, and how much of its depth
/// is seen: the rest would show the squares it is made of.
const LIES_M: f64 = 0.025;
const DEPTH_SHARE: f64 = 0.3;
/// How much nearer the eye than it is it is taken to be, so that sand does not come through
/// it, and its foam a little more.
const DEPTH_BIAS_FRACTION: f32 = 0.004;
const FOAM_BIAS_FRACTION: f32 = 0.006;
/// Wet sand, as linear red, green and blue, and how much of the dry it hides at the most.
const WET: [f32; 3] = [0.115, 0.085, 0.055];
const WET_HIDES: f64 = 0.62;
/// The water of the sheet, full of sand and air, and how much it hides at its edge and
/// where it is deep.
const WATER: [f32; 3] = [0.33, 0.37, 0.34];
const WATER_HIDES: (f64, f64) = (0.2, 0.55);
/// How deep that is, in metres, and how far under the still sea the sheet is gone, for the
/// sea itself is drawn there.
const DEEP_M: f64 = 0.35;
const GONE_UNDER_M: f64 = 0.3;
const ROUGHNESS: f32 = 0.1;
/// How high over the sand at the edge of the water the band of foam behind it goes, in
/// metres, and how much of the very edge and of the sheet is covered with it as it arrives.
const EDGE_FOAM_M: f64 = 0.11;
const EDGE_THICK: f64 = 0.88;
const SHEET_FOAM: f64 = 0.5;
/// The colour of foam, how many metres one picture of it is wide, and how many pixels.
const FOAM: [f32; 4] = [0.9, 0.93, 0.93, 1.0];
const FOAM_WIDE_M: f64 = 3.2;
const FOAM_PX: usize = 256;
/// Its bubbles: how many there are a side, how thick their rims are, and how fast those
/// thin out from the middle of a rim.
const BUBBLES: [(usize, f32, f32); 3] = [(6, 1.0, 1.5), (15, 0.85, 1.1), (34, 0.62, 0.8)];
/// The noise that has foam thick in some places and thin in others, and that which bends the
/// rims: patches a side, and how much each does.
const THICK: [(usize, f32); 5] = [(4, 0.12), (9, 0.24), (19, 0.22), (41, 0.13), (90, 0.09)];
/// Nor does it lie the same from one picture to the next, or the repeat would show from
/// afar: it is pulled aside by up to so many metres and is so much more or less, as a share,
/// in swells whose waves are so many metres long, east and north.
const PULLED_M: f64 = 1.1;
const PATCHY: f64 = 0.55;
const SWELLS_M: [(f64, f64); 4] = [(13.7, 21.1), (-9.3, 17.9), (29.3, -11.9), (7.1, 8.3)];
const BENT: [(usize, f32); 3] = [(5, 0.1), (14, 0.045), (37, 0.018)];
/// How bright the thinnest foam is, as a share of the thickest.
const THIN_FOAM: f32 = 0.72;
const FOAM_SEED: u64 = 0xF0A3;
/// How far from the ear the edge of the water is listened for, in metres, how near a corner
/// has to be to it to be on it, in metres of height, and how steep the sand is taken to be
/// there, in metres up for each metre along.
const HEARD_WITHIN_M: f32 = 40.0;
const AT_EDGE_M: f64 = 0.07;
const HEARD_SLOPE: f64 = 0.06;
/// What is less opaque than this is left out, and the picture is never less than this.
const FOAM_CUTOFF: f32 = 0.5;
/// Foam goes up and down with the water, by so many metres a metre of its height.
const FOAM_GOES: f64 = 11.0;
/// How quickly the waves are put right when the breakers shown say otherwise, as a share a
/// frame, and by how many seconds they may be off before they are put right at once.
const FOLLOWS: f64 = 0.05;
const JUMPS_FROM_S: f64 = 1.0;

/// A corner of the squares.
#[derive(Debug, Clone, Copy)]
struct Corner {
    /// The sand there, with Y up, in metres from the middle of the layer.
    at: Vec3,
    /// How high it is over the still sea, in metres.
    over_m: f64,
    strand: Strand,
    /// Metres east and north, for the picture of the foam.
    map: (f64, f64),
    /// How far the picture of the foam is pulled aside there, in metres, and how much of the
    /// foam there is.
    patchy: ((f64, f64), f64),
    /// How much of it is seen from so far off, 0 to 1.
    seen: f64,
}

/// A corner at the moment drawn.
#[derive(Debug, Clone, Copy)]
struct Now {
    at: Vec3,
    /// How high the edge of the water is over the sand there, in metres: under 0 where the
    /// sand is dry or only wet.
    deep_m: f64,
    wet: f64,
    /// How much of the water there is foam, 0 to 1.
    foam: f64,
    map: (f64, f64),
    over_m: f64,
    seen: f64,
}

/// The sea on the sand round the eye.
#[derive(Debug, Default)]
pub(crate) struct SwashLayer {
    corners: Vec<Corner>,
    squares: Vec<[usize; 4]>,
    /// Where the eye was, when, and how high the sea stood when it was last looked where
    /// the sand is.
    looked: Option<(DVec3, f64, f64)>,
    frame: Option<LocalFrame>,
    /// When a crest passes the zero of the map, in seconds, once a breaker has said so.
    from_s: Option<f64>,
    waves: Option<Swash>,
    materials: Option<(MaterialHandle, MaterialHandle, TextureHandle)>,
    sheet: Option<Drawn>,
    foam: Option<Drawn>,
}

/// Smooth noise from 0 to 1 over a picture, with so many patches a side, that repeats.
fn noise(rng: &mut SeededRng, patches: usize) -> Vec<f32> {
    let lots: Vec<f32> = (0..patches * patches)
        .map(|_| rng.next_f64() as f32)
        .collect();
    let lot = |row: usize, column: usize| {
        lots.get(row % patches * patches + column % patches)
            .copied()
            .unwrap_or(0.5)
    };
    let mix = |a: f32, b: f32, share: f32| a + (b - a) * share * share * (3.0 - 2.0 * share);
    (0..FOAM_PX * FOAM_PX)
        .map(|at| {
            let place = |px: usize| px as f32 / FOAM_PX as f32 * patches as f32;
            let (x, y) = (place(at % FOAM_PX), place(at / FOAM_PX));
            let (column, row) = (x as usize, y as usize);
            let (along, up) = (x.fract(), y.fract());
            mix(
                mix(lot(row, column), lot(row, column + 1), along),
                mix(lot(row + 1, column), lot(row + 1, column + 1), along),
                up,
            )
        })
        .collect()
}

/// How much nearer the middle of the nearest bubble is than that of the next at each place of
/// a picture `across` bubbles wide, in bubbles: 0 on their rims. The places are `bent` aside.
fn off_rims(rng: &mut SeededRng, across: usize, bent: &[f32]) -> Vec<f32> {
    let middles: Vec<(f32, f32)> = (0..across * across)
        .map(|_| (rng.next_f64() as f32, rng.next_f64() as f32))
        .collect();
    let whole = across as i32;
    let off = |at: usize, bent: &f32| {
        let place = |px: usize| (px as f32 / FOAM_PX as f32 + bent) * across as f32;
        let (x, y) = (place(at % FOAM_PX), place(at / FOAM_PX));
        let (mut nearest, mut next) = (f32::MAX, f32::MAX);
        for near in 0..9 {
            let column = x.floor() as i32 + near % 3 - 1;
            let row = y.floor() as i32 + near / 3 - 1;
            let inside = row.rem_euclid(whole) * whole + column.rem_euclid(whole);
            let Some((east, north)) = middles.get(inside as usize) else {
                continue;
            };
            let (along, up) = (column as f32 + east - x, row as f32 + north - y);
            let away = (along * along + up * up).sqrt();
            if away < nearest {
                next = nearest;
                nearest = away;
            } else {
                next = next.min(away);
            }
        }
        next - nearest
    };
    bent.iter()
        .enumerate()
        .map(|(at, bent)| off(at, bent))
        .collect()
}

/// A picture of foam: torn rims of bubbles, thick in some places and gone in others, whose
/// alpha goes evenly from [`FOAM_CUTOFF`] to 1, so that leaving out what is under a number
/// leaves that share.
fn foam_picture() -> TextureData {
    let mut rng = SeededRng::new(FOAM_SEED);
    let mut sum = |parts: &[(usize, f32)]| {
        let mut all = vec![0.0_f32; FOAM_PX * FOAM_PX];
        for (patches, weight) in parts {
            for (all, one) in all.iter_mut().zip(noise(&mut rng, *patches)) {
                *all += (one - 0.5) * weight;
            }
        }
        all
    };
    let thick = sum(&THICK);
    let bent = sum(&BENT);
    let mut high = vec![f32::MIN; FOAM_PX * FOAM_PX];
    for (across, over, falls) in BUBBLES {
        for (high, off) in high.iter_mut().zip(off_rims(&mut rng, across, &bent)) {
            *high = high.max(over - falls * off);
        }
    }
    for (high, thick) in high.iter_mut().zip(&thick) {
        *high += thick;
    }
    let mut order: Vec<usize> = (0..high.len()).collect();
    order.sort_by(|a, b| high[*a].total_cmp(&high[*b]));
    let mut pixels = vec![255_u8; high.len() * 4];
    for (rank, at) in order.iter().enumerate() {
        let share = rank as f32 / high.len() as f32;
        if let Some(pixel) = pixels.get_mut(at * 4..at * 4 + 4) {
            // Thin foam lets some of what is under it through.
            let white = (255.0 * (THIN_FOAM + (1.0 - THIN_FOAM) * share)) as u8;
            let alpha = (255.0 * (FOAM_CUTOFF + (1.0 - FOAM_CUTOFF) * share)) as u8;
            pixel.copy_from_slice(&[white, white, white, alpha]);
        }
    }
    TextureData {
        width: FOAM_PX as u32,
        height: FOAM_PX as u32,
        format: TextureFormat::Rgba8Srgb,
        pixels,
        repeat: true,
    }
}

/// The alpha that leaves so much of the picture of foam, 0 to 1.
fn leaves(share: f64) -> f32 {
    let cutoff = f64::from(FOAM_CUTOFF);
    (cutoff / (1.0 - share.clamp(0.0, 1.0) * (1.0 - cutoff))) as f32
}

/// Whether the open sea lies before a place on the shore whose still level is `level_m`.
pub(super) fn is_open(at: Geodetic, level_m: f64, surf: &SurfRules, ground_m: GroundM<'_>) -> bool {
    let (sin, cos) = surf.toward();
    let narrow = at.latitude_rad.cos().max(0.01);
    OPEN_OUT_M.iter().all(|out_m| {
        let out_rad = out_m / MEAN_RADIUS_M;
        ground_m(
            at.latitude_rad - cos * out_rad,
            at.longitude_rad - sin * out_rad / narrow,
        )
        .is_none_or(|floor_m| floor_m < level_m - OPEN_DEPTH_M)
    })
}

/// The corners and squares of the strand round an eye.
struct Survey<'a> {
    frame: LocalFrame,
    eye: DVec3,
    level_m: f64,
    surf: SurfRules,
    ground_m: GroundM<'a>,
    /// Radians from one small corner to the next, to the north and to the east.
    step_rad: (f64, f64),
    known: BTreeMap<(i64, i64), Option<usize>>,
    corners: Vec<Corner>,
}

impl Survey<'_> {
    fn place(&self, row: i64, column: i64) -> (f64, f64) {
        (
            row as f64 * self.step_rad.0,
            column as f64 * self.step_rad.1,
        )
    }

    fn corner(&mut self, row: i64, column: i64) -> Option<usize> {
        if let Some(known) = self.known.get(&(row, column)) {
            return *known;
        }
        let (latitude, longitude) = self.place(row, column);
        let made = (self.ground_m)(latitude, longitude).map(|height_m| {
            let at = Geodetic::new(latitude, longitude, height_m);
            let local = self.frame.to_local(at.to_ecef());
            let map = sea_map(at);
            let away_m = at.to_ecef().distance(self.eye);
            self.corners.push(Corner {
                at: local.as_vec3(),
                over_m: height_m - self.level_m,
                strand: Strand::new(&self.surf, map.0, map.1),
                map,
                patchy: patchy(map),
                seen: 1.0 - smoothstep(SEEN_WITHIN_M - FADES_OVER_M, SEEN_WITHIN_M, away_m),
            });
            self.corners.len() - 1
        });
        self.known.insert((row, column), made);
        made
    }

    /// The corners of a square that is `side` small ones wide.
    fn square(&mut self, row: i64, column: i64, side: i64) -> Option<[usize; 4]> {
        Some([
            self.corner(row, column)?,
            self.corner(row, column + side)?,
            self.corner(row + side, column + side)?,
            self.corner(row + side, column)?,
        ])
    }
}

/// Where between two corners the edge of the water is, when it is between them.
fn edge(a: &Now, b: &Now) -> Now {
    let share = (a.deep_m / (a.deep_m - b.deep_m)).clamp(0.0, 1.0);
    let mix = |a: f64, b: f64| a + (b - a) * share;
    Now {
        at: a.at + (b.at - a.at) * share as f32,
        deep_m: 0.0,
        wet: mix(a.wet, b.wet),
        foam: mix(a.foam, b.foam),
        map: (mix(a.map.0, b.map.0), mix(a.map.1, b.map.1)),
        over_m: mix(a.over_m, b.over_m),
        seen: mix(a.seen, b.seen),
    }
}

/// The part of a square under water, or the part that is not.
fn part(square: &[Now; 4], is_under: bool) -> Vec<Now> {
    let mut corners = Vec::with_capacity(6);
    for (at, here) in square.iter().enumerate() {
        let next = &square[(at + 1) % 4];
        if (here.deep_m > 0.0) == is_under {
            corners.push(*here);
        }
        if (here.deep_m > 0.0) != (next.deep_m > 0.0) {
            corners.push(edge(here, next));
        }
    }
    corners
}

/// Adds a flat piece with so many corners, each with its place, colour and place in the
/// picture.
fn push_fan(mesh: &mut MeshData, corners: &[(Vec3, [f32; 4], [f32; 2])]) {
    if corners.len() < 3 {
        return;
    }
    let first = mesh.positions.len() as u32;
    for (at, color, uv) in corners {
        mesh.positions.push(at.to_array());
        mesh.normals.push([0.0, 1.0, 0.0]);
        mesh.colors.push(*color);
        mesh.uvs.push(*uv);
    }
    for next in 1..corners.len() as u32 - 1 {
        mesh.indices.extend([first, first + next, first + next + 1]);
    }
}

/// How the water of the sheet looks at a corner, and where it lies.
fn water_at(now: &Now) -> (Vec3, [f32; 4]) {
    let deep = (now.deep_m / DEEP_M).clamp(0.0, 1.0);
    let hides = WATER_HIDES.0 + (WATER_HIDES.1 - WATER_HIDES.0) * deep;
    let left = smoothstep(-GONE_UNDER_M, 0.0, now.over_m) * now.seen;
    let [r, g, b] = WATER;
    // On the sand, or on the still sea where that is higher.
    let up_m = LIES_M + now.deep_m.max(0.0) * DEPTH_SHARE;
    let up_m = up_m.max(LIES_M - now.over_m);
    (
        now.at + Vec3::Y * up_m as f32,
        [r, g, b, (hides * left) as f32],
    )
}

/// How far aside the picture of the foam is pulled at a place on the sea's map, in metres
/// east and north, and how much of the foam there is, about 1.
fn patchy(map: (f64, f64)) -> ((f64, f64), f64) {
    let swell = |from: usize| {
        let sum: f64 = SWELLS_M
            .iter()
            .enumerate()
            .map(|(at, (east_m, north_m))| {
                let turns = map.0 / east_m + map.1 / north_m;
                (std::f64::consts::TAU * turns + ((at + 1) * from) as f64).sin()
            })
            .sum();
        sum / SWELLS_M.len() as f64
    };
    (
        (swell(1) * PULLED_M, swell(2) * PULLED_M),
        1.0 + swell(3) * PATCHY,
    )
}

/// How much of the water is foam where the last wave is `into` its time and its water
/// stands `deep_m` metres over the sand, 0 to 1.
fn foam_at(now: &ow_ocean::SwashNow, deep_m: f64, over_m: f64) -> f64 {
    let rough = now.roughness();
    let edge = 1.0 - smoothstep(0.0, EDGE_FOAM_M * (0.4 + 0.6 * rough), deep_m);
    // The edge that slides back is thin and leaves its foam behind.
    let edge = edge
        * if now.is_rising() {
            1.0
        } else {
            0.25 + 0.7 * rough
        };
    let sheet = SHEET_FOAM * rough * smoothstep(0.0, 0.12, deep_m);
    (edge * EDGE_THICK).max(sheet) * smoothstep(-FROM_UNDER_M, -FROM_UNDER_M * 0.4, over_m)
}

impl SwashLayer {
    /// The waves that run up the sand, while there are any near.
    pub(crate) fn waves(&self) -> Option<Swash> {
        self.waves.filter(|_| !self.squares.is_empty())
    }

    /// The waves of the sea, whether or not they run up any sand near.
    pub(crate) fn at_sea(&self) -> Option<Swash> {
        self.waves
    }

    /// Where the edge of the water is nearest to `ear`, in Earth-centred metres, and how fast it
    /// goes `seconds` into the clock, in metres per second, up the beach above 0.
    pub(crate) fn run_up(&self, ear: DVec3, seconds: f64) -> Option<(DVec3, f64)> {
        let (waves, frame) = (self.waves()?, self.frame?);
        let ear = frame.to_local(ear).as_vec3();
        let near = self.corners.iter().filter_map(|corner| {
            let away_m = (corner.at - ear).length();
            let is_edge = away_m < HEARD_WITHIN_M
                && (waves.at(&corner.strand, seconds).edge_m - corner.over_m).abs() < AT_EDGE_M;
            is_edge.then_some((away_m, corner))
        });
        let (_, corner) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
        let speed_m_s = waves.speed_m_s(&corner.strand, seconds, HEARD_SLOPE);
        Some((frame.to_world(corner.at.as_dvec3()), speed_m_s))
    }

    /// How many squares of sand it is drawn on.
    pub(crate) fn count(&self) -> usize {
        self.squares.len()
    }

    /// Learns from the breakers shown when they come.
    fn follow(&mut self, snapshot: &Snapshot, surf: &SurfRules, seconds: f64) {
        let breaker = snapshot.entities.iter().find(|entity| {
            matches!(
                entity.appearance,
                Appearance::Figure {
                    kind: StandIn::Breaker,
                    ..
                }
            )
        });
        let Some(breaker) = breaker else { return };
        let (east, north) = sea_map(Geodetic::from_ecef(breaker.transform.translation));
        let (along_m, _) = surf.along_across_m(east, north);
        let told_s = Swash::from_crest_s(surf, along_m, seconds);
        let period_s = surf.period_s.max(0.1);
        self.from_s = Some(self.from_s.map_or(told_s, |was_s| {
            let off_s = (told_s - was_s + period_s * 0.5).rem_euclid(period_s) - period_s * 0.5;
            if off_s.abs() > JUMPS_FROM_S {
                told_s
            } else {
                was_s + off_s * FOLLOWS
            }
        }));
    }

    /// Looks where the sand is round `eye`.
    fn look(&mut self, eye: DVec3, level_m: f64, waves: &Swash, ground_m: GroundM<'_>) {
        self.corners.clear();
        self.squares.clear();
        let place = Geodetic::from_ecef(eye);
        let to_m = waves.highest_m();
        if place.height_m - level_m > SEEN_FROM_M || to_m <= 0.0 {
            return;
        }
        // The same squares for everyone near: the grid narrows by whole tenths of a degree.
        let band = (place.latitude_rad.to_degrees() * 10.0).round() / 10.0;
        let fine_rad = SQUARE_M / FINER as f64 / MEAN_RADIUS_M;
        let step_rad = (fine_rad, fine_rad / band.to_radians().cos().max(0.01));
        let frame = LocalFrame::at(Geodetic {
            height_m: level_m,
            ..place
        });
        let mut survey = Survey {
            frame,
            eye,
            level_m,
            surf: waves.surf,
            ground_m,
            step_rad,
            known: BTreeMap::new(),
            corners: Vec::new(),
        };
        let middle = |rad: f64, step: f64| (rad / step / FINER as f64).floor() as i64;
        let (row, column) = (
            middle(place.latitude_rad, step_rad.0),
            middle(place.longitude_rad, step_rad.1),
        );
        let reach = (SEEN_WITHIN_M / SQUARE_M).ceil() as i64;
        let mut squares = Vec::new();
        for rows in -reach..=reach {
            for columns in -reach..=reach {
                let away_m = (rows as f64).hypot(columns as f64) * SQUARE_M;
                if away_m > SEEN_WITHIN_M {
                    continue;
                }
                let (row, column) = ((row + rows) * FINER, (column + columns) * FINER);
                // The middle first: most squares are nowhere near the edge of the sea.
                let (latitude, longitude) = survey.place(row + FINER / 2, column + FINER / 2);
                let Some(over_m) = ground_m(latitude, longitude).map(|at_m| at_m - level_m) else {
                    continue;
                };
                let slack_m = SQUARE_M * STEEPEST;
                if over_m > to_m + slack_m || over_m < -FROM_UNDER_M - slack_m {
                    continue;
                }
                let Some(whole) = survey.square(row, column, FINER) else {
                    continue;
                };
                let high = whole.map(|corner| survey.corners[corner].over_m);
                let least = high.iter().copied().fold(f64::MAX, f64::min);
                let most = high.iter().copied().fold(f64::MIN, f64::max);
                let at = Geodetic::new(latitude, longitude, level_m);
                if least > to_m
                    || most < -FROM_UNDER_M
                    || most - least > STEEPEST * SQUARE_M
                    || !is_open(at, level_m, &waves.surf, ground_m)
                {
                    continue;
                }
                if away_m > FINE_WITHIN_M {
                    squares.push(whole);
                    continue;
                }
                for part in 0..FINER * FINER {
                    let (up, along) = (part / FINER, part % FINER);
                    squares.extend(survey.square(row + up, column + along, 1));
                }
            }
        }
        // Only the corners of squares that are drawn, for each is worked out every frame.
        let mut kept = vec![None; survey.corners.len()];
        for corner in squares.iter_mut().flatten() {
            let own = *corner;
            *corner = *kept[own].get_or_insert_with(|| {
                self.corners.push(survey.corners[own]);
                self.corners.len() - 1
            });
        }
        self.squares = squares;
        self.frame = Some(frame);
    }

    /// Draws the sea on the sand round `eye`, where the still sea stands at `level_m` and
    /// has waves of `wave_m` metres, `seconds` into its clock.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        snapshot: &Snapshot,
        eye: DVec3,
        (seconds, level_m, wave_m): (f64, f64, f64),
        ground_m: GroundM<'_>,
    ) {
        let surf = SurfRules::default();
        self.follow(snapshot, &surf, seconds);
        let waves = Swash {
            surf,
            from_s: self.from_s.unwrap_or(0.0),
            wave_m,
        };
        self.waves = Some(waves);
        let looks = self.looked.is_none_or(|(from, at_s, was_m)| {
            from.distance(eye) > LOOKED_AFTER_M
                || (was_m - level_m).abs() > LOOKED_AFTER_TIDE_M
                || !(0.0..LOOKED_EVERY_S).contains(&(seconds - at_s))
        });
        if looks {
            self.looked = Some((eye, seconds, level_m));
            self.look(eye, level_m, &waves, ground_m);
        }
        let render = ports.render.as_mut();
        erase(render, &mut self.sheet);
        erase(render, &mut self.foam);
        let Some(frame) = self.frame.filter(|_| !self.squares.is_empty()) else {
            return;
        };
        let (sheet, foam) = self.meshes(&waves, seconds);
        let Some((wet, white, _)) = self.materials_in(render) else {
            return;
        };
        self.sheet = show(render, sheet, wet, &frame);
        self.foam = show(render, foam, white, &frame);
    }

    /// The wet sand and the sheet of water, and the foam on it, `seconds` into the clock.
    fn meshes(&self, waves: &Swash, seconds: f64) -> (MeshData, MeshData) {
        let toward = waves.surf.toward();
        let now: Vec<Now> = self
            .corners
            .iter()
            .map(|corner| {
                let swash = waves.at(&corner.strand, seconds);
                let deep_m = swash.edge_m - corner.over_m;
                let wet = if deep_m > 0.0 {
                    1.0
                } else {
                    waves.wet(&corner.strand, seconds, corner.over_m)
                };
                // The foam goes up the beach and back with the water.
                let gone_m = swash.edge_m * FOAM_GOES;
                let (pulled_m, share) = corner.patchy;
                Now {
                    at: corner.at,
                    deep_m,
                    wet,
                    foam: (foam_at(&swash, deep_m, corner.over_m) * share).min(1.0),
                    map: (
                        corner.map.0 + pulled_m.0 - toward.0 * gone_m,
                        corner.map.1 + pulled_m.1 - toward.1 * gone_m,
                    ),
                    over_m: corner.over_m,
                    seen: corner.seen,
                }
            })
            .collect();
        let (mut sheet, mut foam) = (MeshData::default(), MeshData::default());
        // The picture repeats, so that the places on it may start anywhere near.
        let (east, north) = self.corners.first().map_or((0.0, 0.0), |corner| corner.map);
        let whole = |metres: f64| (metres / FOAM_WIDE_M).floor() * FOAM_WIDE_M;
        let (east, north) = (whole(east), whole(north));
        let on_picture = |now: &Now| {
            [
                ((now.map.0 - east) / FOAM_WIDE_M) as f32,
                ((now.map.1 - north) / FOAM_WIDE_M) as f32,
            ]
        };
        for square in &self.squares {
            let square = square.map(|corner| now[corner]);
            let is_wet = square.iter().any(|now| now.wet > 0.01 && now.over_m > 0.0);
            if square.iter().any(|now| now.deep_m <= 0.0) && is_wet {
                let dry: Vec<_> = part(&square, false)
                    .iter()
                    .map(|now| {
                        let [r, g, b] = WET;
                        let hides = (now.wet * WET_HIDES * now.seen) as f32;
                        (now.at + Vec3::Y * LIES_M as f32, [r, g, b, hides], [0.0; 2])
                    })
                    .collect();
                push_fan(&mut sheet, &dry);
            }
            let under = part(&square, true);
            if under.is_empty() {
                continue;
            }
            let water: Vec<_> = under
                .iter()
                .map(|now| {
                    let (at, color) = water_at(now);
                    (at, color, [0.0; 2])
                })
                .collect();
            push_fan(&mut sheet, &water);
            if under.iter().any(|now| now.foam * now.seen > 0.02) {
                let white: Vec<_> = under
                    .iter()
                    .map(|now| {
                        let [r, g, b, _] = FOAM;
                        let left = leaves(now.foam * now.seen);
                        (water_at(now).0, [r, g, b, left], on_picture(now))
                    })
                    .collect();
                push_fan(&mut foam, &white);
            }
        }
        (sheet, foam)
    }

    /// What the sheet and the foam are made of, made when first needed.
    fn materials_in(
        &mut self,
        render: &mut dyn RenderPort,
    ) -> Option<(MaterialHandle, MaterialHandle, TextureHandle)> {
        if self.materials.is_none() {
            let sheet = MaterialDesc {
                roughness: ROUGHNESS,
                alpha_blend: true,
                double_sided: true,
                depth_bias_fraction: DEPTH_BIAS_FRACTION,
                ..MaterialDesc::default()
            };
            let picture = render.create_texture(foam_picture()).ok()?;
            let foam = MaterialDesc {
                roughness: 0.9,
                base_color_texture: Some(picture),
                alpha_cutoff: FOAM_CUTOFF,
                double_sided: true,
                depth_bias_fraction: FOAM_BIAS_FRACTION,
                ..MaterialDesc::default()
            };
            let sheet = render.create_material(sheet).ok()?;
            let foam = render.create_material(foam).ok()?;
            self.materials = Some((sheet, foam, picture));
        }
        self.materials
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEVEL_M: f64 = 0.8;

    /// A beach that rises 5 m in 100 toward the north-east from the edge of the still sea.
    fn beach(latitude: f64, longitude: f64) -> Option<f64> {
        let edge = Geodetic::from_degrees(34.01, -118.5, 0.0);
        let north = (latitude - edge.latitude_rad) * MEAN_RADIUS_M;
        let east = (longitude - edge.longitude_rad) * MEAN_RADIUS_M * edge.latitude_rad.cos();
        Some(LEVEL_M + (north + east) * 0.5_f64.sqrt() * 0.05)
    }

    fn eye() -> DVec3 {
        Geodetic::from_degrees(34.01, -118.5, LEVEL_M + 2.0).to_ecef()
    }

    fn day() -> Swash {
        Swash {
            surf: SurfRules::default(),
            from_s: 0.0,
            wave_m: 0.6,
        }
    }

    #[test]
    fn the_picture_of_foam_leaves_the_share_it_is_asked_for() {
        let picture = foam_picture();
        assert_eq!(picture.validate(), Ok(()));
        for share in [0.1, 0.5, 0.9] {
            let alpha = leaves(share);
            let kept = picture
                .pixels
                .iter()
                .skip(3)
                .step_by(4)
                .filter(|own| f32::from(**own) / 255.0 * alpha >= FOAM_CUTOFF);
            let kept = kept.count() as f64 / (FOAM_PX * FOAM_PX) as f64;
            assert!((kept - share).abs() < 0.03, "{kept} of {share}");
        }
    }

    #[test]
    fn the_water_goes_up_and_down_the_sand_and_leaves_it_wet() {
        let mut layer = SwashLayer::default();
        layer.look(eye(), LEVEL_M, &day(), &beach);
        assert!(layer.count() > 500, "{}", layer.count());
        // The water stays under its edge, and over the sand.
        let highest = |mesh: &MeshData, is_so: &dyn Fn([f32; 4]) -> bool| {
            let shown = mesh.positions.iter().zip(&mesh.colors);
            shown
                .filter(|(_, color)| color[3] > 0.05 && is_so(**color))
                .map(|(at, _)| at[1])
                .fold(f32::MIN, f32::max)
        };
        let is_water = |color: [f32; 4]| color[0] > 0.2;
        let (mut most, mut least) = (f32::MIN, f32::MAX);
        for tick in 0..60 {
            let (sheet, foam) = layer.meshes(&day(), 400.0 + f64::from(tick) * 0.4);
            assert_eq!(sheet.validate(), Ok(()));
            assert!(foam.indices.is_empty() || foam.validate().is_ok());
            let water = highest(&sheet, &is_water);
            assert!(f64::from(water) < day().highest_m() + 0.1);
            most = most.max(water);
            least = least.min(water);
            assert!(highest(&sheet, &|color| !is_water(color)) > 0.1);
        }
        assert!(most > least + 0.15, "{least} to {most}");
    }

    #[test]
    fn there_is_none_in_a_harbour_or_on_a_calm_day_or_from_far_up() {
        let count = |eye: DVec3, waves: Swash, ground_m: GroundM<'_>| {
            let mut layer = SwashLayer::default();
            layer.look(eye, LEVEL_M, &waves, ground_m);
            layer.count()
        };
        assert!(count(eye(), day(), &beach) > 0);
        let calm = Swash {
            wave_m: 0.0,
            ..day()
        };
        assert_eq!(count(eye(), calm, &beach), 0);
        let up = Geodetic::from_degrees(34.01, -118.5, 200.0).to_ecef();
        assert_eq!(count(up, day(), &beach), 0);
        // Land again on the other side of the water.
        let harbour = |latitude: f64, longitude: f64| {
            beach(latitude, longitude).map(|ground_m| ground_m.max(LEVEL_M - 0.45))
        };
        assert_eq!(count(eye(), day(), &harbour), 0);
    }

    #[test]
    fn it_comes_with_the_breakers_and_is_drawn_and_taken_away() {
        let mut layer = SwashLayer::default();
        let surf = SurfRules::default();
        let crest = Geodetic::from_degrees(34.009, -118.501, LEVEL_M);
        let snapshot = Snapshot {
            entities: vec![ow_session::ReplicatedEntity {
                id: ow_session::NetId(3),
                transform: ow_math::Transform::from_translation(crest.to_ecef()),
                appearance: Appearance::Figure {
                    kind: StandIn::Breaker,
                    size: Vec3::ONE,
                    color: [0.0; 4],
                    ground_drop: 0.0,
                    dents: ow_session::Dents::NONE,
                },
                guise: None,
            }],
            tick: 1,
        };
        layer.follow(&snapshot, &surf, 700.0);
        let waves = Swash {
            from_s: layer.from_s.unwrap(),
            ..day()
        };
        let (east, north) = sea_map(crest);
        let there = waves.at(&Strand::new(&surf, east, north), 700.001);
        assert!(there.into < 0.001, "{there:?}");

        let mut ports = ClientPorts::null();
        layer.update(&mut ports, &snapshot, eye(), (700.0, LEVEL_M, 0.6), &beach);
        assert!(layer.sheet.is_some() && layer.waves().is_some());
        let far = Geodetic::from_degrees(34.2, -118.5, 300.0).to_ecef();
        layer.update(&mut ports, &snapshot, far, (701.0, LEVEL_M, 0.6), &beach);
        assert!(layer.sheet.is_none() && layer.foam.is_none());
    }
}
