//! Going up and down ladders, and the trunks of trees.
//!
//! A ladder is taken by walking or swimming at it, and from its top by walking out
//! over it. Forward goes up, back goes down, and the jump control lets go.

use crate::CharacterRules;
use crate::climb::Climb;
use crate::motor::{Character, Intent, Mode, Surroundings, flat};
use ow_math::DVec3;

/// A ladder near a character.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ladder {
    /// Where it meets the edge of what it leads up to, in metres.
    pub top: DVec3,
    /// The level unit direction from the ladder on to what it leads up to.
    pub way: DVec3,
    /// How far down from its top it goes, in metres.
    pub tall_m: f64,
    /// Whether it is the trunk of a tree. One is only taken with the jump control held, from
    /// below, and leads up to nothing.
    pub is_trunk: bool,
}

/// How far from the edge someone on a ladder hangs, in metres.
const HANGS_OUT_M: f64 = 0.5;
/// How far aside of a ladder, how far before it and how far behind its top someone
/// may be to take it, in metres. There can be a railing between.
const ASIDE_M: f64 = 0.45;
const BEFORE_M: f64 = 0.95;
const BEHIND_M: f64 = 0.9;
/// How squarely they have to go at it, as the cosine of the angle between.
const SQUARELY: f64 = 0.7;
/// How far under its top someone comes to who takes it from there, and at least
/// how far under it someone is who takes it from below, in metres.
const TAKEN_DOWN_M: f64 = 1.1;
const LEAST_UP_M: f64 = 0.6;
/// How near the top's height someone stands who takes it from there, in metres.
const AT_TOP_M: f64 = 0.5;
/// How fast someone falls past a ladder that they can no longer take hold of, in
/// metres per second.
const TOO_FAST_M_S: f64 = 7.0;
/// How far on to what a ladder leads up to someone may come to stand, in metres.
/// The nearest place with room is taken.
const STANDS_IN_M: [f64; 4] = [0.5, 0.8, 1.1, 1.5];
/// How long stepping off its top and on to it from there takes, in seconds.
const STEPS_OFF_S: f64 = 0.8;
/// How quickly the body comes to the ladder, in metres per second.
const COMES_M_S: f64 = 2.0;
/// How fast someone who lets go moves away from it, in metres per second.
const LETS_GO_M_S: f64 = 1.2;
/// How far along the sweep that asks for room goes, in metres.
const ROOM_M: f64 = 0.05;

impl Ladder {
    /// How far a place is before the edge, and how far aside of the ladder's
    /// middle, in metres.
    fn seen_from(&self, at: DVec3) -> (f64, f64) {
        let out = flat(self.top - at);
        let before = out.dot(self.way);
        (before, flat(out - self.way * before).length())
    }

    /// Where the feet are of someone on it at a height.
    fn hangs(&self, height_m: f64) -> DVec3 {
        let at = self.top - self.way * HANGS_OUT_M;
        DVec3::new(at.x, height_m, at.z)
    }
}

impl Character {
    /// Has somebody who is beside a ladder or a trunk hold on to it, facing a compass direction
    /// in radians, as they do who climb down from a branch.
    pub fn holds_on(&mut self, facing_rad: f64) {
        self.climb = None;
        self.mode = Mode::Climbing;
        self.on_ladder = true;
        self.jump_held = true;
        self.facing_rad = facing_rad;
        self.velocity = DVec3::ZERO;
    }

