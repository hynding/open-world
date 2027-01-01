//! Stunts: how far somebody went on one wheel, how long they were in the air, how far they
//! slid sideways, how deep they fell before a canopy opened, and how near the ground they
//! flew.
//!
//! A [`StuntTally`] is fed what somebody did each tick and says when a stunt is over and how
//! large it was. It knows nothing of who or what moved.

use ow_rules::rule_struct;
use std::f64::consts::TAU;

/// How much longer than it may be too small to count a stunt may pause, in seconds: a wheel
/// that touches the ground for a moment ends nothing.
const PAUSES_S: f64 = 0.25;
/// The share of a full turn that counts as one: it ends on a slope.
const A_TURN: f64 = 0.8;

rule_struct! {
    /// From where on a stunt is told of.
    pub struct StuntCounts under "stunts" {
        /// 1 counts stunts; 0 tells of none.
        enabled: 1.0,
        /// The shortest ride on the back wheel, in metres.
        wheelie_m: 12.0,
        /// The shortest ride on the front wheel, in metres.
        stoppie_m: 4.0,
        /// The shortest time in the air, in seconds.
        jump_s: 0.7,
        /// The least length of a jump, in metres.
        jump_m: 4.0,
        /// The shortest slide of a car, in metres.
        drift_m: 20.0,
        /// How far aside of its nose a car has to go to slide, in radians.
        drift_rad: 0.3,
        /// The slowest it may, in metres per second.
        drift_m_s: 8.0,
        /// The least depth of a jump off a roof or a cliff, in metres.
        base_jump_m: 20.0,
        /// How near the ground flying in a wingsuit is close to it, in metres.
        skims_m: 15.0,
        /// The shortest such flight, in metres.
        skim_m: 60.0,
    }
}

/// A kind of stunt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StuntKind {
    /// Metres on the back wheel.
    Wheelie,
    /// Metres on the front wheel.
    Stoppie,
    /// Metres through the air on wheels.
    Jump,
    /// Full turns in one jump.
    Flips,
    /// Metres sideways in a car.
    Drift,
    /// Metres from a roof or a cliff to the ground, under a canopy at the end.
    BaseJump,
    /// Metres close to the ground in a wingsuit.
    Skim,
}

impl StuntKind {
    /// Every kind, in the order they are kept in.
    pub const ALL: [Self; 7] = [
        Self::Wheelie,
        Self::Stoppie,
        Self::Jump,
        Self::Flips,
        Self::Drift,
        Self::BaseJump,
        Self::Skim,
    ];

    /// What it is called in a scenario.
    pub fn word(self) -> &'static str {
        match self {
            Self::Wheelie => "wheelie",
            Self::Stoppie => "stoppie",
            Self::Jump => "jump",
            Self::Flips => "flips",
            Self::Drift => "drift",
            Self::BaseJump => "base-jump",
            Self::Skim => "skim",
        }
    }

    /// The kind that is called so.
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }

    /// Where it is among [`Self::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// A stunt that is over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stunt {
    /// Which it was.
    pub kind: StuntKind,
    /// How large it was: metres, or turns.
    pub amount: f64,
    /// How long it took, in seconds.
    pub seconds: f64,
    /// For a jump off a roof, how high up the canopy opened, in metres.
    pub opened_m: Option<f64>,
}

/// The best somebody has done of each kind, in the order of [`StuntKind::ALL`]: 0 for none.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StuntBests(pub [f32; StuntKind::ALL.len()]);

impl StuntBests {
    /// The best of a kind, if there is one.
    pub fn of(&self, kind: StuntKind) -> Option<f64> {
        let best = self.0.get(kind.index()).copied().map(f64::from)?;
        (best > 0.0).then_some(best)
    }

    /// Takes a stunt in. Gives whether it is better than any before.
    pub fn take(&mut self, stunt: &Stunt) -> bool {
        let amount = stunt.amount as f32;
        match self.0.get_mut(stunt.kind.index()) {
            Some(best) if amount > *best && amount.is_finite() => {
                *best = amount;
                true
            }
            _ => false,
        }
    }

