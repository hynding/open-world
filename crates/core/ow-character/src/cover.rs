//! Keeping behind something: a wall, a fence, a parked car or a crate.
//!
//! Whoever crouches down before something solid, or goes at it crouched, gets their
//! back to it. From there they go along it without coming out from behind it, look
//! out round its end or over its top while they push that way, and leave it by going
//! away from it or standing up. As with a climb, nothing on the map is marked: what
//! is solid and high enough hides whoever is behind it.

use crate::CharacterRules;
use crate::hang::right_of;
use crate::motor::{Character, Surroundings, flat};
use ow_math::DVec3;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

/// How squarely someone goes at what they get behind, as the cosine of the angle
/// between.
const SQUARELY: f64 = 0.5;
/// The least height of what hides somebody, in metres over their feet.
const HIDES_FROM_M: f64 = 0.8;
/// How much lower than that the body begins that is swept at it, in metres. It is a
/// ball there, which meets an edge at its side and not at its foot.
const UNDER_M: f64 = 0.15;
/// How high the head and shoulders of somebody who looks over it are, in metres over
/// their feet: from here up there must be room.
const OVER_FROM_M: f64 = 1.3;
/// How far from it somebody stays behind it, in metres.
const HELD_WITHIN_M: f64 = 0.4;
/// The gap kept to it, in metres.
const GAP_M: f64 = 0.03;
/// How quickly somebody closes a wider one, as a share of their pace for each metre.
const CLOSES_PER_M: f64 = 8.0;
/// How far beside somebody it must go on for them to go on behind it, in metres. A
/// body is met to its own half width past the end, so that they stay this much less
/// that before it.
const GOES_ON_M: f64 = 0.45;
/// How far from where they face somebody who crouches down on the spot looks for
/// something to get behind, in radians to the right, the likeliest first: also what is
/// at their shoulder, and not what is at their back.
const LOOKS_RAD: [f64; 5] = [0.0, FRAC_PI_4, -FRAC_PI_4, FRAC_PI_2, -FRAC_PI_2];
/// The push along it, at it or away from it that counts as one, 0 to 1.
const PUSHES_FROM: f64 = 0.3;
/// How far to the side somebody reaches who looks out round the end, in metres.
pub const LEANS_OUT_M: f64 = 0.55;
/// How high somebody who looks over it is, in metres.
const LOOKS_OVER_M: f64 = 1.6;

/// Which way somebody in cover looks out, as they face what they are behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LooksOut {
    /// Round its left end.
    Left,
    /// Round its right end.
    Right,
    /// Over its top.
    Over,
}

/// What somebody keeps behind.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Cover {
    /// The level unit direction to it.
    way: DVec3,
    /// Whether they could look over it.
    is_low: bool,
    /// How they look out, if they do.
    looks: Option<LooksOut>,
    /// Whether they still push the way they came to it. Only pushing anew looks over.
    is_new: bool,
    /// How much longer they are up over it after something they threw, in seconds.
    up_s: f64,
}

/// What somebody at `feet` could keep behind along `way`, no farther off than
/// `reach_m`: how far it is and the direction square to it.
fn near(
    feet: DVec3,
    way: DVec3,
    reach_m: f64,
    rules: &CharacterRules,
    world: &dyn Surroundings,
) -> Option<(f64, DVec3)> {
    let up_m = (HIDES_FROM_M - UNDER_M - rules.step_height_m).max(0.0);
    let from = feet + DVec3::new(0.0, up_m, 0.0);
    let high_m = (rules.crouch_height_m - up_m).max(0.0);
    let hit = world.shelter(from, way * reach_m, high_m)?;
    let to_it = flat(hit.normal.as_dvec3() * -1.0).try_normalize()?;
    (to_it.dot(way) >= SQUARELY).then_some((hit.distance_m.max(0.0), to_it))
}

impl Character {
    /// Whether they keep behind something.
    pub fn is_in_cover(&self) -> bool {
        self.is_crouched() && self.cover.is_some()
    }

    /// How they look out from behind what they are behind, if they do.
    pub fn looks_out(&self) -> Option<LooksOut> {
        self.cover
            .filter(|_| self.is_in_cover())
            .and_then(|cover| cover.looks)
    }

