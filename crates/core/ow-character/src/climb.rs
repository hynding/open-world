//! Climbing up an edge by the hands, and vaulting over what is low.
//!
//! What can be climbed is found from the same questions a walk asks of the
//! world, so anything solid can be: a wall, a roof, a crate or a car.

use crate::CharacterRules;
use crate::motor::{Character, Mode, Surroundings, flat};
use ow_math::DVec3;

/// How far behind its face the top of something is looked for, in metres. The first is less
/// than the thickness of a fence of boards: at its very edge it was up to an engine's
/// rounding whether the top was there.
const LOOKED_FOR_M: [f64; 6] = [0.045, 0.12, 0.2, 0.3, 0.42, 0.55];
/// How far onto what is climbed someone comes to stand, in metres.
const STANDS_IN_M: f64 = 0.42;
/// How squarely someone has to go at what they climb, as the cosine of the
/// angle between.
const SQUARELY: f64 = 0.5;
/// How much faster a vault goes than a climb.
const VAULT_FASTER: f64 = 1.9;
/// The shortest that either takes, in seconds.
const SHORTEST_S: f64 = 0.3;
/// The share of the way at which the body is up, and at which it begins to go
/// over the edge.
const IS_UP_AT: f64 = 0.75;
const GOES_OVER_AT: f64 = 0.45;
/// How far above the water a swimmer reaches, in metres.
const OUT_OF_WATER_M: f64 = 1.0;
/// The gap kept over the edge while looking whether there is room, in metres.
const OVER_M: f64 = 0.03;
/// The farthest that what is climbed goes up or down from one look to the next, in metres.
const FOLLOWS_M: f64 = 0.15;

/// Someone on the way up or over something.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Climb {
    /// How far it goes first and how far then, in metres: up and then over
    /// an edge, or over it and then down. Where it began is not kept, because
    /// whoever climbs may be given a new place to measure from at every step.
    first: DVec3,
    then: DVec3,
    /// How high over the straight way a leap goes, in metres. Nothing for whoever
    /// does not leap.
    leaps_m: Option<f64>,
    /// The unit direction over the edge, level.
    pub(crate) way: DVec3,
    lasts_s: f64,
    for_s: f64,
    /// Whether it is low enough to go over in one move.
    pub(crate) is_vault: bool,
    /// Whether there is nothing to stand on beyond the edge, as behind a
    /// fence.
    pub(crate) is_over: bool,
    /// How high what they climb onto was when last looked at, in metres.
    top_m: Option<f64>,
}

impl Climb {
    /// Looks for something to climb where someone is going, and begins if it
    /// can be: its top is in reach, level enough, and has room above it.
    pub(crate) fn begin(
        who: &Character,
        wish: DVec3,
        rules: &CharacterRules,
        world: &dyn Surroundings,
        winded: bool,
    ) -> Option<Self> {
        let wish = flat(wish).try_normalize()?;
        let from = who.position;
        let hit = world.sweep(from, wish * rules.climb_reach_m.max(0.0))?;
        let way = flat(hit.normal.as_dvec3() * -1.0).try_normalize()?;
        if way.dot(wish) < SQUARELY {
            return None;
        }
        let highest_m = if who.mode == Mode::Swimming {
            who.float_depth(rules) + OUT_OF_WATER_M
        } else if winded {
            rules.vault_height_m
        } else {
            rules.climb_height_m
        };
        let face_m = hit.distance_m.max(0.0) + rules.radius_m;
        let rise_at = |in_m: f64| {
            let at = from + way * (face_m + in_m);
            let top = world.ground(at.x, at.z, from.y + highest_m + rules.step_height_m)?;
            let level = f64::from(top.normal.y) >= rules.max_slope_rad.cos();
            level.then_some(top.height_m - from.y)
        };
        let rises: Vec<(f64, f64)> = LOOKED_FOR_M
            .iter()
            .filter_map(|in_m| Some((*in_m, rise_at(*in_m)?)))
            .collect();
        let rise_m = rises.iter().map(|(_, rise_m)| *rise_m).fold(0.0, f64::max);
        if rise_m <= rules.step_height_m || rise_m > highest_m {
            return None;
        }
        // Behind something thin there is nowhere to stand.
        let is_edge = |(_, rise): &&(f64, f64)| rise_m - rise < rules.step_height_m;
        let first_m = rises.iter().find(is_edge)?.0;
        let beyond = rises
            .iter()
            .find(|(in_m, rise)| *in_m > first_m && rise_m - rise >= rules.step_height_m);
        let is_over = beyond.is_some();
        let on_m = face_m + beyond.map_or(STANDS_IN_M, |(in_m, _)| in_m + 0.08);
        let above = DVec3::new(from.x, from.y + rise_m + OVER_M, from.z);
        if world.sweep(above, way * on_m).is_some() {
            return None;
        }
        let is_vault = rise_m <= rules.vault_height_m;
        let speed_m_s = rules.climb_speed_m_s.max(0.1) * if is_vault { VAULT_FASTER } else { 1.0 };
        Some(Self {
            first: DVec3::new(0.0, rise_m, 0.0),
            then: way * on_m,
            leaps_m: None,
            way,
            lasts_s: (rise_m / speed_m_s).max(SHORTEST_S),
            for_s: 0.0,
            is_vault,
            is_over,
            top_m: None,
        })
    }

