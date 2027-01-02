//! Moving a character one step at a time.

use crate::CharacterRules;
use crate::climb::Climb;
use crate::cover::Cover;
use crate::hang::Hang;
use crate::ladder::Ladder;
use crate::stance::Stance;
use ow_math::{DVec3, Vec3};
use ow_ocean::{float_acceleration_m_s2, submerged_fraction};

/// Whoever is thrown up through the water faster than this comes out of it, in metres per
/// second: more than a jump.
const LEAVES_WATER_M_S: f64 = 6.0;

/// How far under a wave a swimmer who does not mean to dive swims back up out
/// of it, and how near the surface they begin to, both in metres from the eyes
/// to the surface.
const KEEPS_UP_M: (f64, f64) = (1.0, 0.04);
/// How far under a dock or a boat over them a swimmer's head stays, in metres.
const CLEAR_OVER_M: f64 = 0.03;
/// The gap kept between the character and anything it walks into, in metres.
const SKIN_M: f64 = 0.02;
/// The stick deflection below which the character walks rather than runs.
const WALK_STICK: f64 = 0.55;
/// The slowest movement that counts as moving, in metres per second.
const MOVING_M_S: f64 = 0.15;
/// The distance covered between two footsteps at a run, in metres.
const STRIDE_M: f64 = 1.1;
/// How quickly the body turns to face the way it moves, in radians per second.
const TURN_RATE_RAD_S: f64 = 10.0;

/// What a character is trying to do, from a player's controls or an AI.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Intent {
    /// Forward (positive) or back along the heading, -1 to 1.
    pub forward: f32,
    /// Right (positive) or left of the heading, -1 to 1.
    pub right: f32,
    /// The compass direction that "forward" means, in radians clockwise from
    /// north. For a player this is where the camera looks.
    pub heading_rad: f32,
    /// Sprint on land, swim fast in water.
    pub sprint: bool,
    /// Jump. Held down, the character jumps again each time it lands.
    /// Under water it swims up.
    pub jump: bool,
    /// Swim down in water. On foot, keep low: crouch, slide at a sprint, roll
    /// out of a landing, and hang from an edge rather than fall over it.
    pub dive: bool,
}

/// The surface under a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// The height of the surface in metres.
    pub height_m: f64,
    /// The unit normal of the surface.
    pub normal: Vec3,
}

/// Something in the way of a sideways move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blocked {
    /// How far the character can travel before touching it, in metres.
    pub distance_m: f64,
    /// The unit normal of the obstacle, pointing back at the character.
    pub normal: Vec3,
}

impl Blocked {
    /// Whether an upright round thing stands in the way of a move over
    /// the ground, and where it stops the mover.
    ///
    /// `from` is where the mover is and `motion` how far it would go,
    /// in metres east and south; `centre` is the thing's middle and
    /// `apart_m` the nearest the two middles may come: the sum of
    /// their radii. A mover already nearer than that is stopped from
    /// going further in and is free to back out.
    pub fn by_disc(
        from: (f64, f64),
        motion: (f64, f64),
        centre: (f64, f64),
        apart_m: f64,
    ) -> Option<Self> {
        let length = motion.0.hypot(motion.1);
        if length.is_nan() || apart_m.is_nan() || length <= f64::EPSILON || apart_m <= 0.0 {
            return None;
        }
        let along = (motion.0 / length, motion.1 / length);
        let out = (from.0 - centre.0, from.1 - centre.1);
        let nearing = -(out.0 * along.0 + out.1 * along.1);
        if nearing <= 0.0 {
            // Level with it or moving away.
            return None;
        }
        let gap_sq = out.0 * out.0 + out.1 * out.1 - apart_m * apart_m;
        let normal_at = |east: f64, south: f64| {
            let size = east.hypot(south);
            if size > f64::EPSILON {
                Vec3::new((east / size) as f32, 0.0, (south / size) as f32)
            } else {
                Vec3::new(-along.0 as f32, 0.0, -along.1 as f32)
            }
        };
        if gap_sq <= 0.0 {
            return Some(Self {
                distance_m: 0.0,
                normal: normal_at(out.0, out.1),
            });
        }
        let under = nearing * nearing - gap_sq;
        if under < 0.0 {
            return None;
        }
        let distance_m = nearing - under.sqrt();
        (distance_m <= length).then(|| Self {
            distance_m,
            normal: normal_at(out.0 + along.0 * distance_m, out.1 + along.1 * distance_m),
        })
    }
}

/// What a character can find out about the world around it.
pub trait Surroundings {
    /// The highest surface at a place that is not above `below_m`, such as
    /// the road under a bridge when asked from the road. Solid ground that
    /// rises above `below_m` is still returned, since nothing can be under
    /// it. `None` when the world there is not known yet.
    fn ground(&self, east_m: f64, south_m: f64, below_m: f64) -> Option<Ground>;

    /// The height of the water surface at a place, if there is water there.
    fn water_m(&self, east_m: f64, south_m: f64) -> Option<f64>;

    /// How the water at a place runs, in metres per second.
    fn current_m_s(&self, _east_m: f64, _south_m: f64) -> DVec3 {
        DVec3::ZERO
    }

    /// How the floor at a place carries whoever stands on it, in metres per second:
    /// an escalator does.
    fn floor_m_s(&self, _feet: DVec3) -> DVec3 {
        DVec3::ZERO
    }

    /// Sweeps the character's body from where its feet are along a sideways
    /// move and reports the first thing in the way.
    fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked>;

    /// The same for someone who keeps low, and reaches only `height_m` up from
    /// their feet.
    fn sweep_low(&self, feet: DVec3, motion: DVec3, _height_m: f64) -> Option<Blocked> {
        self.sweep(feet, motion)
    }

    /// The same for what somebody can keep behind: what stands there, and no person
    /// and nothing that drives by.
    fn shelter(&self, feet: DVec3, motion: DVec3, height_m: f64) -> Option<Blocked> {
        self.sweep_low(feet, motion, height_m)
    }

    /// Whether a body that reaches `from_m` up from its feet can reach up to
    /// `to_m` there, both in metres.
    fn has_room(&self, _feet: DVec3, _from_m: f64, _to_m: f64) -> bool {
        true
    }

    /// The nearest ladder within a few metres of a place, if there is one.
    fn ladder(&self, _at: DVec3) -> Option<Ladder> {
        None
    }
}