    /// How far beside their feet, level and in metres, the head and the hands of
    /// somebody are who looks out round an end.
    pub fn leans_out(&self) -> DVec3 {
        let side = match self.looks_out() {
            Some(LooksOut::Left) => -1.0,
            Some(LooksOut::Right) => 1.0,
            Some(LooksOut::Over) | None => return DVec3::ZERO,
        };
        self.cover.map_or(DVec3::ZERO, |cover| {
            right_of(cover.way) * (side * LEANS_OUT_M)
        })
    }

    /// How far up from their feet they can be seen and hit, in metres.
    pub fn shows_up_to_m(&self, rules: &CharacterRules) -> f64 {
        match self.looks_out() {
            Some(LooksOut::Over) => LOOKS_OVER_M.min(rules.height_m),
            _ => self.body_height_m(rules),
        }
    }

    /// Has somebody in cover come up over it for `for_s` seconds, as to throw something
    /// along `heading_rad`. Nothing happens where it is too high, where they look out
    /// already or where they throw another way.
    pub fn comes_up(&mut self, heading_rad: f64, for_s: f64) {
        if self.looks_out().is_some() {
            return;
        }
        if let Some(cover) = self.cover.as_mut()
            && cover.is_low
            && crate::heading_vector(heading_rad).dot(cover.way) > 0.0
        {
            cover.looks = Some(LooksOut::Over);
            cover.up_s = for_s.max(0.0);
        }
    }

    /// Has them do without cover until they get behind something again.
    pub fn leaves_cover(&mut self) {
        self.cover = None;
    }

