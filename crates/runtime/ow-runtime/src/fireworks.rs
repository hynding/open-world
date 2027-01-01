//! Fireworks: which shells are let off when, and where, the same for everybody.
//!
//! Nothing of them is sent but that they are let off now. What goes up follows from the
//! time all players share.

use ow_agents::Festival;
use ow_math::{SeededRng, Vec3};
use std::f32::consts::TAU;

/// The time is dealt out in turns this long, in seconds, with a few shells in each.
const TURN_S: f64 = 2.6;
const SHELLS_A_TURN: usize = 3;
/// The share of the turns' places that have a shell, and how many more do in every such
/// turn, when all go up at once.
const SHARE: f64 = 0.62;
const SALVO_EVERY: u64 = 9;
/// How high shells burst, in metres, and how fast they go up on the way there, in metres
/// per second.
const BURSTS_M: (f64, f64) = (120.0, 260.0);
const RISES_M_S: f64 = 78.0;
/// How far from the middle they are let off, in metres.
const ASIDE_M: f64 = 60.0;
/// How long the sparks of a burst glow, in seconds.
pub(crate) const GLOWS_S: (f32, f32) = (1.9, 3.8);
/// Mixed into the time to deal shells out.
const SALT: u64 = 0x6669_7265;
/// The colours of the sparks, linear.
const COLORS: [[f32; 3]; 7] = [
    [1.0, 0.12, 0.07],
    [0.15, 1.0, 0.2],
    [0.16, 0.3, 1.0],
    [1.0, 0.72, 0.22],
    [0.85, 0.2, 1.0],
    [0.1, 0.85, 0.95],
    [1.0, 0.92, 0.82],
];
const GOLD: [f32; 3] = [1.0, 0.55, 0.16];

/// What the shells of a display are like: their colours, and how many of every eight are balls,
/// rings, willows and glitter.
struct Theme {
    colors: &'static [[f32; 3]],
    shapes: [usize; 4],
}

/// The display of a festival by its number, or of a holiday.
fn theme_of(whose: u8) -> Theme {
    let Some(festival) = Festival::of_number(whose) else {
        return Theme {
            colors: &COLORS,
            shapes: [4, 1, 1, 2],
        };
    };
    match festival {
        // Red and gold, much of it hanging down like the lanterns.
        Festival::Lanterns => Theme {
            colors: &[[1.0, 0.08, 0.04], [1.0, 0.1, 0.03], GOLD, [1.0, 0.72, 0.22]],
            shapes: [3, 1, 3, 1],
        },
        // Petals: pink and white, with some green.
        Festival::Blossom => Theme {
            colors: &[
                [1.0, 0.25, 0.5],
                [1.0, 0.5, 0.68],
                [1.0, 0.9, 0.88],
                [0.3, 1.0, 0.35],
            ],
            shapes: [5, 2, 0, 1],
        },
        // The sea and its foam.
        Festival::Seaside => Theme {
            colors: &[
                [0.08, 0.3, 1.0],
                [0.1, 0.75, 1.0],
                [0.1, 1.0, 0.85],
                [0.9, 0.95, 1.0],
            ],
            shapes: [3, 3, 0, 2],
        },
        // Falling leaves and straw.
        Festival::Harvest => Theme {
            colors: &[[1.0, 0.35, 0.04], [1.0, 0.6, 0.1], GOLD, [0.9, 0.12, 0.03]],
            shapes: [2, 0, 3, 3],
        },
    }
}

/// How the sparks of a shell fly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// A ball of them.
    Ball,
    /// A ring.
    Ring,
    /// A ball that hangs down in long golden threads.
    Willow,
    /// A ball whose sparks twinkle before they go out.
    Glitter,
}

/// One shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shell {
    /// The time it bursts, in seconds of the time everybody shares.
    pub(crate) bursts_s: f64,
    /// How long it takes to get there, in seconds.
    pub(crate) rises_for_s: f64,
    /// Where it is let off and where it bursts, in metres east, up and south of the
    /// middle.
    pub(crate) from: Vec3,
    pub(crate) at: Vec3,
    pub(crate) shape: Shape,
    /// The colours of its sparks, first those outside and then those inside.
    pub(crate) colors: [[f32; 3]; 2],
    /// How far its sparks fly, in metres, and how long they glow, in seconds.
    pub(crate) reach_m: f32,
    pub(crate) glows_s: f32,
    pub(crate) seed: u64,
}

impl Shell {
    /// Whether anything of it is to be seen at a time in seconds.
    fn is_seen(&self, seconds: f64) -> bool {
        (self.bursts_s - self.rises_for_s..self.bursts_s + f64::from(self.glows_s))
            .contains(&seconds)
    }
}