/// The broad way a character is moving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Feet on the ground.
    OnFoot,
    /// In the air.
    Falling,
    /// Afloat.
    Swimming,
    /// Going up an edge by the hands, or over something low.
    Climbing,
}

/// What the body is doing, for animation and sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gait {
    /// Standing still.
    Idle,
    /// Walking.
    Walk,
    /// Running.
    Run,
    /// Sprinting.
    Sprint,
    /// Rising in a jump.
    Jump,
    /// Falling.
    Fall,
    /// Afloat and staying put.
    Tread,
    /// Swimming along.
    Swim,
    /// Swimming with the head under water.
    Dive,
    /// Climbing up an edge.
    Climb,
    /// Going up or down a ladder, or holding on to it.
    Ladder,
    /// Vaulting over something low.
    Vault,
    /// Bent low, going or staying.
    Crouch,
    /// Sliding along the ground.
    Slide,
    /// Rolling out of a landing.
    Roll,
    /// Hanging from an edge by the hands.
    Hang,
    /// Leaping from one edge to another.
    Leap,
}

/// What happened during one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepReport {
    /// What the body is doing now.
    pub gait: Gait,
    /// True when a foot came down during this step.
    pub footstep: bool,
    /// The downward speed at which the character landed or hit the water
    /// during this step, in metres per second.
    pub landed_m_s: Option<f64>,
    /// How much of that speed a roll took the harm out of, in metres per second.
    pub softened_m_s: f64,
    /// True when the character went into the water during this step.
    pub splashed: bool,
    /// False when the world under the character is not known yet, so it was
    /// held where it is.
    pub world_known: bool,
    /// True when the head was under water at the end of the step.
    pub head_under: bool,
}

/// A person in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Character {
    /// Where the feet are, in metres.
    pub position: DVec3,
    /// How the body is moving, in metres per second.
    pub velocity: DVec3,
    /// The compass direction the body faces, in radians clockwise from north.
    pub facing_rad: f64,
    /// The broad way it is moving.
    pub mode: Mode,
    /// Health left, from 0 to the rules' maximum.
    pub health: f64,
    /// Stamina left, in seconds of sprinting.
    pub stamina_s: f64,
    /// Breath left, in seconds under water.
    pub air_s: f64,
    /// True while the head is under water.
    pub head_under: bool,
    /// Distance covered since the last footstep, in metres.
    stride_m: f64,
    /// True while the jump control has been held since the last jump.
    pub(crate) jump_held: bool,
    /// True from the moment stamina runs out until enough is won back.
    winded: bool,
    /// What is being climbed.
    pub(crate) climb: Option<Climb>,
    /// Whether they are on a ladder, or will be once that is done.
    pub(crate) on_ladder: bool,
    /// The edge they hang from, or will once what is climbed is done.
    pub(crate) hang: Option<Hang>,
    /// How they hold themselves on their feet.
    pub(crate) stance: Stance,
    /// What they keep behind, crouched.
    pub(crate) cover: Option<Cover>,
    /// True while the control that keeps low has been held since the last step.
    pub(crate) low_held: bool,
    /// How what they stand on carried them at the last step, in metres per
    /// second. On foot, `velocity` is over that.
    carried: DVec3,
}

/// The unit vector for a compass heading: north is -Z, east is +X.
pub fn heading_vector(heading_rad: f64) -> DVec3 {
    DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos())
}

pub(crate) fn flat(v: DVec3) -> DVec3 {
    DVec3::new(v.x, 0.0, v.z)
}

/// Moves `current` toward `target` by at most `step`.
fn approach(current: DVec3, target: DVec3, step: f64) -> DVec3 {
    let gap = target - current;
    let distance = gap.length();
    if distance <= step || distance <= f64::EPSILON {
        target
    } else {
        current + gap * (step / distance)
    }
}

impl Character {
    /// Spends or wins back stamina for effort that is not made on foot,
    /// such as pedalling. `hard` asks for the effort of a sprint. Returns
    /// true when that effort is made: there is stamina for it and the
    /// character is not winded.
    pub fn exert(&mut self, dt_seconds: f64, hard: bool, rules: &CharacterRules) -> bool {
        let dt_seconds = if dt_seconds.is_finite() {
            dt_seconds.max(0.0)
        } else {
            0.0
        };
        if self.stamina_s <= 0.0 {
            self.winded = true;
        } else if self.stamina_s >= rules.second_wind_s.min(rules.stamina_s) {
            self.winded = false;
        }
        let made = hard && !self.winded && self.is_alive();
        if made {
            self.stamina_s = (self.stamina_s - dt_seconds).max(0.0);
        } else {
            self.stamina_s =
                (self.stamina_s + rules.stamina_recovery * dt_seconds).min(rules.stamina_s);
        }
        made
    }

    /// A character standing at a place with full health and stamina.
    pub fn new(position: DVec3, facing_rad: f64, rules: &CharacterRules) -> Self {
        Self {
            position,
            velocity: DVec3::ZERO,
            facing_rad,
            mode: Mode::OnFoot,
            health: rules.health,
            stamina_s: rules.stamina_s,
            air_s: rules.breath_s,
            head_under: false,
            stride_m: 0.0,
            jump_held: false,
            winded: false,
            climb: None,
            on_ladder: false,
            hang: None,
            stance: Stance::Upright,
            cover: None,
            low_held: false,
            carried: DVec3::ZERO,
        }
    }

    /// How they move over the world, in metres per second: by their own feet
    /// and with whatever they stand on.
    pub fn velocity_over_ground(&self) -> DVec3 {
        self.velocity + self.carried
    }

    /// Forgets what carried them, for whoever is put on their feet somewhere
    /// new.
    pub fn forget_floor(&mut self) {
        self.carried = DVec3::ZERO;
    }

    /// Lets go of what carried them: from here their velocity is their own.
    fn leave_floor(&mut self) {
        self.velocity += self.carried;
        self.carried = DVec3::ZERO;
    }

    /// Takes up how the floor moves now, in metres per second. Feet hold on
    /// to a floor that speeds up, slows down or turns gently; what is more
    /// than they can hold becomes a slide over it. Returns whether they slip.
    fn take_floor(&mut self, dt: f64, floor: DVec3, rules: &CharacterRules) -> bool {
        let jerk = self.carried - floor;
        let slip = approach(jerk, DVec3::ZERO, rules.grip_m_s2.max(0.0) * dt);
        self.velocity += slip;
        self.carried = floor;
        slip != DVec3::ZERO
    }

