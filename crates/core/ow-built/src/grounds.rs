//! Sports grounds, playgrounds and golf courses: what lies on them, what is painted there and
//! what stands there.
//!
//! The map has the outline of each and which game is played. The courts are laid out inside it
//! by the measures of the game: as many as there is room for, along the way they fit best, and
//! smaller than the rules say where the outline is. Everybody who holds the same tile lays out
//! the same.

use crate::car_park::{Laid, dot, each_area, left_of, point_at};
use crate::mesh::{BuiltMesh, Site, linear};
use crate::paint::Plan;
use crate::playground::put_up_playground;
use crate::tile::{BuiltTile, GeoPoint, PavedKind};
use ow_math::polygon::signed_area_m2;
use ow_math::{DVec3, SeededRng, hypot};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// How high over the ground a surface lies, what is laid on it, and the lines, in metres.
const SURFACE_M: f64 = 0.03;
const INNER_M: f64 = 0.06;
const LINES_M: f64 = 0.1;
/// How far what lies on a fairway is over the ground, in metres: its pieces are not laid where
/// those of the fairway are, so there has to be more between them.
const ON_GRASS_M: f64 = 0.14;
/// How wide lines are on hard courts and on grass, in metres.
const COURT_LINE_M: f64 = 0.06;
const FIELD_LINE_M: f64 = 0.12;
/// How wide a lane of a running track is, and the line where races end, in metres.
const LANE_M: f64 = 1.22;
const FINISH_M: f64 = 0.15;
/// How far what stands there goes into the ground, in metres.
pub(crate) const DEEP_M: f64 = 0.4;

/// Colours, as sRGB.
const WHITE: [u8; 3] = [228, 228, 222];
const TENNIS: [[u8; 3]; 3] = [[46, 98, 142], [62, 112, 84], [74, 88, 140]];
const TENNIS_ROUND: [[u8; 3]; 3] = [[58, 104, 74], [128, 66, 54], [58, 104, 74]];
const BASKETBALL: [[u8; 3]; 3] = [[122, 120, 116], [148, 84, 62], [64, 98, 122]];
const KEYS: [[u8; 3]; 3] = [[112, 72, 58], [62, 96, 80], [150, 92, 60]];
const ASPHALT: [u8; 3] = [112, 112, 113];
const CONCRETE: [u8; 3] = [168, 166, 158];
const TURF: [[u8; 3]; 2] = [[88, 108, 58], [98, 118, 66]];
const FAIRWAY: [[u8; 3]; 2] = [[90, 114, 58], [100, 126, 66]];
const GREEN: [u8; 3] = [108, 142, 78];
const SAND: [u8; 3] = [214, 198, 162];
const TRACK: [u8; 3] = [166, 82, 62];
const CLAY: [u8; 3] = [156, 108, 74];
const CHIPS: [[u8; 3]; 3] = [[166, 134, 98], [70, 100, 128], [152, 88, 68]];
pub(crate) const STEEL: [f32; 4] = [0.42, 0.43, 0.44, 1.0];
const FENCE: [f32; 4] = [0.05, 0.09, 0.06, 1.0];
const NET: [f32; 4] = [0.05, 0.05, 0.05, 1.0];
const PAINTED_WHITE: [f32; 4] = [0.75, 0.75, 0.72, 1.0];
const ORANGE: [f32; 4] = [0.75, 0.16, 0.02, 1.0];
pub(crate) const PLAY_COLORS: [[f32; 4]; 4] = [
    [0.62, 0.06, 0.04, 1.0],
    [0.04, 0.16, 0.5, 1.0],
    [0.72, 0.42, 0.03, 1.0],
    [0.05, 0.3, 0.1, 1.0],
];

/// The measures of a court or a field, in metres.
struct Measures {
    /// How long and how wide it is between its lines.
    court: Plan,
    /// The same with the room round it.
    room: Plan,
}

const TENNIS_M: Measures = Measures {
    court: (23.77, 10.97),
    room: (33.0, 15.5),
};
const BASKETBALL_M: Measures = Measures {
    court: (25.6, 15.24),
    room: (28.0, 17.5),
};
/// Half a court, with one hoop.
const HALF_COURT_M: Measures = Measures {
    court: (12.8, 13.4),
    room: (14.0, 15.0),
};
const HANDBALL_M: Measures = Measures {
    court: (10.36, 6.1),
    room: (13.5, 7.6),
};
const FOUR_SQUARE_M: Measures = Measures {
    court: (4.88, 4.88),
    room: (6.6, 6.6),
};
const TETHERBALL_M: Measures = Measures {
    court: (6.1, 6.1),
    room: (7.0, 7.0),
};
const VOLLEYBALL_M: Measures = Measures {
    court: (16.0, 8.0),
    room: (22.0, 14.0),
};
const SOCCER_M: Measures = Measures {
    court: (100.0, 64.0),
    room: (106.0, 70.0),
};
const FOOTBALL_M: Measures = Measures {
    court: (109.73, 48.77),
    room: (113.0, 53.0),
};

/// How much more than whole courts there has to be room for to lay one more out.
const NEARLY: f64 = 0.2;
/// The least a court may be shrunk for people to play on it.
const PLAYED_FROM: f64 = 0.9;
/// The same for a field of soccer or football, which people play on however small it is.
const SOCCER_FROM: f64 = 0.3;
/// The same for a diamond.
const BASEBALL_FROM: f64 = 0.5;
/// The least room to every side for people who throw a ball to one another, in metres.
const CATCH_FROM_M: f64 = 2.0;
/// How far it is from one base to the next on a full diamond, in metres.
const FULL_BASE_M: f64 = 27.43;
/// The most courts there are beside one another and after one another.
const MOST_COURTS: f64 = 12.0;

/// One court, by its middle, with the way it runs, one metre long, and how large it is against
/// what its measures say.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Court {
    at: Plan,
    along: Plan,
    scale: f64,
}

/// A four-sided piece of a surface or a line: its corners against the clock, its colour as
/// sRGB, and how far over the ground it lies, in metres.
pub(crate) type Piece = ([Plan; 4], [u8; 3], f64);

impl Court {
    /// The place so far along it and to its left, by its measures.
    fn on(&self, (along, left): Plan) -> Plan {
        let across = left_of(self.along);
        let (along, left) = (along * self.scale, left * self.scale);
        (
            self.at.0 + self.along.0 * along + across.0 * left,
            self.at.1 + self.along.1 * along + across.1 * left,
        )
    }

    /// The rectangle between two places on it.
    fn rectangle(&self, from: Plan, to: Plan) -> [Plan; 4] {
        [
            self.on(from),
            self.on((to.0, from.1)),
            self.on(to),
            self.on((from.0, to.1)),
        ]
    }

    /// A straight line between two places, so wide.
    fn line(&self, from: Plan, to: Plan, wide_m: f64) -> Option<[Plan; 4]> {
        let (a, b) = (self.on(from), self.on(to));
        let long_m = hypot(b.0 - a.0, b.1 - a.1);
        if long_m < 1e-3 {
            return None;
        }
        let half = wide_m * 0.5 / long_m;
        let aside = ((a.1 - b.1) * half, (b.0 - a.0) * half);
        Some([
            (a.0 - aside.0, a.1 - aside.1),
            (b.0 - aside.0, b.1 - aside.1),
            (b.0 + aside.0, b.1 + aside.1),
            (a.0 + aside.0, a.1 + aside.1),
        ])
    }
}

/// What is laid on a ground, as it grows.
#[derive(Default)]
struct Marks {
    pieces: Vec<Piece>,
    wide_m: f64,
}

impl Marks {
    fn rectangle(&mut self, court: &Court, from: Plan, to: Plan, color: [u8; 3]) {
        let corners = court.rectangle(from, to);
        self.pieces.push((corners, color, INNER_M));
    }

    fn line(&mut self, court: &Court, from: Plan, to: Plan) {
        let line = court.line(from, to, self.wide_m);
        self.pieces.extend(line.map(|line| (line, WHITE, LINES_M)));
    }

