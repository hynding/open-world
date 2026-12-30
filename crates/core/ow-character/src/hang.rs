//! Hanging from an edge by the hands.
//!
//! Someone who keeps low and goes over an edge lets themselves down from it
//! instead of falling, and whoever jumps at one with the same control held stays
//! at it. From there they go along it hand over hand and round its corners, leap
//! to another edge beside, behind or over them, climb up, or let go. Like a climb
//! it is found from what a walk asks of the world, so that nothing on
//! the map is marked.

use crate::CharacterRules;
use crate::climb::Climb;
use crate::motor::{Character, Intent, Mode, Surroundings, flat};
use ow_math::DVec3;

/// How squarely someone faces the edge they hold, as the cosine of the angle
/// between.
const SQUARELY: f64 = 0.5;
/// How far under an edge the lowest part of a body is that is swept at it, in
/// metres: even a thin deck is met.
const UNDER_EDGE_M: f64 = 0.35;
/// How far behind its face the top of an edge is looked for, in metres.
const LOOKED_FOR_M: [f64; 3] = [0.05, 0.14, 0.26];
/// How much an edge may go up or down from one look to the next, in metres.
const EDGE_CHANGES_M: f64 = 0.3;
/// What is found this near to where the look down for a top begins goes on up from
/// there, in metres.
const INSIDE_M: f64 = 1e-3;
/// How far beside them the top of an edge is looked for as well when it is not found
/// straight before them, in metres. At the very corner of a building they hang half
/// past its end, where one look straight down can miss it.
const BESIDE_M: [f64; 3] = [0.0, 0.03, -0.03];
/// How far away an edge is still held, in metres.
const HELD_WITHIN_M: f64 = 0.4;
/// How far beyond an edge someone looks back at it to let themselves down, and
/// how far back they look, both in metres.
const BEYOND_M: f64 = 0.2;
const LOOKS_BACK_M: f64 = 1.2;
/// How long letting oneself down takes, and coming to hang from the air, in
/// seconds.
const LETS_DOWN_S: f64 = 0.9;
const CATCHES_S: f64 = 0.25;
/// The least that an edge is over the feet of whoever catches it, in metres.
const CATCHES_FROM_M: f64 = 1.5;
/// The room under the feet that it takes to hang, in metres.
const CLEAR_M: f64 = 0.1;
/// The gap kept to the wall, in metres.
const GAP_M: f64 = 0.03;
/// How far onto an edge someone comes to stand, in metres.
const STANDS_IN_M: f64 = 0.42;
/// How fast someone who lets go moves away from the wall, in metres per second.
const LETS_GO_M_S: f64 = 0.4;
/// The push sideways or at the wall that counts as one, 0 to 1.
const PUSHES_FROM: f64 = 0.3;
/// How far a stick may move and still be held the same way.
const SAME_STICK: f32 = 0.4;
/// How far beside them an edge has to be missing for whoever hangs there to leap,
/// and how much farther off each next look for another one is, in metres.
const GAP_FROM_M: f64 = 0.9;
const LEAP_LOOKS_M: f64 = 0.2;
/// How much higher or lower than theirs an edge beside or behind them is looked for,
/// in metres, the likeliest first.
const LEAP_RISES_M: [f64; 4] = [0.0, 0.5, -0.5, -1.0];
/// How much more than its own height over them an edge above is looked for each time,
/// in metres.
const UP_LOOKS_M: f64 = 0.25;
/// How far toward the wall beside or above them another edge is reached, in metres.
const LEAP_INWARD_M: f64 = 0.8;
/// How squarely somebody faces the edge beside them that they leap to, as the cosine of
/// the angle between.
const LEAPS_SQUARELY: f64 = 0.95;
/// How fast somebody leaps, in metres per second, and the shortest that takes, in
/// seconds.
const LEAPS_M_S: f64 = 4.0;
const LEAPS_FOR_S: f64 = 0.35;
/// How high over the straight way a leap goes, as a share of how far it is.
const LEAP_ARC: f64 = 0.1;

/// Where somebody who hangs goes as long as they hold the stick the same way.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Goes {
    /// Along the edge, to their right (1) or left (-1).
    Along(f64),
    /// Away from the wall, which is nowhere unless they leap.
    Away,
}

