//! A helicopter: anything held up by one large rotor.

use crate::air::{ahead, control, right_of, substeps};
use crate::wing::Flyer;
use ow_math::{DVec3, wrap_angle};
use ow_nature::{Aloft, EARTH_AIR_KG_M3};
use ow_rules::rule_struct;

/// How much more power a real rotor takes to push air down than a perfect
/// one, tail rotor included.
const INDUCED_LOSS: f64 = 1.25;
/// How the power that turns the blades grows with the square of the speed
/// along over the speed of the blade tips.
const PROFILE_GROWTH: f64 = 4.6;
/// The least height of the rotor over the ground that ground effect is
/// worked out for, as a share of the rotor's radius.
const NEAREST_GROUND_SHARE: f64 = 0.5;
/// The fastest it sinks by itself just over the ground, in metres per
/// second, and how much faster for each metre further up: a pilot slows the
/// last part of a descent.
const FLARE_M_S: (f64, f64) = (0.8, 0.4);
/// The rotor carries nothing below this share of its working speed.
const LIFTS_FROM_SHARE: f64 = 0.5;
/// How strongly the climb asked for is held, per second.
const CLIMB_HELD_PER_S: f64 = 1.6;
/// The lean for each metre per second between the speed asked for and the
/// speed there is, in radians.
const LEAN_PER_M_S: f64 = 0.05;
/// How quickly the attitude follows what is asked of it, per second.
const ATTITUDE_PER_S: f64 = 2.2;
/// How quickly the heading takes up the turn asked for, per second.
const TURN_PER_S: f64 = 3.0;
/// The most the rotor pulls, in times the weight.
const MOST_LOAD: f64 = 2.0;
/// Falling faster than this through the air keeps a rotor turning with no
/// engine, in metres per second.
const TURNED_BY_AIR_M_S: f64 = 4.0;
/// How well the skids hold on the ground, as a share of the weight on them.
const SKID_GRIP: f64 = 0.6;
/// Air that whirls faster than this throws it about, and as hard as it can when it is faster by
/// so much more, in metres per second.
const WHIRLS_FROM_M_S: f64 = 11.0;
const WHIRLS_OVER_M_S: f64 = 22.0;
/// The most it is carried along with such air, as a share of the way to its speed each second,
/// and turned round and tipped over, in radians per second. It is never tipped further than
/// this, in radians.
const WHIRLED_PER_S: f64 = 0.54;
const SPUN_RAD_S: f64 = 1.5;
const TIPPED_RAD_S: f64 = 1.6;
const TIPPED_MOST_RAD: f64 = 1.1;
/// How many times the thrust that the power allows is halved in on.
const THRUST_TRIES: u32 = 14;

rule_struct! {
    /// A helicopter. The defaults are a light one with four seats and a
    /// piston engine.
    pub struct HelicopterRules under "helicopter" {
        /// Mass with a pilot and fuel, in kilograms.
        mass_kg: 950.0,
        /// Radius of the main rotor, in metres.
        rotor_radius_m: 5.0,
        /// Speed of the blade tips, in metres per second.
        tip_speed_m_s: 215.0,
        /// The most power the engine gives at sea level, in watts.
        power_w: 160_000.0,
        /// The power it takes only to turn the blades, in watts.
        profile_power_w: 24_000.0,
        /// Drag area met nose first, in square metres.
        drag_area_m2: 0.9,
        /// Drag area met side on or from above, in square metres.
        side_drag_area_m2: 4.0,
        /// The speed held with the stick right forward, in metres per second.
        cruise_speed_m_s: 52.0,
        /// The speed held backwards with the stick right back, in metres
        /// per second.
        back_speed_m_s: 7.0,
        /// The climb or descent asked for by the collective, in metres per
        /// second.
        climb_speed_m_s: 5.0,
        /// The furthest it leans forward or back, in radians.
        max_tilt_rad: 0.32,
        /// The furthest it leans to come to a hover by itself with the
        /// stick let go, in radians.
        steady_tilt_rad: 0.2,
        /// The furthest the nose comes up to stop with the stick pulled back, in radians.
        stops_tilt_rad: 0.45,
        /// The steepest bank, in radians.
        max_bank_rad: 0.75,
        /// How fast the pedals turn it in a hover, in radians per second.
        turn_rate_rad_s: 0.9,
        /// How long the rotor takes to come up to speed, in seconds.
        spin_up_s: 6.0,
        /// How long the rotor takes to stop, in seconds.
        run_down_s: 14.0,
        /// The fastest the skids can meet the ground without harm, in
        /// metres per second downward.
        safe_touchdown_m_s: 3.0,
        /// Height of the balance point above the ground at rest, in metres.
        gear_height_m: 1.25,
        /// Width of the cabin, in metres.
        width_m: 1.5,
        /// Height from the skids to the top of the rotor, in metres.
        height_m: 3.3,
        /// Length from the nose to the end of the tail, in metres.
        length_m: 9.0,
        /// 1 when one stands near where players start, else 0.
        present: 1.0,
        /// The heaviest thing it lifts on its line, in kilograms.
        lifts_kg: 260.0,
    }
}