    /// The four lines of a rectangle between two places.
    fn frame(&mut self, court: &Court, from: Plan, to: Plan) {
        let corners = [from, (to.0, from.1), to, (from.0, to.1)];
        for (a, b) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            self.line(court, *a, *b);
        }
    }

    /// A part of a circle round a place from one angle to another, in radians against the
    /// clock from the way the court runs.
    fn arc(&mut self, court: &Court, middle: Plan, radius_m: f64, (from, to): (f64, f64)) {
        let steps = ((to - from).abs() * (radius_m * court.scale).sqrt() * 2.4)
            .ceil()
            .clamp(4.0, 40.0);
        let on = |step: f64| {
            let (sin, cos) = (from + (to - from) * step / steps).sin_cos();
            (middle.0 + radius_m * cos, middle.1 + radius_m * sin)
        };
        for step in 0..steps as u32 {
            self.line(court, on(f64::from(step)), on(f64::from(step) + 1.0));
        }
    }

    /// A round piece, or the part of one between two angles as for [`Self::arc`].
    fn fan(
        &mut self,
        court: &Court,
        (middle, radius_m): (Plan, f64),
        (from, to): (f64, f64),
        color: [u8; 3],
        over_m: f64,
    ) {
        let steps = ((to - from).abs() * 3.0).ceil().clamp(4.0, 20.0);
        let on = |step: f64| {
            let (sin, cos) = (from + (to - from) * step / steps).sin_cos();
            court.on((middle.0 + radius_m * cos, middle.1 + radius_m * sin))
        };
        for step in 0..steps as u32 / 2 {
            let step = f64::from(step) * 2.0;
            let corners = [court.on(middle), on(step), on(step + 1.0), on(step + 2.0)];
            self.pieces.push((corners, color, over_m));
        }
    }
}

/// The middle of a ground along the ways its longest side and the way to the left of it run,
/// and how far it reaches to each side of that, in metres.
pub(crate) fn reach_of(laid: &Laid<'_>) -> (Plan, Plan) {
    let (low, high) = laid.reach(laid.along);
    let (right, left) = laid.reach(left_of(laid.along));
    let middle = ((low + high) * 0.5, (right + left) * 0.5);
    (
        laid.plan(middle.0, middle.1),
        ((high - low) * 0.5, (left - right) * 0.5),
    )
}

/// Lays courts of some measures out in a ground.
fn courts(laid: &Laid<'_>, measures: &Measures) -> Vec<Court> {
    let (middle, half) = reach_of(laid);
    let fits = |turned: bool| {
        let (long, wide) = if turned { (half.1, half.0) } else { half };
        let count = |room_m: f64, one_m: f64| {
            (room_m * 2.0 / one_m + NEARLY)
                .floor()
                .clamp(1.0, MOST_COURTS)
        };
        let count = (count(long, measures.room.0), count(wide, measures.room.1));
        let scale = (long * 2.0 / count.0 / measures.court.0)
            .min(wide * 2.0 / count.1 / measures.court.1)
            .min(1.0);
        (scale, count)
    };
    let (straight, turned) = (fits(false), fits(true));
    // The way that takes the largest courts, and then the most of them.
    let covers = |(scale, count): (f64, Plan)| scale * scale * scale * count.0 * count.1;
    let is_turned = covers(turned) > covers(straight) * 1.01;
    let (scale, count) = if is_turned { turned } else { straight };
    let along = if is_turned {
        left_of(laid.along)
    } else {
        laid.along
    };
    let (long, wide) = if is_turned { (half.1, half.0) } else { half };
    let left = left_of(along);
    let mut found = Vec::new();
    for row in 0..count.0 as u32 {
        for column in 0..count.1 as u32 {
            let part = |index: u32, of: f64, half_m: f64| {
                ((f64::from(index) + 0.5) / of * 2.0 - 1.0) * half_m
            };
            let (on, aside) = (part(row, count.0, long), part(column, count.1, wide));
            let at = (
                middle.0 + along.0 * on + left.0 * aside,
                middle.1 + along.1 * on + left.1 * aside,
            );
            if laid.outline.holds(at) {
                found.push(Court { at, along, scale });
            }
        }
    }
    found
}

/// A number that is the same for everyone who holds the ground.
pub(crate) fn seed_of(laid: &Laid<'_>) -> u64 {
    let corner = laid.corners.first().copied().unwrap_or_default();
    (corner.0 * 7.0 + corner.1 * 13.0).abs() as u64
}

/// Whether a basketball court has room for two hoops.
fn is_half_court(laid: &Laid<'_>) -> bool {
    let whole = courts(laid, &BASKETBALL_M);
    whole.first().is_none_or(|court| court.scale < 0.72)
}

/// A baseball field, by its home plate, as a court whose way runs to second base, and how far
/// it is from one base to the next, in metres.
fn diamond(laid: &Laid<'_>) -> Option<(Court, f64)> {
    let cornered = cornered_diamond(laid);
    if cornered
        .as_ref()
        .is_some_and(|(_, base_m)| *base_m > FULL_BASE_M * BASEBALL_FROM)
    {
        return cornered;
    }
    // One whose corner is cut off or round, as most are: where there is room for bases.
    let fitted = fitted_diamond(laid);
    let base_of = |found: &Option<(Court, f64)>| found.as_ref().map_or(0.0, |(_, base_m)| *base_m);
    if base_of(&fitted) > base_of(&cornered) {
        fitted
    } else {
        cornered
    }
}

/// How many ways a diamond is turned to see where it fits, and how many steps across a ground
/// its plate is tried at.
const TURNED: u32 = 16;
const TRIED: u32 = 12;
/// How far beyond the bases and behind the plate there has to be ground, as shares of the way
/// between bases.
const BEYOND_BASES: f64 = 0.35;
const BEHIND_PLATE: f64 = 0.3;

/// The largest diamond that fits into a ground without a corner for its plate.
fn fitted_diamond(laid: &Laid<'_>) -> Option<(Court, f64)> {
    let (middle, half) = reach_of(laid);
    let left = left_of(laid.along);
    let most_m = (half.0.min(half.1) * 2.0 * 0.45).min(18.29);
    let fits = |court: &Court, base_m: f64| {
        let far = base_m * std::f64::consts::SQRT_2;
        let beyond = 1.0 + BEYOND_BASES;
        let corners = [
            (-base_m * BEHIND_PLATE, 0.0),
            (far * 0.5, far * 0.5 * beyond),
            (far * 0.5, -far * 0.5 * beyond),
            (far * beyond, 0.0),
            (far * 0.9, far * 0.42),
            (far * 0.9, -far * 0.42),
        ];
        corners.iter().all(|at| laid.outline.holds(court.on(*at)))
    };
    let mut best: Option<(Court, f64)> = None;
    for turned in 0..TURNED {
        let (sin, cos) = (f64::from(turned) * TAU / f64::from(TURNED)).sin_cos();
        let along = (
            laid.along.0 * cos + left.0 * sin,
            laid.along.1 * cos + left.1 * sin,
        );
        for cell in 0..TRIED * TRIED {
            let part = |index: u32| (f64::from(index) + 0.5) / f64::from(TRIED) * 2.0 - 1.0;
            let (on, aside) = (part(cell % TRIED) * half.0, part(cell / TRIED) * half.1);
            let at = (
                middle.0 + laid.along.0 * on + left.0 * aside,
                middle.1 + laid.along.1 * on + left.1 * aside,
            );
            let court = Court {
                at,
                along,
                scale: 1.0,
            };
            // Only one that is clearly larger is better, so that the first of two alike stays.
            let mut base_m = best.as_ref().map_or(2.0, |(_, base_m)| *base_m) + 0.5;
            while base_m <= most_m && fits(&court, base_m) {
                best = Some((court, base_m));
                base_m += 0.5;
            }
        }
    }
    best
}

/// A diamond whose plate is in a corner of its ground.
fn cornered_diamond(laid: &Laid<'_>) -> Option<(Court, f64)> {
    // Home is the corner nearest to a right one with long sides on both sides of it.
    let count = laid.corners.len();
    let corner = |index: usize| laid.corners.get(index % count.max(1)).copied();
    let mut best: Option<(f64, Court, f64)> = None;
    for index in 0..count {
        let (before, here, after) = (
            corner(index + count - 1)?,
            corner(index)?,
            corner(index + 1)?,
        );
        let side = |to: Plan| {
            let way = (to.0 - here.0, to.1 - here.1);
            let long_m = hypot(way.0, way.1).max(1e-6);
            ((way.0 / long_m, way.1 / long_m), long_m)
        };
        let ((a, a_m), (b, b_m)) = (side(before), side(after));
        let score = a_m.min(b_m) * (1.0 - dot(a, b).abs());
        let way = (a.0 + b.0, a.1 + b.1);
        let long = hypot(way.0, way.1);
        if long < 1e-3 || best.as_ref().is_some_and(|(most, ..)| *most >= score) {
            continue;
        }
        let along = (way.0 / long, way.1 / long);
        // Some room behind the plate, but not all there is on a small field.
        let back_m = (a_m.min(b_m) * 0.12).min(9.0);
        let at = (here.0 + along.0 * back_m, here.1 + along.1 * back_m);
        let court = Court {
            at,
            along,
            scale: 1.0,
        };
        best = Some((score, court, a_m.min(b_m)));
    }
    let (_, court, side_m) = best?;
    let base_m: f64 = if side_m > 85.0 { FULL_BASE_M } else { 18.29 };
    Some((court, base_m.min(side_m * 0.45)))
}