/// What someone hangs from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hang {
    /// The level unit direction to the wall.
    way: DVec3,
    /// How the stick was held when they began to go that way, ahead and to the right.
    /// As long as it is held like that they go on, also round a corner, where the view
    /// may not have followed, and while the view comes round behind them.
    goes: Option<((f32, f32), Goes)>,
}

impl Hang {
    fn at(way: DVec3) -> Self {
        Self { way, goes: None }
    }

    /// The level unit direction to the right of whoever faces the wall.
    fn right(&self) -> DVec3 {
        right_of(self.way)
    }
}

/// The level unit direction to the right of whoever looks along `way`.
pub(crate) fn right_of(way: DVec3) -> DVec3 {
    DVec3::new(-way.z, 0.0, way.x)
}

/// An edge near someone.
struct Edge {
    /// How high it is, in metres.
    top_m: f64,
    /// The level unit direction on to it.
    way: DVec3,
    /// How far a body can go toward it, in metres.
    gap_m: f64,
}

/// Looks along `way` from a body at `at` for an edge about `top_m` high that is
/// no farther than `reach_m`.
fn edge_near(
    (at, top_m): (DVec3, f64),
    way: DVec3,
    reach_m: f64,
    rules: &CharacterRules,
    world: &dyn Surroundings,
) -> Option<Edge> {
    let from = DVec3::new(at.x, top_m - rules.step_height_m - UNDER_EDGE_M, at.z);
    let hit = world.sweep(from, way * reach_m)?;
    let to_wall = flat(hit.normal.as_dvec3() * -1.0).try_normalize()?;
    if to_wall.dot(way) < SQUARELY {
        return None;
    }
    let gap_m = hit.distance_m.max(0.0);
    let below_m = top_m + EDGE_CHANGES_M;
    let top_at = |on: DVec3| {
        // What goes on up from there is a wall, and has no top here.
        let top = world
            .ground(on.x, on.z, below_m)
            .filter(|top| top.height_m < below_m - INSIDE_M)?;
        let is_level = f64::from(top.normal.y) >= rules.max_slope_rad.cos();
        (is_level && (top.height_m - top_m).abs() < EDGE_CHANGES_M).then_some(top.height_m)
    };
    let top = BESIDE_M.iter().find_map(|beside_m| {
        let from = at + right_of(to_wall) * *beside_m;
        LOOKED_FOR_M
            .iter()
            .filter_map(|in_m| top_at(from + to_wall * (gap_m + rules.radius_m + in_m)))
            .reduce(f64::max)
    })?;
    Some(Edge {
        top_m: top,
        way: to_wall,
        gap_m,
    })
}

/// Where the feet are of whoever hangs from an edge seen from `from`, if there is room.
fn hangs_at(
    from: DVec3,
    edge: &Edge,
    rules: &CharacterRules,
    world: &dyn Surroundings,
) -> Option<DVec3> {
    let at = from + edge.way * (edge.gap_m - GAP_M);
    let to = DVec3::new(at.x, edge.top_m - rules.hang_m, at.z);
    let ground = world.ground(to.x, to.z, to.y + rules.step_height_m)?;
    let is_clear = ground.height_m < to.y - CLEAR_M;
    (is_clear && world.sweep(to, edge.way * -CLEAR_M).is_none()).then_some(to)
}

impl Character {
    /// Whether they hang from an edge by their hands.
    pub fn is_hanging(&self) -> bool {
        self.mode == Mode::Climbing && self.hang.is_some() && self.climb.is_none()
    }

    /// Whether they are in the air on the way from one edge to another.
    pub fn is_leaping(&self) -> bool {
        self.mode == Mode::Climbing && self.climb.is_some_and(|climb| climb.is_leap())
    }

