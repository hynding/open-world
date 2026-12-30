//! Hanging from an edge by the hands.
//!
//! Someone who keeps low and goes over an edge lets themselves down from it
//! instead of falling, and whoever jumps at one with the same control held stays
//! at it. From there they go along it hand over hand, climb up, or let go. Like
//! a climb it is found from what a walk asks of the world, so that nothing on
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

/// What someone hangs from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hang {
    /// The level unit direction to the wall.
    way: DVec3,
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
    let top = LOOKED_FOR_M
        .iter()
        .filter_map(|in_m| {
            let on = at + to_wall * (gap_m + rules.radius_m + in_m);
            let top = world.ground(on.x, on.z, top_m + EDGE_CHANGES_M)?;
            let is_level = f64::from(top.normal.y) >= rules.max_slope_rad.cos();
            (is_level && (top.height_m - top_m).abs() < EDGE_CHANGES_M).then_some(top.height_m)
        })
        .reduce(f64::max)?;
    Some(Edge {
        top_m: top,
        way: to_wall,
        gap_m,
    })
}

impl Character {
    /// Whether they hang from an edge by their hands.
    pub fn is_hanging(&self) -> bool {
        self.mode == Mode::Climbing && self.hang.is_some() && self.climb.is_none()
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
        let at = from + edge.way * (edge.gap_m - GAP_M);
        let to = DVec3::new(at.x, edge.top_m - rules.hang_m, at.z);
        let is_clear = world
            .ground(to.x, to.z, to.y + rules.step_height_m)
            .is_some_and(|ground| ground.height_m < to.y - CLEAR_M);
        if !is_clear || world.sweep(to, edge.way * -CLEAR_M).is_some() {
            return false;
        }
        self.climb = Some(Climb::at_the_top(to - self.position, edge.way, lasts_s));
        self.hang = Some(Hang { way: edge.way });
        self.mode = Mode::Climbing;
        self.jump_held = true;
        true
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

        let pushes = wish.dot(hang.way);
        let wants_up = (intent.jump && !was_held) || (pushes > SQUARELY && !intent.dive);
        if wants_up && let Some(climb) = self.up_from(&edge, rules, world) {
            let effort_s = climb.rise_m() * rules.climb_stamina_s_per_m;
            self.stamina_s = (self.stamina_s - effort_s).max(0.0);
            self.hang = None;
            self.climb = Some(climb);
            return;
        }

        // Along it, hand over hand, as far as it goes.
        let right = DVec3::new(-hang.way.z, 0.0, hang.way.x);
        let along = wish.dot(right);
        let motion = right * (along * rules.shimmy_speed_m_s.max(0.0) * dt);
        let next = if along.abs() < PUSHES_FROM || world.sweep(self.position, motion).is_some() {
            None
        } else {
            look(self.position + motion).map(|edge| (self.position + motion, edge))
        };
        let (at, edge) = next.unwrap_or((self.position, edge));
        let before = self.position;
        let level = at + edge.way * (edge.gap_m - GAP_M);
        self.position = DVec3::new(level.x, edge.top_m - rules.hang_m, level.z);
        self.velocity = (self.position - before) / dt;
        self.hang = Some(Hang { way: edge.way });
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