impl PavedKind {
    /// Whether it floats in a harbour.
    pub fn is_afloat(self) -> bool {
        matches!(self, Self::Dock | Self::Berth)
    }

    /// Whether it is ground for a game or for play, and not for vehicles.
    pub fn is_a_ground(self) -> bool {
        !self.has_bays()
            && !self.is_of_an_airfield()
            && !self.is_afloat()
            && !matches!(self, Self::Apron | Self::Forecourt | Self::Courtyard)
    }
}

/// A running track with its outer edge first and its inner one back again, and the lines
/// between its lanes.
fn track(corners: &[Plan]) -> Vec<Piece> {
    let half = corners.len() / 2;
    let (one, back) = corners.split_at(half);
    let across: Vec<(Plan, Plan)> = one
        .iter()
        .copied()
        .zip(back.iter().rev().copied())
        .collect();
    let wide_m = across
        .iter()
        .map(|(a, b)| hypot(b.0 - a.0, b.1 - a.1))
        .sum::<f64>()
        / across.len().max(1) as f64;
    let lanes = (wide_m / LANE_M).round().max(1.0);
    let line = COURT_LINE_M / wide_m.max(LANE_M);
    let mut pieces = Vec::new();
    for pair in across.windows(2) {
        let [now, next] = pair else { continue };
        let at = |(a, b): (Plan, Plan), share: f64| {
            (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
        };
        let mut strip = |from: f64, to: f64, color: [u8; 3], over_m: f64| {
            let corners = [at(*now, from), at(*next, from), at(*next, to), at(*now, to)];
            pieces.push((corners, color, over_m));
        };
        strip(0.0, 1.0, TRACK, SURFACE_M);
        for number in 0..=lanes as u32 {
            let from = (f64::from(number) / lanes).min(1.0 - line);
            strip(from, from + line, WHITE, LINES_M);
        }
    }
    // Where every race ends.
    if let [first, second, ..] = across.as_slice() {
        let long_m = hypot(second.0.0 - first.0.0, second.0.1 - first.0.1);
        let share = (FINISH_M / long_m.max(FINISH_M)).min(1.0);
        let on = |a: Plan, b: Plan| (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
        let corners = [
            first.0,
            on(first.0, second.0),
            on(first.1, second.1),
            first.1,
        ];
        pieces.push((corners, WHITE, LINES_M));
    }
    for (corners, ..) in &mut pieces {
        if signed_area_m2(corners) < 0.0 {
            corners.reverse();
        }
    }
    pieces
}

/// What lies on a ground and is painted there.
pub(crate) fn laid_on(laid: &Laid<'_>) -> Vec<Piece> {
    use PavedKind as Kind;
    if matches!(
        laid.area.kind,
        Kind::Mown | Kind::Cemetery | Kind::SoldiersCemetery
    ) {
        // The land is green there as it is.
        return Vec::new();
    }
    if laid.area.kind == Kind::Track {
        return track(&laid.corners);
    }
    let seed = seed_of(laid);
    let pick = |colors: &[[u8; 3]; 3]| colors[(seed % 3) as usize];
    let kind = laid.area.kind;
    let mut marks = Marks {
        wide_m: COURT_LINE_M,
        ..Marks::default()
    };
    let surface = match kind {
        Kind::Tennis => pick(&TENNIS_ROUND),
        Kind::Basketball => pick(&BASKETBALL),
        Kind::Handball | Kind::SkatePark => CONCRETE,
        Kind::FourSquare | Kind::Tetherball => ASPHALT,
        Kind::Volleyball | Kind::Bunker | Kind::Arena => SAND,
        Kind::Playground => pick(&CHIPS),
        Kind::Green | Kind::Tee => GREEN,
        Kind::Fairway => FAIRWAY[0],
        _ => TURF[0],
    };
    let over_m = match kind {
        // What lies in a fairway is over it.
        Kind::Green | Kind::Tee | Kind::Bunker => ON_GRASS_M,
        _ => SURFACE_M,
    };
    let whole = laid.pieces().into_iter();
    marks
        .pieces
        .extend(whole.map(|piece| (piece, surface, over_m)));
    match kind {
        Kind::Tennis => {
            for court in courts(laid, &TENNIS_M) {
                tennis_lines(&mut marks, &court, pick(&TENNIS));
            }
        }
        Kind::Basketball => basketball_lines(&mut marks, laid, pick(&KEYS)),
        Kind::Handball => {
            for court in courts(laid, &HANDBALL_M) {
                let (long, wide) = (HANDBALL_M.court.0 * 0.5, HANDBALL_M.court.1 * 0.5);
                marks.frame(&court, (-long, -wide), (long, wide));
                let short = -long + 4.88;
                marks.line(&court, (short, -wide), (short, wide));
            }
        }
        Kind::FourSquare => {
            for court in courts(laid, &FOUR_SQUARE_M) {
                let half = FOUR_SQUARE_M.court.0 * 0.5;
                marks.frame(&court, (-half, -half), (half, half));
                marks.line(&court, (-half, 0.0), (half, 0.0));
                marks.line(&court, (0.0, -half), (0.0, half));
            }
        }
        Kind::Tetherball => {
            for court in courts(laid, &TETHERBALL_M) {
                let half = TETHERBALL_M.court.0 * 0.5;
                marks.arc(&court, (0.0, 0.0), half, (0.0, TAU));
                marks.line(&court, (-half, 0.0), (half, 0.0));
            }
        }
        Kind::Volleyball => {
            for court in courts(laid, &VOLLEYBALL_M) {
                let half = (VOLLEYBALL_M.court.0 * 0.5, VOLLEYBALL_M.court.1 * 0.5);
                marks.frame(&court, (-half.0, -half.1), half);
            }
        }
        Kind::Soccer => soccer_lines(&mut marks, laid),
        Kind::Football => football_lines(&mut marks, laid),
        Kind::Baseball => baseball_lines(&mut marks, laid),
        _ => {}
    }
    marks.pieces
}

fn tennis_lines(marks: &mut Marks, court: &Court, color: [u8; 3]) {
    let (long, wide) = (TENNIS_M.court.0 * 0.5, TENNIS_M.court.1 * 0.5);
    let (single, service) = (4.115, 6.4);
    marks.rectangle(court, (-long, -wide), (long, wide), color);
    marks.frame(court, (-long, -wide), (long, wide));
    for side in [-1.0, 1.0] {
        marks.line(court, (-long, side * single), (long, side * single));
        marks.line(court, (side * service, -single), (side * service, single));
        marks.line(court, (side * long, 0.0), (side * (long - 0.3), 0.0));
    }
    marks.line(court, (-service, 0.0), (service, 0.0));
}

/// How far a hoop and its board are from the line behind them, how far the free throw line is,
/// and how wide the key is, in metres.
const HOOP_M: f64 = 1.6;
const BOARD_M: f64 = 1.2;
const FREE_THROW_M: f64 = 5.8;
const KEY_M: f64 = 3.66;

/// The ends of the basketball courts of a ground that have a hoop: each as a court whose way
/// runs from the line behind the hoop into the court, with that line at its middle.
fn hoops(laid: &Laid<'_>) -> Vec<Court> {
    let is_half = is_half_court(laid);
    let measures = if is_half {
        &HALF_COURT_M
    } else {
        &BASKETBALL_M
    };
    let long = measures.court.0 * 0.5;
    let mut ends = Vec::new();
    for court in courts(laid, measures) {
        ends.push(Court {
            at: court.on((-long, 0.0)),
            ..court
        });
        if !is_half {
            ends.push(Court {
                at: court.on((long, 0.0)),
                along: (-court.along.0, -court.along.1),
                ..court
            });
        }
    }
    ends
}

fn basketball_lines(marks: &mut Marks, laid: &Laid<'_>, key: [u8; 3]) {
    let is_half = is_half_court(laid);
    let measures = if is_half {
        &HALF_COURT_M
    } else {
        &BASKETBALL_M
    };
    let (long, wide) = (measures.court.0 * 0.5, measures.court.1 * 0.5);
    for court in courts(laid, measures) {
        marks.frame(&court, (-long, -wide), (long, wide));
        if !is_half {
            marks.line(&court, (0.0, -wide), (0.0, wide));
            marks.arc(&court, (0.0, 0.0), 1.83, (0.0, TAU));
        }
    }
    for end in hoops(laid) {
        let half = KEY_M * 0.5;
        marks.rectangle(&end, (0.0, -half), (FREE_THROW_M, half), key);
        marks.frame(&end, (0.0, -half), (FREE_THROW_M, half));
        marks.arc(&end, (FREE_THROW_M, 0.0), 1.83, (-FRAC_PI_2, FRAC_PI_2));
        // Three points are from beyond this.
        let three_m = 6.02;
        marks.arc(&end, (HOOP_M, 0.0), three_m, (-FRAC_PI_2, FRAC_PI_2));
        for side in [-three_m, three_m] {
            marks.line(&end, (0.0, side), (HOOP_M, side));
        }
    }
}

fn soccer_lines(marks: &mut Marks, laid: &Laid<'_>) {
    for court in courts(laid, &SOCCER_M) {
        marks.wide_m = FIELD_LINE_M;
        let (long, wide) = (SOCCER_M.court.0 * 0.5, SOCCER_M.court.1 * 0.5);
        let stripes = 10;
        for stripe in (0..stripes).step_by(2) {
            let from = -long + f64::from(stripe) * 2.0 * long / f64::from(stripes);
            let to = from + 2.0 * long / f64::from(stripes);
            marks.rectangle(&court, (from, -wide), (to, wide), TURF[1]);
        }
        marks.frame(&court, (-long, -wide), (long, wide));
        marks.line(&court, (0.0, -wide), (0.0, wide));
        marks.arc(&court, (0.0, 0.0), 9.15, (0.0, TAU));
        for side in [-1.0, 1.0] {
            for (deep, half) in [(16.5, 20.16), (5.5, 9.16)] {
                let from = (side * long, -half);
                marks.line(&court, from, (side * (long - deep), -half));
                marks.line(&court, (side * long, half), (side * (long - deep), half));
                let across = side * (long - deep);
                marks.line(&court, (across, -half), (across, half));
            }
            // The part of the circle round the penalty mark that is out of the box.
            let turned = if side > 0.0 { PI } else { 0.0 };
            let part = (5.5_f64 / 9.15).acos();
            marks.arc(
                &court,
                (side * (long - 11.0), 0.0),
                9.15,
                (turned - part, turned + part),
            );
        }
    }
}

fn football_lines(marks: &mut Marks, laid: &Laid<'_>) {
    for court in courts(laid, &FOOTBALL_M) {
        marks.wide_m = FIELD_LINE_M;
        let (long, wide) = (FOOTBALL_M.court.0 * 0.5, FOOTBALL_M.court.1 * 0.5);
        let yards_5 = 4.572;
        let goal = yards_5 * 10.0;
        for stripe in (0..20).step_by(2) {
            let from = -goal + f64::from(stripe) * yards_5;
            marks.rectangle(&court, (from, -wide), (from + yards_5, wide), TURF[1]);
        }
        marks.frame(&court, (-long, -wide), (long, wide));
        for line in 0..=20 {
            let on = -goal + f64::from(line) * yards_5;
            marks.line(&court, (on, -wide), (on, wide));
            // The short marks that a play begins between.
            for side in [-8.1, 8.1] {
                marks.line(&court, (on - 0.4, side), (on + 0.4, side));
            }
        }
    }
}

fn baseball_lines(marks: &mut Marks, laid: &Laid<'_>) {
    let Some((court, base_m)) = diamond(laid) else {
        return;
    };
    marks.wide_m = FIELD_LINE_M;
    let quarter = PI * 0.25;
    let far = base_m * std::f64::consts::SQRT_2;
    let first = (base_m * quarter.cos(), -base_m * quarter.sin());
    // The clay from the lines round to behind second base, with the grass within the bases.
    let mound = (base_m * 0.672, 0.0);
    marks.fan(&court, (mound, base_m * 1.056), (0.0, TAU), CLAY, INNER_M);
    let inside = 0.86;
    let middle = far * 0.5;
    let square = [
        (middle - far * 0.5 * inside, 0.0),
        (middle, -far * 0.5 * inside),
        (middle + far * 0.5 * inside, 0.0),
        (middle, far * 0.5 * inside),
    ];
    let square = square.map(|at| court.on(at));
    let on_clay = INNER_M + 0.01;
    marks.pieces.push((square, TURF[1], on_clay));
    marks.fan(&court, (mound, 2.74), (0.0, TAU), CLAY, on_clay + 0.01);
    let home = ((0.0, 0.0), base_m * 0.15);
    marks.fan(&court, home, (0.0, TAU), CLAY, on_clay + 0.01);
    marks.line(&court, (mound.0, -0.3), (mound.0, 0.3));
    // The lines go on to the edge of the field.
    let (_, half) = reach_of(laid);
    let most_m = (hypot(half.0, half.1) * 2.0) as u32;
    for side in [-1.0, 1.0] {
        let on = |far_m: f64| (far_m * quarter.cos(), side * far_m * quarter.sin());
        let end = (1..most_m)
            .map(f64::from)
            .take_while(|far_m| laid.outline.holds(court.on(on(*far_m))))
            .last()
            .unwrap_or(base_m);
        marks.line(&court, (0.0, 0.0), on(end));
    }
    for base in [first, (far, 0.0), (first.0, -first.1), (0.2, 0.0)] {
        let half = 0.25;
        let corners = [(-half, 0.0), (0.0, -half), (half, 0.0), (0.0, half)];
        let corners = corners.map(|by| court.on((base.0 + by.0, base.1 + by.1)));
        marks.pieces.push((corners, WHITE, LINES_M + 0.01));
    }
}

/// What stands on a ground is put up with this: places are metres along the way of a court, to
/// its left and up from the ground.
pub(crate) struct Kit<'a> {
    pub(crate) mesh: &'a mut BuiltMesh,
    pub(crate) site: Site,
    pub(crate) along: Plan,
}

impl Kit<'_> {
    fn world(&self, (along, left, up): (f64, f64, f64)) -> DVec3 {
        let across = left_of(self.along);
        self.site.world(
            self.along.0 * along + across.0 * left,
            self.along.1 * along + across.1 * left,
            up,
        )
    }

    /// A flat piece that is seen from the side its corners go round against the clock.
    pub(crate) fn face(&mut self, corners: [(f64, f64, f64); 4], color: [f32; 4]) {
        self.mesh
            .quad(corners.map(|corner| self.world(corner)), color);
    }

    /// A block between two of its corners.
    pub(crate) fn block(&mut self, from: (f64, f64, f64), to: (f64, f64, f64), color: [f32; 4]) {
        let (low, high) = (
            (from.0.min(to.0), from.1.min(to.1), from.2.min(to.2)),
            (from.0.max(to.0), from.1.max(to.1), from.2.max(to.2)),
        );
        let at = |x: bool, y: bool, z: bool| {
            self.world((
                if x { high.0 } else { low.0 },
                if y { high.1 } else { low.1 },
                if z { high.2 } else { low.2 },
            ))
        };
        let (o, l) = (false, true);
        let faces = [
            [at(o, o, l), at(l, o, l), at(l, l, l), at(o, l, l)],
            [at(o, o, o), at(l, o, o), at(l, o, l), at(o, o, l)],
            [at(l, o, o), at(l, l, o), at(l, l, l), at(l, o, l)],
            [at(l, l, o), at(o, l, o), at(o, l, l), at(l, l, l)],
            [at(o, l, o), at(o, o, o), at(o, o, l), at(o, l, l)],
            [at(o, l, o), at(l, l, o), at(l, o, o), at(o, o, o)],
        ];
        for face in faces {
            self.mesh.quad(face, color);
        }
    }

    /// A post that stands on the ground, so high and so thick.
    pub(crate) fn post(&mut self, (along, left): Plan, high_m: f64, thick_m: f64, color: [f32; 4]) {
        let half = thick_m * 0.5;
        self.block(
            (along - half, left - half, -DEEP_M),
            (along + half, left + half, high_m),
            color,
        );
    }

    /// A bar from one place to another.
    pub(crate) fn bar(
        &mut self,
        from: (f64, f64, f64),
        to: (f64, f64, f64),
        thick_m: f64,
        color: [f32; 4],
    ) {
        let (a, b) = (self.world(from), self.world(to));
        let up = self.world((0.0, 0.0, 1.0)) - self.world((0.0, 0.0, 0.0));
        let way = (b - a).normalize_or(DVec3::ZERO);
        let side = if way.dot(up).abs() > 0.95 {
            self.world((1.0, 0.0, 0.0)) - self.world((0.0, 0.0, 0.0))
        } else {
            up
        };
        let across = way.cross(side).normalize_or(DVec3::ZERO) * (thick_m * 0.5);
        let over = across.cross(way).normalize_or(DVec3::ZERO) * (thick_m * 0.5);
        let ring = |end: DVec3| {
            [
                end + across + over,
                end - across + over,
                end - across - over,
                end + across - over,
            ]
        };
        let (low, high) = (ring(a), ring(b));
        for index in 0..4 {
            let next = (index + 1) % 4;
            self.mesh
                .quad([low[index], high[index], high[next], low[next]], color);
        }
    }

    /// A thin sheet that is seen from both sides.
    pub(crate) fn sheet(&mut self, corners: [(f64, f64, f64); 4], color: [f32; 4]) {
        let [a, b, c, d] = corners.map(|corner| self.world(corner));
        self.mesh.quad([a, b, c, d], color);
        self.mesh.quad([d, c, b, a], color);
    }

    /// A net of strings in a flat piece: how many there are between its first two corners and
    /// between its second and its third.
    fn strings(
        &mut self,
        corners: [(f64, f64, f64); 4],
        (along, up): (u32, u32),
        thick_m: f64,
        color: [f32; 4],
    ) {
        let mix = |a: (f64, f64, f64), b: (f64, f64, f64), share: f64| {
            (
                a.0 + (b.0 - a.0) * share,
                a.1 + (b.1 - a.1) * share,
                a.2 + (b.2 - a.2) * share,
            )
        };
        let [a, b, c, d] = corners;
        for string in 0..=along {
            let share = f64::from(string) / f64::from(along.max(1));
            self.bar(mix(a, b, share), mix(d, c, share), thick_m, color);
        }
        for string in 0..=up {
            let share = f64::from(string) / f64::from(up.max(1));
            self.bar(mix(a, d, share), mix(b, c, share), thick_m, color);
        }
    }
}