    /// Whether these can be somebody's.
    pub fn is_sound(&self) -> bool {
        self.0.iter().all(|best| best.is_finite() && *best >= 0.0)
    }
}

/// How somebody moves in a tick, for what counts as a stunt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Doing {
    /// Nothing that could be one.
    Nothing,
    /// On their own feet, or afloat.
    Standing,
    /// On two wheels that are on the ground: how many of them, back and front.
    OnWheels {
        /// Only the back wheel touches the ground.
        back: bool,
        /// Only the front wheel does.
        front: bool,
    },
    /// In a car on the ground, going so far aside of its nose, in radians.
    Driving {
        /// See above.
        aside_rad: f64,
    },
    /// On wheels or in a car with no wheel on the ground, turned over or round by so much
    /// since the tick before, in radians.
    Aloft {
        /// See above.
        turned_rad: f64,
    },
    /// Falling with nothing open.
    Falling,
    /// In a wingsuit.
    Gliding,
    /// Under a canopy.
    UnderCanopy,
}

/// What somebody did in a tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    /// How long it was, in seconds.
    pub dt_s: f64,
    /// How they moved.
    pub doing: Doing,
    /// How far they came over the ground, in metres.
    pub moved_m: f64,
    /// How fast they are, in metres per second.
    pub speed_m_s: f64,
    /// How high they are above the sea, and above what is under them, in metres.
    pub height_m: f64,
    /// See `height_m`.
    pub above_m: f64,
    /// Whether they are well: a stunt that hurt is none.
    pub is_well: bool,
}

/// A stretch of doing one thing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Stretch {
    metres: f64,
    seconds: f64,
    paused_s: f64,
}

impl Stretch {
    /// Goes on or pauses. Gives the stretch once it is over.
    fn step(&mut self, goes_on: bool, moved: &Moved) -> Option<Self> {
        if goes_on {
            self.metres += moved.moved_m;
            self.seconds += moved.dt_s;
            self.paused_s = 0.0;
            return None;
        }
        if self.seconds <= 0.0 {
            return None;
        }
        self.paused_s += moved.dt_s;
        (self.paused_s > PAUSES_S).then(|| std::mem::take(self))
    }
}

/// A way down from a roof or a cliff.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Descent {
    from_m: f64,
    seconds: f64,
    opened_m: Option<f64>,
}

/// Counts somebody's stunts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StuntTally {
    back: Stretch,
    front: Stretch,
    slide: Stretch,
    skim: Stretch,
    /// The jump they are in: how far, how long, and how far turned over.
    aloft: Option<(Stretch, f64)>,
    descent: Option<Descent>,
    /// The height they last stood at on their own feet, in metres.
    stood_m: Option<f64>,
}

impl StuntTally {
    /// How a jump off a roof begins, goes on and ends.
    fn fall(&mut self, moved: &Moved, rules: &StuntCounts) -> Option<Stunt> {
        let is_open = moved.doing == Doing::UnderCanopy;
        if is_open || matches!(moved.doing, Doing::Falling | Doing::Gliding) {
            if let Some(from_m) = self.stood_m.take() {
                self.descent = Some(Descent {
                    from_m,
                    seconds: 0.0,
                    opened_m: None,
                });
            }
            let descent = self.descent.as_mut()?;
            descent.seconds += moved.dt_s;
            if is_open && descent.opened_m.is_none() {
                descent.opened_m = Some(moved.above_m);
            }
            return None;
        }
        if moved.doing == Doing::Nothing {
            return None;
        }
        // Whoever jumps out of something did not jump off a roof.
        self.stood_m = (moved.doing == Doing::Standing).then_some(moved.height_m);
        let descent = self.descent.take()?;
        let deep_m = descent.from_m - moved.height_m;
        (moved.is_well && descent.opened_m.is_some() && deep_m >= rules.base_jump_m).then_some(
            Stunt {
                kind: StuntKind::BaseJump,
                amount: deep_m,
                seconds: descent.seconds,
                opened_m: descent.opened_m,
            },
        )
    }