rule_struct! {
    /// A heavy helicopter on wheels, for lifting. The defaults are one with two turbines and
    /// four blades, for a crew of two and ten passengers.
    pub struct HeavyHelicopterRules under "heavy_helicopter" {
        /// Mass with a pilot and fuel, in kilograms.
        mass_kg: 7_600.0,
        /// Radius of the main rotor, in metres.
        rotor_radius_m: 8.2,
        /// Speed of the blade tips, in metres per second.
        tip_speed_m_s: 220.0,
        /// The most power the engines give at sea level, in watts.
        power_w: 2_700_000.0,
        /// The power it takes only to turn the blades, in watts.
        profile_power_w: 330_000.0,
        /// Drag area met nose first, in square metres.
        drag_area_m2: 3.2,
        /// Drag area met side on or from above, in square metres.
        side_drag_area_m2: 16.0,
        /// The speed held with the stick right forward, in metres per second.
        cruise_speed_m_s: 72.0,
        /// The climb or descent asked for by the collective, in metres per second.
        climb_speed_m_s: 7.0,
        /// The furthest it leans forward or back, in radians.
        max_tilt_rad: 0.3,
        /// How fast the pedals turn it in a hover, in radians per second.
        turn_rate_rad_s: 0.6,
        /// How long the rotor takes to come up to speed, in seconds.
        spin_up_s: 11.0,
        /// How long the rotor takes to stop, in seconds.
        run_down_s: 24.0,
        /// The fastest the wheels can meet the ground without harm, in metres per second
        /// downward.
        safe_touchdown_m_s: 3.6,
        /// Height of the balance point above the ground at rest, in metres.
        gear_height_m: 2.0,
        /// Width of the cabin, in metres.
        width_m: 2.4,
        /// Height from the wheels to the top of the rotor, in metres.
        height_m: 4.9,
        /// Length from the nose to the end of the tail, in metres.
        length_m: 15.6,
        /// The heaviest thing it lifts on its line, in kilograms.
        lifts_kg: 3_600.0,
    }
}

impl HeavyHelicopterRules {
    /// A heavy helicopter, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// More power, quicker turns and tougher wheels.
    pub fn arcade() -> Self {
        Self {
            power_w: 5_500_000.0,
            cruise_speed_m_s: 90.0,
            climb_speed_m_s: 12.0,
            max_tilt_rad: 0.45,
            turn_rate_rad_s: 1.1,
            spin_up_s: 3.0,
            safe_touchdown_m_s: 8.0,
            lifts_kg: 8_000.0,
            ..Self::default()
        }
    }

