//! The numbers that shape how a person moves.

use ow_nature::{NatureRules, SEA_WATER_KG_M3};
use ow_rules::rule_struct;

rule_struct! {
    /// How a person moves. The defaults are an ordinary fit adult; the
    /// arcade preset is quicker and more forgiving.
    pub struct CharacterRules under "character" {
        /// Standing height in metres.
        height_m: 1.8,
        /// Half the width of the body in metres.
        radius_m: 0.3,
        /// Height of the eyes above the feet in metres.
        eye_height_m: 1.7,
        /// Walking speed in metres per second.
        walk_speed_m_s: 1.4,
        /// Running speed in metres per second.
        run_speed_m_s: 3.6,
        /// Sprinting speed in metres per second.
        sprint_speed_m_s: 7.0,
        /// How far up from the feet someone who keeps low reaches, in metres.
        crouch_height_m: 1.15,
        /// Speed of someone crouched, in metres per second.
        crouch_speed_m_s: 1.3,
        /// The least speed that crouching turns into a slide, in metres per second.
        slide_from_m_s: 5.5,
        /// The fastest anybody slides, in metres per second.
        slide_most_m_s: 9.0,
        /// How strongly the ground slows a slide, as a share of the weight on it.
        slide_friction: 0.55,
        /// The slowest landing that is rolled out of, in metres per second.
        roll_from_m_s: 4.5,
        /// How much faster a landing does no harm to someone who rolls, in metres
        /// per second.
        roll_saves_m_s: 2.5,
        /// How long a roll takes, in seconds.
        roll_s: 0.75,
        /// How quickly speed changes on the ground, in metres per second squared.
        ground_acceleration_m_s2: 14.0,
        /// How hard what someone stands on, such as the roof of a car, may speed
        /// up, slow down or turn before their feet slip, in metres per second
        /// squared.
        grip_m_s2: 5.0,
        /// How quickly speed changes in the air, in metres per second squared.
        air_acceleration_m_s2: 1.5,
        /// How high a standing jump lifts the feet, in metres.
        jump_height_m: 0.45,
        /// The pull of gravity in metres per second squared.
        gravity_m_s2: 9.806_65,
        /// The tallest step climbed without jumping, in metres.
        step_height_m: 0.4,
        /// The tallest thing climbed by its edge with both hands, in metres
        /// over the feet.
        climb_height_m: 2.3,
        /// The tallest thing vaulted over in one move, in metres.
        vault_height_m: 1.15,
        /// How fast someone climbs up to an edge, in metres per second.
        climb_speed_m_s: 1.7,
        /// How fast someone goes up and down a ladder, in metres per second.
        ladder_speed_m_s: 1.1,
        /// How far away something is that can be climbed, in metres.
        climb_reach_m: 0.6,
        /// The seconds of sprinting that a metre of climbing takes out of
        /// someone. Vaulting takes nothing.
        climb_stamina_s_per_m: 1.0,
        /// How far under an edge the feet are of someone who hangs from it, in metres.
        hang_m: 2.1,
        /// How fast someone who hangs goes along an edge, in metres per second.
        shimmy_speed_m_s: 0.7,
        /// Seconds of stamina that a second of hanging takes.
        hang_stamina_per_s: 0.25,
        /// How far to the side someone who hangs leaps to another edge, in metres.
        /// With 0 nobody leaps.
        leap_m: 2.2,
        /// How far behind them an edge is that they turn round and leap to, in metres
        /// from wall to wall.
        leap_back_m: 2.8,
        /// How far up someone who hangs leaps to an edge over them, in metres.
        leap_up_m: 0.9,
        /// Seconds of stamina that a leap takes.
        leap_stamina_s: 1.5,
        /// How far away a wall is that someone who crouches gets behind, in metres.
        /// With 0 nobody does.
        cover_reach_m: 0.6,
        /// The steepest slope that can be walked up, in radians.
        max_slope_rad: 0.87,
        /// How far the ground may drop under the feet in one step before the
        /// character is falling rather than walking, in metres.
        ground_snap_m: 0.35,
        /// The fastest landing that does no harm, in metres per second.
        safe_landing_speed_m_s: 6.5,
        /// Health lost per metre per second of landing speed above the safe speed.
        fall_damage_per_m_s: 9.0,
        /// The same for flying into a wall: whoever flies puts their arms and feet out before
        /// them, and falls from there.
        wall_damage_per_m_s: 3.5,
        /// The depth of water at which wading turns into swimming, in metres.
        swim_depth_m: 1.3,
        /// The depth of water shallow enough to stand up from swimming, in metres.
        stand_depth_m: 1.1,
        /// How much wading waist-deep slows a walk, 0 for not at all to 1 for a standstill.
        wading_drag: 0.6,
        /// Swimming speed in metres per second.
        swim_speed_m_s: 0.9,
        /// Fast swimming speed in metres per second.
        swim_sprint_speed_m_s: 1.7,
        /// How quickly speed changes in water, in metres per second squared.
        swim_acceleration_m_s2: 2.5,
        /// The body's average density in kilograms per cubic metre. Sea
        /// water is 1025, so a little less than that floats with the head out.
        body_density_kg_m3: 945.0,
        /// How strongly water resists moving up and down, per second.
        water_drag_per_s: 4.0,
        /// How fast a swimmer goes down or up under water, in metres per second.
        dive_speed_m_s: 0.9,
        /// How long a breath lasts under water, in seconds.
        breath_s: 45.0,
        /// Seconds of breath won back per second with the head out.
        breath_recovery: 6.0,
        /// Health lost per second under water with no breath left.
        drowning_per_s: 12.0,
        /// The most stamina, in seconds of sprinting.
        stamina_s: 20.0,
        /// The stamina needed to sprint again after running out, in seconds.
        second_wind_s: 3.0,
        /// Seconds of stamina won back per second of not sprinting.
        stamina_recovery: 0.5,
        /// The most health.
        health: 100.0,
    }
}

