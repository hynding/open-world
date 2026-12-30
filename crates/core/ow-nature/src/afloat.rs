//! How loose things float, drift and sink, and how the wind takes them.
//!
//! A thing is taken as a box of eight parts. Each part is lifted by the water it takes the
//! place of and held back by the water it moves through, at its own place, so that a crate
//! rights itself, a plank lies flat and a car whose front is full of water goes down by the
//! nose.

use crate::NatureRules;
use ow_math::{DQuat, DVec3};
use ow_rules::rule_struct;

/// How many parts a thing is taken as.
const PARTS: usize = 8;
/// How quickly water that a thing moves through slowly brings it to its own speed, per
/// second, for a thing that weighs as much as the water it takes the place of.
const STICKS_PER_S: f64 = 0.8;
/// The most of its speed through the water or the air that a thing loses in one step.
const LOSES_MOST: f64 = 0.4;
/// How much of what a car keeps dry fills up before it goes down.
const SINKS_WHEN_FULL: f64 = 0.8;
/// How deep a car lies for the water to come in as fast as it does, as a share of its height.
const COMES_IN_AT: f64 = 0.15;
/// How long water takes to run out of a full car that stands clear of it, in seconds.
const RUNS_OUT_S: f64 = 20.0;
/// How much sooner a wreck goes down than a sound car.
const WRECK_SOONER: f64 = 4.0;

rule_struct! {
    /// How things that are loose in the water behave.
    pub struct AfloatRules under "afloat" {
        /// 1 for loose things and cars to be moved by the water and the wind, 0 for not.
        enabled: 1.0 => (0.0, 1.0),
        /// How long a sound car floats before it goes down, in seconds. Real ones float for
        /// half a minute to two minutes.
        car_floats_s: 60.0 => (0.0, 1.0e6),
        /// How hard water and air hold back a blunt thing: its drag coefficient.
        drag: 1.05 => (0.0, 10.0),
        /// The share of the wind's speed that the top of the water runs at.
        wind_drift: 0.03 => (0.0, 1.0),
    }
}

/// A loose thing as the water sees it. Its own axes are X to its right, Y up and -Z ahead.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loose {
    /// Half its size along its own axes, in metres.
    pub half_m: DVec3,
    /// Where its middle is from where it balances, along its own axes, in metres.
    pub middle_m: DVec3,
    /// What it weighs in kilograms.
    pub mass_kg: f64,
    /// How much water its front half and its back half take the place of when they are
    /// under, in cubic metres.
    pub takes_m3: [f64; 2],
}

/// How a loose thing moves, in a frame with Y up and its zero where the thing balances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moves {
    /// How it is turned, from its own axes to the frame's.
    pub turn: DQuat,
    /// How it goes, in metres per second.
    pub velocity: DVec3,
    /// How it spins, in radians per second.
    pub spin: DVec3,
}

/// The water a loose thing is in, in the same frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Water {
    /// How far the surface is above where the thing balances, in metres.
    pub surface_m: f64,
    /// How the water runs, in metres per second.
    pub runs: DVec3,
}

/// What the water does to a loose thing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Afloat {
    /// Forces in newtons, each with where it acts from where the thing balances, in metres.
    pub pushes: [(DVec3, DVec3); PARTS],
    /// How much of the thing is under water, 0 to 1.
    pub under: f64,
}

impl Loose {
    /// The area it turns to something that comes `along`, a direction in its own axes, in
    /// square metres.
    fn faces_m2(&self, along: DVec3) -> f64 {
        let half = self.half_m;
        4.0 * (along.x.abs() * half.y * half.z
            + along.y.abs() * half.x * half.z
            + along.z.abs() * half.x * half.y)
    }

    /// The force of something that flows past a share of it, in newtons. `past` is how that
    /// goes as the thing sees it, in metres per second, and `density_kg_m3` how thick it is.
    fn drag(
        &self,
        turn: &DQuat,
        past: DVec3,
        density_kg_m3: f64,
        share: f64,
        rules: &AfloatRules,
        dt: f64,
    ) -> DVec3 {
        let speed = past.length();
        if speed <= 1e-9 || share <= 0.0 || dt <= 0.0 {
            return DVec3::ZERO;
        }
        let own = turn.inverse().rotate(past / speed);
        let push = 0.5 * density_kg_m3 * rules.drag * self.faces_m2(own) * speed * speed * share;
        let most = LOSES_MOST * self.mass_kg * share * speed / dt;
        past * (push.min(most) / speed)
    }