/// The shells of a turn in the display of a festival by its number, or of a holiday.
fn shells_of(whose: u8, turn: u64) -> impl Iterator<Item = Shell> {
    let theme = theme_of(whose);
    let is_salvo = turn.is_multiple_of(SALVO_EVERY);
    let many = if is_salvo {
        SHELLS_A_TURN * 2
    } else {
        SHELLS_A_TURN
    };
    (0..many).filter_map(move |place| {
        let mut rng = SeededRng::new(SALT).fork(turn).fork(place as u64);
        if !is_salvo && rng.next_f64() > SHARE {
            return None;
        }
        let up_m = rng.range(BURSTS_M.0, BURSTS_M.1);
        let rises_for_s = up_m / RISES_M_S;
        let let_off_s = if is_salvo {
            place as f64 * 0.12
        } else {
            rng.next_f64() * TURN_S
        };
        let aside = |rng: &mut SeededRng| rng.range(-ASIDE_M, ASIDE_M);
        let from = Vec3::new(aside(&mut rng) as f32, 0.0, aside(&mut rng) as f32);
        let leans = |rng: &mut SeededRng| (up_m * rng.range(-0.16, 0.16)) as f32;
        let at = from + Vec3::new(leans(&mut rng), up_m as f32, leans(&mut rng));
        let [balls, rings, willows, _] = theme.shapes;
        let shape = match rng.index(theme.shapes.iter().sum()) {
            drawn if drawn < balls => Shape::Ball,
            drawn if drawn < balls + rings => Shape::Ring,
            drawn if drawn < balls + rings + willows => Shape::Willow,
            _ => Shape::Glitter,
        };
        let mut color = || theme.colors[rng.index(theme.colors.len())];
        let (colors, reach_m, glows_s) = match shape {
            Shape::Willow => ([GOLD, GOLD], 62.0, GLOWS_S.1),
            Shape::Ring => ([color(), color()], 58.0, GLOWS_S.0),
            Shape::Glitter => ([GOLD, color()], 64.0, 2.7),
            Shape::Ball => ([color(), color()], 72.0, 2.2),
        };
        Some(Shell {
            bursts_s: turn as f64 * TURN_S + let_off_s + rises_for_s,
            rises_for_s,
            from,
            at,
            shape,
            colors,
            reach_m: reach_m * rng.range(0.7, 1.15) as f32,
            glows_s,
            seed: rng.next_u64(),
        })
    })
}

/// The time shells are let off in, in seconds of the time everybody shares.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Display {
    from_s: Option<f64>,
    until_s: f64,
    /// The number of the festival it is of, or 0.
    whose: u8,
}

impl Display {
    /// Notes whether shells are let off at `seconds`, and whose display that is: the number of a
    /// festival, or 0.
    pub(crate) fn note(&mut self, on: Option<u8>, seconds: f64) {
        let is_on = on.is_some();
        if let Some(whose) = on {
            self.whose = whose;
            self.from_s.get_or_insert(seconds);
            self.until_s = seconds;
        }
        let is_over = !is_on && seconds - self.until_s > longest_s();
        if is_over || seconds + longest_s() < self.until_s {
            self.from_s = None;
        }
    }

    /// The shells to be seen or about to burst at `seconds`.
    pub(crate) fn shells(&self, seconds: f64) -> Vec<Shell> {
        self.between(seconds, seconds)
            .into_iter()
            .filter(|shell| shell.is_seen(seconds))
            .collect()
    }

    /// Those that burst after `before_s` and until `now_s`.
    pub(crate) fn bursts(&self, before_s: f64, now_s: f64) -> Vec<Shell> {
        self.between(before_s, now_s)
            .into_iter()
            .filter(|shell| shell.bursts_s > before_s && shell.bursts_s <= now_s)
            .collect()
    }

    /// Those that are let off after `before_s` and until `now_s`.
    pub(crate) fn launches(&self, before_s: f64, now_s: f64) -> Vec<Shell> {
        self.between(before_s, now_s)
            .into_iter()
            .filter(|shell| {
                let let_off_s = shell.bursts_s - shell.rises_for_s;
                let_off_s > before_s && let_off_s <= now_s
            })
            .collect()
    }

    /// All that were let off in the display and might be seen between two times.
    fn between(&self, before_s: f64, now_s: f64) -> Vec<Shell> {
        let Some(from_s) = self.from_s else {
            return Vec::new();
        };
        let turn = |seconds: f64| (seconds / TURN_S).floor().max(0.0) as u64;
        (turn(before_s - longest_s())..=turn(now_s))
            .flat_map(|turn| shells_of(self.whose, turn))
            .filter(|shell| (from_s..=self.until_s).contains(&(shell.bursts_s - shell.rises_for_s)))
            .collect()
    }
}