impl CharacterRules {
    /// An ordinary fit adult, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Quicker, springier and harder to hurt.
    pub fn arcade() -> Self {
        Self {
            run_speed_m_s: 5.0,
            sprint_speed_m_s: 10.0,
            crouch_speed_m_s: 2.2,
            slide_from_m_s: 7.0,
            slide_most_m_s: 14.0,
            slide_friction: 0.4,
            roll_saves_m_s: 6.0,
            shimmy_speed_m_s: 1.4,
            leap_m: 3.2,
            leap_back_m: 4.5,
            leap_up_m: 1.4,
            ground_acceleration_m_s2: 30.0,
            air_acceleration_m_s2: 8.0,
            jump_height_m: 1.2,
            safe_landing_speed_m_s: 14.0,
            fall_damage_per_m_s: 3.0,
            wall_damage_per_m_s: 1.5,
            swim_speed_m_s: 1.6,
            swim_sprint_speed_m_s: 3.0,
            dive_speed_m_s: 2.0,
            breath_s: 600.0,
            drowning_per_s: 4.0,
            stamina_s: 120.0,
            stamina_recovery: 2.0,
            ..Self::default()
        }
    }

    /// The same person going at a share of their usual speed, 0 to 1, as
    /// someone who limps does.
    pub fn at_pace(&self, share: f64) -> Self {
        let share = share.clamp(0.0, 1.0);
        Self {
            walk_speed_m_s: self.walk_speed_m_s * share,
            run_speed_m_s: self.run_speed_m_s * share,
            sprint_speed_m_s: self.sprint_speed_m_s * share,
            crouch_speed_m_s: self.crouch_speed_m_s * share,
            swim_speed_m_s: self.swim_speed_m_s * share,
            swim_sprint_speed_m_s: self.swim_sprint_speed_m_s * share,
            ..*self
        }
    }

    /// The same person in a world like this. Their legs throw them up as fast as ever, so
    /// that they jump higher where gravity is less; their feet hold less well where they
    /// weigh less or the ground is smooth; and they float higher in heavier water.
    #[must_use]
    pub fn in_world(&self, nature: &NatureRules) -> Self {
        let pull = nature.pull_share();
        let holds = nature.grip * pull.min(1.0);
        Self {
            gravity_m_s2: self.gravity_m_s2 * pull,
            jump_height_m: self.jump_height_m / pull,
            ground_acceleration_m_s2: self.ground_acceleration_m_s2 * holds,
            body_density_kg_m3: self.body_density_kg_m3
                * (SEA_WATER_KG_M3 / nature.water_density_kg_m3),
            ..*self
        }
    }

    /// The upward speed at the start of a jump, in metres per second.
    pub fn jump_speed_m_s(&self) -> f64 {
        (2.0 * self.gravity_m_s2 * self.jump_height_m.max(0.0)).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_rules::RuleSet;

    #[test]
    fn presets_differ_and_rules_override_them() {
        let real = CharacterRules::realistic();
        let mut arcade = CharacterRules::arcade();
        assert!(arcade.sprint_speed_m_s > real.sprint_speed_m_s);
        assert!(arcade.jump_speed_m_s() > real.jump_speed_m_s());
        arcade
            .apply(&RuleSet::parse("character.jump_height_m 3").unwrap())
            .unwrap();
        assert_eq!(arcade.jump_height_m, 3.0);
        assert!(
            arcade
                .apply(&RuleSet::parse("character.jmp 3").unwrap())
                .is_err()
        );
    }

    #[test]
    fn a_standing_jump_reaches_its_height() {
        let rules = CharacterRules::realistic();
        let v = rules.jump_speed_m_s();
        assert!((v * v / (2.0 * rules.gravity_m_s2) - rules.jump_height_m).abs() < 1e-9);
    }

    #[test]
    fn on_the_moon_a_jump_starts_as_fast_and_goes_six_times_as_high() {
        let earth = CharacterRules::realistic();
        assert_eq!(earth.in_world(&NatureRules::default()), earth);
        let moon = earth.in_world(&NatureRules {
            gravity_m_s2: 1.62,
            ..NatureRules::default()
        });
        assert!((moon.jump_speed_m_s() - earth.jump_speed_m_s()).abs() < 1e-9);
        assert!((moon.jump_height_m / earth.jump_height_m - 6.05).abs() < 0.01);
    }
}