    /// The step between a ladder and what it leads up to, either way: `go` metres
    /// in `lasts_s` seconds, facing `way`.
    pub(crate) fn at_the_top(go: DVec3, way: DVec3, lasts_s: f64) -> Self {
        let (level, up) = (flat(go), DVec3::new(0.0, go.y, 0.0));
        let (first, then) = if go.y >= 0.0 {
            (up, level)
        } else {
            (level, up)
        };
        Self {
            first,
            then,
            leaps_m: None,
            way,
            lasts_s,
            for_s: 0.0,
            is_vault: false,
            is_over: false,
            top_m: None,
        }
    }

    /// A leap of `go` metres that goes `over_m` over the straight way and lasts
    /// `lasts_s` seconds, to end facing `way`.
    pub(crate) fn leap(go: DVec3, over_m: f64, way: DVec3, lasts_s: f64) -> Self {
        Self {
            leaps_m: Some(over_m),
            ..Self::at_the_top(go, way, lasts_s)
        }
    }

    /// Whether they are in the air between two edges.
    pub(crate) fn is_leap(&self) -> bool {
        self.leaps_m.is_some()
    }

    /// How much higher its end is than its beginning, in metres.
    pub(crate) fn rise_m(&self) -> f64 {
        self.first.y + self.then.y
    }

    /// Goes on for `dt` seconds, and returns how far that takes someone, in
    /// metres.
    pub(crate) fn step(&mut self, dt: f64) -> DVec3 {
        let before = self.gone();
        self.for_s = (self.for_s + dt).min(self.lasts_s);
        self.gone() - before
    }

    /// How far what someone at `from` climbs onto has gone up since it was last looked at,
    /// in metres, as the side of a boat does on the swell.
    pub(crate) fn follows(&mut self, from: DVec3, step_m: f64, world: &dyn Surroundings) -> f64 {
        let end = from + self.first + self.then - self.gone();
        let Some(top) = world.ground(end.x, end.z, end.y + step_m) else {
            return 0.0;
        };
        let was = self.top_m.replace(top.height_m).unwrap_or(top.height_m);
        let up_m = top.height_m - was;
        // What goes farther at once is something else.
        if up_m.abs() < FOLLOWS_M { up_m } else { 0.0 }
    }

    /// How far someone has come since it began, in metres.
    fn gone(&self) -> DVec3 {
        let share = self.for_s / self.lasts_s;
        if let Some(over_m) = self.leaps_m {
            let up_m = over_m * 4.0 * share * (1.0 - share);
            return (self.first + self.then) * share + DVec3::new(0.0, up_m, 0.0);
        }
        let eased = |share: f64| {
            let share = share.clamp(0.0, 1.0);
            share * share * (3.0 - 2.0 * share)
        };
        let first = eased(share / IS_UP_AT);
        let then = eased((share - GOES_OVER_AT) / (1.0 - GOES_OVER_AT));
        self.first * first + self.then * then
    }

    pub(crate) fn is_done(&self) -> bool {
        self.for_s >= self.lasts_s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motor::{Blocked, Gait, Ground, Intent};
    use ow_math::Vec3;

    const DT: f64 = 1.0 / 60.0;

    /// Level ground with a block across the way north: its near face, how
    /// deep it is and how high, in metres, and whether there is a ceiling
    /// close above it.
    struct Block {
        face_m: f64,
        deep_m: f64,
        high_m: f64,
        low_ceiling: bool,
        water_m: Option<f64>,
        /// How high the ground beside it is, in metres.
        ground_m: f64,
    }

    impl Block {
        fn of(deep_m: f64, high_m: f64) -> Self {
            Self {
                face_m: -5.0,
                deep_m,
                high_m,
                low_ceiling: false,
                water_m: None,
                ground_m: 0.0,
            }
        }
    }

    impl Surroundings for Block {
        fn ground(&self, _east_m: f64, south_m: f64, below_m: f64) -> Option<Ground> {
            let on_it = (self.face_m - self.deep_m..=self.face_m).contains(&south_m);
            Some(Ground {
                height_m: if on_it {
                    self.high_m.min(below_m)
                } else {
                    self.ground_m
                },
                normal: Vec3::Y,
            })
        }

        fn water_m(&self, _east_m: f64, _south_m: f64) -> Option<f64> {
            self.water_m
        }

        fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
            let stops = feet.y + 0.4 < self.high_m || self.low_ceiling;
            let face = self.face_m + 0.3;
            let is_past = feet.z < self.face_m - self.deep_m - 0.3;
            let meets = stops && !is_past && motion.z < 0.0 && feet.z + motion.z < face;
            meets.then(|| Blocked {
                distance_m: (feet.z - face).max(0.0),
                normal: Vec3::Z,
            })
        }
    }