    /// What the wind does to as much of it as is out of the water, in newtons at where it
    /// balances. `wind` is in metres per second and `density_kg_m3` how thick the air is.
    pub fn blown(
        &self,
        moves: &Moves,
        wind: DVec3,
        density_kg_m3: f64,
        out: f64,
        rules: &AfloatRules,
        dt: f64,
    ) -> DVec3 {
        let past = wind - moves.velocity;
        self.drag(&moves.turn, past, density_kg_m3, out, rules, dt)
    }

    /// What the water does to it in a step of `dt` seconds.
    pub fn floats(
        &self,
        moves: &Moves,
        water: &Water,
        nature: &NatureRules,
        rules: &AfloatRules,
        dt: f64,
    ) -> Afloat {
        let up = moves.turn.inverse().rotate(DVec3::Y);
        let half = self.half_m * 0.5;
        let gravity = nature.gravity_m_s2;
        let takes_m3 = self.takes_m3[0].max(0.0) + self.takes_m3[1].max(0.0);
        // Something thin that weighs little would be thrown out of the water by a step.
        let light = nature.water_density_kg_m3 * takes_m3 / self.mass_kg.max(1e-6);
        let tall_m = 2.0
            * (up.x.abs() * half.x + up.y.abs() * half.y + up.z.abs() * half.z)
                .max(gravity * light * dt * dt);
        let mut under = 0.0;
        let pushes = std::array::from_fn(|part| {
            let side = |bit: usize| if part >> bit & 1 == 0 { -1.0 } else { 1.0 };
            let own =
                self.middle_m + DVec3::new(side(0) * half.x, side(1) * half.y, side(2) * half.z);
            let at = moves.turn.rotate(own);
            let share = ((water.surface_m - at.y) / tall_m.max(1e-9) + 0.5).clamp(0.0, 1.0);
            if share <= 0.0 {
                return (at, DVec3::ZERO);
            }
            under += share / PARTS as f64;
            let takes = self.takes_m3[part >> 2 & 1].max(0.0) / (PARTS as f64 * 0.5);
            let lift = nature.water_density_kg_m3 * gravity * takes * share;
            let past = water.runs - (moves.velocity + moves.spin.cross(at));
            let part_share = share / PARTS as f64;
            let sticks = past * (STICKS_PER_S * self.mass_kg * part_share);
            let held = self.drag(
                &moves.turn,
                past,
                nature.water_density_kg_m3,
                part_share,
                rules,
                dt,
            );
            (at, DVec3::Y * lift + held + sticks)
        });
        Afloat { pushes, under }
    }
}