    /// Takes hold of a ladder they go at, if there is one, or of a trunk when they `jump` at
    /// it. Returns true when they did.
    pub(crate) fn takes_ladder(
        &mut self,
        wish: DVec3,
        jump: bool,
        world: &dyn Surroundings,
    ) -> bool {
        let Some(wish) = flat(wish).try_normalize() else {
            return false;
        };
        let may = match self.mode {
            Mode::OnFoot => true,
            Mode::Falling => self.velocity.y > -TOO_FAST_M_S,
            Mode::Swimming => !self.head_under,
            Mode::Climbing => false,
        };
        let Some(ladder) = world
            .ladder(self.position)
            .filter(|ladder| may && ladder.is_trunk == jump)
        else {
            return false;
        };
        let (before, aside) = ladder.seen_from(self.position);
        let under = ladder.top.y - self.position.y;
        let toward = wish.dot(ladder.way);
        if aside > ASIDE_M || toward.abs() < SQUARELY {
            return false;
        }
        if toward > 0.0 {
            let is_there = (0.0..BEFORE_M).contains(&before)
                && (LEAST_UP_M..ladder.tall_m + LEAST_UP_M).contains(&under);
            if is_there {
                self.climb = None;
                self.mode = Mode::Climbing;
                self.on_ladder = true;
                // Held on, it does not let go again.
                self.jump_held = jump;
            }
            return is_there;
        }
        let is_there = !ladder.is_trunk
            && self.mode == Mode::OnFoot
            && (-BEHIND_M..HANGS_OUT_M).contains(&before)
            && under.abs() < AT_TOP_M;
        if is_there {
            let down = ladder.hangs(ladder.top.y - TAKEN_DOWN_M) - self.position;
            self.climb = Some(Climb::at_the_top(down, ladder.way, STEPS_OFF_S));
            self.mode = Mode::Climbing;
            self.on_ladder = true;
        }
        is_there
    }

    /// Goes on up or down the ladder they are on for one step. `was_held` is
    /// whether the jump control was held already.
    pub(crate) fn go_on_ladder(
        &mut self,
        dt: f64,
        (intent, wish): (&Intent, DVec3),
        rules: &CharacterRules,
        world: &dyn Surroundings,
        was_held: bool,
    ) {
        let ladder = world.ladder(self.position).filter(|_| self.is_alive());
        let lets_go = intent.jump && !was_held;
        self.jump_held = intent.jump;
        let Some(ladder) = ladder.filter(|_| !lets_go) else {
            let away = heading_away(self.facing_rad);
            self.velocity = if lets_go {
                away * LETS_GO_M_S
            } else {
                DVec3::ZERO
            };
            self.on_ladder = false;
            self.mode = Mode::Falling;
            return;
        };
        let pace = rules.ladder_speed_m_s.max(0.0);
        let up = wish.dot(ladder.way).clamp(-1.0, 1.0) * pace;
        let height = self.position.y + up * dt;
        let before = self.position;
        let gap = ladder.hangs(height) - self.position;
        let level = flat(gap);
        let comes = level * (COMES_M_S * dt / level.length().max(1e-9)).min(1.0);
        self.position += DVec3::new(comes.x, gap.y, comes.z);
        self.velocity = (self.position - before) / dt;
        self.turn_toward(ladder.way, dt);

        // Off its top.
        if up > 0.0 && height >= ladder.top.y - TAKEN_DOWN_M {
            let at_top = DVec3::new(self.position.x, ladder.top.y + ROOM_M, self.position.z);
            let has_room = |in_m: &&f64| {
                let at = at_top + ladder.way * (**in_m + HANGS_OUT_M);
                world.sweep(at, ladder.way * ROOM_M).is_none()
                    && world.sweep(at, ladder.way * -ROOM_M).is_none()
                    && world
                        .ground(at.x, at.z, ladder.top.y + rules.step_height_m)
                        .is_some_and(|ground| {
                            (ground.height_m - ladder.top.y).abs() < rules.step_height_m
                        })
            };
            let stands_in = STANDS_IN_M
                .iter()
                .find(|in_m| !ladder.is_trunk && has_room(in_m));
            if let Some(in_m) = stands_in {
                let go = ladder.way * (in_m + HANGS_OUT_M)
                    + DVec3::new(0.0, ladder.top.y - self.position.y, 0.0);
                self.climb = Some(Climb::at_the_top(go, ladder.way, STEPS_OFF_S));
                self.on_ladder = false;
            } else {
                self.position.y = before.y.min(ladder.top.y - TAKEN_DOWN_M);
            }
            return;
        }
        if up >= 0.0 {
            return;
        }
        // Down into the water, on to the ground or off its foot.
        let water = world.water_m(self.position.x, self.position.z);
        let floats = water.is_some_and(|surface| surface - height >= self.float_depth(rules));
        let ground = world.ground(
            self.position.x,
            self.position.z,
            before.y + rules.step_height_m,
        );
        let stands = ground.is_some_and(|ground| height <= ground.height_m);
        let next = if floats {
            Mode::Swimming
        } else if stands {
            Mode::OnFoot
        } else if height < ladder.top.y - ladder.tall_m {
            Mode::Falling
        } else {
            return;
        };
        self.on_ladder = false;
        self.velocity = DVec3::ZERO;
        self.mode = next;
    }
}