    /// Lets someone low, who has just gone over an edge `top_m` high along
    /// `out`, down from it to hang by their hands. Returns false when there is
    /// nothing to hang from, or the way down is short.
    pub(crate) fn lets_down(
        &mut self,
        top_m: f64,
        out: DVec3,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> bool {
        let Some(out) = flat(out).try_normalize() else {
            return false;
        };
        if rules.climb_reach_m <= 0.0 || self.stamina_s <= 0.0 {
            return false;
        }
        let here = DVec3::new(self.position.x, top_m, self.position.z);
        let go_out = out * (rules.radius_m * 2.0 + BEYOND_M);
        if world.sweep(here, go_out).is_some() {
            return false;
        }
        let beyond = here + go_out;
        let Some(edge) = edge_near((beyond, top_m), out * -1.0, LOOKS_BACK_M, rules, world) else {
            return false;
        };
        self.comes_to_hang(beyond, &edge, LETS_DOWN_S, rules, world)
    }

    /// Catches the edge that somebody in the air would climb, `rise_m` over their
    /// feet along `way`. Returns false when they are to climb it.
    pub(crate) fn catches(
        &mut self,
        rise_m: f64,
        way: DVec3,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> bool {
        if rise_m < CATCHES_FROM_M {
            return false;
        }
        let top_m = self.position.y + rise_m;
        let reach_m = rules.climb_reach_m.max(0.0);
        edge_near((self.position, top_m), way, reach_m, rules, world)
            .is_some_and(|edge| self.comes_to_hang(self.position, &edge, CATCHES_S, rules, world))
    }

    /// Goes from where they are to hanging at an edge seen from `from`, if there
    /// is room to.
    fn comes_to_hang(
        &mut self,
        from: DVec3,
        edge: &Edge,
        lasts_s: f64,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> bool {
        let Some(to) = hangs_at(from, edge, rules, world) else {
            return false;
        };
        let climb = Climb::at_the_top(to - self.position, edge.way, lasts_s);
        self.goes_to_hang(climb, edge.way);
        true
    }

    /// Hangs from an edge along `way` as soon as `climb` has brought them there.
    fn goes_to_hang(&mut self, climb: Climb, way: DVec3) {
        self.climb = Some(climb);
        self.hang = Some(Hang::at(way));
        self.mode = Mode::Climbing;
        self.jump_held = true;
    }

    /// Takes how the stick is held as going away from the wall, by which they came over
    /// the edge. Only pushing anew has them go anywhere from there.
    pub(crate) fn keeps_going_away(&mut self, intent: &Intent) {
        if let Some(hang) = self.hang.as_mut() {
            hang.goes = Some(((intent.forward, intent.right), Goes::Away));
        }
    }

    /// Goes on hanging for one step. `was_held` is whether the jump control was
    /// held already.
    pub(crate) fn hang_on(
        &mut self,
        dt: f64,
        (intent, wish): (&Intent, DVec3),
        rules: &CharacterRules,
        world: &dyn Surroundings,
        was_held: bool,
    ) {
        self.jump_held = intent.jump;
        let Some(hang) = self.hang.filter(|_| self.is_alive()) else {
            self.lets_go(DVec3::ZERO);
            return;
        };
        self.stamina_s = (self.stamina_s - rules.hang_stamina_per_s.max(0.0) * dt).max(0.0);
        let lets_go = (intent.dive && !self.low_held) || self.stamina_s <= 0.0;
        let top_m = self.position.y + rules.hang_m;
        let look = |at: DVec3| edge_near((at, top_m), hang.way, HELD_WITHIN_M, rules, world);
        let Some(edge) = look(self.position).filter(|_| !lets_go) else {
            self.lets_go(hang.way * -LETS_GO_M_S);
            return;
        };

        let stick = (intent.forward, intent.right);
        let is_same = |held: (f32, f32)| {
            wish.length() >= PUSHES_FROM && (stick.0 - held.0).hypot(stick.1 - held.1) < SAME_STICK
        };
        let goes = hang.goes.filter(|(held, _)| is_same(*held)).or_else(|| {
            let along = wish.dot(hang.right());
            let goes = if along.abs() >= PUSHES_FROM {
                Goes::Along(along.signum())
            } else if wish.dot(hang.way) < -SQUARELY {
                Goes::Away
            } else {
                return None;
            };
            Some((stick, goes))
        });
        let hang = Hang { goes, ..hang };

        // Off to another edge, if they jump toward one.
        let jumps = intent.jump && !was_held;
        let pushes = wish.dot(hang.way);
        let is_away = matches!(goes, Some((_, Goes::Away)));
        let to_side = goes.and_then(|(_, goes)| match goes {
            Goes::Along(side) => Some(side),
            Goes::Away => None,
        });
        if jumps && self.leaps(&hang, (to_side, is_away), rules, world) {
            return;
        }
        let wants_up = (jumps && !is_away) || (pushes > SQUARELY && goes.is_none() && !intent.dive);
        if wants_up {
            if let Some(climb) = self.up_from(&edge, rules, world) {
                let effort_s = climb.rise_m() * rules.climb_stamina_s_per_m;
                self.stamina_s = (self.stamina_s - effort_s).max(0.0);
                self.hang = None;
                self.climb = Some(climb);
                return;
            }
            if jumps && self.leaps_up(&hang, rules, world) {
                return;
            }
        }

        // Along it, hand over hand, as far as it goes, and round its corners.
        let speed_m_s = rules.shimmy_speed_m_s.max(0.0) * wish.length();
        let motion = to_side.map(|side| hang.right() * (side * speed_m_s * dt));
        let next = motion.and_then(|motion| match world.sweep(self.position, motion) {
            None => look(self.position + motion).map(|edge| (self.position + motion, edge)),
            Some(_) => self
                .edge_of_the_next_wall(motion, top_m, rules, world)
                .map(|edge| (self.position, edge)),
        });
        let (at, edge) = next.unwrap_or((self.position, edge));
        let before = self.position;
        let level = at + edge.way * (edge.gap_m - GAP_M);
        self.position = DVec3::new(level.x, edge.top_m - rules.hang_m, level.z);
        self.velocity = (self.position - before) / dt;
        self.hang = Some(Hang {
            way: edge.way,
            ..hang
        });
        self.turn_toward(edge.way, dt);

        // The ground or the water may come up to meet them.
        let water = world.water_m(self.position.x, self.position.z);
        let floats =
            water.is_some_and(|surface| surface - self.position.y >= self.float_depth(rules));
        let stands = world
            .ground(
                self.position.x,
                self.position.z,
                self.position.y + rules.step_height_m,
            )
            .is_some_and(|ground| ground.height_m >= self.position.y);
        if floats || stands {
            self.hang = None;
            self.velocity = DVec3::ZERO;
            self.mode = if floats { Mode::Swimming } else { Mode::OnFoot };
        }
    }

    /// The edge of the wall that ends the one they go along by `motion`, in the corner
    /// between the two.
    fn edge_of_the_next_wall(
        &self,
        motion: DVec3,
        top_m: f64,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> Option<Edge> {
        let way = motion.try_normalize()?;
        edge_near((self.position, top_m), way, HELD_WITHIN_M, rules, world)
    }

    /// Leaps to an edge beside them, on the side where theirs ends (1 for the right,
    /// -1 for the left), or to one behind them. Returns false when there is none.
    fn leaps(
        &mut self,
        hang: &Hang,
        (to_side, is_away): (Option<f64>, bool),
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> bool {
        if rules.leap_m < GAP_FROM_M {
            return false;
        }
        let top_m = self.position.y + rules.hang_m;
        if is_away {
            let back = hang.way * -1.0;
            return LEAP_RISES_M.iter().any(|rise_m| {
                let reach_m = (rules.leap_back_m - rules.radius_m * 2.0).max(0.0);
                let seen = (self.position, top_m + rise_m);
                edge_near(seen, back, reach_m, rules, world)
                    .is_some_and(|edge| self.leaps_to(self.position, &edge, rules, world))
            });
        }
        let Some(side) = to_side else {
            return false;
        };
        let beside = |far_m: f64| self.position + hang.right() * (side * far_m);
        let goes_on = edge_near(
            (beside(GAP_FROM_M), top_m),
            hang.way,
            HELD_WITHIN_M,
            rules,
            world,
        );
        if goes_on.is_some() {
            return false;
        }
        let looks = ((rules.leap_m - GAP_FROM_M) / LEAP_LOOKS_M).max(0.0) as u32;
        let found = (0..=looks).find_map(|look| {
            let at = beside(GAP_FROM_M + f64::from(look) * LEAP_LOOKS_M);
            LEAP_RISES_M.iter().find_map(|rise_m| {
                let seen = (at, top_m + rise_m);
                let edge = edge_near(seen, hang.way, LEAP_INWARD_M, rules, world)?;
                // Not at the very corner of another building.
                let is_square = edge.way.dot(hang.way) > LEAPS_SQUARELY;
                (is_square && hangs_at(at, &edge, rules, world).is_some()).then_some((at, edge))
            })
        });
        found.is_some_and(|(at, edge)| self.leaps_to(at, &edge, rules, world))
    }

    /// Leaps to an edge over them. Returns false when there is none in reach.
    fn leaps_up(&mut self, hang: &Hang, rules: &CharacterRules, world: &dyn Surroundings) -> bool {
        let top_m = self.position.y + rules.hang_m;
        let looks = (rules.leap_up_m / UP_LOOKS_M).max(0.0) as u32;
        // The first is the one they hang from.
        (2..=looks).any(|look| {
            let seen = (self.position, top_m + f64::from(look) * UP_LOOKS_M);
            edge_near(seen, hang.way, LEAP_INWARD_M, rules, world)
                .filter(|edge| edge.top_m > top_m + EDGE_CHANGES_M)
                .is_some_and(|edge| self.leaps_to(self.position, &edge, rules, world))
        })
    }

    /// Leaps to hang at an edge seen from `from`, if nothing is in the way.
    fn leaps_to(
        &mut self,
        from: DVec3,
        edge: &Edge,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> bool {
        let effort_s = rules.leap_stamina_s.max(0.0);
        let Some(to) = hangs_at(from, edge, rules, world).filter(|_| self.stamina_s > effort_s)
        else {
            return false;
        };
        let go = to - self.position;
        let highest = self.position + DVec3::new(0.0, go.y.max(0.0), 0.0);
        if world.sweep(highest, flat(go)).is_some() {
            return false;
        }
        let far_m = go.length();
        let lasts_s = (far_m / LEAPS_M_S).max(LEAPS_FOR_S);
        self.stamina_s -= effort_s;
        self.goes_to_hang(
            Climb::leap(go, far_m * LEAP_ARC, edge.way, lasts_s),
            edge.way,
        );
        true
    }

    /// The climb from hanging at an edge up onto it, if there is room there.
    fn up_from(
        &self,
        edge: &Edge,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> Option<Climb> {
        if let Some(climb) = Climb::begin(self, edge.way, rules, world, false) {
            return Some(climb);
        }
        // Under a thin deck there is no wall before the body to begin from.
        let go = edge.way * (edge.gap_m + rules.radius_m + STANDS_IN_M);
        let to = self.position + go;
        let stands = world.ground(to.x, to.z, edge.top_m + rules.step_height_m)?;
        let above = DVec3::new(self.position.x, edge.top_m + GAP_M, self.position.z);
        let has_room = (stands.height_m - edge.top_m).abs() < rules.step_height_m
            && world.sweep(above, go).is_none();
        let rise_m = stands.height_m - self.position.y;
        let lasts_s = rise_m / rules.climb_speed_m_s.max(0.1);
        has_room.then(|| Climb::at_the_top(go + DVec3::new(0.0, rise_m, 0.0), edge.way, lasts_s))
    }

    fn lets_go(&mut self, velocity: DVec3) {
        self.hang = None;
        self.velocity = velocity;
        self.mode = Mode::Falling;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{Block, Blocks};
    use crate::motor::{Blocked, Gait, Ground};
    use ow_math::Vec3;

    const DT: f64 = 1.0 / 60.0;
    /// How high the roof is, and how far east and west it goes, in metres.
    const ROOF_M: f64 = 6.0;
    const HALF_M: f64 = 4.0;

    /// A flat roof south of its edge at 0, `thick_m` deep, with nothing else
    /// under it.
    struct Roof {
        thick_m: f64,
    }

    impl Surroundings for Roof {
        fn ground(&self, east_m: f64, south_m: f64, below_m: f64) -> Option<Ground> {
            let on_it = south_m >= 0.0 && east_m.abs() <= HALF_M && below_m >= ROOF_M;
            Some(Ground {
                height_m: if on_it { ROOF_M } else { 0.0 },
                normal: Vec3::Y,
            })
        }

        fn water_m(&self, _: f64, _: f64) -> Option<f64> {
            None
        }

        fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
            let meets = feet.y + 0.4 < ROOF_M && feet.y + 1.8 > ROOF_M - self.thick_m;
            let is_before = feet.z <= -0.3 + 1e-9 && feet.x.abs() <= HALF_M;
            (meets && is_before && motion.z > 0.0 && feet.z + motion.z > -0.3).then(|| Blocked {
                distance_m: (-0.3 - feet.z).max(0.0),
                normal: -Vec3::Z,
            })
        }
    }

    const WALL: Roof = Roof { thick_m: ROOF_M };

    fn steps(who: &mut Character, seconds: f64, intent: Intent, world: &Roof) -> Vec<Gait> {
        let rules = CharacterRules::realistic();
        (0..(seconds / DT).round() as usize)
            .map(|_| who.step(DT, &intent, &rules, world).gait)
            .collect()
    }

    /// Someone who has let themselves down from the roof.
    fn hangs(world: &Roof) -> Character {
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(0.0, ROOF_M, 1.0), 0.0, &rules);
        let low = Intent {
            forward: 1.0,
            dive: true,
            ..Intent::default()
        };
        let gaits = steps(&mut who, 2.5, low, world);
        assert_eq!(gaits.last(), Some(&Gait::Hang), "{who:?}");
        assert!((who.position.y + rules.hang_m - ROOF_M).abs() < 1e-6);
        assert!((-0.4..-0.3).contains(&who.position.z), "{who:?}");
        who
    }

    #[test]
    fn someone_low_lets_themselves_down_from_a_roof_and_drops() {
        for world in [WALL, Roof { thick_m: 0.2 }] {
            let mut who = hangs(&world);
            // They face the wall, and hold on for as long as the control is held.
            assert!((who.facing_rad.abs() - std::f64::consts::PI).abs() < 0.01);
            let held = Intent {
                dive: true,
                ..Intent::default()
            };
            assert!(
                steps(&mut who, 1.0, held, &world)
                    .iter()
                    .all(|gait| *gait == Gait::Hang)
            );
            steps(&mut who, 0.2, Intent::default(), &world);
            assert!(who.is_hanging());
            // Pressed again it lets go.
            steps(&mut who, 1.5, held, &world);
            assert_eq!((who.mode, who.position.y), (Mode::OnFoot, 0.0));
        }
    }

    #[test]
    fn someone_upright_walks_off_it_and_falls() {
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(0.0, ROOF_M, 1.0), 0.0, &rules);
        let north = Intent {
            forward: 1.0,
            ..Intent::default()
        };
        assert!(!steps(&mut who, 2.0, north, &WALL).contains(&Gait::Hang));
        assert!(who.health < rules.health);
    }

    #[test]
    fn hand_over_hand_goes_to_the_end_of_the_edge_and_no_farther() {
        let mut who = hangs(&WALL);
        let breath = who.stamina_s;
        // Facing south, east is to the left of the view.
        let east = Intent {
            right: -1.0,
            heading_rad: std::f32::consts::PI,
            ..Intent::default()
        };
        steps(&mut who, 2.0, east, &WALL);
        let rules = CharacterRules::realistic();
        assert!((who.position.x - 2.0 * rules.shimmy_speed_m_s).abs() < 0.1);
        assert!(who.stamina_s < breath);
        steps(&mut who, 8.0, east, &WALL);
        assert!(who.is_hanging() && (who.position.x - HALF_M).abs() < 0.05);
    }

    #[test]
    fn someone_who_hangs_climbs_up_and_nobody_hangs_for_ever() {
        for world in [WALL, Roof { thick_m: 0.2 }] {
            let mut who = hangs(&world);
            let up = Intent {
                jump: true,
                ..Intent::default()
            };
            let gaits = steps(&mut who, 2.0, up, &world);
            assert!(gaits.contains(&Gait::Climb));
            assert_eq!((who.mode, who.position.y), (Mode::OnFoot, ROOF_M));
            assert!(who.position.z > 0.0);
        }
        let mut who = hangs(&WALL);
        steps(&mut who, 120.0, Intent::default(), &WALL);
        assert_eq!(who.position.y, 0.0);
    }

    /// Someone who hangs in the middle of the north side of the block that begins at 0
    /// and goes 4 m east and west and 6 m south, `ROOF_M` high, among other blocks.
    fn hangs_among(others: &[Block]) -> (Character, Blocks) {
        let mut blocks = vec![Block::on_the_ground((-4.0, 4.0), (0.0, 6.0), ROOF_M)];
        blocks.extend_from_slice(others);
        let world = Blocks(blocks);
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(0.0, ROOF_M, 1.0), 0.0, &rules);
        let low = Intent {
            forward: 1.0,
            dive: true,
            ..Intent::default()
        };
        goes(&mut who, 2.5, low, &world);
        assert!(who.is_hanging(), "{who:?}");
        goes(&mut who, 0.1, Intent::default(), &world);
        (who, world)
    }

    fn goes(who: &mut Character, seconds: f64, intent: Intent, world: &Blocks) -> Vec<Gait> {
        let rules = CharacterRules::realistic();
        (0..(seconds / DT).round() as usize)
            .map(|_| who.step(DT, &intent, &rules, world).gait)
            .collect()
    }

    /// The controls of somebody whose view looks south: `right` is west.
    fn looks_south(forward: f32, right: f32, jump: bool) -> Intent {
        Intent {
            forward,
            right,
            heading_rad: std::f32::consts::PI,
            jump,
            ..Intent::default()
        }
    }

    #[test]
    fn hand_over_hand_goes_round_the_corners_of_a_building() {
        let (mut who, world) = hangs_among(&[]);
        // To the west, and round the corner on to the west side with the same key.
        let gaits = goes(&mut who, 8.0, looks_south(0.0, 1.0, false), &world);
        assert!(gaits.iter().all(|gait| *gait == Gait::Hang), "{who:?}");
        assert!((who.position.x + 4.33).abs() < 0.05, "{who:?}");
        assert!(who.position.z > 0.5, "{who:?}");
        // They face it, to the east.
        assert!((who.facing_rad - std::f64::consts::FRAC_PI_2).abs() < 0.05);
        // The other way they go back, and with the stick let go they stay.
        let at = who.position;
        goes(&mut who, 0.5, Intent::default(), &world);
        assert!((who.position - at).length() < 1e-6);
        // Now the view has followed, to the east: left is north.
        let north = Intent {
            right: -1.0,
            heading_rad: std::f32::consts::FRAC_PI_2,
            ..Intent::default()
        };
        goes(&mut who, 4.0, north, &world);
        assert!(who.is_hanging() && who.position.z < -0.3, "{who:?}");
    }

    #[test]
    fn whoever_still_holds_the_way_they_came_stays_while_the_view_comes_round() {
        let world = Blocks(vec![Block::on_the_ground((-4.0, 4.0), (0.0, 6.0), ROOF_M)]);
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(0.0, ROOF_M, 0.5), 0.0, &rules);
        let low = Intent {
            forward: 1.0,
            dive: true,
            ..Intent::default()
        };
        while who.mode != Mode::Climbing {
            goes(&mut who, DT, low, &world);
        }
        // The view goes from north, away from the wall, round to south, while they still
        // let themselves down.
        for step in 0..=60_u8 {
            let ahead = Intent {
                forward: 1.0,
                heading_rad: f32::from(step) / 60.0 * std::f32::consts::PI,
                ..Intent::default()
            };
            goes(&mut who, 0.05, ahead, &world);
        }
        assert!(who.is_hanging() && who.position.x.abs() < 0.01, "{who:?}");
        // Pushed anew it is toward the wall, and up.
        goes(&mut who, 0.1, Intent::default(), &world);
        goes(&mut who, 2.5, looks_south(1.0, 0.0, false), &world);
        assert!(!who.is_hanging() && (who.position.y - ROOF_M).abs() < 0.01);
    }

    #[test]
    fn in_a_corner_the_hands_go_on_along_the_other_wall() {
        // A wing as high goes north from the west end.
        let wing = Block::on_the_ground((-6.0, -2.0), (-8.0, 0.0), ROOF_M);
        let (mut who, world) = hangs_among(&[wing]);
        goes(&mut who, 5.0, looks_south(0.0, 1.0, false), &world);
        assert!(who.is_hanging(), "{who:?}");
        assert!((who.position.x + 1.67).abs() < 0.05, "{who:?}");
        assert!(who.position.z < -1.0, "{who:?}");
        // A higher one ends the way.
        let wing = Block::on_the_ground((-6.0, -2.0), (-8.0, 0.0), ROOF_M + 3.0);
        let (mut who, world) = hangs_among(&[wing]);
        goes(&mut who, 5.0, looks_south(0.0, 1.0, false), &world);
        assert!(who.is_hanging() && who.position.z > -0.4, "{who:?}");
    }

    #[test]
    fn a_leap_to_the_side_crosses_a_gap_and_no_wide_one() {
        for (gap_m, higher_m, makes_it) in [(1.2, 0.0, true), (1.0, 0.5, true), (3.0, 0.0, false)] {
            let near = -4.0 - gap_m;
            let other = Block::on_the_ground((near - 4.0, near), (0.0, 6.0), ROOF_M + higher_m);
            let (mut who, world) = hangs_among(&[other]);
            goes(&mut who, 5.0, looks_south(0.0, 1.0, false), &world);
            assert!(who.is_hanging() && who.position.x > -4.4, "{who:?}");
            let breath = who.stamina_s;
            let gaits = goes(&mut who, 0.2, looks_south(0.0, 1.0, true), &world);
            assert_eq!(gaits.contains(&Gait::Leap), makes_it, "{gap_m}: {who:?}");
            if makes_it {
                goes(&mut who, 1.0, Intent::default(), &world);
                assert!(who.is_hanging() && who.position.x < near, "{who:?}");
                let top_m = who.position.y + CharacterRules::realistic().hang_m;
                assert!((top_m - ROOF_M - higher_m).abs() < 1e-6);
                assert!(who.stamina_s < breath - 1.0);
            }
        }
    }

    #[test]
    fn a_leap_back_crosses_an_alley_and_ends_facing_the_other_wall() {
        let other = Block::on_the_ground((-4.0, 4.0), (-9.0, -2.5), ROOF_M - 0.6);
        let (mut who, world) = hangs_among(&[other]);
        goes(&mut who, 0.1, looks_south(-1.0, 0.0, true), &world);
        assert!(who.is_leaping(), "{who:?}");
        goes(&mut who, 1.5, Intent::default(), &world);
        assert!(who.is_hanging(), "{who:?}");
        assert!((who.position.z + 2.17).abs() < 0.02, "{who:?}");
        assert!(who.facing_rad.abs() < 0.05, "{who:?}");
        // With nothing behind them they stay where they are.
        let (mut who, world) = hangs_among(&[]);
        goes(&mut who, 1.0, looks_south(-1.0, 0.0, true), &world);
        assert!(who.is_hanging() && who.position.z > -0.4, "{who:?}");
    }

    #[test]
    fn a_leap_up_reaches_a_ledge_over_one_too_narrow_to_stand_on() {
        // East of the roof a ledge a hand deep runs along a wall, under the eaves of a
        // roof 0.8 m higher.
        let world = Blocks(vec![
            Block::on_the_ground((-4.0, 0.0), (0.0, 6.0), ROOF_M),
            Block::on_the_ground((0.0, 4.0), (0.0, 0.1), ROOF_M),
            Block::on_the_ground((0.0, 4.0), (0.1, 6.0), ROOF_M + 0.8),
            Block::on_the_ground((0.0, 4.0), (0.0, 6.0), ROOF_M + 0.8).from(ROOF_M + 0.6),
        ]);
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(-1.0, ROOF_M, 1.0), 0.0, &rules);
        let low = Intent {
            forward: 1.0,
            dive: true,
            ..Intent::default()
        };
        goes(&mut who, 2.5, low, &world);
        goes(&mut who, 3.0, looks_south(0.0, -1.0, false), &world);
        assert!(who.is_hanging() && who.position.x > 0.8, "{who:?}");
        goes(&mut who, 0.1, Intent::default(), &world);
        goes(&mut who, 0.1, looks_south(0.0, 0.0, true), &world);
        goes(&mut who, 1.0, Intent::default(), &world);
        assert!(who.is_hanging(), "{who:?}");
        assert!((who.position.y + rules.hang_m - ROOF_M - 0.8).abs() < 0.01);
    }

    #[test]
    fn an_edge_is_caught_from_the_air_with_the_control_held() {
        let rules = CharacterRules::realistic();
        let mut who = Character::new(DVec3::new(0.0, ROOF_M - 1.9, -0.6), 0.0, &rules);
        who.mode = Mode::Falling;
        let catch = Intent {
            forward: 1.0,
            heading_rad: std::f32::consts::PI,
            jump: true,
            dive: true,
            ..Intent::default()
        };
        steps(&mut who, 0.6, catch, &WALL);
        assert!(who.is_hanging(), "{who:?}");
    }
}