    fn goes(block: &Block, seconds: f64) -> (Character, Vec<Gait>) {
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(0.0, 0.0, -4.5), 0.0, &rules);
        if block.water_m.is_some() {
            who.mode = Mode::Swimming;
            who.position.y = -who.float_depth(&rules);
        }
        let mut gaits = Vec::new();
        for step in 0..(seconds / DT) as usize {
            let intent = Intent {
                forward: 1.0,
                jump: step == 0,
                ..Intent::default()
            };
            gaits.push(who.step(DT, &intent, &rules, block).gait);
        }
        (who, gaits)
    }

    #[test]
    fn a_ledge_in_reach_is_climbed_and_stood_on() {
        let (who, gaits) = goes(&Block::of(20.0, 2.1), 2.0);
        assert!(gaits.contains(&Gait::Climb));
        assert_eq!(who.mode, Mode::OnFoot);
        assert!((who.position.y - 2.1).abs() < 1e-6, "{:?}", who.position);
        assert!(who.position.z < -5.2);
        let rules = CharacterRules::realistic();
        assert!(who.stamina_s < rules.stamina_s);
    }

    #[test]
    fn a_fence_is_vaulted_without_breaking_stride() {
        let (who, gaits) = goes(&Block::of(0.1, 1.0), 1.5);
        assert!(gaits.contains(&Gait::Vault));
        assert_eq!(who.mode, Mode::OnFoot);
        assert_eq!(who.position.y, 0.0);
        assert!(who.position.z < -6.5, "{:?}", who.position);
        assert_eq!(who.health, CharacterRules::realistic().health);
    }

    #[test]
    fn what_is_too_high_or_has_no_room_above_is_not_climbed() {
        let (who, gaits) = goes(&Block::of(20.0, 3.4), 2.0);
        assert!(!gaits.contains(&Gait::Climb) && gaits.contains(&Gait::Jump));
        assert!(who.position.z > -5.0);
        let low = Block {
            low_ceiling: true,
            ..Block::of(20.0, 1.8)
        };
        let (who, gaits) = goes(&low, 2.0);
        assert!(!gaits.contains(&Gait::Climb));
        assert!(who.position.z > -5.0);
    }

    #[test]
    fn a_swimmer_climbs_onto_what_the_swell_lifts_and_drops() {
        let rules = CharacterRules::realistic();
        for lifts_m in [-0.6, 0.6] {
            let mut boat = Block {
                water_m: Some(0.0),
                ground_m: -9.0,
                ..Block::of(20.0, 0.4)
            };
            let mut who = Character::new(DVec3::new(0.0, 0.0, -4.5), 0.0, &rules);
            who.mode = Mode::Swimming;
            who.position.y = -who.float_depth(&rules);
            for step in 0..120 {
                boat.high_m = 0.4 + lifts_m * f64::from(step) / 120.0;
                boat.water_m = Some(boat.high_m - 0.4);
                let intent = Intent {
                    forward: 1.0,
                    jump: step == 0,
                    ..Intent::default()
                };
                who.step(DT, &intent, &rules, &boat);
            }
            assert_eq!(who.mode, Mode::OnFoot, "{lifts_m}");
            assert!((who.position.y - boat.high_m).abs() < 0.05, "{who:?}");
        }
    }

    #[test]
    fn a_swimmer_climbs_out_over_the_edge_of_a_quay() {
        let quay = Block {
            water_m: Some(0.0),
            ..Block::of(20.0, 0.7)
        };
        let (who, gaits) = goes(&quay, 2.5);
        assert!(gaits.contains(&Gait::Climb), "{gaits:?}");
        assert!((who.position.y - 0.7).abs() < 1e-6, "{:?}", who.position);
    }

    #[test]
    fn someone_out_of_breath_only_vaults() {
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(0.0, 0.0, -4.5), 0.0, &rules);
        let north = DVec3::new(0.0, 0.0, -1.0);
        let block = Block::of(20.0, 2.0);
        assert!(Climb::begin(&who, north, &rules, &block, false).is_some());
        assert!(Climb::begin(&who, north, &rules, &block, true).is_none());
        let low = Block::of(20.0, 1.0);
        assert!(Climb::begin(&who, north, &rules, &low, true).is_some());
        // And not at a slant along it.
        who.facing_rad = 1.4;
        let along = DVec3::new(0.95, 0.0, -0.2);
        assert!(Climb::begin(&who, along, &rules, &block, false).is_none());
    }
}
