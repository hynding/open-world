//! Animals on the ground: grazing, ambling, and bolting from trouble.

use crate::group::{Animal, Group, flat};
use ow_math::{DVec3, SeededRng, wrap_angle};

/// How far from where its group is an animal picks its next spot, in
/// metres.
const SPREAD_M: f64 = 14.0;
/// How near its spot an animal stops, in metres.
const THERE_M: f64 = 0.6;
/// The shortest and longest it stands at a spot, in seconds.
const STANDS_S: (f64, f64) = (4.0, 16.0);
/// How quickly it gains and loses speed, in metres per second squared.
const GAINS_M_S2: f64 = 7.0;
/// How quickly it turns, in radians per second.
const TURNS_RAD_S: f64 = 4.0;
/// How near another one of its group it lets itself come, in metres.
const APART_M: f64 = 1.6;

/// The compass direction of a way over the ground, in radians.
fn bearing(way: DVec3) -> f64 {
    way.x.atan2(-way.z)
}

fn spot_near(centre: DVec3, rng: &mut SeededRng) -> DVec3 {
    let around = rng.range(0.0, std::f64::consts::TAU);
    let far = SPREAD_M * rng.next_f64().sqrt();
    centre + DVec3::new(around.sin(), 0.0, -around.cos()) * far
}

impl Animal {
    /// One step over the ground at up to the speeds of its kind: `walk` and
    /// `run`, in metres per second.
    fn go(&mut self, dt: f64, walk: f64, run: f64, centre: DVec3, rng: &mut SeededRng) {
        let (way, wanted) = if self.fright_s > 0.0 {
            self.fright_s -= dt;
            self.rest_s = 0.0;
            self.spot = None;
            (self.away, run)
        } else if self.rest_s > 0.0 {
            self.rest_s -= dt;
            (DVec3::ZERO, 0.0)
        } else {
            let spot = *self.spot.get_or_insert_with(|| spot_near(centre, rng));
            let to_go = flat(spot - self.position);
            if to_go.length() <= THERE_M {
                self.spot = None;
                self.rest_s = rng.range(STANDS_S.0, STANDS_S.1);
                (DVec3::ZERO, 0.0)
            } else {
                (to_go, walk)
            }
        };
        let speed = flat(self.velocity).length();
        let change = (wanted - speed).clamp(-GAINS_M_S2 * dt, GAINS_M_S2 * dt);
        let speed = (speed + change).max(0.0);
        if way != DVec3::ZERO {
            let turn = wrap_angle(bearing(way) - self.facing_rad);
            self.facing_rad += turn.clamp(-TURNS_RAD_S * dt, TURNS_RAD_S * dt);
        }
        self.velocity = DVec3::new(self.facing_rad.sin(), 0.0, -self.facing_rad.cos()) * speed;
        self.position += self.velocity * dt;
        self.position.y = 0.0;
    }
}

impl Group {
    /// Moves a group of animals that walk for `dt` seconds.
    pub(crate) fn step_on_foot(&mut self, dt: f64) {
        let (walk, run) = (self.species.cruise_m_s(), self.species.run_m_s());
        let bolting = self.animals.iter().any(|animal| animal.fright_s > 0.0);
        if bolting {
            // They gather again where they have run to.
            let count = self.animals.len().max(1) as f64;
            let sum = self
                .animals
                .iter()
                .fold(DVec3::ZERO, |sum, animal| sum + animal.position);
            self.centre = flat(sum / count);
            self.bound_for = self.centre;
        }
        let centre = self.centre;
        for animal in &mut self.animals {
            animal.go(dt, walk, run, centre, &mut self.rng);
        }
        // They give each other room.
        for index in 1..self.animals.len() {
            let (before, rest) = self.animals.split_at_mut(index);
            let Some(animal) = rest.first_mut() else {
                continue;
            };
            for other in before {
                let away = flat(animal.position - other.position);
                let too_close = APART_M - away.length();
                if too_close > 0.0 {
                    let push = away.normalize_or(DVec3::X) * (too_close * dt.min(0.5));
                    animal.position += push;
                    other.position -= push;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Species;

    fn herd(seconds: f64) -> Group {
        let mut group = Group::new(Species::Deer, 8);
        for _ in 0..(seconds * 60.0) as u32 {
            group.step(1.0 / 60.0, DVec3::ZERO);
        }
        group
    }

    #[test]
    fn a_herd_grazes_about_its_range_and_stands_much_of_the_time() {
        let mut group = Group::new(Species::Deer, 8);
        let (mut stood, mut moved) = (0_u32, 0_u32);
        for _ in 0..(240 * 60) {
            group.step(1.0 / 60.0, DVec3::ZERO);
            for animal in &group.animals {
                let speed = animal.velocity.length();
                assert!(speed <= Species::Deer.cruise_m_s() + 1e-6);
                assert_eq!(animal.position.y, 0.0);
                if speed < 0.05 {
                    stood += 1;
                } else {
                    moved += 1;
                }
            }
        }
        assert!(stood > 1_000 && moved > 1_000, "{stood} {moved}");
        for animal in &group.animals {
            let far = flat(animal.position).length();
            assert!(far < Species::Deer.range_m() + SPREAD_M * 2.0, "{far}");
        }
    }

    #[test]
    fn a_herd_bolts_from_someone_near_and_settles_again() {
        let mut group = herd(20.0);
        let trouble = group.animals[0].position + DVec3::new(6.0, 0.0, 0.0);
        let before = flat(group.animals[0].position - trouble).length();
        assert!(group.alarm(trouble, 40.0) >= 1);
        for _ in 0..(5 * 60) {
            group.step(1.0 / 60.0, DVec3::ZERO);
        }
        let after = flat(group.animals[0].position - trouble).length();
        assert!(after > before + 30.0, "{before} to {after}");
        for _ in 0..(20 * 60) {
            group.step(1.0 / 60.0, DVec3::ZERO);
        }
        assert!(
            group
                .animals
                .iter()
                .all(|animal| animal.velocity.length() <= Species::Deer.cruise_m_s() + 1e-6)
        );
    }
}