    /// Keeps somebody crouched behind what they are behind for one step, or has them get
    /// behind what is before them. Returns where they go instead of where they wish to,
    /// at most one unit long, or `None` for whoever is behind nothing.
    pub(crate) fn keeps_behind(
        &mut self,
        dt: f64,
        wish: DVec3,
        begins: bool,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> Option<DVec3> {
        if !self.is_crouched() || !self.is_alive() {
            self.cover = None;
            return None;
        }
        let Some(mut cover) = self.cover else {
            self.gets_behind(wish, begins, rules, world);
            // They turn round in this step and go in the next.
            return self.cover.map(|_| DVec3::ZERO);
        };
        let at = near(self.position, cover.way, HELD_WITHIN_M, rules, world);
        let pushes = wish.dot(cover.way);
        let Some((gap_m, way)) = at.filter(|_| pushes > -SQUARELY) else {
            self.cover = None;
            return None;
        };
        cover.way = way;
        let over = self.position + DVec3::new(0.0, OVER_FROM_M - rules.step_height_m, 0.0);
        let head_m = (rules.height_m - OVER_FROM_M + rules.step_height_m).max(0.0);
        cover.is_low = world
            .sweep_low(over, way * (gap_m + rules.radius_m * 2.0), head_m)
            .is_none()
            && world.has_room(self.position, self.body_height_m(rules), rules.height_m);
        cover.is_new &= pushes >= PUSHES_FROM;
        cover.up_s = (cover.up_s - dt).max(0.0);

        let right = right_of(way);
        let along = wish.dot(right);
        let mut goes = way * ((gap_m - GAP_M).max(0.0) * CLOSES_PER_M).min(1.0);
        cover.looks = None;
        if along.abs() >= PUSHES_FROM && along.abs() >= pushes {
            let side = right * along.signum();
            let beside = self.position + side * GOES_ON_M;
            if near(beside, way, HELD_WITHIN_M, rules, world).is_some() {
                goes += right * along;
            } else if world
                .sweep_low(self.position, side * LEANS_OUT_M, rules.crouch_height_m)
                .is_none()
            {
                cover.looks = Some(if along > 0.0 {
                    LooksOut::Right
                } else {
                    LooksOut::Left
                });
            }
        } else if cover.is_low && (cover.up_s > 0.0 || (pushes > SQUARELY && !cover.is_new)) {
            cover.looks = Some(LooksOut::Over);
        }
        self.cover = Some(cover);
        Some(goes)
    }

    /// Gets behind what is before somebody who crouches down there, when `begins` says
    /// that they do so just now, or who goes at it.
    fn gets_behind(
        &mut self,
        wish: DVec3,
        begins: bool,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) {
        let goes = wish.length() >= PUSHES_FROM;
        let (way, reach_m) = if goes {
            // Whoever goes past something does not stick to it.
            let reach_m = if begins {
                rules.cover_reach_m
            } else {
                GAP_M * 2.0
            };
            (wish, reach_m.min(rules.cover_reach_m))
        } else if begins {
            (crate::heading_vector(self.facing_rad), rules.cover_reach_m)
        } else {
            return;
        };
        let turns_rad = if goes {
            &LOOKS_RAD[..1]
        } else {
            &LOOKS_RAD[..]
        };
        let found = way
            .try_normalize()
            .filter(|_| reach_m > 0.0)
            .and_then(|way| {
                let right = right_of(way);
                turns_rad.iter().find_map(|turn_rad| {
                    let way = way * turn_rad.cos() + right * turn_rad.sin();
                    near(self.position, way, reach_m, rules, world)
                })
            });
        self.cover = found.map(|(_, way)| Cover {
            way,
            is_low: false,
            looks: None,
            is_new: goes,
            up_s: 0.0,
        });
    }

    /// The level direction somebody in cover faces: away from it with their back to it,
    /// and toward it as they look out.
    pub(crate) fn faces_in_cover(&self) -> Option<DVec3> {
        let cover = self.cover?;
        Some(cover.way * if cover.looks.is_some() { 1.0 } else { -1.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{Block, Blocks};
    use crate::motor::{Gait, Intent, Mode};

    const DT: f64 = 1.0 / 60.0;

    /// A block across the way north, 5 m off and 6 m wide.
    fn before(top_m: f64) -> Blocks {
        Blocks(vec![Block::on_the_ground((-3.0, 3.0), (-7.0, -5.0), top_m)])
    }

    fn goes(
        who: &mut Character,
        seconds: f64,
        (forward, right): (f32, f32),
        low: bool,
        world: &Blocks,
    ) {
        let intent = Intent {
            forward,
            right,
            dive: low,
            ..Intent::default()
        };
        for _ in 0..(seconds / DT).round() as usize {
            who.step(DT, &intent, &CharacterRules::realistic(), world);
        }
    }

    /// Somebody who has walked up to it and crouched down there.
    fn behind(world: &Blocks) -> Character {
        let mut who = Character::new(DVec3::ZERO, 0.0, &CharacterRules::realistic());
        goes(&mut who, 2.0, (1.0, 0.0), false, world);
        goes(&mut who, 0.1, (0.0, 0.0), false, world);
        assert!(!who.is_in_cover());
        goes(&mut who, 0.8, (0.0, 0.0), true, world);
        assert!(who.is_in_cover(), "{who:?}");
        who
    }

    #[test]
    fn whoever_crouches_before_a_wall_gets_their_back_to_it() {
        for top_m in [0.9, 1.2, 4.0] {
            let world = before(top_m);
            let mut who = behind(&world);
            assert!((who.position.z + 4.67).abs() < 0.03, "{who:?}");
            assert!((who.facing_rad.abs() - std::f64::consts::PI).abs() < 0.01);
            assert_eq!(who.looks_out(), None);
            // Upright again they are behind nothing.
            goes(&mut who, 0.2, (0.0, 0.0), false, &world);
            assert!(!who.is_in_cover());
        }
        // A kerb hides nobody, and there is nothing in the open.
        for world in [before(0.5), Blocks(Vec::new())] {
            let mut who = Character::new(
                DVec3::new(0.0, 0.0, -4.6),
                0.0,
                &CharacterRules::realistic(),
            );
            goes(&mut who, 0.5, (0.0, 0.0), true, &world);
            assert!(who.is_crouched() && !who.is_in_cover());
        }
    }

    #[test]
    fn whoever_crouches_beside_a_wall_gets_behind_it_whichever_way_they_came() {
        let world = before(1.2);
        // The wall is to the north of them: only from the south do they turn it their back.
        for (heading_rad, gets_behind) in [(-1.5, true), (0.6, true), (1.5, true), (3.1, false)] {
            let at = DVec3::new(0.0, 0.0, -4.5);
            let mut who = Character::new(at, heading_rad, &CharacterRules::realistic());
            goes(&mut who, 0.5, (0.0, 0.0), true, &world);
            assert_eq!(who.is_in_cover(), gets_behind, "{heading_rad}: {who:?}");
        }
    }

    #[test]
    fn whoever_goes_at_it_crouched_gets_behind_it_and_who_goes_past_does_not() {
        let world = before(1.2);
        let mut who = Character::new(
            DVec3::new(0.0, 0.0, -3.5),
            0.0,
            &CharacterRules::realistic(),
        );
        goes(&mut who, 2.5, (1.0, 0.0), true, &world);
        assert!(who.is_in_cover(), "{who:?}");
        // They still push, and do not look over it yet.
        assert_eq!(who.looks_out(), None);
        let mut who = Character::new(
            DVec3::new(-5.0, 0.0, -4.6),
            0.0,
            &CharacterRules::realistic(),
        );
        for _ in 0..180 {
            goes(&mut who, DT, (0.0, 1.0), true, &world);
            assert!(!who.is_in_cover());
        }
        assert!(who.position.x > -2.0);
    }

    #[test]
    fn they_stay_behind_it_to_its_end_and_look_out_there() {
        let world = before(4.0);
        for (right, looks) in [(1.0, LooksOut::Right), (-1.0, LooksOut::Left)] {
            let mut who = behind(&world);
            goes(&mut who, 1.0, (0.0, right), true, &world);
            assert!((who.position.x.abs() - 1.3).abs() < 0.2, "{who:?}");
            assert_eq!(who.looks_out(), None);
            goes(&mut who, 3.0, (0.0, right), true, &world);
            assert!(who.is_in_cover());
            assert!((2.7..2.95).contains(&who.position.x.abs()), "{who:?}");
            assert_eq!(who.looks_out(), Some(looks));
            // Their head is past the end, and they look at what is behind it.
            assert!((who.position + who.leans_out()).x.abs() > 3.2);
            assert!(who.facing_rad.abs() < 0.01, "{who:?}");
            // They come back in as soon as they stop.
            goes(&mut who, 0.1, (0.0, 0.0), true, &world);
            assert_eq!((who.looks_out(), who.leans_out()), (None, DVec3::ZERO));
        }
    }

    #[test]
    fn over_something_low_they_look_and_throw_and_over_a_wall_not() {
        let rules = CharacterRules::realistic();
        let (low, high) = (before(1.1), before(4.0));
        let mut who = behind(&low);
        assert_eq!(who.shows_up_to_m(&rules), rules.crouch_height_m);
        goes(&mut who, 0.1, (1.0, 0.0), true, &low);
        assert_eq!(who.looks_out(), Some(LooksOut::Over));
        assert!(who.shows_up_to_m(&rules) > 1.5);
        goes(&mut who, 0.1, (0.0, 0.0), true, &low);
        assert_eq!(who.looks_out(), None);
        // A throw to the south needs nothing, one to the north takes a moment.
        who.comes_up(std::f64::consts::PI, 0.5);
        assert_eq!(who.looks_out(), None);
        who.comes_up(0.0, 0.5);
        goes(&mut who, 0.3, (0.0, 0.0), true, &low);
        assert_eq!(who.looks_out(), Some(LooksOut::Over));
        goes(&mut who, 0.3, (0.0, 0.0), true, &low);
        assert_eq!(who.looks_out(), None);
        let mut who = behind(&high);
        goes(&mut who, 0.1, (1.0, 0.0), true, &high);
        who.comes_up(0.0, 0.5);
        assert_eq!(who.looks_out(), None);
    }

    #[test]
    fn they_leave_it_by_going_away_and_vault_over_it() {
        let world = before(1.1);
        let mut who = behind(&world);
        goes(&mut who, 0.5, (-1.0, 0.0), true, &world);
        assert!(who.is_crouched() && !who.is_in_cover());
        assert!(who.position.z > -4.3, "{who:?}");
        let mut who = behind(&world);
        let over = Intent {
            forward: 1.0,
            jump: true,
            dive: true,
            ..Intent::default()
        };
        let report = who.step(DT, &over, &CharacterRules::realistic(), &world);
        assert_eq!(report.gait, Gait::Vault);
        assert!(!who.is_in_cover());
        goes(&mut who, 1.5, (0.0, 0.0), false, &world);
        assert_eq!((who.mode, who.position.y), (Mode::OnFoot, 1.1));
    }
}