/// Adds what stands on the grounds of a tile: nets, hoops, goals, fences and what children play
/// on. All of it is solid.
pub(crate) fn add_grounds(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    if !tile.areas.iter().any(|area| area.kind.is_a_ground()) {
        return;
    }
    each_area(tile, &mut |_, laid, frame| {
        if !laid.area.kind.is_a_ground() {
            return;
        }
        let (height_m, rise) = laid.plane();
        let mut kit_at = |at: Plan, along: Plan, put: &mut dyn FnMut(&mut Kit<'_>)| {
            let ground_m = height_m + dot(rise, at);
            put(&mut Kit {
                mesh,
                site: Site::at(point_at(frame, at), ground_m),
                along,
            });
        };
        put_up(laid, &mut kit_at);
    });
}

/// A court, a field or a basket of a tile, for those who play there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GameCourt {
    /// Which game: [`PavedKind::Tennis`], [`PavedKind::Volleyball`],
    /// [`PavedKind::Basketball`], [`PavedKind::Soccer`], [`PavedKind::Football`] or
    /// [`PavedKind::Baseball`].
    pub kind: PavedKind,
    /// The middle of the court, of the end line under a basket, or the plate of a diamond. Of
    /// a ground without room for bases it is the middle.
    pub point: GeoPoint,
    /// The compass direction from one end of the court to the other, from under the basket into
    /// the court, or from the plate to second base, in radians.
    pub heading_rad: f64,
    /// How large it is, as a share of a full one.
    pub scale: f64,
    /// How far there is room to every side of its middle, in metres, if it is meant for baseball
    /// and has no room for bases.
    pub ring_m: Option<f64>,
}