    /// Whether they hang on a ladder, going up or down it or holding on.
    pub fn is_on_ladder(&self) -> bool {
        self.on_ladder && self.climb.is_none()
    }

    /// Whether something low is being gone over in one move.
    pub fn is_vaulting(&self) -> bool {
        self.climb.is_some_and(|climb| climb.is_vault)
    }

    /// True while there is health left.
    pub fn is_alive(&self) -> bool {
        self.health > 0.0
    }

    /// Where the eyes are, in metres.
    pub fn eye(&self, rules: &CharacterRules) -> DVec3 {
        let height = match self.mode {
            // Afloat, only the head is above the water.
            Mode::Swimming => rules.height_m - 0.1,
            _ => rules.eye_height_m - (rules.height_m - self.body_height_m(rules)),
        };
        self.position + DVec3::new(0.0, height, 0.0)
    }

    /// The direction the controls ask for, at most one unit long.
    fn wish(intent: &Intent) -> DVec3 {
        let heading = f64::from(intent.heading_rad);
        let forward = heading_vector(heading);
        let right = DVec3::new(heading.cos(), 0.0, heading.sin());
        let wish = forward * f64::from(intent.forward.clamp(-1.0, 1.0))
            + right * f64::from(intent.right.clamp(-1.0, 1.0));
        let length = wish.length();
        if length > 1.0 { wish / length } else { wish }
    }

    /// Goes on with what is being climbed for one step.
    fn climb_on(&mut self, dt: f64, wish: DVec3, rules: &CharacterRules, world: &dyn Surroundings) {
        let Some(mut climb) = self.climb.take() else {
            self.mode = Mode::Falling;
            return;
        };
        if !self.is_alive() {
            self.mode = Mode::Falling;
            self.on_ladder = false;
            self.hang = None;
            return;
        }
        if !self.on_ladder && self.hang.is_none() {
            self.position.y += climb.follows(self.position, rules.step_height_m, world);
        }
        let went = climb.step(dt);
        self.position += went;
        self.velocity = went / dt;
        self.turn_toward(climb.way, dt);
        if !climb.is_done() {
            self.climb = Some(climb);
            return;
        }
        if self.on_ladder || self.hang.is_some() {
            self.velocity = DVec3::ZERO;
            return;
        }
        // On over it at a run after a vault, or just onto it.
        let on_m_s = if wish.dot(climb.way) > 0.3 && climb.is_vault {
            rules.run_speed_m_s
        } else {
            rules.walk_speed_m_s
        };
        self.velocity = climb.way * on_m_s;
        self.mode = if climb.is_over {
            Mode::Falling
        } else {
            Mode::OnFoot
        };
    }

    /// Moves sideways by the current velocity, stopping at and sliding along
    /// whatever is in the way.
    fn slide(&mut self, dt: f64, rules: &CharacterRules, world: &dyn Surroundings) {
        let mut motion = flat(self.velocity) * dt;
        // Two passes: up to the obstacle, then along it.
        for _ in 0..2 {
            let distance = motion.length();
            if distance <= f64::EPSILON {
                return;
            }
            let hit = if self.is_low() {
                world.sweep_low(self.position, motion, self.body_height_m(rules))
            } else {
                world.sweep(self.position, motion)
            };
            match hit {
                None => {
                    self.position += motion;
                    return;
                }
                Some(hit) => {
                    let travel = (hit.distance_m - SKIN_M).clamp(0.0, distance);
                    self.position += motion * (travel / distance);
                    let normal = flat(hit.normal.as_dvec3());
                    let Some(normal) = normal.try_normalize() else {
                        return;
                    };
                    let rest = motion * (1.0 - travel / distance);
                    motion = rest - normal * rest.dot(normal).min(0.0);
                    let into = self.velocity.dot(normal).min(0.0);
                    self.velocity -= normal * into;
                }
            }
        }
    }

    pub(crate) fn turn_toward(&mut self, direction: DVec3, dt: f64) {
        if flat(direction).length() < MOVING_M_S {
            return;
        }
        let target = direction.x.atan2(-direction.z);
        let gap = ow_math::wrap_angle(target - self.facing_rad);
        let step = (TURN_RATE_RAD_S * dt).min(gap.abs());
        self.facing_rad = ow_math::wrap_angle(self.facing_rad + step * gap.signum());
    }