    /// It as something [`Helicopter`] can move.
    pub fn moving(&self) -> HelicopterRules {
        HelicopterRules {
            mass_kg: self.mass_kg,
            rotor_radius_m: self.rotor_radius_m,
            tip_speed_m_s: self.tip_speed_m_s,
            power_w: self.power_w,
            profile_power_w: self.profile_power_w,
            drag_area_m2: self.drag_area_m2,
            side_drag_area_m2: self.side_drag_area_m2,
            cruise_speed_m_s: self.cruise_speed_m_s,
            climb_speed_m_s: self.climb_speed_m_s,
            max_tilt_rad: self.max_tilt_rad,
            turn_rate_rad_s: self.turn_rate_rad_s,
            spin_up_s: self.spin_up_s,
            run_down_s: self.run_down_s,
            safe_touchdown_m_s: self.safe_touchdown_m_s,
            gear_height_m: self.gear_height_m,
            width_m: self.width_m,
            height_m: self.height_m,
            length_m: self.length_m,
            lifts_kg: self.lifts_kg,
            ..HelicopterRules::default()
        }
    }
}

/// Which helicopter it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum HelicopterMake {
    /// A light one on skids.
    #[default]
    Light,
    /// A heavy one on wheels.
    Heavy,
}

impl HelicopterRules {
    /// A light helicopter, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Much more power, quicker turns and tougher skids.
    pub fn arcade() -> Self {
        Self {
            power_w: 420_000.0,
            cruise_speed_m_s: 75.0,
            climb_speed_m_s: 12.0,
            max_tilt_rad: 0.5,
            steady_tilt_rad: 0.3,
            stops_tilt_rad: 0.6,
            max_bank_rad: 1.0,
            turn_rate_rad_s: 1.6,
            spin_up_s: 2.0,
            safe_touchdown_m_s: 8.0,
            ..Self::default()
        }
    }

    /// The height of the rotor above the balance point, in metres.
    pub fn rotor_above_m(&self) -> f64 {
        (self.height_m - self.gear_height_m).max(0.0)
    }

    /// The power it takes to pull with `thrust_n` newtons, in watts, going
    /// through the air at `level_m_s` along the ground and at `through_m_s`
    /// up through the rotor, with the rotor `rotor_m` metres over the ground
    /// in air of `density_kg_m3`.
    fn power_for(
        &self,
        thrust_n: f64,
        level_m_s: f64,
        through_m_s: f64,
        rotor_m: Option<f64>,
        density_kg_m3: f64,
    ) -> f64 {
        let radius = self.rotor_radius_m.max(0.5);
        let disc = std::f64::consts::PI * radius * radius;
        // The speed the rotor gives the air in a hover, and the lower one
        // it needs when it meets fresh air on the way (Glauert).
        let hover_2 = thrust_n.max(0.0) / (2.0 * density_kg_m3.max(0.05) * disc);
        let along_2 = level_m_s * level_m_s;
        let pushed = (-along_2 / 2.0 + (along_2 * along_2 / 4.0 + hover_2 * hover_2).sqrt())
            .max(0.0)
            .sqrt();
        // Near the ground the air has nowhere to go and holds the rotor up
        // (Cheeseman and Bennett). Speed blows that cushion away.
        let cushion = rotor_m.map_or(1.0, |rotor_m| {
            let height = rotor_m.max(radius * NEAREST_GROUND_SHARE);
            let share = (radius / (4.0 * height)).powi(2);
            1.0 - share / (1.0 + along_2 / hover_2.max(1.0))
        });
        let advance = level_m_s / self.tip_speed_m_s.max(1.0);
        thrust_n * (INDUCED_LOSS * pushed * cushion + through_m_s)
            + self.profile_power_w * (1.0 + PROFILE_GROWTH * advance * advance)
    }
}

/// What the pilot asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HelicopterControls {
    /// Stick forward (positive) or back, -1 to 1: how fast to go. Let go, it
    /// comes to a hover.
    pub forward: f64,
    /// Turn right (positive) or left, -1 to 1: with the pedals when slow, by
    /// banking when fast.
    pub turn: f64,
    /// Collective: climb (positive) or descend, -1 to 1. Zero holds the
    /// height.
    pub climb: f64,
    /// Whether the engine runs.
    pub engine: bool,
}

/// What happened during one step.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HelicopterReport {
    /// The power used, as a share of what the engine can give here. Above 1
    /// it could not do what was asked.
    pub power_share: f64,
    /// True when the skids were on the ground at the end of the step.
    pub on_ground: bool,
    /// The downward speed at which the skids met the ground during this
    /// step, in metres per second.
    pub touchdown_m_s: Option<f64>,
}