/// How far there is ground to every side of the middle of an outline, in metres, and the place
/// with the most room near that middle.
fn room_in(laid: &Laid<'_>) -> (Plan, f64) {
    const STEPS: u32 = 7;
    let (middle, half) = reach_of(laid);
    let left = left_of(laid.along);
    let most_m = half.0.min(half.1);
    let room_m = |at: Plan| {
        let holds = |far_m: f64| {
            (0..8).all(|turned| {
                let (sin, cos) = (f64::from(turned) * FRAC_PI_2 * 0.5).sin_cos();
                laid.outline.holds((at.0 + cos * far_m, at.1 + sin * far_m))
            })
        };
        let steps = (1..=(most_m / 0.5) as u32).map(|step| f64::from(step) * 0.5);
        steps
            .take_while(|far_m| holds(*far_m))
            .last()
            .unwrap_or(0.0)
    };
    let mut best = (middle, room_m(middle));
    for cell in 0..STEPS * STEPS {
        let part = |index: u32| (f64::from(index) + 0.5) / f64::from(STEPS) * 2.0 - 1.0;
        let (on, aside) = (part(cell % STEPS) * half.0, part(cell / STEPS) * half.1);
        let at = (
            middle.0 + laid.along.0 * on + left.0 * aside,
            middle.1 + laid.along.1 * on + left.1 * aside,
        );
        let room_m = room_m(at);
        if room_m > best.1 + 1.0 {
            best = (at, room_m);
        }
    }
    best
}

/// The courts of a tile that are as large as their game wants them.
pub fn game_courts(tile: &BuiltTile) -> Vec<GameCourt> {
    let mut found = Vec::new();
    each_area(tile, &mut |_, laid, frame| {
        let kind = laid.area.kind;
        let courts = match kind {
            PavedKind::Tennis => courts(laid, &TENNIS_M),
            PavedKind::Volleyball => courts(laid, &VOLLEYBALL_M),
            PavedKind::Basketball => hoops(laid),
            PavedKind::Soccer => courts(laid, &SOCCER_M),
            PavedKind::Football => courts(laid, &FOOTBALL_M),
            PavedKind::Baseball => diamond(laid)
                .map(|(court, base_m)| Court {
                    scale: base_m / FULL_BASE_M,
                    ..court
                })
                .into_iter()
                .collect(),
            _ => return,
        };
        let least = match kind {
            PavedKind::Soccer | PavedKind::Football => SOCCER_FROM,
            PavedKind::Baseball => BASEBALL_FROM,
            _ => PLAYED_FROM,
        };
        let of = |court: &Court, ring_m: Option<f64>| GameCourt {
            kind,
            point: point_at(frame, court.at),
            heading_rad: court.along.0.atan2(court.along.1),
            scale: court.scale,
            ring_m,
        };
        let large = courts.iter().filter(|court| court.scale > least);
        let before = found.len();
        found.extend(large.map(|court| of(court, None)));
        if kind == PavedKind::Baseball && found.len() == before {
            // Without room for bases, people throw a ball to one another.
            let (at, room_m) = room_in(laid);
            let court = Court {
                at,
                along: laid.along,
                scale: 1.0,
            };
            if room_m >= CATCH_FROM_M {
                found.push(of(&court, Some(room_m)));
            }
        }
    });
    found
}

/// A running track that goes all the way round.
#[derive(Debug, Clone, PartialEq)]
pub struct RunningTrack {
    /// Its inner and its outer edge, side by side, the way people run: against the clock as
    /// seen from above. It begins at the line where races end and comes back to it.
    pub edges: Vec<(GeoPoint, GeoPoint)>,
}

/// The running tracks of a tile that go all the way round. Straight ones are left out.
pub fn running_tracks(tile: &BuiltTile) -> Vec<RunningTrack> {
    let mut found = Vec::new();
    each_area(tile, &mut |_, laid, frame| {
        if laid.area.kind != PavedKind::Track {
            return;
        }
        let half = laid.corners.len() / 2;
        let (outer, back) = laid.corners.split_at(half);
        let (Some(first), Some(last)) = (outer.first(), outer.last()) else {
            return;
        };
        if hypot(first.0 - last.0, first.1 - last.1) > COMES_ROUND_M || half < 4 {
            return;
        }
        let mut edges: Vec<(GeoPoint, GeoPoint)> = outer
            .iter()
            .zip(back.iter().rev())
            .map(|(outer, inner)| (point_at(frame, *inner), point_at(frame, *outer)))
            .collect();
        if signed_area_m2(outer) < 0.0 {
            edges.reverse();
        }
        found.push(RunningTrack { edges });
    });
    found
}

