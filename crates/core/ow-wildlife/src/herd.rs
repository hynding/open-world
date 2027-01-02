//! Animals on the ground: grazing, ambling, and bolting from trouble.

use crate::group::{Animal, Group, flat};
use ow_math::{DVec3, SeededRng, wrap_angle};

/// How near its spot an animal stops, in metres.
const THERE_M: f64 = 0.6;
/// The shortest and longest it stands at a spot, in seconds.
const STANDS_S: (f64, f64) = (4.0, 16.0);
/// How long it stands on its way to a neighbour's ground, as a share of that.
const STRAY_LINGERS: f64 = 0.1;
/// How quickly it gains and loses speed, in metres per second squared.
const GAINS_M_S2: f64 = 7.0;
/// How quickly it turns, in radians per second.
const TURNS_RAD_S: f64 = 4.0;

/// How long one runs after another animal before it gives up, in seconds, how much of its
/// speed it runs at, and how long it stands and how long it is before it tries again, in
/// seconds. What it runs after gets away.
const HUNTS_S: f64 = 7.0;
const HUNTS_SHARE: f64 = 0.72;
const PANTS_S: f64 = 5.0;
const SPENT_S: f64 = 75.0;
/// How much of its speed one goes off at whose time is over.
const TROTS_SHARE: f64 = 0.28;
/// How near what it runs after gets to safety, in metres.
const LOST_M: f64 = 1.6;

/// The compass direction of a way over the ground, in radians.
fn bearing(way: DVec3) -> f64 {
    way.x.atan2(-way.z)
}

/// Somewhere to go to within `spread_m` metres of the middle of the group.
fn spot_near(centre: DVec3, spread_m: f64, rng: &mut SeededRng) -> DVec3 {
    let around = rng.range(0.0, std::f64::consts::TAU);
    let far = spread_m * rng.next_f64().sqrt();
    centre + DVec3::new(around.sin(), 0.0, -around.cos()) * far
}

impl Animal {
    /// Has it run after something at `at`, in the group's axes, unless it is out of breath
    /// or frightened itself. Returns whether it has just begun to.
    pub fn hunt(&mut self, at: DVec3) -> bool {
        if self.fright_s > 0.0 || self.spent_s > 0.0 {
            return false;
        }
        let left_s = self.hunts.map_or(HUNTS_S, |(_, left_s)| left_s);
        let begins = self.hunts.is_none();
        self.hunts = Some((flat(at), left_s));
        begins
    }

    /// True while it runs after something.
    pub fn is_hunting(&self) -> bool {
        self.hunts.is_some()
    }

    /// The way to what it runs after, for as long as it has breath and there is any hope.
    fn chases(&mut self, dt: f64) -> Option<DVec3> {
        let (at, left_s) = self.hunts?;
        let to_go = flat(at - self.position);
        if left_s <= dt || to_go.length() < LOST_M {
            self.hunts = None;
            self.rest_s = PANTS_S;
            self.spent_s = SPENT_S;
            return None;
        }
        self.hunts = Some((at, left_s - dt));
        Some(to_go)
    }

    /// One step over the ground at up to the speeds of its kind: `walk` and
    /// `run`, in metres per second. It goes to spots so far from the centre of the group, and
    /// stands at them for a share of the usual time.
    fn go(
        &mut self,
        dt: f64,
        (walk, run): (f64, f64),
        (centre, spread_m, lingers): (DVec3, f64, f64),
        rng: &mut SeededRng,
    ) {
        self.spent_s = (self.spent_s - dt).max(0.0);
        let (way, wanted) = if self.fright_s > 0.0 {
            self.hunts = None;
            self.fright_s -= dt;
            self.rest_s = 0.0;
            self.spot = None;
            (self.away, run)
        } else if let Some(to_go) = self.chases(dt) {
            self.rest_s = 0.0;
            self.spot = None;
            (to_go, run * HUNTS_SHARE)
        } else if self.rest_s > 0.0 {
            self.rest_s -= dt;
            (DVec3::ZERO, 0.0)
        } else {
            let spot = *self
                .spot
                .get_or_insert_with(|| spot_near(centre, spread_m, rng));
            let to_go = flat(spot - self.position);
            if to_go.length() <= THERE_M {
                self.spot = None;
                self.rest_s = rng.range(STANDS_S.0, STANDS_S.1) * lingers;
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
        let (apart_m, spread_m) = self.species.keeps_apart_m();
        let (mut walk, run) = (self.species.cruise_m_s(), self.species.run_m_s());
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
        let lingers = if self.is_going() {
            // At a trot, and without looking back.
            walk = walk.max(run * TROTS_SHARE);
            for animal in &mut self.animals {
                animal.spot = None;
                animal.rest_s = 0.0;
            }
            0.0
        } else if self.strays.is_some() {
            STRAY_LINGERS
        } else {
            1.0
        };
        for animal in &mut self.animals {
            animal.go(dt, (walk, run), (centre, spread_m, lingers), &mut self.rng);
        }
        // They give each other room.
        for index in 1..self.animals.len() {
            let (before, rest) = self.animals.split_at_mut(index);
            let Some(animal) = rest.first_mut() else {
                continue;
            };
            for other in before {
                let away = flat(animal.position - other.position);
                let too_close = apart_m - away.length();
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
            assert!(
                far < Species::Deer.range_m() + Species::Deer.keeps_apart_m().1 * 2.0,
                "{far}"
            );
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
    #[test]
    fn a_coyote_runs_after_a_rabbit_that_gets_away() {
        let mut coyotes = Group::new(Species::Coyote, 4);
        let dt = 1.0 / 60.0;
        let mut rabbit = coyotes.animals[0].position + DVec3::X * 16.0;
        assert!(coyotes.animals[0].hunt(rabbit));
        let (from, mut ran_s) = (coyotes.animals[0].position, 0.0);
        for _ in 0..(20.0 / dt) as u32 {
            rabbit += DVec3::X * (Species::Rabbit.run_m_s() * dt);
            if coyotes.animals[0].is_hunting() {
                assert!(!coyotes.animals[0].hunt(rabbit), "it is at it already");
                ran_s += dt;
            }
            coyotes.step(dt, DVec3::ZERO);
            assert!(coyotes.animals[0].position.distance(rabbit) > LOST_M);
        }
        assert!((HUNTS_S - 0.1..HUNTS_S + 0.1).contains(&ran_s), "{ran_s}");
        assert!(coyotes.animals[0].position.distance(from) > 25.0);
        assert!(!coyotes.animals[0].hunt(rabbit), "it is out of breath");
    }
}