/// A helicopter in flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Helicopter {
    /// Where it is, how it moves and how it is turned. A nose-down pitch is
    /// negative.
    pub flyer: Flyer,
    /// How fast the rotor turns, as a share of its working speed, 0 to 1.
    pub rotor_share: f64,
    /// How fast the heading turns, in radians per second.
    pub turning_rad_s: f64,
}

impl Helicopter {
    /// One standing still with its rotor stopped.
    pub fn new(position: DVec3, heading_rad: f64) -> Self {
        Self {
            flyer: Flyer {
                position,
                velocity: DVec3::ZERO,
                heading_rad,
                pitch_rad: 0.0,
                bank_rad: 0.0,
            },
            rotor_share: 0.0,
            turning_rad_s: 0.0,
        }
    }

    /// Advances the flight by `dt_seconds` in the `air` around
    /// it.
    ///
    /// `ground_m` is the height at which the balance point rests when the
    /// skids are on whatever is under it, or `None` when that is not known.
    /// The helicopter cannot go below it.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &HelicopterRules,
        controls: &HelicopterControls,
        air: &Aloft,
        ground_m: Option<f64>,
    ) -> HelicopterReport {
        let (count, dt) = substeps(dt_seconds);
        let forward = control(controls.forward, -1.0, 1.0);
        let turn = control(controls.turn, -1.0, 1.0);
        let climb = control(controls.climb, -1.0, 1.0);
        let mass = rules.mass_kg.max(1.0);
        let weight = mass * air.gravity_m_s2;
        let mut report = HelicopterReport {
            on_ground: ground_m.is_some_and(|ground| self.flyer.position.y <= ground + 1e-3),
            ..HelicopterReport::default()
        };
        for _ in 0..count {
            let on_ground = report.on_ground;
            let density = air.density_kg_m3;
            let through_air = self.flyer.velocity - air.wind;
            self.turn_rotor(rules, controls.engine, on_ground, through_air.y, dt);

            let (_, top, _) = self.flyer.axes();
            let lifts = ((self.rotor_share - LIFTS_FROM_SHARE) / (1.0 - LIFTS_FROM_SHARE))
                .clamp(0.0, 1.0)
                .powi(2);
            // What the collective asks for: standing on its skids it is
            // light only when told to climb.
            let asked = if on_ground && climb <= 0.0 {
                0.0
            } else {
                let above = ground_m.map_or(f64::INFINITY, |ground| self.flyer.position.y - ground);
                let slowest = -(FLARE_M_S.0 + FLARE_M_S.1 * above.max(0.0));
                let sink = (climb * rules.climb_speed_m_s).max(slowest) - self.flyer.velocity.y;
                (mass * (air.gravity_m_s2 + CLIMB_HELD_PER_S * sink)).max(0.0) / top.y.max(0.3)
            }
            .min(weight * MOST_LOAD)
                * lifts;
            let level = through_air.x.hypot(through_air.z);
            let through = through_air.dot(top);
            let rotor_m =
                ground_m.map(|ground| self.flyer.position.y - ground + rules.height_m.max(0.0));
            let has = if controls.engine {
                rules.power_w * (density / EARTH_AIR_KG_M3).min(1.0)
            } else {
                0.0
            };
            let power = |thrust| rules.power_for(thrust, level, through, rotor_m, density);
            let needs = power(asked);
            let thrust = if needs <= has {
                asked
            } else {
                let (mut low, mut high) = (0.0, asked);
                for _ in 0..THRUST_TRIES {
                    let middle = 0.5 * (low + high);
                    if power(middle) <= has {
                        low = middle;
                    } else {
                        high = middle;
                    }
                }
                low
            };
            report.power_share = needs / rules.power_w.max(1.0);

            let mut force =
                top * thrust - DVec3::Y * weight + self.drag(rules, through_air, density);
            if on_ground {
                let carried = (-force.y).max(0.0);
                force.y = force.y.max(0.0);
                let level = DVec3::new(self.flyer.velocity.x, 0.0, self.flyer.velocity.z);
                let sliding = level.length();
                let grip = carried * SKID_GRIP;
                if sliding > grip / mass * dt {
                    force -= level * (grip / sliding);
                } else if force.x.hypot(force.z) <= grip {
                    force.x = 0.0;
                    force.z = 0.0;
                    self.flyer.velocity.x = 0.0;
                    self.flyer.velocity.z = 0.0;
                }
            }
            self.flyer.velocity += force * (dt / mass);
            self.flyer.position += self.flyer.velocity * dt;
            self.lean(rules, (forward, turn), on_ground, air.gravity_m_s2, dt);

            report.on_ground = false;
            if let Some(ground) = ground_m
                && self.flyer.position.y <= ground
            {
                if !on_ground && self.flyer.velocity.y < 0.0 {
                    let sink = -self.flyer.velocity.y;
                    report.touchdown_m_s =
                        Some(report.touchdown_m_s.map_or(sink, |before| before.max(sink)));
                }
                self.flyer.position.y = ground;
                self.flyer.velocity.y = self.flyer.velocity.y.max(0.0);
                report.on_ground = true;
            }
        }
        report
    }

    /// Has air that whirls round in a column, as in a waterspout, throw it about for
    /// `dt_seconds`. The wind of steady air it leans against and holds its place in; this takes
    /// hold of one side of the rotor and not of the other. From 11 m/s it is
    /// carried along, turned round against the clock, as such columns turn, and tipped over,
    /// more than its pilot can hold against, though they can still fly out of it.
    pub fn whirled(&mut self, dt_seconds: f64, whirl: DVec3) {
        let share = ((whirl.length() - WHIRLS_FROM_M_S) / WHIRLS_OVER_M_S).clamp(0.0, 1.0);
        // Anything that is not a number, or too weak, leaves it alone.
        if !(share > 0.0 && dt_seconds > 0.0) {
            return;
        }
        let flyer = &mut self.flyer;
        let past = whirl - flyer.velocity;
        flyer.velocity += past * (share * WHIRLED_PER_S * dt_seconds).min(1.0);
        let tips = share * TIPPED_RAD_S * dt_seconds;
        let way = past.normalize_or(DVec3::ZERO);
        let heading_rad = flyer.heading_rad;
        flyer.pitch_rad = (flyer.pitch_rad - way.dot(ahead(heading_rad)) * tips)
            .clamp(-TIPPED_MOST_RAD, TIPPED_MOST_RAD);
        flyer.bank_rad = (flyer.bank_rad + way.dot(right_of(heading_rad)) * tips)
            .clamp(-TIPPED_MOST_RAD, TIPPED_MOST_RAD);
        flyer.heading_rad = wrap_angle(heading_rad - share * SPUN_RAD_S * dt_seconds);
    }

    /// Brings the rotor up to speed or lets it run down. In a fall the air
    /// keeps it turning.
    fn turn_rotor(
        &mut self,
        rules: &HelicopterRules,
        engine: bool,
        on_ground: bool,
        climb_m_s: f64,
        dt: f64,
    ) {
        let kept = !on_ground && climb_m_s < -TURNED_BY_AIR_M_S;
        self.rotor_share += if engine {
            dt / rules.spin_up_s.max(0.1)
        } else if kept {
            0.0
        } else {
            -dt / rules.run_down_s.max(0.1)
        };
        self.rotor_share = self.rotor_share.clamp(0.0, 1.0);
    }

    /// The air's hold on the body, in newtons.
    fn drag(&self, rules: &HelicopterRules, through_air: DVec3, density_kg_m3: f64) -> DVec3 {
        let speed = through_air.length();
        let nose = ahead(self.flyer.heading_rad);
        let along = nose * through_air.dot(nose);
        let across = through_air - along;
        (along * rules.drag_area_m2 + across * rules.side_drag_area_m2)
            * (-0.5 * density_kg_m3 * speed)
    }

    /// Leans and turns it as the pilot asks.
    fn lean(
        &mut self,
        rules: &HelicopterRules,
        (forward, turn): (f64, f64),
        on_ground: bool,
        gravity_m_s2: f64,
        dt: f64,
    ) {
        let settle = (ATTITUDE_PER_S * dt).min(1.0);
        if on_ground {
            self.flyer.pitch_rad -= self.flyer.pitch_rad * settle;
            self.flyer.bank_rad -= self.flyer.bank_rad * settle;
            self.turning_rad_s = 0.0;
            return;
        }
        let going = self.flyer.velocity.dot(ahead(self.flyer.heading_rad));
        let drifting = self.flyer.velocity.dot(right_of(self.flyer.heading_rad));
        let wanted = if forward >= 0.0 {
            forward * rules.cruise_speed_m_s
        } else {
            forward * rules.back_speed_m_s
        };
        let most = if forward == 0.0 {
            rules.steady_tilt_rad
        } else {
            rules.max_tilt_rad
        };
        let most_up = if forward < 0.0 {
            rules.stops_tilt_rad.max(most)
        } else {
            most
        };
        let pitch = -((wanted - going) * LEAN_PER_M_S).clamp(-most_up, most);
        // Fast, it turns only as quickly as its bank carries it round.
        let steepest = rules.max_bank_rad.clamp(0.0, 1.4);
        let quickest = if going.abs() > 1.0 {
            (gravity_m_s2 * steepest.tan() / going.abs()).min(rules.turn_rate_rad_s)
        } else {
            rules.turn_rate_rad_s
        };
        let wanted_turn = turn * quickest;
        self.turning_rad_s += (wanted_turn - self.turning_rad_s) * (TURN_PER_S * dt).min(1.0);
        let steady = (drifting * LEAN_PER_M_S).clamp(-rules.steady_tilt_rad, rules.steady_tilt_rad);
        let bank = ((going * self.turning_rad_s / gravity_m_s2).atan() - steady)
            .clamp(-steepest, steepest);
        self.flyer.pitch_rad += (pitch - self.flyer.pitch_rad) * settle;
        self.flyer.bank_rad += (bank - self.flyer.bank_rad) * settle;
        self.flyer.heading_rad = wrap_angle(self.flyer.heading_rad + self.turning_rad_s * dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_nature::NatureRules;

    const DT: f64 = 1.0 / 60.0;
    const STILL: HelicopterControls = HelicopterControls {
        forward: 0.0,
        turn: 0.0,
        climb: 0.0,
        engine: true,
    };

    fn fly(
        craft: &mut Helicopter,
        rules: &HelicopterRules,
        controls: HelicopterControls,
        seconds: f64,
        ground: Option<f64>,
    ) -> HelicopterReport {
        let mut report = HelicopterReport::default();
        let mut touched = None;
        for _ in 0..(seconds / DT) as u32 {
            let air = NatureRules::default().aloft(DVec3::ZERO, craft.flyer.position.y);
            report = craft.step(DT, rules, &controls, &air, ground);
            touched = report.touchdown_m_s.or(touched);
        }
        report.touchdown_m_s = touched;
        report
    }

    fn aloft(height_m: f64) -> Helicopter {
        Helicopter {
            rotor_share: 1.0,
            ..Helicopter::new(DVec3::new(0.0, height_m, 0.0), 0.0)
        }
    }

    #[test]
    fn it_lifts_off_once_the_rotor_is_up_to_speed_and_hovers_with_hands_off() {
        let rules = HelicopterRules::realistic();
        let ground = Some(rules.gear_height_m);
        let mut craft = Helicopter::new(DVec3::new(0.0, rules.gear_height_m, 0.0), 0.0);
        let up = HelicopterControls {
            climb: 1.0,
            ..STILL
        };
        assert!(fly(&mut craft, &rules, up, 2.0, ground).on_ground);
        assert!(!fly(&mut craft, &rules, up, 14.0, ground).on_ground);
        assert!(craft.flyer.position.y > 20.0, "{craft:?}");
        fly(&mut craft, &rules, STILL, 5.0, ground);
        let before = craft.flyer.position;
        let report = fly(&mut craft, &rules, STILL, 20.0, ground);
        assert!(craft.flyer.position.distance(before) < 0.5, "{craft:?}");
        assert!((0.5..0.95).contains(&report.power_share), "{report:?}");
    }

    #[test]
    fn a_whirl_throws_it_about_and_lets_it_fly_out() {
        let rules = HelicopterRules::realistic();
        let whirled = |whirl: DVec3, controls: HelicopterControls| {
            let mut craft = aloft(80.0);
            for _ in 0..120 {
                let air = NatureRules::default().aloft(whirl, craft.flyer.position.y);
                craft.step(DT, &rules, &controls, &air, None);
                craft.whirled(DT, whirl);
            }
            craft
        };
        // What any gust does it holds its place in.
        let breeze = whirled(DVec3::new(8.0, 2.0, 0.0), STILL);
        assert!(breeze.flyer.heading_rad.abs() < 0.01, "{breeze:?}");
        let blown = whirled(DVec3::new(30.0, 15.0, 0.0), STILL);
        let flyer = blown.flyer;
        assert!(
            flyer.velocity.x > 8.0 && flyer.velocity.y > 1.0,
            "{flyer:?}"
        );
        assert!(
            flyer.bank_rad.abs() > 0.15 || flyer.pitch_rad.abs() > 0.15,
            "{flyer:?}"
        );
        assert!(flyer.heading_rad.abs() > 1.0, "{flyer:?}");
        // Out of it, it is steady again.
        let mut craft = blown;
        fly(&mut craft, &rules, STILL, 25.0, None);
        assert!(craft.flyer.velocity.length() < 1.0, "{craft:?}");
        assert!(craft.flyer.bank_rad.abs() < 0.05, "{craft:?}");
        craft.whirled(DT, DVec3::new(f64::NAN, 0.0, 0.0));
        assert!(craft.flyer.velocity.length() < 1.0, "{craft:?}");
    }

    #[test]
    fn a_heavy_one_hovers_with_a_van_under_it_and_not_with_twice_that() {
        let heavy = HeavyHelicopterRules::realistic();
        let holds = |load_kg| {
            let rules = HelicopterRules {
                mass_kg: heavy.mass_kg + load_kg,
                ..heavy.moving()
            };
            let mut craft = aloft(200.0);
            fly(&mut craft, &rules, STILL, 20.0, None);
            craft.flyer.position.y > 198.0
        };
        assert!(holds(0.0) && holds(heavy.lifts_kg));
        assert!(!holds(heavy.lifts_kg * 2.0));
    }

    #[test]
    fn it_comes_down_softly_and_stands() {
        let rules = HelicopterRules::realistic();
        let ground = Some(rules.gear_height_m);
        let mut craft = aloft(30.0);
        let down = HelicopterControls {
            climb: -1.0,
            ..STILL
        };
        let report = fly(&mut craft, &rules, down, 25.0, ground);
        assert!(report.on_ground);
        assert!(report.touchdown_m_s.unwrap() < rules.safe_touchdown_m_s);
        let stopped = fly(
            &mut craft,
            &rules,
            HelicopterControls::default(),
            20.0,
            ground,
        );
        assert!(stopped.on_ground);
        assert_eq!(craft.rotor_share, 0.0);
        assert_eq!(craft.flyer.velocity, DVec3::ZERO);
    }

    #[test]
    fn the_stick_forward_reaches_a_real_top_speed_without_sinking() {
        let rules = HelicopterRules::realistic();
        let mut craft = aloft(300.0);
        let ahead = HelicopterControls {
            forward: 1.0,
            ..STILL
        };
        fly(&mut craft, &rules, ahead, 90.0, None);
        let speed = -craft.flyer.velocity.z;
        assert!((44.0..56.0).contains(&speed), "{speed} m/s");
        assert!(craft.flyer.pitch_rad < -0.05, "{craft:?}");
        assert!((craft.flyer.position.y - 300.0).abs() < 12.0, "{craft:?}");
        // Let go, it comes to a hover.
        fly(&mut craft, &rules, STILL, 90.0, None);
        assert!(craft.flyer.velocity.length() < 0.5, "{craft:?}");
    }

    #[test]
    fn the_stick_back_stops_it_in_a_third_less_room_than_hands_off() {
        let rules = HelicopterRules::realistic();
        let along = |forward| HelicopterControls { forward, ..STILL };
        let mut craft = aloft(300.0);
        fly(&mut craft, &rules, along(1.0), 40.0, None);
        let stops_m = |forward| {
            let (mut craft, from) = (craft, craft.flyer.position);
            while craft.flyer.velocity.z < -1.0 {
                fly(&mut craft, &rules, along(forward), 0.1, None);
            }
            assert!((craft.flyer.position.y - from.y).abs() < 15.0, "{craft:?}");
            craft.flyer.position.distance(from)
        };
        let (let_go, pulled) = (stops_m(0.0), stops_m(-1.0));
        assert!((180.0..330.0).contains(&pulled), "{pulled} m");
        assert!(pulled < 0.67 * let_go, "{pulled} m, {let_go} m");
    }

    #[test]
    fn it_takes_less_power_on_the_move_and_near_the_ground() {
        let rules = HelicopterRules::realistic();
        let weight = rules.mass_kg * ow_nature::EARTH_GRAVITY_M_S2;
        let power = |level, rotor| rules.power_for(weight, level, 0.0, rotor, 1.2);
        assert!(power(25.0, None) < 0.7 * power(0.0, None));
        assert!(power(0.0, Some(3.3)) < 0.92 * power(0.0, None));
        assert!(power(0.0, Some(60.0)) > 0.99 * power(0.0, None));
    }

    #[test]
    fn too_heavy_to_hover_it_can_still_float_on_its_cushion() {
        let rules = HelicopterRules {
            mass_kg: 1_320.0,
            power_w: 148_000.0,
            ..HelicopterRules::realistic()
        };
        let ground = Some(rules.gear_height_m);
        let mut craft = aloft(rules.gear_height_m + 40.0);
        fly(&mut craft, &rules, STILL, 60.0, ground);
        let above = craft.flyer.position.y - rules.gear_height_m;
        assert!((0.2..8.0).contains(&above), "{above} m up");
    }

    #[test]
    fn with_no_engine_the_air_keeps_the_rotor_turning_on_the_way_down() {
        let rules = HelicopterRules::realistic();
        let mut craft = aloft(500.0);
        let dead = HelicopterControls {
            engine: false,
            climb: 0.0,
            ..STILL
        };
        fly(&mut craft, &rules, dead, 25.0, None);
        let sink = -craft.flyer.velocity.y;
        assert!((7.0..18.0).contains(&sink), "{sink} m/s");
        assert!(craft.rotor_share > 0.7, "{craft:?}");
    }

    #[test]
    fn it_turns_on_the_spot_and_banks_into_a_fast_turn() {
        let rules = HelicopterRules::realistic();
        let mut craft = aloft(100.0);
        let right = HelicopterControls { turn: 1.0, ..STILL };
        fly(&mut craft, &rules, right, 2.0, None);
        assert!((0.8..1.9).contains(&craft.flyer.heading_rad), "{craft:?}");
        assert!(craft.flyer.position.x.hypot(craft.flyer.position.z) < 1.0);

        let mut fast = aloft(100.0);
        fast.flyer.velocity = DVec3::new(0.0, 0.0, -40.0);
        let round = HelicopterControls {
            forward: 1.0,
            turn: 1.0,
            ..STILL
        };
        fly(&mut fast, &rules, round, 4.0, None);
        assert!(fast.flyer.bank_rad > 0.4, "{fast:?}");
        let course = fast.flyer.velocity.x.atan2(-fast.flyer.velocity.z);
        assert!(course > 0.3, "{course} {fast:?}");
    }

    #[test]
    fn odd_numbers_do_no_harm() {
        let mut craft = aloft(50.0);
        let odd = HelicopterControls {
            forward: f64::NAN,
            turn: f64::INFINITY,
            climb: f64::NAN,
            engine: true,
        };
        let air = Aloft::on_earth(DVec3::ZERO, EARTH_AIR_KG_M3);
        craft.step(f64::NAN, &HelicopterRules::default(), &odd, &air, None);
        craft.step(1.0, &HelicopterRules::default(), &odd, &air, None);
        assert!(craft.flyer.position.is_finite());
    }
}
