//! Anything that flies on a wing.

use crate::SteadyRules;
use crate::air::{ahead, control, heading_of, right_of, substeps};
use ow_math::DVec3;
use ow_nature::Aloft;
use ow_rules::rule_struct;

/// The density of air that is thick enough to steer in as usual, in kilograms per cubic
/// metre: that of about 10 km up.
const STEERS_FROM_KG_M3: f64 = 0.38;
/// A craft banks as it is told from this high over where it would stand, in metres, and less
/// below.
const BANKS_FROM_M: f64 = 4.0;
/// How far the wheels follow ground that falls away under them, in metres, as long as the wing
/// carries less than this share of the weight and the craft goes up or down no faster than this,
/// in metres per second.
const WHEELS_FOLLOW_M: f64 = 0.3;
const FOLLOW_BELOW_SHARE: f64 = 0.6;
const FOLLOW_SLOWER_THAN_M_S: f64 = 1.5;
/// Wheels that come down on the ground faster than this touch it, and do not only follow it, in
/// metres per second.
const MEETS_FROM_M_S: f64 = 0.2;
/// How quickly the nose swings to face the way the wing is going, per second.
const WEATHERCOCK_PER_S: f64 = 3.0;
/// The tangent of the steepest bank for which the nose is turned all the way into a turn.
const LEADS_MOST: f64 = 2.5;
/// How quickly a stalled wing's nose drops, in radians per second.
const STALL_NOSE_DROP_RAD_S: f64 = 0.5;
/// Drag of a wing held flat against the air, as a coefficient.
const FLAT_PLATE_DRAG: f64 = 1.1;
/// How far past the stall the lift falls to its lowest, in radians.
const STALL_FADE_RAD: f64 = 0.3;
/// How much more a wing that all but touches the ground lifts, as a share, and how many times
/// its height over the ground goes into its span where that is half gone.
const GROUND_LIFTS: f64 = 0.16;
const GROUND_TIMES: f64 = 16.0;
/// An engine that gives less than this share of its thrust idles.
const IDLES_BELOW: f64 = 0.35;
/// The share of the greatest lift left well past the stall.
const STALLED_LIFT_SHARE: f64 = 0.5;
/// The share of the greatest lift a wing gives upside down.
const INVERTED_LIFT_SHARE: f64 = 0.6;
/// Below this speed on the ground, in metres per second, the wheels can
/// hold the craft still.
const HOLD_SPEED_M_S: f64 = 0.3;

/// The numbers that make one winged craft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wing {
    /// Mass in flight, in kilograms.
    pub mass_kg: f64,
    /// Wing area in square metres.
    pub area_m2: f64,
    /// Wing span in metres. Within that height of the ground the air under it carries better.
    pub span_m: f64,
    /// Lift coefficient with the wing edge-on to the air.
    pub lift_at_zero: f64,
    /// Lift coefficient gained per radian the wing is tilted to the air.
    pub lift_slope_per_rad: f64,
    /// The greatest lift coefficient, reached at the stall.
    pub max_lift: f64,
    /// Drag coefficient when making no lift.
    pub drag_at_zero_lift: f64,
    /// Drag coefficient added per unit of lift coefficient squared.
    pub induced_drag: f64,
    /// Drag coefficient added by full air brakes.
    pub brake_drag: f64,
    /// The share of the lift that the air brakes take away on the ground, which puts the weight
    /// on the wheels.
    pub brake_dumps: f64,
    /// Sideways force coefficient per unit of sideslip, which keeps the
    /// craft flying nose first.
    pub side_force: f64,
    /// The greatest thrust, standing still, in newtons.
    pub thrust_n: f64,
    /// The power that limits thrust at speed, in watts. Thrust is never
    /// more than this divided by the airspeed.
    pub power_w: f64,
    /// How fast full pitch control turns the nose, in radians per second.
    pub pitch_rate_rad_s: f64,
    /// How fast full roll control banks, in radians per second.
    pub roll_rate_rad_s: f64,
    /// The steepest bank, in radians.
    pub max_bank_rad: f64,
    /// The steepest nose-up or nose-down attitude, in radians.
    pub max_pitch_rad: f64,
    /// How strongly the nose returns to its trimmed angle to the air, per second.
    pub stability_per_s: f64,
    /// The angle to the air the craft holds with the controls let go, in radians.
    pub trim_rad: f64,
    /// The airspeed at which the controls have their full effect, in metres
    /// per second.
    pub control_speed_m_s: f64,
    /// How quickly the wings level with the roll control let go, per second.
    pub levelling_per_s: f64,
    /// Rolling resistance on the ground, as a share of the weight on the wheels.
    pub rolling_drag: f64,
    /// Braking on the ground with full brakes, as a share of the weight on
    /// the wheels.
    pub wheel_brake: f64,
    /// How fast full steering turns the craft on the ground, in radians per
    /// second.
    pub steer_rate_rad_s: f64,
    /// The steepest nose-up attitude with the wheels on the ground, in radians.
    pub rotate_rad: f64,
}