impl AfloatRules {
    /// How full of water a car is after `dt` seconds, 0 to 1, when it was `full` and has
    /// `under` of itself in the water, 0 to 1. A car that has only `sound` of its strength
    /// left, 0 to 1, fills sooner.
    pub fn car_fills(&self, full: f64, under: f64, sound: f64, dt: f64) -> f64 {
        let full = full.clamp(0.0, 1.0);
        if under <= 0.0 {
            return (full - dt / RUNS_OUT_S).max(0.0);
        }
        let sooner = 1.0 + (WRECK_SOONER - 1.0) * (1.0 - sound.clamp(0.0, 1.0));
        let whole_s = self.car_floats_s.max(0.1) / SINKS_WHEN_FULL;
        (full + dt / whole_s * sooner * (under / COMES_IN_AT).min(1.0)).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Lets a cube of one metre go at a height over calm water and gives where its middle
    /// is and how fast it goes after some seconds.
    fn drop_cube(density: f64, nature: &NatureRules, seconds: f64) -> (f64, f64) {
        let cube = Loose {
            half_m: DVec3::splat(0.5),
            middle_m: DVec3::ZERO,
            mass_kg: density,
            takes_m3: [0.5, 0.5],
        };
        let (mut y, mut vy) = (1.0, 0.0);
        for _ in 0..(seconds / DT) as usize {
            let moves = Moves {
                turn: DQuat::IDENTITY,
                velocity: DVec3::new(0.0, vy, 0.0),
                spin: DVec3::ZERO,
            };
            let water = Water {
                surface_m: -y,
                runs: DVec3::ZERO,
            };
            let felt = cube.floats(&moves, &water, nature, &AfloatRules::default(), DT);
            let lift: f64 = felt.pushes.iter().map(|(_, force)| force.y).sum();
            vy += (lift / cube.mass_kg - nature.gravity_m_s2) * DT;
            y += vy * DT;
        }
        (y, vy)
    }

    #[test]
    fn wood_floats_half_out_and_stone_goes_down() {
        let earth = NatureRules::default();
        let (y, vy) = drop_cube(512.5, &earth, 20.0);
        assert!(y.abs() < 0.03 && vy.abs() < 0.05, "{y} {vy}");
        let (y, vy) = drop_cube(2_400.0, &earth, 5.0);
        assert!(y < -5.0, "{y}");
        // It no longer gains speed: the water holds it back.
        assert!((-6.0..-1.0).contains(&vy), "{vy}");
    }

    #[test]
    fn how_deep_it_floats_does_not_follow_from_gravity_but_from_the_water() {
        let moon = NatureRules {
            gravity_m_s2: 1.62,
            ..NatureRules::default()
        };
        assert!(drop_cube(512.5, &moon, 60.0).0.abs() < 0.05);
        let brine = NatureRules {
            water_density_kg_m3: 5_000.0,
            ..NatureRules::default()
        };
        assert!(drop_cube(2_400.0, &brine, 20.0).0 > -0.1);
    }

    #[test]
    fn nothing_is_thrown_out_of_the_water_however_thin_and_heavy_the_world() {
        let nature = NatureRules {
            gravity_m_s2: 40.0,
            water_density_kg_m3: 5_000.0,
            ..NatureRules::default()
        };
        let sheet = Loose {
            half_m: DVec3::new(0.5, 0.005, 0.5),
            middle_m: DVec3::ZERO,
            mass_kg: 3.0,
            takes_m3: [0.005, 0.005],
        };
        let (mut y, mut vy) = (0.0_f64, 0.0_f64);
        for _ in 0..3_000 {
            let moves = Moves {
                turn: DQuat::IDENTITY,
                velocity: DVec3::new(0.0, vy, 0.0),
                spin: DVec3::ZERO,
            };
            let water = Water {
                surface_m: -y,
                runs: DVec3::ZERO,
            };
            let felt = sheet.floats(&moves, &water, &nature, &AfloatRules::default(), DT);
            let lift: f64 = felt.pushes.iter().map(|(_, force)| force.y).sum();
            vy += (lift / sheet.mass_kg - nature.gravity_m_s2) * DT;
            y += vy * DT;
            assert!(y.abs() < 1.2 && vy.abs() < 8.0, "{y} {vy}");
        }
        assert!(vy.abs() < 0.1, "{vy}");
    }

    #[test]
    fn a_tilted_crate_is_turned_back_and_a_current_takes_it_along() {
        let crate_ = Loose {
            half_m: DVec3::new(0.6, 0.2, 0.6),
            middle_m: DVec3::ZERO,
            mass_kg: 100.0,
            takes_m3: [0.288, 0.288],
        };
        let moves = Moves {
            turn: DQuat::from_rotation_z(0.3),
            velocity: DVec3::ZERO,
            spin: DVec3::ZERO,
        };
        let water = Water {
            surface_m: 0.0,
            runs: DVec3::new(2.0, 0.0, 0.0),
        };
        let nature = NatureRules::default();
        let rules = AfloatRules::default();
        let still = Water {
            runs: DVec3::ZERO,
            ..water
        };
        let felt = crate_.floats(&moves, &still, &nature, &rules, DT);
        let turning: DVec3 = felt
            .pushes
            .iter()
            .fold(DVec3::ZERO, |sum, (at, force)| sum + at.cross(*force));
        assert!(turning.z < -10.0, "{turning:?}");
        let felt = crate_.floats(&moves, &water, &nature, &rules, DT);
        assert!(felt.pushes.iter().map(|(_, force)| force.x).sum::<f64>() > 50.0);
        // The wind on the Moon moves nothing.
        let wind = DVec3::new(10.0, 0.0, 0.0);
        assert_eq!(crate_.blown(&moves, wind, 0.0, 1.0, &rules, DT).x, 0.0);
        assert!(crate_.blown(&moves, wind, 1.2, 1.0, &rules, DT).x > 10.0);
    }

    #[test]
    fn a_car_fills_in_its_time_a_wreck_sooner_and_it_runs_out_again() {
        let rules = AfloatRules::default();
        let after = |sound: f64, seconds: f64| {
            (0..(seconds / DT) as usize).fold(0.0, |full, _| rules.car_fills(full, 0.3, sound, DT))
        };
        assert!((after(1.0, rules.car_floats_s) - SINKS_WHEN_FULL).abs() < 0.01);
        assert!(after(0.0, 20.0) > 0.99);
        assert_eq!(rules.car_fills(0.5, 0.0, 1.0, RUNS_OUT_S), 0.0);
    }
}