/// How near its beginning a track that goes all the way round ends, in metres.
const COMES_ROUND_M: f64 = 2.0;

/// Hands on a kit that puts things up at a place, along a way.
pub(crate) type KitAt<'a> = dyn FnMut(Plan, Plan, &mut dyn FnMut(&mut Kit<'_>)) + 'a;

fn put_up(laid: &Laid<'_>, kit_at: &mut KitAt<'_>) {
    use PavedKind as Kind;
    match laid.area.kind {
        Kind::Tennis => {
            let courts = courts(laid, &TENNIS_M);
            for court in &courts {
                kit_at(court.at, court.along, &mut |kit| {
                    net(kit, 6.4 * court.scale, (0.0, 1.0), 26);
                });
            }
            let has_room = courts.first().is_some_and(|court| {
                let (_, half) = reach_of(laid);
                half.0.max(half.1) * 2.0 > court.scale * TENNIS_M.court.0 + 4.0
            });
            if has_room {
                fence(laid, kit_at, 3.0);
            }
        }
        Kind::Volleyball => {
            for court in courts(laid, &VOLLEYBALL_M) {
                kit_at(court.at, court.along, &mut |kit| {
                    net(kit, 4.9 * court.scale, (1.43, 2.43), 20);
                });
            }
        }
        Kind::Basketball => {
            for end in hoops(laid) {
                kit_at(end.at, end.along, &mut hoop);
            }
        }
        Kind::Handball => {
            for court in courts(laid, &HANDBALL_M) {
                let (long, wide) = (
                    HANDBALL_M.court.0 * 0.5 * court.scale,
                    HANDBALL_M.court.1 * 0.5 * court.scale,
                );
                kit_at(court.at, court.along, &mut |kit| {
                    let wall = linear([196, 188, 172], 1.0);
                    kit.block(
                        (-long - 0.25, -wide, -DEEP_M),
                        (-long, wide, 4.88 * court.scale),
                        wall,
                    );
                });
            }
        }
        Kind::Tetherball => {
            for court in courts(laid, &TETHERBALL_M) {
                kit_at(court.at, court.along, &mut |kit| {
                    kit.post((0.0, 0.0), 3.05, 0.07, STEEL);
                    kit.bar((0.0, 0.0, 3.0), (0.28, 0.1, 1.2), 0.015, NET);
                    kit.block((0.2, 0.0, 1.0), (0.4, 0.2, 1.2), PLAY_COLORS[2]);
                });
            }
        }
        Kind::Soccer => {
            for court in courts(laid, &SOCCER_M) {
                let long = SOCCER_M.court.0 * 0.5;
                for side in [-1.0, 1.0] {
                    let along = (-court.along.0 * side, -court.along.1 * side);
                    let size = court.scale.max(0.45);
                    kit_at(court.on((side * long, 0.0)), along, &mut |kit| {
                        goal(kit, size);
                    });
                }
            }
        }
        Kind::Football => {
            for court in courts(laid, &FOOTBALL_M) {
                let long = FOOTBALL_M.court.0 * 0.5;
                for side in [-1.0, 1.0] {
                    kit_at(court.on((side * long, 0.0)), court.along, &mut |kit| {
                        let yellow = linear([226, 188, 40], 1.0);
                        kit.post((0.0, 0.0), 3.05, 0.17, yellow);
                        kit.bar((0.0, -2.82, 3.05), (0.0, 2.82, 3.05), 0.12, yellow);
                        for left in [-2.82, 2.82] {
                            kit.bar((0.0, left, 3.0), (0.0, left, 9.1), 0.1, yellow);
                        }
                    });
                }
            }
        }
        Kind::Baseball => {
            if let Some((court, base_m)) = diamond(laid) {
                kit_at(court.at, court.along, &mut |kit| backstop(kit, base_m));
            }
        }
        Kind::Playground => put_up_playground(laid, kit_at),
        Kind::SkatePark => skate_park(laid, kit_at),
        Kind::Green => {
            let (middle, _) = reach_of(laid);
            if laid.outline.holds(middle) {
                kit_at(middle, laid.along, &mut |kit| {
                    kit.post((0.0, 0.0), 2.2, 0.03, PAINTED_WHITE);
                    // The hole it stands in, which is not cut into the ground.
                    let over_m = ON_GRASS_M + 0.012;
                    let hole = [(0.11, 0.0), (0.0, 0.11), (-0.11, 0.0), (0.0, -0.11)];
                    kit.sheet(hole.map(|(x, y)| (x, y, over_m)), NET);
                    let flag = [
                        (0.0, 0.0, 2.15),
                        (0.0, 0.45, 2.05),
                        (0.0, 0.45, 1.95),
                        (0.0, 0.0, 1.8),
                    ];
                    kit.sheet(flag, PLAY_COLORS[0]);
                });
            }
        }
        _ => {}
    }
}

/// A net across a court, so far to each side of its middle and between two heights, with so
/// many strings.
fn net(kit: &mut Kit<'_>, half_m: f64, (low_m, high_m): Plan, strings: u32) {
    for side in [-half_m, half_m] {
        kit.post((0.0, side), high_m + 0.05, 0.08, FENCE);
    }
    let corners = [
        (0.0, -half_m, low_m + 0.05),
        (0.0, half_m, low_m + 0.05),
        (0.0, half_m, high_m - 0.04),
        (0.0, -half_m, high_m - 0.04),
    ];
    kit.strings(corners, (strings, 5), 0.012, NET);
    kit.block(
        (-0.02, -half_m, high_m - 0.07),
        (0.02, half_m, high_m),
        PAINTED_WHITE,
    );
}

/// A hoop on its board and its post, over the line behind it.
fn hoop(kit: &mut Kit<'_>) {
    kit.post((-0.5, 0.0), 3.3, 0.14, STEEL);
    kit.bar((-0.5, 0.0, 3.25), (BOARD_M, 0.0, 3.25), 0.09, STEEL);
    kit.bar((-0.5, 0.0, 2.4), (BOARD_M - 0.02, 0.0, 3.1), 0.06, STEEL);
    let (wide, low, high) = (0.91, 2.9, 3.97);
    kit.block(
        (BOARD_M, -wide, low),
        (BOARD_M + 0.04, wide, high),
        PAINTED_WHITE,
    );
    // The square that is aimed at.
    let face = BOARD_M + 0.05;
    for (from, to) in [
        ((-0.3, 3.05), (0.3, 3.05)),
        ((-0.3, 3.5), (0.3, 3.5)),
        ((-0.3, 3.05), (-0.3, 3.5)),
        ((0.3, 3.05), (0.3, 3.5)),
    ] {
        kit.bar((face, from.0, from.1), (face, to.0, to.1), 0.05, ORANGE);
    }
    let (middle, radius) = (BOARD_M + 0.4, 0.23);
    let sides = 12;
    let ring = |step: u32, radius: f64, up: f64| {
        let (sin, cos) = (f64::from(step) / f64::from(sides) * TAU).sin_cos();
        (middle + radius * cos, radius * sin, up)
    };
    for step in 0..sides {
        kit.bar(
            ring(step, radius, 3.05),
            ring(step + 1, radius, 3.05),
            0.025,
            ORANGE,
        );
        kit.bar(
            ring(step, radius, 3.04),
            ring(step + 1, radius * 0.6, 2.62),
            0.012,
            PAINTED_WHITE,
        );
    }
    kit.bar(
        (face, 0.0, 3.05),
        (middle - radius, 0.0, 3.05),
        0.06,
        ORANGE,
    );
}

/// A goal with its net, whose mouth is towards the way of the kit.
fn goal(kit: &mut Kit<'_>, size: f64) {
    let (half, high, deep) = (3.66 * size, 2.44 * size.max(0.8), 2.0 * size);
    for side in [-half, half] {
        kit.post((0.0, side), high, 0.12, PAINTED_WHITE);
        kit.bar((0.0, side, high), (-deep, side, 0.0), 0.05, PAINTED_WHITE);
    }
    kit.bar((0.0, -half, high), (0.0, half, high), 0.12, PAINTED_WHITE);
    let back = [
        (-deep, -half, 0.02),
        (-deep, half, 0.02),
        (0.0, half, high),
        (0.0, -half, high),
    ];
    kit.strings(back, (18, 8), 0.012, PAINTED_WHITE);
}