    /// Counts one tick. Gives what is over with it, at most two at once: a jump and its turns.
    pub fn step(&mut self, moved: &Moved, rules: &StuntCounts) -> [Option<Stunt>; 2] {
        if rules.enabled < 0.5 || !(moved.dt_s > 0.0 && moved.moved_m.is_finite()) {
            return [None; 2];
        }
        let of = |kind, least_m: f64, over: Option<Stretch>| {
            over.filter(|stretch| stretch.metres >= least_m && moved.is_well)
                .map(|stretch| Stunt {
                    kind,
                    amount: stretch.metres,
                    seconds: stretch.seconds,
                    opened_m: None,
                })
        };
        let fell = self.fall(moved, rules);
        if let Doing::Aloft { turned_rad } = moved.doing {
            let (stretch, turned) = self.aloft.get_or_insert_default();
            stretch.metres += moved.moved_m;
            stretch.seconds += moved.dt_s;
            stretch.paused_s = 0.0;
            *turned += turned_rad;
        } else if moved.doing == Doing::Nothing
            && let Some((stretch, _)) = &mut self.aloft
            && stretch.paused_s < PAUSES_S
        {
            // Just over the ground, or coming off.
            stretch.metres += moved.moved_m;
            stretch.seconds += moved.dt_s;
            stretch.paused_s += moved.dt_s;
        } else if let Some((stretch, turned)) = self.aloft.take()
            && stretch.seconds >= rules.jump_s
            && stretch.metres >= rules.jump_m
            && moved.is_well
            && matches!(moved.doing, Doing::OnWheels { .. } | Doing::Driving { .. })
        {
            let turns = (turned.abs() / TAU + 1.0 - A_TURN).floor();
            let one = |kind, amount| Stunt {
                kind,
                amount,
                seconds: stretch.seconds,
                opened_m: None,
            };
            return [
                Some(one(StuntKind::Jump, stretch.metres)),
                (turns >= 1.0).then(|| one(StuntKind::Flips, turns)),
            ];
        }
        let (on_back, on_front) = match moved.doing {
            Doing::OnWheels { back, front } => (back, front),
            _ => (false, false),
        };
        let slides = matches!(moved.doing, Doing::Driving { aside_rad }
            if aside_rad.abs() >= rules.drift_rad && moved.speed_m_s >= rules.drift_m_s);
        let skims = moved.doing == Doing::Gliding && moved.above_m <= rules.skims_m;
        let back = self.back.step(on_back, moved);
        let front = self.front.step(on_front, moved);
        let slide = self.slide.step(slides, moved);
        let skim = self.skim.step(skims, moved);
        let first = of(StuntKind::Wheelie, rules.wheelie_m, back)
            .or_else(|| of(StuntKind::Stoppie, rules.stoppie_m, front))
            .or_else(|| of(StuntKind::Drift, rules.drift_m, slide))
            .or_else(|| of(StuntKind::Skim, rules.skim_m, skim));
        [first, fell]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn moved(doing: Doing, speed_m_s: f64) -> Moved {
        Moved {
            dt_s: DT,
            doing,
            moved_m: speed_m_s * DT,
            speed_m_s,
            height_m: 10.0,
            above_m: 0.0,
            is_well: true,
        }
    }

    fn run(tally: &mut StuntTally, seconds: f64, moved: Moved) -> Vec<Stunt> {
        let rules = StuntCounts::default();
        (0..(seconds / DT).round() as u32)
            .flat_map(|_| tally.step(&moved, &rules))
            .flatten()
            .collect()
    }

    const DOWN: Doing = Doing::OnWheels {
        back: false,
        front: false,
    };
    const UP: Doing = Doing::OnWheels {
        back: true,
        front: false,
    };

    #[test]
    fn a_long_wheelie_is_told_once_and_a_short_one_never() {
        let mut tally = StuntTally::default();
        assert!(run(&mut tally, 2.0, moved(UP, 10.0)).is_empty());
        // A wheel that touches for a moment ends nothing.
        assert!(run(&mut tally, 0.1, moved(DOWN, 10.0)).is_empty());
        assert!(run(&mut tally, 1.0, moved(UP, 10.0)).is_empty());
        let over = run(&mut tally, 1.0, moved(DOWN, 10.0));
        assert_eq!(over.len(), 1);
        assert_eq!(over[0].kind, StuntKind::Wheelie);
        assert!((over[0].amount - 30.0).abs() < 0.5, "{over:?}");
        run(&mut tally, 0.5, moved(UP, 10.0));
        assert!(run(&mut tally, 1.0, moved(DOWN, 10.0)).is_empty());
    }

    #[test]
    fn a_jump_tells_how_far_and_how_often_it_turned_over() {
        let mut tally = StuntTally::default();
        let turns = Doing::Aloft {
            turned_rad: TAU * 0.9 * DT / 1.5,
        };
        run(&mut tally, 1.5, moved(turns, 20.0));
        let over = run(&mut tally, 0.1, moved(DOWN, 20.0));
        let kinds: Vec<(StuntKind, f64)> = over.iter().map(|s| (s.kind, s.amount)).collect();
        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert_eq!(kinds[1], (StuntKind::Flips, 1.0));
        assert!((kinds[0].1 - 30.0).abs() < 0.5);
        // One that ended badly is none.
        run(&mut tally, 1.5, moved(turns, 20.0));
        let hurt = Moved {
            is_well: false,
            ..moved(DOWN, 20.0)
        };
        assert!(run(&mut tally, 0.1, hurt).is_empty());
        // Nor is one on the spot.
        run(
            &mut tally,
            1.5,
            moved(Doing::Aloft { turned_rad: 0.0 }, 0.1),
        );
        assert!(run(&mut tally, 0.1, moved(DOWN, 0.1)).is_empty());
    }

    #[test]
    fn a_car_slides_only_sideways_and_fast() {
        let mut tally = StuntTally::default();
        let slides = Doing::Driving { aside_rad: -0.5 };
        let straight = Doing::Driving { aside_rad: 0.05 };
        run(&mut tally, 3.0, moved(slides, 12.0));
        let over = run(&mut tally, 1.0, moved(straight, 12.0));
        assert_eq!(over.len(), 1);
        assert_eq!(over[0].kind, StuntKind::Drift);
        run(&mut tally, 3.0, moved(slides, 4.0));
        assert!(run(&mut tally, 1.0, moved(straight, 12.0)).is_empty());
    }

    #[test]
    fn a_jump_off_a_roof_counts_under_a_canopy_and_not_from_an_aeroplane() {
        let at = |doing, height_m: f64| Moved {
            height_m,
            above_m: height_m,
            ..moved(doing, 0.0)
        };
        let down = |tally: &mut StuntTally, opens: bool| {
            run(tally, 1.0, at(Doing::Falling, 60.0));
            if opens {
                run(tally, 3.0, at(Doing::UnderCanopy, 40.0));
            }
            run(tally, 0.1, at(Doing::Standing, 0.0))
        };
        let mut tally = StuntTally::default();
        run(&mut tally, 0.1, at(Doing::Standing, 70.0));
        let over = down(&mut tally, true);
        assert_eq!(over.len(), 1);
        assert_eq!(
            (over[0].kind, over[0].amount, over[0].opened_m),
            (StuntKind::BaseJump, 70.0, Some(40.0))
        );
        run(&mut tally, 0.1, at(Doing::Standing, 70.0));
        assert!(down(&mut tally, false).is_empty());
        run(&mut tally, 0.1, at(Doing::Standing, 70.0));
        run(&mut tally, 0.1, at(DOWN, 70.0));
        assert!(down(&mut tally, true).is_empty());
    }

    #[test]
    fn the_best_of_each_kind_is_kept() {
        let mut bests = StuntBests::default();
        let one = |amount| Stunt {
            kind: StuntKind::Drift,
            amount,
            seconds: 2.0,
            opened_m: None,
        };
        assert_eq!(bests.of(StuntKind::Drift), None);
        assert!(bests.take(&one(30.0)) && !bests.take(&one(25.0)) && bests.take(&one(31.0)));
        assert_eq!(bests.of(StuntKind::Drift), Some(31.0));
        assert!(bests.is_sound());
        for kind in StuntKind::ALL {
            assert_eq!(StuntKind::of_word(kind.word()), Some(kind));
            assert_eq!(StuntKind::ALL[kind.index()], kind);
        }
    }
}