/// The unit direction behind someone who faces a way.
fn heading_away(facing_rad: f64) -> DVec3 {
    crate::motor::heading_vector(facing_rad) * -1.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motor::{Blocked, Gait, Ground};
    use ow_math::Vec3;

    const DT: f64 = 1.0 / 60.0;
    /// How high the deck of the quay is, in metres.
    const DECK_M: f64 = 4.0;

    /// A quay with its edge at 0 to the north of the sea, which is 3 m deep, a
    /// ladder down it and a railing along it.
    struct Quay;

    impl Surroundings for Quay {
        fn ground(&self, _: f64, south_m: f64, below_m: f64) -> Option<Ground> {
            let on_it = south_m <= 0.0 && below_m >= DECK_M;
            Some(Ground {
                height_m: if on_it { DECK_M } else { -3.0 },
                normal: Vec3::Y,
            })
        }

        fn water_m(&self, _: f64, _: f64) -> Option<f64> {
            Some(0.0)
        }

        fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
            // The face of the quay from below, and the railing from the deck.
            let face = if feet.y + 0.4 < DECK_M { 0.3 } else { -0.05 };
            let to = feet.z + motion.z;
            let north = motion.z < 0.0 && feet.z >= face && to < face;
            let south = motion.z > 0.0 && feet.z <= -0.45 && to > -0.45 && feet.y + 0.4 >= DECK_M;
            (north || south).then(|| Blocked {
                distance_m: 0.0,
                normal: if north { Vec3::Z } else { Vec3::Z * -1.0 },
            })
        }

        fn ladder(&self, at: DVec3) -> Option<Ladder> {
            (at.x.abs() < 2.0 && at.z.abs() < 2.0).then_some(Ladder {
                top: DVec3::new(0.0, DECK_M, 0.0),
                way: DVec3::new(0.0, 0.0, -1.0),
                tall_m: 6.0,
                is_trunk: false,
            })
        }
    }

    fn goes(who: &mut Character, forward: f32, jump: bool, seconds: f64) -> Vec<Gait> {
        let rules = CharacterRules::realistic();
        let intent = Intent {
            forward,
            jump,
            ..Intent::default()
        };
        (0..(seconds / DT) as u32)
            .map(|_| who.step(DT, &intent, &rules, &Quay).gait)
            .collect()
    }

    fn swimmer() -> Character {
        let mut who = Character::new(
            DVec3::new(0.2, -1.5, 3.0),
            0.0,
            &CharacterRules::realistic(),
        );
        who.mode = Mode::Swimming;
        who
    }

    #[test]
    fn a_swimmer_climbs_out_up_a_ladder_and_over_the_railing() {
        let mut who = swimmer();
        let gaits = goes(&mut who, 1.0, false, 12.0);
        assert!(gaits.contains(&Gait::Ladder), "{who:?}");
        assert_eq!(who.mode, Mode::OnFoot, "{who:?}");
        assert!((who.position.y - DECK_M).abs() < 0.05 && who.position.z < -0.4);
    }

    #[test]
    fn from_the_deck_they_climb_down_and_swim() {
        let mut who = Character::new(
            DVec3::new(0.0, DECK_M, -0.6),
            std::f64::consts::PI,
            &CharacterRules::realistic(),
        );
        // Back, as seen by someone who looks at the quay.
        let gaits = goes(&mut who, -1.0, false, 9.0);
        assert!(gaits.contains(&Gait::Ladder), "{who:?}");
        assert_eq!(who.mode, Mode::Swimming, "{who:?}");
        assert!(who.position.z > 0.0);
    }

    #[test]
    fn they_stay_where_they_are_and_let_go_with_the_jump_control() {
        let mut who = swimmer();
        let gaits = goes(&mut who, 1.0, false, 5.0);
        assert_eq!(gaits.last(), Some(&Gait::Ladder), "{who:?}");
        let height = who.position.y;
        goes(&mut who, 0.0, false, 2.0);
        assert!((who.position.y - height).abs() < 1e-9);
        goes(&mut who, 0.0, true, 2.0);
        assert_eq!(who.mode, Mode::Swimming, "{who:?}");
    }

    #[test]
    fn whoever_is_knocked_off_falls_and_swims() {
        let mut who = swimmer();
        goes(&mut who, 1.0, false, 5.0);
        who.mode = Mode::Falling;
        goes(&mut who, 0.0, false, 3.0);
        assert_eq!(who.mode, Mode::Swimming, "{who:?}");
    }

    /// A palm on flat ground, with its trunk at 0.
    struct Palm;

    impl Surroundings for Palm {
        fn ground(&self, _: f64, _: f64, _: f64) -> Option<Ground> {
            Some(Ground {
                height_m: 0.0,
                normal: Vec3::Y,
            })
        }

        fn water_m(&self, _: f64, _: f64) -> Option<f64> {
            None
        }

        fn sweep(&self, _: DVec3, _: DVec3) -> Option<Blocked> {
            None
        }

        fn ladder(&self, at: DVec3) -> Option<Ladder> {
            Some(Ladder {
                top: DVec3::new(0.0, 9.0, 0.0),
                way: flat(at * -1.0).try_normalize()?,
                tall_m: 9.0,
                is_trunk: true,
            })
        }
    }

    #[test]
    fn a_trunk_is_climbed_by_who_jumps_at_it_and_nobody_else() {
        let rules = CharacterRules::realistic();
        let goes = |who: &mut Character, forward: f32, jump: bool, seconds: f64| {
            let intent = Intent {
                forward,
                jump,
                ..Intent::default()
            };
            for _ in 0..(seconds / DT) as u32 {
                who.step(DT, &intent, &rules, &Palm);
            }
        };
        let before = Character::new(DVec3::new(0.0, 0.0, 0.8), 0.0, &rules);
        let mut walker = before.clone();
        goes(&mut walker, 1.0, false, 0.2);
        assert_eq!(walker.mode, Mode::OnFoot);

        let mut climber = before;
        goes(&mut climber, 1.0, true, 0.5);
        assert_eq!(climber.mode, Mode::Climbing, "{climber:?}");
        goes(&mut climber, 1.0, false, 30.0);
        assert_eq!(climber.mode, Mode::Climbing, "{climber:?}");
        assert!((7.0..9.0).contains(&climber.position.y), "{climber:?}");
        for _ in 0..300 {
            if climber.mode == Mode::Climbing {
                goes(&mut climber, -1.0, false, 0.1);
            }
        }
        assert_eq!(climber.mode, Mode::OnFoot, "{climber:?}");
        assert!(climber.position.y.abs() < 0.05, "{climber:?}");

        goes(&mut climber, 1.0, true, 1.5);
        goes(&mut climber, 0.0, false, 0.1);
        let height = climber.position.y;
        assert!(height > 0.5, "{climber:?}");
        goes(&mut climber, 0.0, true, 0.1);
        assert_eq!(climber.mode, Mode::Falling, "{climber:?}");
    }

    #[test]
    fn nobody_takes_a_ladder_they_go_past() {
        let mut who = swimmer();
        who.position.x = 1.0;
        assert!(!goes(&mut who, 1.0, false, 6.0).contains(&Gait::Ladder));
    }
}