/// The fence behind the plate, and a bench to each side.
fn backstop(kit: &mut Kit<'_>, base_m: f64) {
    let back = -(base_m * 0.25).min(6.0);
    let half = (base_m * 0.16).max(2.5);
    let high = 4.5;
    let places = [
        (back + half * 0.9, -half * 2.0),
        (back, -half),
        (back, half),
        (back + half * 0.9, half * 2.0),
    ];
    for pair in places.windows(2) {
        let [a, b] = pair else { continue };
        let corners = [
            (a.0, a.1, 0.05),
            (b.0, b.1, 0.05),
            (b.0, b.1, high),
            (a.0, a.1, high),
        ];
        kit.strings(corners, (10, 9), 0.02, STEEL);
    }
    for place in places {
        kit.post(place, high, 0.1, STEEL);
    }
    for side in [-1.0, 1.0] {
        let (from, to) = (base_m * 0.35, base_m * 0.35 + 5.0);
        let left = side * (from + 5.5);
        kit.block((from, left - 0.2, 0.4), (to, left + 0.2, 0.46), STEEL);
        for leg in [from + 0.4, to - 0.4] {
            kit.post((leg, left), 0.4, 0.08, STEEL);
        }
    }
}

/// How far the posts of a fence are from one another, how far in from the edge it stands, and
/// how wide the ways in are, in metres.
const FENCE_POSTS_M: f64 = 3.0;
const FENCE_IN_M: f64 = 0.3;
const WAY_IN_M: f64 = 1.8;

/// A fence round a ground, with a way in through the middle of its longer sides.
fn fence(laid: &Laid<'_>, kit_at: &mut KitAt<'_>, high_m: f64) {
    let (middle, _) = reach_of(laid);
    let next = laid.corners.iter().cycle().skip(1);
    for (a, b) in laid.corners.iter().zip(next) {
        let (way, long_m) = ((b.0 - a.0, b.1 - a.1), hypot(b.0 - a.0, b.1 - a.1));
        if long_m < 1.0 {
            continue;
        }
        let way = (way.0 / long_m, way.1 / long_m);
        let left = left_of(way);
        let inward = if dot((middle.0 - a.0, middle.1 - a.1), left) > 0.0 {
            FENCE_IN_M
        } else {
            -FENCE_IN_M
        };
        let half_in = if long_m > 12.0 { WAY_IN_M * 0.5 } else { 0.0 };
        let parts = if half_in > 0.0 {
            vec![
                (0.0, long_m * 0.5 - half_in),
                (long_m * 0.5 + half_in, long_m),
            ]
        } else {
            vec![(0.0, long_m)]
        };
        for (from, to) in parts {
            let count = ((to - from) / FENCE_POSTS_M).ceil().max(1.0);
            for step in 0..count as u32 {
                let on = |step: f64| from + (to - from) * step / count;
                let (start, end) = (on(f64::from(step)), on(f64::from(step) + 1.0));
                // Each stretch stands on its own ground.
                let at = (
                    a.0 + way.0 * start + left.0 * inward,
                    a.1 + way.1 * start + left.1 * inward,
                );
                let reach_m = end - start;
                let is_last = step + 1 == count as u32;
                kit_at(at, way, &mut |kit| {
                    kit.post((0.0, 0.0), high_m, 0.07, FENCE);
                    if is_last {
                        kit.post((reach_m, 0.0), high_m, 0.07, FENCE);
                    }
                    let corners = [
                        (0.0, 0.0, 0.08),
                        (reach_m, 0.0, 0.08),
                        (reach_m, 0.0, high_m),
                        (0.0, 0.0, high_m),
                    ];
                    kit.strings(corners, (9, 9), 0.016, FENCE);
                });
            }
        }
    }
}

/// The places on a ground that have some room round them, in rows, in an order that is the same
/// for everyone.
pub(crate) fn places_on(laid: &Laid<'_>, room_m: f64, rng: &mut SeededRng) -> Vec<Plan> {
    let (_, half) = reach_of(laid);
    let (middle, _) = reach_of(laid);
    let left = left_of(laid.along);
    let rows = |half_m: f64| ((half_m * 2.0 / (room_m * 2.0)).floor().clamp(1.0, 12.0)) as u32;
    let (long, wide) = (rows(half.0), rows(half.1));
    let mut found = Vec::new();
    for row in 0..long {
        for column in 0..wide {
            let part = |index: u32, of: u32| f64::from(index) + 0.5 - f64::from(of) * 0.5;
            let (on, aside) = (
                part(row, long) * room_m * 2.0,
                part(column, wide) * room_m * 2.0,
            );
            let at = |on: f64, aside: f64| {
                (
                    middle.0 + laid.along.0 * on + left.0 * aside,
                    middle.1 + laid.along.1 * on + left.1 * aside,
                )
            };
            let edge = room_m * 0.7;
            let is_in = [
                (0.0, 0.0),
                (edge, edge),
                (edge, -edge),
                (-edge, edge),
                (-edge, -edge),
            ]
            .iter()
            .all(|by| laid.outline.holds(at(on + by.0, aside + by.1)));
            if is_in {
                found.push(at(on, aside));
            }
        }
    }
    for index in (1..found.len()).rev() {
        found.swap(index, rng.index(index + 1));
    }
    found
}

/// How much room each thing in a skate park has round its middle, in metres, and the most of
/// them there are.
const SKATE_ROOM_M: f64 = 5.0;
const MOST_TO_SKATE_ON: usize = 14;

fn skate_park(laid: &Laid<'_>, kit_at: &mut KitAt<'_>) {
    let mut rng = SeededRng::new(seed_of(laid)).fork(2);
    let places = places_on(laid, SKATE_ROOM_M, &mut rng);
    let paint = linear(CONCRETE, 0.92);
    for (number, at) in places.into_iter().take(MOST_TO_SKATE_ON).enumerate() {
        let along = if rng.index(2) == 0 {
            laid.along
        } else {
            left_of(laid.along)
        };
        kit_at(at, along, &mut |kit| match number % 4 {
            0 => quarter_pipe(kit, paint),
            1 => {
                // A block to grind along, with a steel edge.
                kit.block((-1.8, -0.4, -DEEP_M), (1.8, 0.4, 0.42), paint);
                for left in [-0.4, 0.4] {
                    kit.bar((-1.8, left, 0.41), (1.8, left, 0.41), 0.05, STEEL);
                }
            }
            2 => ramps(kit, paint),
            _ => {
                kit.bar((-2.0, 0.0, 0.45), (2.0, 0.0, 0.45), 0.06, STEEL);
                for post in [-1.6, 0.0, 1.6] {
                    kit.post((post, 0.0), 0.44, 0.06, STEEL);
                }
            }
        });
    }
}

/// A ramp that curves up to a platform.
fn quarter_pipe(kit: &mut Kit<'_>, paint: [f32; 4]) {
    let (high, radius, wide, steps) = (1.3, 2.0_f64, 2.2, 7);
    let turned = (1.0 - high / radius).acos();
    let on = |step: u32| {
        let turn = turned * f64::from(step) / f64::from(steps);
        (radius * turn.sin() - 1.4, radius * (1.0 - turn.cos()))
    };
    for step in 0..steps {
        let (a, b) = (on(step), on(step + 1));
        kit.sheet(
            [
                (a.0, -wide, a.1),
                (b.0, -wide, b.1),
                (b.0, wide, b.1),
                (a.0, wide, a.1),
            ],
            paint,
        );
        for left in [-wide, wide] {
            let side = [
                (a.0, left, -0.1),
                (b.0, left, -0.1),
                (b.0, left, b.1),
                (a.0, left, a.1),
            ];
            kit.sheet(side, paint);
        }
    }
    let top = on(steps).0;
    kit.block((top, -wide, -DEEP_M), (top + 1.2, wide, high), paint);
    kit.bar((top, -wide, high), (top, wide, high), 0.06, STEEL);
}