    /// Advances the character by `dt_seconds`.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        intent: &Intent,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> StepReport {
        let mut report = StepReport {
            gait: Gait::Idle,
            footstep: false,
            landed_m_s: None,
            softened_m_s: 0.0,
            splashed: false,
            world_known: true,
            head_under: self.head_under,
        };
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            report.gait = self.gait(rules, false);
            return report;
        }
        let reach = self.position.y + rules.step_height_m;
        let Some(ground) = world.ground(self.position.x, self.position.z, reach) else {
            // The world here has not arrived. Stay put rather than fall
            // through where the ground will be.
            self.velocity = DVec3::ZERO;
            report.world_known = false;
            return report;
        };
        let wish = if self.is_alive() {
            Self::wish(intent)
        } else {
            DVec3::ZERO
        };
        let water = world.water_m(self.position.x, self.position.z);
        if self.stamina_s <= 0.0 {
            self.winded = true;
        } else if self.stamina_s >= rules.second_wind_s.min(rules.stamina_s) {
            self.winded = false;
        }
        self.take_stance(dt_seconds, (intent, wish), rules, world, water);
        if !self.is_crouched() {
            self.cover = None;
        }
        let sprinting =
            intent.sprint && !self.winded && wish.length() > WALK_STICK && !self.is_low();
        let was = self.mode;
        // Whoever was knocked off or taken away holds on to nothing any more.
        self.on_ladder &= self.mode == Mode::Climbing;
        self.hang = self.hang.filter(|_| self.mode == Mode::Climbing);

        // Deep enough in the water, the character floats whatever it was doing.
        if let Some(surface) = water {
            let float_depth = self.float_depth(rules);
            // Whoever climbs out of it is on the way up.
            let is_thrown = self.mode == Mode::Falling && self.velocity.y > LEAVES_WATER_M_S;
            if !matches!(self.mode, Mode::Swimming | Mode::Climbing)
                && !is_thrown
                && surface - ground.height_m > rules.swim_depth_m
                && surface - self.position.y >= float_depth * 0.8
            {
                if self.mode == Mode::Falling {
                    report.landed_m_s = Some((-self.velocity.y).max(0.0));
                }
                self.mode = Mode::Swimming;
                report.splashed = true;
            }
        }

        if self.is_alive() {
            self.takes_ladder(wish, intent.jump, world);
        }
        let was_held = self.jump_held;
        if intent.jump && self.is_alive() {
            let presses = !self.jump_held;
            let may = match self.mode {
                Mode::OnFoot => presses,
                Mode::Falling => true,
                // Out of the water, over the edge of whatever is there.
                Mode::Swimming => !self.head_under,
                Mode::Climbing => false,
            };
            let climb = if may {
                Climb::begin(self, wish, rules, world, self.winded)
            } else {
                None
            };
            let catches = climb.is_some_and(|climb| {
                self.mode == Mode::Falling
                    && intent.dive
                    && self.catches(climb.rise_m(), climb.way, rules, world)
            });
            if let Some(climb) = climb.filter(|_| !catches) {
                if !climb.is_vault {
                    let effort_s = climb.rise_m() * rules.climb_stamina_s_per_m;
                    self.stamina_s = (self.stamina_s - effort_s).max(0.0);
                }
                self.climb = Some(climb);
                self.mode = Mode::Climbing;
                self.jump_held = true;
            }
        }

        if self.mode != Mode::OnFoot {
            self.leave_floor();
        }
        match self.mode {
            Mode::Climbing if self.is_on_ladder() => {
                self.go_on_ladder(dt_seconds, (intent, wish), rules, world, was_held);
            }
            Mode::Climbing if self.is_hanging() => {
                self.hang_on(dt_seconds, (intent, wish), rules, world, was_held);
            }
            Mode::Climbing => self.climb_on(dt_seconds, wish, rules, world),
            Mode::OnFoot => self.walk(
                dt_seconds, intent, wish, sprinting, rules, world, ground, water,
            ),
            Mode::Falling => self.fall(dt_seconds, (intent, wish), rules, world, &mut report),
            Mode::Swimming => {
                self.swim(dt_seconds, intent, wish, sprinting, rules, world, water);
            }
        }

        // Breath: it runs down with the head under water and comes back in
        // the air. With none left, health goes instead.
        self.head_under = self.mode == Mode::Swimming
            && water.is_some_and(|surface| surface > self.position.y + rules.eye_height_m);
        report.head_under = self.head_under;
        if self.head_under {
            self.air_s = (self.air_s - dt_seconds).max(0.0);
            if self.air_s <= 0.0 {
                self.health = (self.health - rules.drowning_per_s * dt_seconds).max(0.0);
            }
        } else {
            self.air_s = (self.air_s + rules.breath_recovery * dt_seconds).min(rules.breath_s);
        }

        // Nothing ends a step under the ground.
        if let Some(under) = world.ground(
            self.position.x,
            self.position.z,
            self.position.y + rules.step_height_m,
        ) && self.position.y < under.height_m
            && !matches!(self.mode, Mode::Falling | Mode::Climbing)
        {
            self.position.y = under.height_m;
        }

        if self.mode == Mode::Climbing {
            // Nobody gets their breath back on the way up.
        } else if sprinting && self.mode != Mode::Falling {
            self.stamina_s = (self.stamina_s - dt_seconds).max(0.0);
        } else {
            self.stamina_s =
                (self.stamina_s + rules.stamina_recovery * dt_seconds).min(rules.stamina_s);
        }

        let speed = flat(self.velocity).length();
        self.low_held = intent.dive;
        let steps = !self.is_sliding() && !self.is_rolling();
        if self.mode == Mode::OnFoot && was == Mode::OnFoot && speed > MOVING_M_S && steps {
            self.stride_m += speed * dt_seconds;
            if self.stride_m >= STRIDE_M {
                self.stride_m = 0.0;
                report.footstep = true;
            }
        }
        report.gait = self.gait(rules, sprinting);
        report
    }

    /// How far below the surface the feet hang when afloat, in metres.
    pub(crate) fn float_depth(&self, rules: &CharacterRules) -> f64 {
        rules.height_m * (rules.body_density_kg_m3 / ow_ocean::SEA_WATER_DENSITY_KG_M3).min(1.0)
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(
        &mut self,
        dt: f64,
        intent: &Intent,
        wish: DVec3,
        sprinting: bool,
        rules: &CharacterRules,
        world: &dyn Surroundings,
        ground: Ground,
        water: Option<f64>,
    ) {
        // The ground may have dropped away since the last step.
        if ground.height_m < self.position.y - rules.ground_snap_m {
            self.mode = Mode::Falling;
            self.leave_floor();
            return;
        }
        let floor = flat(world.floor_m_s(self.position));
        let slips = self.take_floor(dt, floor, rules);
        self.position.y = self.position.y.max(ground.height_m);

        let begins = intent.dive && !self.low_held;
        let behind = self.keeps_behind(dt, wish, begins, rules, world);
        let wish = behind.unwrap_or(wish);
        let stick = wish.length();
        let mut top = if self.is_low() {
            rules.crouch_speed_m_s
        } else if sprinting {
            rules.sprint_speed_m_s
        } else if stick > WALK_STICK {
            rules.run_speed_m_s
        } else {
            rules.walk_speed_m_s / WALK_STICK
        };
        if let Some(surface) = water {
            let depth = (surface - self.position.y).max(0.0);
            let share = (depth / rules.stand_depth_m.max(0.01)).min(1.0);
            top *= 1.0 - rules.wading_drag.clamp(0.0, 1.0) * share;
        }
        let target = wish * top;
        let sideways = if slips {
            // Feet that slip have nothing left to push with.
            flat(self.velocity)
        } else {
            self.carried_on(dt, wish, ground, rules).unwrap_or_else(|| {
                let step = rules.ground_acceleration_m_s2 * dt;
                approach(flat(self.velocity), target, step)
            })
        };
        self.velocity = DVec3::new(sideways.x, 0.0, sideways.z);

        let before = self.position;
        self.slide(dt, rules, world);
        let faces = behind.and_then(|_| self.faces_in_cover());
        self.turn_toward(faces.unwrap_or(self.velocity), dt);
        // What carries them is no speed of their own.
        if floor != DVec3::ZERO {
            let own = self.velocity;
            self.velocity = floor;
            self.slide(dt, rules, world);
            self.velocity = own;
        }

        // Follow the ground at the new place, unless it is too steep.
        let reach = before.y + rules.step_height_m;
        match world.ground(self.position.x, self.position.z, reach) {
            None => {
                self.position = before;
                self.velocity = DVec3::ZERO;
            }
            Some(next) => {
                let run = flat(self.position - before).length();
                let rise = next.height_m - before.y;
                let too_steep = rise > rules.step_height_m
                    || (rise > 0.0
                        && run > f64::EPSILON
                        && rise > rules.step_height_m.min(0.05)
                        && rise / run > rules.max_slope_rad.tan()
                        && f64::from(next.normal.y) < rules.max_slope_rad.cos());
                if too_steep {
                    self.position = before;
                    self.velocity = DVec3::ZERO;
                } else if next.height_m < before.y - rules.ground_snap_m {
                    if self.is_crouched()
                        && self.lets_down(before.y, self.position - before, rules, world)
                    {
                        self.keeps_going_away(intent);
                        self.carried = DVec3::ZERO;
                        return;
                    }
                    self.mode = Mode::Falling;
                    self.leave_floor();
                } else {
                    self.position.y = next.height_m;
                }
            }
        }

        let may_jump = self.mode == Mode::OnFoot && self.is_alive() && !self.is_rolling();
        if intent.jump && !self.jump_held && may_jump && self.may_stand(rules, world) {
            self.velocity.y = rules.jump_speed_m_s();
            self.mode = Mode::Falling;
            self.leave_floor();
        }
        self.jump_held = intent.jump;
    }

    fn fall(
        &mut self,
        dt: f64,
        (intent, wish): (&Intent, DVec3),
        rules: &CharacterRules,
        world: &dyn Surroundings,
        report: &mut StepReport,
    ) {
        self.velocity.y -= rules.gravity_m_s2 * dt;
        let sideways = flat(self.velocity) + wish * (rules.air_acceleration_m_s2 * dt);
        // Steering in the air cannot add speed beyond a run.
        let limit = flat(self.velocity).length().max(rules.run_speed_m_s);
        let sideways = if sideways.length() > limit {
            sideways * (limit / sideways.length())
        } else {
            sideways
        };
        self.velocity.x = sideways.x;
        self.velocity.z = sideways.z;
        self.slide(dt, rules, world);
        self.position.y += self.velocity.y * dt;

        // Landing: ask for the ground from where the feet were, so a roof
        // passed on the way down is found.
        let from = self.position.y - self.velocity.y.min(0.0) * dt + rules.step_height_m;
        if let Some(ground) = world.ground(self.position.x, self.position.z, from)
            && self.position.y <= ground.height_m
            && self.velocity.y <= 0.0
        {
            let speed = -self.velocity.y;
            self.position.y = ground.height_m;
            self.velocity.y = 0.0;
            self.mode = Mode::OnFoot;
            report.landed_m_s = Some(speed);
            report.softened_m_s = self.rolls_out(speed, intent.dive, rules);
            let excess = speed - report.softened_m_s - rules.safe_landing_speed_m_s;
            if excess > 0.0 {
                self.health = (self.health - excess * rules.fall_damage_per_m_s).max(0.0);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn swim(
        &mut self,
        dt: f64,
        intent: &Intent,
        wish: DVec3,
        sprinting: bool,
        rules: &CharacterRules,
        world: &dyn Surroundings,
        water: Option<f64>,
    ) {
        let Some(surface) = water else {
            // The water is gone: out of a pool, or the tide went out.
            self.mode = Mode::Falling;
            return;
        };
        let top = if sprinting {
            rules.swim_sprint_speed_m_s
        } else {
            rules.swim_speed_m_s
        };
        // Whoever swims does so through water that may itself be running.
        let current = flat(world.current_m_s(self.position.x, self.position.z));
        let sideways = approach(
            flat(self.velocity),
            wish * top + current,
            rules.swim_acceleration_m_s2 * dt,
        );
        self.velocity.x = sideways.x;
        self.velocity.z = sideways.z;

        let under = submerged_fraction(self.position.y, rules.height_m, surface);
        let lift = float_acceleration_m_s2(under, rules.body_density_kg_m3)
            * (rules.gravity_m_s2 / ow_nature::EARTH_GRAVITY_M_S2);
        // Swimming down, or up from under the water, works against the
        // body's own lift; otherwise it bobs to where it floats.
        let stroke = if !self.is_alive() {
            None
        } else if intent.dive {
            Some(-rules.dive_speed_m_s)
        } else if intent.jump && under >= 1.0 {
            Some(rules.dive_speed_m_s)
        } else if (-KEEPS_UP_M.1..KEEPS_UP_M.0)
            .contains(&(surface - self.position.y - rules.eye_height_m))
        {
            // A wave comes over: up with it, to keep the face out.
            Some(rules.dive_speed_m_s)
        } else {
            None
        };
        match stroke {
            Some(target) => {
                let gap = target - self.velocity.y;
                let step = rules.swim_acceleration_m_s2 * dt;
                self.velocity.y += gap.clamp(-step, step);
            }
            None => {
                self.velocity.y += (lift - rules.water_drag_per_s * self.velocity.y) * dt;
            }
        }
        self.slide(dt, rules, world);
        self.turn_toward(self.velocity - current, dt);
        // Nobody comes up through a dock or a boat that lies over them.
        let (up_m, head_m) = (self.velocity.y * dt, rules.height_m);
        if up_m > 0.0 && !world.has_room(self.position, head_m, head_m + up_m + CLEAR_OVER_M) {
            self.velocity.y = 0.0;
        }
        self.position.y += self.velocity.y * dt;

        if let Some(ground) = world.ground(
            self.position.x,
            self.position.z,
            self.position.y + rules.step_height_m,
        ) {
            if self.position.y < ground.height_m {
                self.position.y = ground.height_m;
                self.velocity.y = self.velocity.y.max(0.0);
            }
            // Shallow enough to stand: walk out.
            if surface - ground.height_m < rules.stand_depth_m {
                self.mode = Mode::OnFoot;
                self.position.y = ground.height_m;
                self.velocity.y = 0.0;
            }
        }
    }

    fn gait(&self, rules: &CharacterRules, sprinting: bool) -> Gait {
        let speed = flat(self.velocity).length();
        match self.mode {
            Mode::Climbing if self.is_on_ladder() => Gait::Ladder,
            Mode::Climbing if self.is_hanging() => Gait::Hang,
            Mode::Climbing if self.is_leaping() => Gait::Leap,
            Mode::Climbing if self.is_vaulting() => Gait::Vault,
            Mode::Climbing => Gait::Climb,
            Mode::Falling if self.velocity.y > 0.0 => Gait::Jump,
            Mode::Falling => Gait::Fall,
            Mode::Swimming if self.head_under => Gait::Dive,
            Mode::Swimming if speed > MOVING_M_S => Gait::Swim,
            Mode::Swimming => Gait::Tread,
            Mode::OnFoot if self.is_sliding() => Gait::Slide,
            Mode::OnFoot if self.is_rolling() => Gait::Roll,
            Mode::OnFoot if self.is_low() => Gait::Crouch,
            Mode::OnFoot if speed <= MOVING_M_S => Gait::Idle,
            Mode::OnFoot if sprinting => Gait::Sprint,
            Mode::OnFoot if speed > (rules.walk_speed_m_s + rules.run_speed_m_s) * 0.5 => Gait::Run,
            Mode::OnFoot => Gait::Walk,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// A beach: flat land in the north, sloping into the sea to the south,
    /// with an optional wall and an optional cliff.
    struct Beach {
        wall_at_east_m: Option<f64>,
        cliff: bool,
        known: bool,
    }

    impl Beach {
        fn plain() -> Self {
            Self {
                wall_at_east_m: None,
                cliff: false,
                known: true,
            }
        }
    }

    impl Surroundings for Beach {
        fn ground(&self, east_m: f64, south_m: f64, _below_m: f64) -> Option<Ground> {
            if !self.known {
                return None;
            }
            if self.cliff && east_m < -20.0 {
                return Some(Ground {
                    height_m: 32.0,
                    normal: Vec3::Y,
                });
            }
            // Level at 2 m north of z = 0, then down one in ten to the south.
            let height_m = if south_m <= 0.0 {
                2.0
            } else {
                2.0 - south_m * 0.1
            };
            Some(Ground {
                height_m,
                normal: Vec3::Y,
            })
        }

        fn water_m(&self, _east_m: f64, south_m: f64) -> Option<f64> {
            (south_m > 15.0).then_some(0.0)
        }

        fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
            let wall = self.wall_at_east_m?;
            let face = wall - 0.3;
            if feet.x <= face && feet.x + motion.x > face && motion.x > 0.0 {
                let distance_m = (face - feet.x) / motion.x * motion.length();
                return Some(Blocked {
                    distance_m,
                    normal: Vec3::new(-1.0, 0.0, 0.0),
                });
            }
            None
        }
    }

    fn run(
        character: &mut Character,
        seconds: f64,
        intent: Intent,
        rules: &CharacterRules,
        world: &dyn Surroundings,
    ) -> Vec<StepReport> {
        (0..(seconds / DT).round() as usize)
            .map(|_| character.step(DT, &intent, rules, world))
            .collect()
    }

    fn north() -> Intent {
        Intent {
            forward: 1.0,
            ..Intent::default()
        }
    }

    #[test]
    fn running_north_reaches_running_speed_and_makes_footsteps() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, 2.0, -5.0), 0.0, &rules);
        let reports = run(&mut person, 3.0, north(), &rules, &world);
        assert!((person.velocity.z + rules.run_speed_m_s).abs() < 1e-6);
        assert!(person.position.z < -5.0 - 9.0, "{:?}", person.position);
        assert_eq!(person.position.y, 2.0);
        assert_eq!(reports.last().unwrap().gait, Gait::Run);
        let steps = reports.iter().filter(|r| r.footstep).count();
        assert!((7..=11).contains(&steps), "{steps} footsteps in 3 s");
    }

    #[test]
    fn a_gentle_stick_walks_and_heading_turns_the_controls() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, 2.0, -50.0), 0.0, &rules);
        let east = Intent {
            forward: 0.5,
            heading_rad: std::f32::consts::FRAC_PI_2,
            ..Intent::default()
        };
        let reports = run(&mut person, 2.0, east, &rules, &world);
        assert_eq!(reports.last().unwrap().gait, Gait::Walk);
        assert!(person.velocity.x > 1.0 && person.velocity.x < 1.5);
        assert!(person.velocity.z.abs() < 1e-6);
        assert!((person.facing_rad - std::f64::consts::FRAC_PI_2).abs() < 0.01);
    }

    #[test]
    fn hard_effort_off_the_feet_spends_stamina_until_winded() {
        let rules = CharacterRules::default();
        let mut person = Character::new(DVec3::ZERO, 0.0, &rules);
        assert!(person.exert(2.0, true, &rules));
        assert!((person.stamina_s - (rules.stamina_s - 2.0)).abs() < 1e-9);
        assert!(!person.exert(1.0, false, &rules));
        assert!(person.stamina_s > rules.stamina_s - 2.0);
        let mut made = 0;
        for _ in 0..1_000 {
            made += u32::from(person.exert(0.1, true, &rules));
        }
        // It runs out, and comes back only in spells after a rest.
        assert!(made < 600, "hard effort for {made} steps of 1000");
        assert!(person.stamina_s < rules.stamina_s);
    }

    #[test]
    fn a_round_thing_stops_a_mover_at_its_edge_and_lets_them_back_out() {
        // Straight at it from 3 m: stopped a metre short of its middle.
        let hit = Blocked::by_disc((0.0, 0.0), (5.0, 0.0), (3.0, 0.0), 1.0).unwrap();
        assert!((hit.distance_m - 2.0).abs() < 1e-9);
        assert!((hit.normal.x + 1.0).abs() < 1e-6 && hit.normal.z.abs() < 1e-6);
        // Too short a step to reach it, a path that passes beside it,
        // and a move away from it are all free.
        assert!(Blocked::by_disc((0.0, 0.0), (1.5, 0.0), (3.0, 0.0), 1.0).is_none());
        assert!(Blocked::by_disc((0.0, 1.2), (5.0, 0.0), (3.0, 0.0), 1.0).is_none());
        assert!(Blocked::by_disc((0.0, 0.0), (-5.0, 0.0), (3.0, 0.0), 1.0).is_none());
        // A glancing path is stopped where the edges meet.
        let glance = Blocked::by_disc((0.0, 0.6), (5.0, 0.0), (3.0, 0.0), 1.0).unwrap();
        assert!((glance.distance_m - 2.2).abs() < 1e-9, "{glance:?}");
        assert!(glance.normal.z > 0.5);
        // Already inside: not a step further in, but out is free.
        let inside = Blocked::by_disc((2.5, 0.0), (1.0, 0.0), (3.0, 0.0), 1.0).unwrap();
        assert_eq!(inside.distance_m, 0.0);
        assert!(Blocked::by_disc((2.5, 0.0), (-1.0, 0.0), (3.0, 0.0), 1.0).is_none());
        assert!(Blocked::by_disc((0.0, 0.0), (0.0, 0.0), (3.0, 0.0), 1.0).is_none());
    }

    #[test]
    fn sprinting_spends_stamina_and_rest_wins_it_back() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, 2.0, -5.0), 0.0, &rules);
        let sprint = Intent {
            sprint: true,
            ..north()
        };
        let reports = run(&mut person, 2.0, sprint, &rules, &world);
        assert_eq!(reports.last().unwrap().gait, Gait::Sprint);
        assert!((person.stamina_s - (rules.stamina_s - 2.0)).abs() < 0.05);
        // Out of breath after 20 s; five more seconds of trying win back
        // too little to sprint again.
        let reports = run(&mut person, 23.0, sprint, &rules, &world);
        assert_eq!(reports.last().unwrap().gait, Gait::Run);
        assert!(person.stamina_s < rules.second_wind_s);
        assert!(flat(person.velocity).length() <= rules.run_speed_m_s + 1e-6);
        run(&mut person, 4.0, Intent::default(), &rules, &world);
        let reports = run(&mut person, 1.0, sprint, &rules, &world);
        assert_eq!(reports.last().unwrap().gait, Gait::Sprint);
    }

    #[test]
    fn a_jump_reaches_its_height_and_lands_unhurt() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, 2.0, -5.0), 0.0, &rules);
        let jump = Intent {
            jump: true,
            ..Intent::default()
        };
        let mut highest: f64 = 0.0;
        let mut landings = 0;
        for _ in 0..50 {
            let report = person.step(DT, &jump, &rules, &world);
            highest = highest.max(person.position.y - 2.0);
            landings += usize::from(report.landed_m_s.is_some());
        }
        assert!((highest - rules.jump_height_m).abs() < 0.03, "{highest}");
        assert_eq!(landings, 1);
        assert_eq!(person.mode, Mode::OnFoot);
        assert_eq!(person.health, rules.health);
        // Held down, the control does not bounce the character again at once.
        assert_eq!(person.position.y, 2.0);
    }

    #[test]
    fn a_long_fall_hurts_and_a_longer_one_kills() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, 8.0, -5.0), 0.0, &rules);
        person.mode = Mode::Falling;
        let reports = run(&mut person, 2.0, Intent::default(), &rules, &world);
        let landed = reports.iter().find_map(|r| r.landed_m_s).unwrap();
        // Six metres: about 10.8 m/s.
        assert!((landed - 10.85).abs() < 0.2, "{landed}");
        assert!(person.health < rules.health && person.health > 0.0);
        assert_eq!(person.position.y, 2.0);

        let mut doomed = Character::new(DVec3::new(0.0, 42.0, -5.0), 0.0, &rules);
        doomed.mode = Mode::Falling;
        run(&mut doomed, 4.0, Intent::default(), &rules, &world);
        assert!(!doomed.is_alive());
        // The dead do not walk.
        run(&mut doomed, 1.0, north(), &rules, &world);
        assert_eq!(flat(doomed.velocity).length(), 0.0);
    }

    #[test]
    fn walls_stop_and_cliffs_refuse() {
        let rules = CharacterRules::realistic();
        let world = Beach {
            wall_at_east_m: Some(3.0),
            cliff: true,
            known: true,
        };
        let mut person = Character::new(DVec3::new(0.0, 2.0, -5.0), 0.0, &rules);
        let east = Intent {
            forward: 1.0,
            heading_rad: std::f32::consts::FRAC_PI_2,
            ..Intent::default()
        };
        run(&mut person, 3.0, east, &rules, &world);
        assert!(
            person.position.x > 2.6 && person.position.x <= 2.7,
            "stopped at {}",
            person.position.x
        );
        // Sliding along the wall still works.
        let north_east = Intent {
            forward: 1.0,
            heading_rad: std::f32::consts::FRAC_PI_4,
            ..Intent::default()
        };
        let z = person.position.z;
        run(&mut person, 1.0, north_east, &rules, &world);
        assert!(person.position.z < z - 1.0);
        assert!(person.position.x <= 2.7);

        let west = Intent {
            forward: 1.0,
            heading_rad: -std::f32::consts::FRAC_PI_2,
            ..Intent::default()
        };
        run(&mut person, 12.0, west, &rules, &world);
        assert!(person.position.x >= -20.0, "{}", person.position.x);
        assert_eq!(person.position.y, 2.0);
    }

    #[test]
    fn walking_into_the_sea_turns_into_swimming_and_back() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, 2.0, 0.0), 0.0, &rules);
        let south = Intent {
            forward: -1.0,
            ..Intent::default()
        };
        let reports = run(&mut person, 40.0, south, &rules, &world);
        assert_eq!(person.mode, Mode::Swimming);
        assert_eq!(reports.iter().filter(|r| r.splashed).count(), 1);
        assert_eq!(reports.last().unwrap().gait, Gait::Swim);
        // Afloat with the head out: feet between 1.5 and 1.8 m under.
        assert!(
            person.position.y < -1.5 && person.position.y > -1.8,
            "feet at {}",
            person.position.y
        );
        assert!((flat(person.velocity).length() - rules.swim_speed_m_s).abs() < 1e-6);
        // Never under the sea bed on the way.
        let rest = run(&mut person, 5.0, Intent::default(), &rules, &world);
        assert_eq!(rest.last().unwrap().gait, Gait::Tread);

        run(&mut person, 60.0, north(), &rules, &world);
        assert_eq!(person.mode, Mode::OnFoot);
        assert_eq!(person.position.y, 2.0);
        assert!(person.position.z < 0.0);
    }

    #[test]
    fn wading_is_slower_than_running() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        // Standing where the water is 0.8 m deep (ground at -0.8, z = 28).
        let mut person = Character::new(DVec3::new(0.0, -0.8, 28.0), 0.0, &rules);
        let east = Intent {
            forward: 1.0,
            heading_rad: std::f32::consts::FRAC_PI_2,
            ..Intent::default()
        };
        run(&mut person, 2.0, east, &rules, &world);
        assert_eq!(person.mode, Mode::OnFoot);
        let speed = flat(person.velocity).length();
        assert!(speed < rules.run_speed_m_s * 0.7 && speed > 1.0, "{speed}");
    }

    #[test]
    fn a_swimmer_dives_holds_their_breath_and_comes_back_up() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        // Afloat where the sea is 6 m deep (z = 80).
        let mut person = Character::new(DVec3::new(0.0, -1.6, 80.0), 0.0, &rules);
        person.mode = Mode::Swimming;
        run(&mut person, 3.0, Intent::default(), &rules, &world);
        assert!(!person.head_under);
        assert_eq!(person.air_s, rules.breath_s);

        let down = Intent {
            dive: true,
            ..Intent::default()
        };
        let reports = run(&mut person, 5.0, down, &rules, &world);
        assert!(person.head_under && reports.last().unwrap().head_under);
        assert_eq!(reports.last().unwrap().gait, Gait::Dive);
        assert!(person.position.y < -4.0, "{:?}", person.position);
        // The sea floor stops the dive.
        run(&mut person, 10.0, down, &rules, &world);
        assert!(
            (person.position.y - -6.0).abs() < 0.05,
            "{:?}",
            person.position
        );
        assert!(person.air_s < rules.breath_s - 10.0);
        assert_eq!(person.health, rules.health);

        // Letting go, the body floats back up and breath returns.
        // (slowly: a body is only a little lighter than the sea).
        run(&mut person, 40.0, Intent::default(), &rules, &world);
        assert!(!person.head_under, "{:?}", person.position);
        run(&mut person, 30.0, Intent::default(), &rules, &world);
        assert_eq!(person.air_s, rules.breath_s);
    }

    #[test]
    fn a_swimmer_rides_the_waves_with_their_head_out() {
        /// Deep water whose surface is as high as it is set.
        struct Swell(std::cell::Cell<f64>);
        impl Surroundings for Swell {
            fn ground(&self, _: f64, _: f64, _: f64) -> Option<Ground> {
                Beach::plain().ground(0.0, 80.0, 0.0)
            }
            fn water_m(&self, _: f64, _: f64) -> Option<f64> {
                Some(self.0.get())
            }
            fn sweep(&self, _: DVec3, _: DVec3) -> Option<Blocked> {
                None
            }
        }
        let rules = CharacterRules::realistic();
        let sea = Swell(std::cell::Cell::new(0.0));
        let mut person = Character::new(DVec3::new(0.0, -1.6, 80.0), 0.0, &rules);
        person.mode = Mode::Swimming;
        let (mut under, ticks) = (0, 60 * 60);
        for tick in 0..ticks {
            // Waves a metre from trough to crest, one every six seconds.
            let phase = f64::from(tick) / 60.0 * std::f64::consts::TAU / 6.0;
            sea.0.set(0.5 * phase.sin());
            person.step(1.0 / 60.0, &Intent::default(), &rules, &sea);
            under += i32::from(person.head_under);
        }
        assert!(under * 50 < ticks, "under for {under} of {ticks} ticks");
    }

    #[test]
    fn a_swimmer_does_not_come_up_through_a_dock() {
        /// Deep water with a dock over the west of it, whose planks begin at the surface.
        struct Docked;
        impl Surroundings for Docked {
            fn ground(&self, _: f64, _: f64, _: f64) -> Option<Ground> {
                Beach::plain().ground(0.0, 80.0, 0.0)
            }
            fn water_m(&self, _: f64, _: f64) -> Option<f64> {
                Some(0.0)
            }
            fn sweep(&self, _: DVec3, _: DVec3) -> Option<Blocked> {
                None
            }
            fn has_room(&self, feet: DVec3, _: f64, to_m: f64) -> bool {
                feet.x > 0.0 || feet.y + to_m < 0.0
            }
        }
        let rules = CharacterRules::realistic();
        let mut person = Character::new(DVec3::new(-3.0, -4.0, 80.0), 0.0, &rules);
        person.mode = Mode::Swimming;
        let up = Intent {
            jump: true,
            ..Intent::default()
        };
        run(&mut person, 10.0, up, &rules, &Docked);
        let head_m = person.position.y + rules.height_m;
        assert!((-0.1..0.0).contains(&head_m), "{head_m}");
        assert!(person.head_under);
        // Out from under it they come up for air.
        let east = Intent {
            forward: 1.0,
            heading_rad: std::f32::consts::FRAC_PI_2,
            ..Intent::default()
        };
        run(&mut person, 12.0, east, &rules, &Docked);
        assert!(!person.head_under, "{:?}", person.position);
    }

    #[test]
    fn staying_under_too_long_drowns() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, -1.6, 80.0), 0.0, &rules);
        person.mode = Mode::Swimming;
        let down = Intent {
            dive: true,
            ..Intent::default()
        };
        run(&mut person, rules.breath_s + 5.0, down, &rules, &world);
        assert!(person.air_s <= 0.0);
        assert!(person.health < rules.health, "{}", person.health);
        run(&mut person, 60.0, down, &rules, &world);
        assert!(!person.is_alive());
    }

    #[test]
    fn swimming_up_from_the_bottom_is_quicker_than_floating() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let start = {
            let mut person = Character::new(DVec3::new(0.0, -6.0, 80.0), 0.0, &rules);
            person.mode = Mode::Swimming;
            person
        };
        let mut floating = start.clone();
        run(&mut floating, 2.0, Intent::default(), &rules, &world);
        let mut stroking = start;
        let up = Intent {
            jump: true,
            ..Intent::default()
        };
        run(&mut stroking, 2.0, up, &rules, &world);
        assert!(stroking.position.y > floating.position.y + 0.3);
    }

    #[test]
    fn an_unknown_world_holds_the_character_still() {
        let rules = CharacterRules::realistic();
        let world = Beach {
            wall_at_east_m: None,
            cliff: false,
            known: false,
        };
        let mut person = Character::new(DVec3::new(0.0, 500.0, 0.0), 0.0, &rules);
        person.mode = Mode::Falling;
        let reports = run(&mut person, 1.0, north(), &rules, &world);
        assert!(reports.iter().all(|r| !r.world_known));
        assert_eq!(person.position, DVec3::new(0.0, 500.0, 0.0));
    }

    #[test]
    fn useless_time_steps_change_nothing() {
        let rules = CharacterRules::realistic();
        let world = Beach::plain();
        let mut person = Character::new(DVec3::new(0.0, 2.0, -5.0), 0.0, &rules);
        let before = person.clone();
        person.step(0.0, &north(), &rules, &world);
        person.step(f64::NAN, &north(), &rules, &world);
        person.step(-1.0, &north(), &rules, &world);
        assert_eq!(person, before);
    }
}