rule_struct! {
    /// A light aeroplane. The defaults are a four-seat, single-engine
    /// trainer with a high wing.
    pub struct PlaneRules under "plane" {
        /// Mass with a pilot and fuel, in kilograms.
        mass_kg: 1_050.0,
        /// Wing area in square metres.
        wing_area_m2: 16.2,
        /// Wing span in metres.
        span_m: 11.0,
        /// Overall length in metres.
        length_m: 8.3,
        /// Height of the balance point above the ground at rest, in metres.
        gear_height_m: 1.2,
        /// The greatest lift coefficient, with the wing about to stall.
        max_lift: 1.5,
        /// Drag coefficient when making no lift.
        drag_at_zero_lift: 0.034,
        /// Thrust standing still at full throttle, in newtons.
        thrust_n: 2_600.0,
        /// Engine power reaching the air at full throttle, in watts.
        power_w: 96_000.0,
        /// How fast full pitch control turns the nose, in radians per second.
        pitch_rate_rad_s: 0.6,
        /// How fast full roll control banks, in radians per second.
        roll_rate_rad_s: 0.9,
        /// The steepest bank, in radians.
        max_bank_rad: 1.05,
        /// The fastest the wheels can meet the ground without harm, in
        /// metres per second downward.
        safe_touchdown_m_s: 3.5,
    }
}

impl PlaneRules {
    /// A light trainer, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// More power, quicker controls and a tougher undercarriage.
    pub fn arcade() -> Self {
        Self {
            thrust_n: 5_000.0,
            power_w: 220_000.0,
            pitch_rate_rad_s: 1.0,
            roll_rate_rad_s: 1.8,
            max_bank_rad: 1.4,
            safe_touchdown_m_s: 8.0,
            ..Self::default()
        }
    }

    /// The wing these rules describe.
    pub fn wing(&self) -> Wing {
        let aspect = self.span_m * self.span_m / self.wing_area_m2.max(1e-3);
        Wing {
            mass_kg: self.mass_kg,
            area_m2: self.wing_area_m2,
            span_m: self.span_m,
            lift_at_zero: 0.35,
            lift_slope_per_rad: 5.0,
            max_lift: self.max_lift,
            drag_at_zero_lift: self.drag_at_zero_lift,
            // The usual estimate for a straight wing of this shape.
            induced_drag: 1.0 / (std::f64::consts::PI * aspect.max(1.0) * 0.75),
            brake_drag: 0.03,
            brake_dumps: 0.0,
            side_force: 1.2,
            thrust_n: self.thrust_n,
            power_w: self.power_w,
            pitch_rate_rad_s: self.pitch_rate_rad_s,
            roll_rate_rad_s: self.roll_rate_rad_s,
            max_bank_rad: self.max_bank_rad,
            max_pitch_rad: 1.2,
            stability_per_s: 2.5,
            trim_rad: 0.0,
            control_speed_m_s: 28.0,
            levelling_per_s: 0.4,
            rolling_drag: 0.03,
            wheel_brake: 0.45,
            steer_rate_rad_s: 0.7,
            rotate_rad: 0.17,
        }
    }
}

rule_struct! {
    /// The floats an aeroplane stands on instead of wheels, with wheels of their own
    /// for the land.
    pub struct FloatRules under "floats" {
        /// 1 when a seaplane is moored with the boats; 0 when none is.
        present: 1.0,
        /// What they add to the mass of the aeroplane, in kilograms.
        mass_kg: 230.0,
        /// What they add to the drag coefficient.
        drag: 0.012,
        /// Height of the balance point above the water at rest, in metres.
        stands_m: 2.1,
        /// The engine pulls so many times as hard as that of the same aeroplane on
        /// wheels, and gives so many times its power.
        engine_scale: 1.5,
        /// How hard the water holds the floats back, as a share of the weight on them.
        water_drag: 0.08,
        /// How fast full steering turns it on the water, in radians per second.
        water_steer_rad_s: 0.5,
    }
}

impl FloatRules {
    /// The rules of an aeroplane that is put on these floats.
    pub fn under(&self, plane: &PlaneRules) -> PlaneRules {
        PlaneRules {
            mass_kg: plane.mass_kg + self.mass_kg.max(0.0),
            drag_at_zero_lift: plane.drag_at_zero_lift + self.drag.max(0.0),
            thrust_n: plane.thrust_n * self.engine_scale.max(0.0),
            power_w: plane.power_w * self.engine_scale.max(0.0),
            gear_height_m: self.stands_m,
            ..*plane
        }
    }