/// The longest a shell is seen from when it is let off, in seconds.
fn longest_s() -> f64 {
    BURSTS_M.1 / RISES_M_S + f64::from(GLOWS_S.1)
}

/// Where a spark that sets out one way is so long after the burst, from there, in metres:
/// the air stops it, and it falls.
pub(crate) fn spark_at(shell: &Shell, way: Vec3, gone_s: f32) -> Vec3 {
    let (slows, falls_m_s2) = match shell.shape {
        Shape::Willow => (1.6, 4.6),
        _ => (2.3, 4.5),
    };
    way * (shell.reach_m * (1.0 - (-slows * gone_s).exp()))
        - Vec3::Y * (0.5 * falls_m_s2 * gone_s * gone_s)
}

/// The ways the sparks of a shell set out, each about 1 long, and which of its colours each
/// has.
pub(crate) fn ways(shell: &Shell) -> Vec<(Vec3, usize)> {
    let mut rng = SeededRng::new(shell.seed);
    let mut share = || rng.next_f64() as f32;
    let (lean, turn) = (share() * 1.2, share() * TAU);
    let on_ball = |share: &mut dyn FnMut() -> f32| {
        let (up, round) = (share() * 2.0 - 1.0, share() * TAU);
        let level = (1.0 - up * up).max(0.0).sqrt();
        Vec3::new(round.cos() * level, up, round.sin() * level)
    };
    match shell.shape {
        Shape::Ring => (0..56)
            .map(|spark| {
                let (sin, cos) = (spark as f32 / 56.0 * TAU).sin_cos();
                // A level ring, leant over.
                let way = Vec3::new(cos, sin * lean.sin(), sin * lean.cos());
                let (s, c) = turn.sin_cos();
                let way = Vec3::new(way.x * c - way.z * s, way.y, way.x * s + way.z * c);
                (way, spark % 2)
            })
            .collect(),
        shape => (0..if shape == Shape::Willow { 90 } else { 170 })
            .map(|spark| {
                let inside = spark % 3 == 0;
                let far = if inside { 0.55 } else { 1.0 };
                let way = on_ball(&mut share) * (far * (0.93 + 0.1 * share()));
                (way, usize::from(inside))
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shells_go_up_burst_and_are_gone_after_the_display() {
        let mut display = Display::default();
        assert!(display.shells(50.0).is_empty());
        let (mut bursts, mut most) = (0, 0);
        for frame in 0..2_400 {
            let seconds = 100.0 + f64::from(frame) * 0.05;
            display.note(Some(0), seconds);
            most = most.max(display.shells(seconds).len());
            bursts += display.bursts(seconds - 0.05, seconds).len();
        }
        assert!((70..160).contains(&bursts), "{bursts} in two minutes");
        assert!((5..30).contains(&most), "{most} at once");
        display.note(None, 220.0);
        let left: Vec<usize> = (0..8)
            .map(|half_s| display.shells(220.0 + f64::from(half_s) * 0.5).len())
            .collect();
        assert!(
            left[0] > 0 && left[7] < left[0],
            "the last burn on: {left:?}"
        );
        display.note(None, 240.0);
        assert!(display.shells(240.0).is_empty());
    }

    #[test]
    fn nothing_that_was_let_off_before_it_began_is_seen() {
        let mut display = Display::default();
        display.note(Some(0), 500.0);
        assert!(display.shells(500.0).is_empty());
    }

    #[test]
    fn each_festival_has_shells_of_its_own() {
        let of = |whose: u8| -> Vec<Shell> {
            (0..200).flat_map(|turn| shells_of(whose, turn)).collect()
        };
        let reddish = |shell: &&Shell| shell.colors[0][0] > shell.colors[0][2];
        for festival in Festival::ALL {
            let shells = of(festival.number());
            assert!(shells.len() > 300 && shells != of(0), "{festival:?}");
            let red = shells.iter().filter(reddish).count();
            match festival {
                Festival::Seaside => assert!(red < shells.len() / 3, "{red}"),
                _ => assert!(red > shells.len() / 2, "{festival:?}: {red}"),
            }
        }
    }

    #[test]
    fn sparks_fly_out_as_far_as_they_reach_and_sink() {
        let shell = (0..200)
            .flat_map(|turn| shells_of(0, turn))
            .find(|shell| shell.shape == Shape::Ball)
            .unwrap();
        for (way, _) in ways(&shell) {
            let far = spark_at(&shell, way, 2.0);
            assert!(far.length() < shell.reach_m * 1.3, "{far:?}");
        }
        let up = spark_at(&shell, Vec3::Y, 0.5).y - spark_at(&shell, Vec3::Y, 3.5).y;
        assert!(up > 0.0, "it never comes down");
    }
}