/// A table with a ramp up each end.
fn ramps(kit: &mut Kit<'_>, paint: [f32; 4]) {
    let (table, foot, wide, high) = (0.9, 2.8, 1.5, 0.75);
    kit.block((-table, -wide, -DEEP_M), (table, wide, high), paint);
    for side in [-1.0, 1.0] {
        kit.sheet(
            [
                (side * table, -wide, high),
                (side * foot, -wide, -0.02),
                (side * foot, wide, -0.02),
                (side * table, wide, high),
            ],
            paint,
        );
        for left in [-wide, wide] {
            let foot = (side * foot, left, -0.02);
            let cheek = [
                (side * table, left, -0.1),
                foot,
                foot,
                (side * table, left, high),
            ];
            kit.sheet(cheek, paint);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::approach::WayKind;
    use crate::tile::tests::sample;
    use crate::tile::{GeoPoint, PavedArea, RoadPoint};
    use crate::{buildings_mesh, paved_areas};

    /// A tile with one ground of a kind, a rectangle of so many metres.
    pub(crate) fn with_ground(kind: PavedKind, long_m: f64, wide_m: f64) -> BuiltTile {
        let mut tile = sample();
        tile.roads.clear();
        tile.buildings.clear();
        tile.places.clear();
        let center = tile.id.bounds().center();
        let (east_deg, north_deg) = (
            center.longitude_rad.to_degrees(),
            center.latitude_rad.to_degrees(),
        );
        let step = 1.0 / 111_320.0;
        let wider = 1.0 / center.latitude_rad.cos();
        let corner = |east: f64, north: f64| RoadPoint {
            point: GeoPoint::new(east_deg + east * step * wider, north_deg + north * step),
            height_m: 30.0,
        };
        tile.areas = vec![PavedArea {
            kind,
            outline: vec![
                corner(0.0, 0.0),
                corner(long_m, 0.0),
                corner(long_m, wide_m),
                corner(0.0, wide_m),
            ],
        }];
        tile
    }

    fn courts_in(kind: PavedKind, measures: &Measures, long_m: f64, wide_m: f64) -> Vec<Court> {
        let tile = with_ground(kind, long_m, wide_m);
        let mut found = Vec::new();
        each_area(&tile, &mut |_, laid, _| found = courts(laid, measures));
        found
    }

    #[test]
    fn as_many_courts_are_laid_out_as_there_is_room_for() {
        let of = |long_m, wide_m| courts_in(PavedKind::Tennis, &TENNIS_M, long_m, wide_m);
        assert_eq!(of(36.0, 18.0).len(), 1);
        // Three side by side, across the longer side of the outline.
        let three = of(50.0, 36.0);
        assert_eq!(three.len(), 3);
        assert!(three.iter().all(|court| court.along.1.abs() > 0.99));
        assert!(three.iter().all(|court| court.scale == 1.0));
        // Only the lines were drawn, and a little too small.
        let small = of(22.0, 11.0);
        assert_eq!(small.len(), 1);
        assert!((0.88..0.95).contains(&small[0].scale), "{small:?}");
        assert_eq!(of(72.0, 48.0).len(), 6);
    }

    #[test]
    fn every_kind_is_laid_flat_and_stands_on_its_ground() {
        for (kind, long_m, wide_m, stands) in [
            (PavedKind::Tennis, 36.0, 18.0, true),
            (PavedKind::Basketball, 28.0, 16.0, true),
            (PavedKind::Basketball, 14.0, 14.0, true),
            (PavedKind::Handball, 13.0, 8.0, true),
            (PavedKind::FourSquare, 6.0, 6.0, false),
            (PavedKind::Tetherball, 7.0, 7.0, true),
            (PavedKind::Volleyball, 24.0, 15.0, true),
            (PavedKind::Soccer, 105.0, 68.0, true),
            (PavedKind::Football, 112.0, 52.0, true),
            (PavedKind::Baseball, 90.0, 90.0, true),
            (PavedKind::Field, 50.0, 40.0, false),
            (PavedKind::Arena, 50.0, 40.0, false),
            (PavedKind::Playground, 30.0, 20.0, true),
            (PavedKind::Playground, 6.0, 5.0, true),
            (PavedKind::SkatePark, 50.0, 40.0, true),
            (PavedKind::Green, 25.0, 20.0, true),
            (PavedKind::Tee, 12.0, 6.0, false),
            (PavedKind::Bunker, 12.0, 6.0, false),
            (PavedKind::Fairway, 200.0, 40.0, false),
            (PavedKind::Mown, 200.0, 40.0, false),
            (PavedKind::Track, 100.0, 9.8, false),
        ] {
            let tile = with_ground(kind, long_m, wide_m);
            assert!(kind.is_a_ground());
            let laid = paved_areas(&tile, WayKind::Ground);
            assert_eq!(laid.is_empty(), kind == PavedKind::Mown, "{kind:?}");
            assert!(paved_areas(&tile, WayKind::CarPark).is_empty());
            for way in &laid {
                assert!(way.long_m > 0.0 && way.wide_m > 0.0, "{kind:?} {way:?}");
            }
            let mesh = buildings_mesh(&tile);
            assert_eq!(!mesh.is_empty(), stands, "{kind:?}");
            assert!(mesh.triangle_count() < 40_000, "{kind:?}");
            for at in &mesh.positions {
                let at = mesh.center + ow_math::Vec3::from_array(*at).as_dvec3();
                let up_m = ow_geo::Geodetic::from_ecef(at).height_m - 30.0;
                assert!((-0.6..9.5).contains(&up_m), "{kind:?} at {up_m} m");
            }
        }
    }

    #[test]
    fn courts_are_played_on_where_they_are_drawn() {
        let count = |kind, long_m, wide_m| {
            let tile = with_ground(kind, long_m, wide_m);
            let middle = tile.id.bounds().center();
            let found = game_courts(&tile);
            for court in &found {
                let at = ow_geo::Geodetic::from_degrees(
                    court.point.latitude_deg,
                    court.point.longitude_deg,
                    0.0,
                );
                let middle = ow_geo::Geodetic::new(middle.latitude_rad, middle.longitude_rad, 0.0);
                assert_eq!(court.kind, kind);
                assert!(at.to_ecef().distance(middle.to_ecef()) < 200.0);
                assert!(court.heading_rad.is_finite());
            }
            found.len()
        };
        assert_eq!(count(PavedKind::Tennis, 34.0, 32.0), 2);
        assert_eq!(count(PavedKind::Tennis, 18.0, 8.0), 0);
        assert_eq!(count(PavedKind::Basketball, 29.0, 18.0), 2);
        assert_eq!(count(PavedKind::Volleyball, 23.0, 15.0), 1);
        assert_eq!(count(PavedKind::Soccer, 105.0, 68.0), 1);
        assert_eq!(count(PavedKind::Baseball, 90.0, 90.0), 1);
        assert_eq!(count(PavedKind::Baseball, 20.0, 20.0), 1);
        assert_eq!(count(PavedKind::Baseball, 3.0, 3.0), 0);
        assert_eq!(count(PavedKind::Football, 112.0, 52.0), 1);
        assert_eq!(count(PavedKind::Football, 30.0, 12.0), 0);
    }

    #[test]
    fn home_is_in_the_corner_of_a_baseball_field() {
        let tile = with_ground(PavedKind::Baseball, 100.0, 100.0);
        let mut home = None;
        each_area(&tile, &mut |_, laid, _| home = diamond(laid));
        let (court, base_m) = home.unwrap();
        assert!((base_m - 27.43).abs() < 0.01);
        assert!((court.along.0.abs() - court.along.1.abs()).abs() < 0.01);
    }

    #[test]
    fn a_ground_too_small_for_bases_has_room_for_a_ring() {
        let small = game_courts(&with_ground(PavedKind::Baseball, 14.0, 13.0));
        let ring_m = small[0].ring_m.unwrap();
        assert!((6.0..=7.0).contains(&ring_m), "{ring_m}");
        let large = game_courts(&with_ground(PavedKind::Baseball, 90.0, 90.0));
        assert_eq!(large[0].ring_m, None);
    }

    #[test]
    fn a_field_with_round_corners_has_bases_all_the_same() {
        let mut tile = with_ground(PavedKind::Baseball, 70.0, 70.0);
        let corners: Vec<RoadPoint> = tile.areas[0].outline.clone();
        let middle = |of: fn(&RoadPoint) -> f64| corners.iter().map(of).sum::<f64>() / 4.0;
        let (east, north) = (
            middle(|at| at.point.longitude_deg),
            middle(|at| at.point.latitude_deg),
        );
        let (wide, high) = (
            corners[1].point.longitude_deg - east,
            corners[2].point.latitude_deg - north,
        );
        tile.areas[0].outline = (0..20)
            .map(|step| {
                let (sin, cos) = (f64::from(step) * TAU / 20.0).sin_cos();
                RoadPoint {
                    point: GeoPoint::new(east + wide * cos, north + high * sin),
                    height_m: 30.0,
                }
            })
            .collect();
        let found = game_courts(&tile);
        assert_eq!(found.len(), 1);
        assert!(found[0].ring_m.is_none(), "{found:?}");
        assert!(found[0].scale * FULL_BASE_M > 17.0, "{found:?}");
    }
}