    /// The same wing while the floats are in the water, which has no brakes.
    pub fn in_water(&self, wing: Wing) -> Wing {
        Wing {
            rolling_drag: self.water_drag.max(0.0),
            wheel_brake: 0.0,
            steer_rate_rad_s: self.water_steer_rad_s.max(0.0),
            ..wing
        }
    }
}

rule_struct! {
    /// A wingsuit and the person in it.
    pub struct WingsuitRules under "wingsuit" {
        /// Mass of the person and gear, in kilograms.
        mass_kg: 85.0,
        /// The suit's wing area in square metres.
        wing_area_m2: 1.4,
        /// The greatest lift coefficient, in a full flare.
        max_lift: 1.0,
        /// Drag coefficient when making no lift.
        drag_at_zero_lift: 0.10,
        /// Drag coefficient added per unit of lift coefficient squared.
        induced_drag: 0.37,
        /// How fast full roll control banks, in radians per second.
        roll_rate_rad_s: 1.2,
    }
}

impl WingsuitRules {
    /// A modern suit, in real units: it glides about two and a half metres
    /// forward for each metre down.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// A much flatter glide.
    pub fn arcade() -> Self {
        Self {
            wing_area_m2: 2.4,
            drag_at_zero_lift: 0.05,
            induced_drag: 0.12,
            roll_rate_rad_s: 2.2,
            ..Self::default()
        }
    }

    /// The wing these rules describe.
    pub fn wing(&self) -> Wing {
        Wing {
            mass_kg: self.mass_kg,
            area_m2: self.wing_area_m2,
            span_m: 0.0,
            lift_at_zero: 0.0,
            lift_slope_per_rad: 2.5,
            max_lift: self.max_lift,
            drag_at_zero_lift: self.drag_at_zero_lift,
            induced_drag: self.induced_drag,
            brake_drag: 0.0,
            brake_dumps: 0.0,
            side_force: 0.8,
            thrust_n: 0.0,
            power_w: 0.0,
            pitch_rate_rad_s: 0.5,
            roll_rate_rad_s: self.roll_rate_rad_s,
            max_bank_rad: 1.0,
            max_pitch_rad: 1.45,
            stability_per_s: 2.5,
            trim_rad: 0.2,
            control_speed_m_s: 25.0,
            levelling_per_s: 0.8,
            rolling_drag: 0.0,
            wheel_brake: 0.0,
            steer_rate_rad_s: 0.0,
            rotate_rad: 0.0,
        }
    }
}

/// What the pilot asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlightControls {
    /// Nose up (positive) or down, -1 to 1.
    pub pitch: f64,
    /// Bank right (positive) or left, -1 to 1. On the ground it steers.
    pub roll: f64,
    /// Engine power, 0 to 1.
    pub throttle: f64,
    /// Air brakes in the air, wheel brakes on the ground, 0 to 1.
    pub brake: f64,
    /// What helps the pilot hold it steady, for one who wants that.
    pub steady: Option<SteadyRules>,
}

/// What happened during one step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FlightReport {
    /// Speed through the air in metres per second.
    pub airspeed_m_s: f64,
    /// The angle the wing met the air at, in radians.
    pub angle_of_attack_rad: f64,
    /// True when the wing was past its greatest lift.
    pub stalled: bool,
    /// True when the wheels were on the ground at the end of the step.
    pub on_ground: bool,
    /// The downward speed at which the wheels met the ground during this
    /// step, in metres per second.
    pub touchdown_m_s: Option<f64>,
}

/// A winged craft in flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flyer {
    /// Where its balance point is, in metres.
    pub position: DVec3,
    /// How it is moving, in metres per second.
    pub velocity: DVec3,
    /// The compass direction the nose points, in radians clockwise from north.
    pub heading_rad: f64,
    /// How far the nose is above the horizon, in radians.
    pub pitch_rad: f64,
    /// How far it is banked, in radians; positive is right wing down.
    pub bank_rad: f64,
}

impl Flyer {
    /// A craft at a place, moving as given, with its nose along its path.
    pub fn new(position: DVec3, velocity: DVec3, heading_rad: f64) -> Self {
        let level = velocity.x.hypot(velocity.z);
        Self {
            position,
            velocity,
            heading_rad: heading_of(velocity).unwrap_or(heading_rad),
            pitch_rad: if level > 0.5 || velocity.y.abs() > 0.5 {
                velocity.y.atan2(level)
            } else {
                0.0
            },
            bank_rad: 0.0,
        }
    }

    /// The unit vectors along the nose, out of the top and along the right
    /// wing.
    pub fn axes(&self) -> (DVec3, DVec3, DVec3) {
        let level = ahead(self.heading_rad);
        let (sin_pitch, cos_pitch) = self.pitch_rad.sin_cos();
        let nose = level * cos_pitch + DVec3::Y * sin_pitch;
        let top_level = DVec3::Y * cos_pitch - level * sin_pitch;
        let right_level = right_of(self.heading_rad);
        let (sin_bank, cos_bank) = self.bank_rad.sin_cos();
        (
            nose,
            top_level * cos_bank + right_level * sin_bank,
            right_level * cos_bank - top_level * sin_bank,
        )
    }

    /// The lift coefficient at an angle to the air, and whether the wing is
    /// stalled there.
    fn lift(wing: &Wing, angle_rad: f64) -> (f64, bool) {
        let slope = wing.lift_slope_per_rad.max(1e-3);
        let linear = wing.lift_at_zero + slope * angle_rad;
        let most = wing.max_lift.max(0.0);
        let least = -most * INVERTED_LIFT_SHARE;
        if linear > most {
            let past = (angle_rad - (most - wing.lift_at_zero) / slope) / STALL_FADE_RAD;
            let faded = most * (1.0 - (1.0 - STALLED_LIFT_SHARE) * past.clamp(0.0, 1.0));
            // Far past the stall a wing is a flat plate.
            let plate = (2.0 * angle_rad).sin().max(0.0) * most * STALLED_LIFT_SHARE;
            (faded.min(most).max(plate.min(faded)), true)
        } else if linear < least {
            (least, true)
        } else {
            (linear, false)
        }
    }

    /// How much of what open air does to a wing it still does `height_m` metres over the ground,
    /// 0 to 1: close to it the air cannot get away from under the wing.
    fn free_air(wing: &Wing, height_m: f64) -> f64 {
        if wing.span_m <= 0.0 {
            return 1.0;
        }
        let times = (GROUND_TIMES * height_m.max(0.0) / wing.span_m).powi(2);
        times / (1.0 + times)
    }

    /// Whether the wheels keep to ground that falls away a little under them, because the wing
    /// does not carry the craft yet, or its brakes have taken the lift away.
    fn stays_down(&self, wing: &Wing, brake: f64, air: &Aloft, ground_m: f64) -> bool {
        let gap_m = self.position.y - ground_m;
        if !(0.0..=WHEELS_FOLLOW_M).contains(&gap_m)
            || self.velocity.y.abs() > FOLLOW_SLOWER_THAN_M_S
        {
            return false;
        }
        let (nose, top, _) = self.axes();
        let through_air = self.velocity - air.wind;
        let along = through_air.normalize_or(nose);
        let (lift, _) = Self::lift(wing, (-along.dot(top)).atan2(along.dot(nose)));
        let pressure = 0.5 * air.density_kg_m3 * through_air.length_squared() * wing.area_m2;
        let lift = lift * (1.0 - wing.brake_dumps * brake);
        pressure * lift < wing.mass_kg * air.pull().length() * FOLLOW_BELOW_SHARE
    }

    /// Advances the flight by `dt_seconds` in the `air` around it.
    ///
    /// `ground_m` is the height at which the craft's balance point rests
    /// when its wheels are on the ground under it, or `None` over nothing
    /// it can roll on. The craft cannot go below it.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        wing: &Wing,
        controls: &FlightControls,
        air: &Aloft,
        ground_m: Option<f64>,
    ) -> FlightReport {
        let (count, dt) = substeps(dt_seconds);
        let pitch = control(controls.pitch, -1.0, 1.0);
        let roll = control(controls.roll, -1.0, 1.0);
        let throttle = control(controls.throttle, 0.0, 1.0);
        let brake = control(controls.brake, 0.0, 1.0);
        let mass = wing.mass_kg.max(1.0);
        let area = wing.area_m2.max(1e-3);
        // Air this thin still turns a craft as told; thinner air does less and less.
        let thickness = (air.density_kg_m3 / STEERS_FROM_KG_M3).clamp(0.0, 1.0);
        let mut met_m_s = None;
        if let Some(ground) = ground_m
            && self.stays_down(wing, brake, air, ground)
        {
            met_m_s = (self.velocity.y < -MEETS_FROM_M_S).then_some(-self.velocity.y);
            self.position.y = ground;
            self.velocity.y = 0.0;
        }
        let mut report = FlightReport {
            on_ground: ground_m.is_some_and(|ground| self.position.y <= ground + 1e-3),
            touchdown_m_s: met_m_s,
            ..FlightReport::default()
        };
        for _ in 0..count {
            let (nose, top, right) = self.axes();
            let through_air = self.velocity - air.wind;
            let speed = through_air.length();
            let along = through_air.normalize_or(nose);
            let angle = (-along.dot(top)).atan2(along.dot(nose));
            let (lift, stalled) = Self::lift(wing, angle);
            let clear_m = ground_m.map_or(f64::INFINITY, |ground| self.position.y - ground);
            let free = if clear_m < wing.span_m {
                // The wing is about as high over the wheels as they let it be.
                Self::free_air(wing, clear_m + wing.span_m / GROUND_TIMES)
            } else {
                1.0
            };
            let dumped = if report.on_ground {
                wing.brake_dumps * brake
            } else {
                0.0
            };
            let lift = lift * (1.0 + GROUND_LIFTS * (1.0 - free)) * (1.0 - dumped);
            let drag = wing.drag_at_zero_lift
                + wing.induced_drag * lift * lift * free
                + wing.brake_drag * brake
                // Past the stall the wing is a plate held against the air.
                + if stalled {
                    FLAT_PLATE_DRAG * angle.sin().powi(2)
                } else {
                    0.0
                };
            let pressure = 0.5 * air.density_kg_m3 * speed * speed * area;
            let lift_along = (top - along * top.dot(along)).normalize_or(DVec3::ZERO);
            let slip = along.dot(right);
            let thrust = if speed > 1.0 {
                wing.thrust_n.min(wing.power_w / speed)
            } else {
                wing.thrust_n
            }
            .max(0.0)
                * throttle;
            let mut force = lift_along * (pressure * lift)
                - along * (pressure * drag)
                - right * (pressure * wing.side_force * slip)
                + nose * thrust
                + air.pull() * mass;

            let on_ground = report.on_ground;
            if on_ground {
                // The ground carries whatever weight the wing does not.
                let carried = (-force.y).max(0.0);
                force.y = force.y.max(0.0);
                let level = DVec3::new(self.velocity.x, 0.0, self.velocity.z);
                let rolling = level.length();
                let grip = carried * (wing.rolling_drag + wing.wheel_brake * brake);
                if rolling > HOLD_SPEED_M_S {
                    force -= level * (grip / rolling);
                } else if DVec3::new(force.x, 0.0, force.z).length() <= grip {
                    // Held still by the wheels.
                    force.x = 0.0;
                    force.z = 0.0;
                    self.velocity.x = 0.0;
                    self.velocity.z = 0.0;
                }
            }

            let went = heading_of(through_air);
            self.velocity += force * (dt / mass);
            if on_ground {
                // Tyres do not slide sideways: the craft rolls where it points.
                let level_nose = ahead(self.heading_rad);
                let rolling = self.velocity.dot(level_nose);
                self.velocity.x = level_nose.x * rolling;
                self.velocity.z = level_nose.z * rolling;
            }
            self.position += self.velocity * dt;

            // The attitude follows the controls, as far as the air moving
            // over them lets it.
            let authority = (speed / wing.control_speed_m_s.max(1.0))
                .powi(2)
                .clamp(0.0, 1.0)
                * thickness;
            let weight = mass * air.pull().length();
            let steadied = controls.steady.filter(|_| !on_ground).map(|steady| {
                steady.steady(
                    self,
                    wing,
                    (pitch, roll),
                    (pressure, weight),
                    clear_m,
                    throttle < IDLES_BELOW,
                )
            });
            let (pitch, trim_rad) =
                steadied.map_or((pitch, wing.trim_rad), |it| (it.pitch, it.trim_rad));
            self.pitch_rad += (pitch * wing.pitch_rate_rad_s
                - wing.stability_per_s * (angle - trim_rad))
                * authority
                * dt;
            if stalled && angle > 0.0 && !on_ground {
                self.pitch_rad -= STALL_NOSE_DROP_RAD_S * dt;
            }
            self.pitch_rad = self
                .pitch_rad
                .clamp(-wing.max_pitch_rad, wing.max_pitch_rad);
            if on_ground {
                self.bank_rad = 0.0;
                self.pitch_rad = self.pitch_rad.clamp(0.0, wing.rotate_rad.max(0.0));
                let rolling = self.velocity.x.hypot(self.velocity.z);
                self.heading_rad = ow_math::wrap_angle(
                    self.heading_rad + roll * wing.steer_rate_rad_s * (rolling / 5.0).min(1.0) * dt,
                );
            } else {
                // On a hop over uneven ground the wheel under the hand steers and does not bank.
                let roll = roll * (clear_m / BANKS_FROM_M).clamp(0.0, 1.0);
                self.bank_rad += dt
                    * match steadied {
                        Some(it) => it.rolls_rad_s * authority,
                        None => {
                            roll * wing.roll_rate_rad_s * authority
                                - wing.levelling_per_s * self.bank_rad * (1.0 - roll.abs())
                        }
                    };
                self.bank_rad = self.bank_rad.clamp(-wing.max_bank_rad, wing.max_bank_rad);
                // The rudder brings the nose round with the turn. Left behind it, the craft would
                // slip outward and turn half as tightly as its bank allows.
                if let (Some(went), Some(goes)) = (went, heading_of(self.velocity - air.wind)) {
                    self.heading_rad += ow_math::wrap_angle(goes - went) * authority;
                }
                if let Some(going) = heading_of(through_air) {
                    // Leant over, a nose held up points into the turn too, seen from above.
                    let up_rad = self.pitch_rad - along.y.clamp(-1.0, 1.0).asin();
                    let into_rad = up_rad * self.bank_rad.tan().clamp(-LEADS_MOST, LEADS_MOST);
                    let gap = ow_math::wrap_angle(going + into_rad - self.heading_rad);
                    self.heading_rad = ow_math::wrap_angle(
                        self.heading_rad + gap * (WEATHERCOCK_PER_S * authority * dt).min(1.0),
                    );
                }
            }

            report.airspeed_m_s = speed;
            report.angle_of_attack_rad = angle;
            report.stalled = stalled;
            report.on_ground = false;
            if let Some(ground) = ground_m
                && self.position.y <= ground
            {
                let sink = -self.velocity.y;
                // The step before may have ended a hair above the ground.
                if sink > if on_ground { MEETS_FROM_M_S } else { 0.0 } {
                    report.touchdown_m_s =
                        Some(report.touchdown_m_s.map_or(sink, |before| before.max(sink)));
                }
                self.position.y = ground;
                self.velocity.y = self.velocity.y.max(0.0);
                report.on_ground = true;
            }
        }
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const AIR: f64 = 1.1;

    fn fly(
        flyer: &mut Flyer,
        wing: &Wing,
        controls: FlightControls,
        seconds: f64,
        ground: Option<f64>,
    ) -> FlightReport {
        let mut report = FlightReport::default();
        for _ in 0..(seconds / DT) as u32 {
            report = flyer.step(
                DT,
                wing,
                &controls,
                &Aloft::on_earth(DVec3::ZERO, AIR),
                ground,
            );
        }
        report
    }

    #[test]
    fn a_wingsuit_glides_about_two_and_a_half_to_one() {
        let wing = WingsuitRules::realistic().wing();
        let mut suit = Flyer::new(
            DVec3::new(0.0, 3_000.0, 0.0),
            DVec3::new(0.0, -50.0, 0.0),
            0.0,
        );
        fly(&mut suit, &wing, FlightControls::default(), 40.0, None);
        let from = suit.position;
        fly(&mut suit, &wing, FlightControls::default(), 30.0, None);
        let forward = from.z - suit.position.z;
        let down = from.y - suit.position.y;
        let ratio = forward / down;
        assert!(
            (2.2..3.0).contains(&ratio),
            "glide {ratio}: {forward} m for {down} m"
        );
        let sink = down / 30.0;
        assert!((12.0..22.0).contains(&sink), "sink {sink} m/s");
        let speed = forward / 30.0;
        assert!((35.0..55.0).contains(&speed), "forward {speed} m/s");
    }

    #[test]
    fn diving_a_wingsuit_is_faster_and_steeper_and_flaring_is_slower() {
        let wing = WingsuitRules::realistic().wing();
        let start = Flyer::new(
            DVec3::new(0.0, 4_000.0, 0.0),
            DVec3::new(0.0, -50.0, 0.0),
            0.0,
        );
        let mut glide = start;
        let level = fly(&mut glide, &wing, FlightControls::default(), 30.0, None);
        let mut dive = start;
        let nose_down = FlightControls {
            pitch: -1.0,
            ..FlightControls::default()
        };
        let fast = fly(&mut dive, &wing, nose_down, 30.0, None);
        assert!(
            fast.airspeed_m_s > level.airspeed_m_s * 1.4,
            "{fast:?} {level:?}"
        );
        assert!(dive.position.y < glide.position.y - 300.0);
        let mut flare = glide;
        let nose_up = FlightControls {
            pitch: 1.0,
            ..FlightControls::default()
        };
        let slow = fly(&mut flare, &wing, nose_up, 4.0, None);
        assert!(slow.airspeed_m_s < level.airspeed_m_s, "{slow:?} {level:?}");
    }

    #[test]
    fn a_hop_on_the_way_to_take_off_does_not_bank() {
        let wing = crate::JetRules::realistic().wing();
        let mut plane = Flyer::new(DVec3::Y * 0.5, DVec3::new(0.0, 0.0, -35.0), 0.0);
        let controls = FlightControls {
            roll: 1.0,
            ..FlightControls::default()
        };
        fly(&mut plane, &wing, controls, 0.5, Some(0.0));
        assert!(plane.bank_rad < 0.05, "{}", plane.bank_rad);
    }

    #[test]
    fn a_touch_is_told_when_the_step_before_ended_a_hair_above_the_ground() {
        let wing = crate::JetRules::realistic().wing();
        for gap_m in [0.0, 5e-4, 2e-2] {
            let down = DVec3::new(0.0, -1.2, -60.0);
            let mut plane = Flyer::new(DVec3::new(0.0, gap_m, 0.0), down, 0.0);
            let report = fly(&mut plane, &wing, FlightControls::default(), DT, Some(0.0));
            let sink = report.touchdown_m_s.unwrap_or(0.0);
            assert!((0.8..1.4).contains(&sink), "{gap_m} m: {report:?}");
        }
    }

    #[test]
    fn wheels_follow_a_runway_that_dips() {
        let wing = crate::JetRules::realistic().wing();
        let mut plane = Flyer::new(DVec3::ZERO, DVec3::new(0.0, 0.0, -35.0), 0.0);
        for dip in 1..5 {
            let ground_m = -0.1 * f64::from(dip);
            let report = fly(
                &mut plane,
                &wing,
                FlightControls::default(),
                DT,
                Some(ground_m),
            );
            assert!(
                report.on_ground && report.touchdown_m_s.is_none(),
                "{report:?}"
            );
        }
    }

    #[test]
    fn banking_right_turns_clockwise() {
        let wing = WingsuitRules::realistic().wing();
        let mut suit = Flyer::new(
            DVec3::new(0.0, 3_000.0, 0.0),
            DVec3::new(0.0, -15.0, -45.0),
            0.0,
        );
        fly(&mut suit, &wing, FlightControls::default(), 5.0, None);
        assert!(suit.heading_rad.abs() < 0.01, "{}", suit.heading_rad);
        let right = FlightControls {
            roll: 1.0,
            ..FlightControls::default()
        };
        fly(&mut suit, &wing, right, 4.0, None);
        assert!(suit.bank_rad > 0.8, "{}", suit.bank_rad);
        assert!(
            (0.3..2.5).contains(&suit.heading_rad),
            "{}",
            suit.heading_rad
        );
        assert!(suit.velocity.x > 5.0, "{:?}", suit.velocity);
        // Letting go levels the wings.
        fly(&mut suit, &wing, FlightControls::default(), 8.0, None);
        assert!(suit.bank_rad.abs() < 0.05, "{}", suit.bank_rad);
    }

    #[test]
    fn a_plane_takes_off_climbs_and_cruises() {
        let rules = PlaneRules::realistic();
        let wing = rules.wing();
        let ground = Some(rules.gear_height_m);
        let mut plane = Flyer::new(DVec3::new(0.0, rules.gear_height_m, 0.0), DVec3::ZERO, 0.0);
        // Brakes hold it at idle.
        let held = fly(
            &mut plane,
            &wing,
            FlightControls {
                brake: 1.0,
                ..FlightControls::default()
            },
            2.0,
            ground,
        );
        assert!(held.on_ground);
        assert!(plane.velocity.length() < 1e-9, "{:?}", plane.velocity);

        // Full power, stick held back: it runs along the ground and lifts off.
        let take_off = FlightControls {
            pitch: 1.0,
            throttle: 1.0,
            ..FlightControls::default()
        };
        let mut seconds = 0.0;
        let mut report = held;
        while report.on_ground && seconds < 60.0 {
            report = plane.step(
                DT,
                &wing,
                &take_off,
                &Aloft::on_earth(DVec3::ZERO, 1.2),
                ground,
            );
            seconds += DT;
        }
        let run_m = -plane.position.z;
        assert!((8.0..30.0).contains(&seconds), "took off after {seconds} s");
        assert!((120.0..500.0).contains(&run_m), "ground run {run_m} m");
        assert!((24.0..36.0).contains(&report.airspeed_m_s), "{report:?}");

        // Ease the stick and climb away.
        let climb = FlightControls {
            pitch: 0.25,
            throttle: 1.0,
            ..FlightControls::default()
        };
        let before = plane.position.y;
        let climbing = fly(&mut plane, &wing, climb, 60.0, ground);
        let rate = (plane.position.y - before) / 60.0;
        assert!(!climbing.stalled, "{climbing:?}");
        assert!((1.5..6.0).contains(&rate), "climbing {rate} m/s");

        // Hands off at full power it settles to a fast cruise without
        // falling out of the sky.
        let cruise = FlightControls {
            throttle: 1.0,
            ..FlightControls::default()
        };
        let cruising = fly(&mut plane, &wing, cruise, 120.0, ground);
        assert!(
            (45.0..75.0).contains(&cruising.airspeed_m_s),
            "{cruising:?}"
        );
        assert!(!cruising.on_ground && !cruising.stalled);
    }

    #[test]
    fn a_plane_without_power_glides_and_lands_on_its_wheels() {
        let rules = PlaneRules::realistic();
        let wing = rules.wing();
        let ground = Some(rules.gear_height_m);
        let mut plane = Flyer::new(
            DVec3::new(0.0, 300.0, 0.0),
            DVec3::new(0.0, 0.0, -40.0),
            0.0,
        );
        let glide = FlightControls {
            pitch: 0.2,
            ..FlightControls::default()
        };
        let from = plane.position;
        let mut touched = None;
        let mut seconds = 0.0;
        while touched.is_none() && seconds < 300.0 {
            let report = plane.step(
                DT,
                &wing,
                &glide,
                &Aloft::on_earth(DVec3::ZERO, 1.2),
                ground,
            );
            touched = report.touchdown_m_s;
            seconds += DT;
        }
        let ratio = (from.z - plane.position.z) / (from.y - plane.position.y);
        assert!((6.0..13.0).contains(&ratio), "glide {ratio}");
        let sink = touched.unwrap();
        assert!(sink < 6.0, "touched down at {sink} m/s");
        // Brakes stop it.
        let stop = FlightControls {
            brake: 1.0,
            ..FlightControls::default()
        };
        let stopped = fly(&mut plane, &wing, stop, 30.0, ground);
        assert!(stopped.on_ground);
        assert!(plane.velocity.length() < 0.01, "{:?}", plane.velocity);
        assert!((plane.position.y - rules.gear_height_m).abs() < 1e-9);
    }

    #[test]
    fn pulling_back_too_slowly_stalls_and_the_nose_drops() {
        let wing = PlaneRules::realistic().wing();
        let mut plane = Flyer::new(
            DVec3::new(0.0, 1_000.0, 0.0),
            DVec3::new(0.0, 0.0, -30.0),
            0.0,
        );
        let back = FlightControls {
            pitch: 1.0,
            ..FlightControls::default()
        };
        let mut stalled = false;
        for _ in 0..(20.0 / DT) as u32 {
            stalled |= plane
                .step(DT, &wing, &back, &Aloft::on_earth(DVec3::ZERO, 1.2), None)
                .stalled;
        }
        assert!(stalled);
        assert!(plane.position.y < 1_000.0);
        assert!(plane.velocity.is_finite() && plane.position.is_finite());
    }

    #[test]
    fn steering_on_the_ground_turns_the_plane() {
        let rules = PlaneRules::realistic();
        let wing = rules.wing();
        let ground = Some(rules.gear_height_m);
        let mut plane = Flyer::new(DVec3::new(0.0, rules.gear_height_m, 0.0), DVec3::ZERO, 0.0);
        let taxi = FlightControls {
            roll: 1.0,
            throttle: 0.3,
            ..FlightControls::default()
        };
        let report = fly(&mut plane, &wing, taxi, 6.0, ground);
        assert!(report.on_ground);
        assert!(plane.heading_rad > 0.5, "{}", plane.heading_rad);
        assert_eq!(plane.bank_rad, 0.0);
        // It rolls where it points.
        let going = heading_of(plane.velocity).unwrap();
        assert!(ow_math::wrap_angle(going - plane.heading_rad).abs() < 0.05);
    }

    #[test]
    fn the_axes_are_square_to_each_other() {
        let flyer = Flyer {
            position: DVec3::ZERO,
            velocity: DVec3::ZERO,
            heading_rad: 0.7,
            pitch_rad: 0.3,
            bank_rad: -0.5,
        };
        let (nose, top, right) = flyer.axes();
        for (a, b) in [(nose, top), (top, right), (nose, right)] {
            assert!(a.dot(b).abs() < 1e-12);
        }
        // Right-handed: right is nose cross top.
        assert!(nose.cross(top).approx_eq(right, 1e-12));
        // Level and heading north, right is east and top is up.
        let level = Flyer::new(DVec3::ZERO, DVec3::ZERO, 0.0);
        let (nose, top, right) = level.axes();
        assert!(nose.approx_eq(DVec3::new(0.0, 0.0, -1.0), 1e-12));
        assert!(top.approx_eq(DVec3::Y, 1e-12));
        assert!(right.approx_eq(DVec3::X, 1e-12));
    }
}
