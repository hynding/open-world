//! Things thrown and fired: a small body that flies under gravity, drag
//! and wind, and bounces.

use ow_math::DVec3;
use ow_nature::Aloft;
use ow_rules::rule_struct;

rule_struct! {
    /// How things are thrown and fired.
    pub struct ShotRules under "shot" {
        /// 1 lets people throw and fire things; 0 has them stay in the hand.
        enabled: 1.0,
        /// How fast something is thrown by hand, in metres per second.
        throw_m_s: 17.0,
        /// The least time from one throw to the next, in seconds.
        throw_every_s: 0.8,
        /// How many times the harm what hits someone does.
        harm_times: 1.0,
        /// The longest something flies, in seconds.
        flies_s: 12.0,
        /// How long paint stays on whatever it hit, in seconds.
        paint_s: 90.0,
        /// How long something that was thrown or put down lies about
        /// before it is tidied away, in seconds.
        lies_s: 600.0,
        /// Animals within this of where something comes down hard flee from
        /// it, in metres.
        startles_m: 18.0,
        /// 1 has what is fast and hard enough go through thin things, such as boards, hedges
        /// and the doors of cars; 0 has everything bounce off them.
        goes_through: 1.0,
        /// How long the holes stay that such a shot leaves, in seconds.
        holes_s: 900.0,
    }
}

/// A thin thing that something in the air can go through, with how thick it is, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Thin {
    /// The leaves and twigs of a hedge.
    Leaves(f64),
    /// The boards of a fence.
    Boards(f64),
    /// Sheets of steel, as a car is made of: how thick they are together.
    Steel(f64),
}

impl Thin {
    /// How hard it holds against what pushes through it, in pascals, and how thick it is, in
    /// metres.
    fn holds(self) -> (f64, f64) {
        match self {
            Self::Leaves(thick_m) => (0.25e6, thick_m),
            Self::Boards(thick_m) => (20.0e6, thick_m),
            Self::Steel(thick_m) => (550.0e6, thick_m),
        }
    }
}

/// How fast something is once it has gone through something thin, in metres per second, or
/// nothing if it does not: it weighs `mass_kg` kilograms, is `radius_m` metres in radius and
/// comes at `speed_m_s`. It pushes a hole of its own width.
pub fn speed_through(thin: Thin, (mass_kg, radius_m): (f64, f64), speed_m_s: f64) -> Option<f64> {
    let (holds_pa, thick_m) = thin.holds();
    let area_m2 = std::f64::consts::PI * radius_m * radius_m;
    let takes_j = holds_pa * area_m2 * thick_m.max(0.0);
    let has_j = 0.5 * mass_kg * speed_m_s * speed_m_s;
    (has_j > takes_j && mass_kg > 0.0).then(|| (2.0 * (has_j - takes_j) / mass_kg).sqrt())
}

/// The longest step the flight is worked out in, in seconds.
const STEP_S: f64 = 1.0 / 120.0;
/// Something slower than this after a bounce has come to rest, in metres
/// per second.
const RESTS_BELOW_M_S: f64 = 1.2;
/// The share of its speed along a surface that a bounce keeps.
const SLIDES_ON: f64 = 0.8;

/// Something in the air.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    /// Where it is, in metres in a local frame.
    pub position: DVec3,
    /// How it is moving, in metres per second.
    pub velocity: DVec3,
    /// How strongly the air holds it back: half its drag coefficient times
    /// its area over its mass, in square metres per kilogram.
    holds_m2_kg: f64,
}

impl Shot {
    /// Something sent off from `position` at `velocity`. It weighs
    /// `mass_kg` kilograms, is a ball of `radius_m` metres and has the drag
    /// coefficient `drag`.
    pub fn new(position: DVec3, velocity: DVec3, mass_kg: f64, radius_m: f64, drag: f64) -> Self {
        let area_m2 = std::f64::consts::PI * radius_m * radius_m;
        Self {
            position,
            velocity,
            holds_m2_kg: 0.5 * drag.max(0.0) * area_m2 / mass_kg.max(1e-4),
        }
    }

    /// Something sent off from `position` at `velocity` that the air holds back by
    /// `holds_m2_kg`, as [`Self::holds_m2_kg`] says it.
    pub fn held_back(position: DVec3, velocity: DVec3, holds_m2_kg: f64) -> Self {
        Self {
            position,
            velocity,
            holds_m2_kg: holds_m2_kg.max(0.0),
        }
    }

    /// How strongly the air holds it back: half its drag coefficient times its area over
    /// its mass, in square metres per kilogram.
    pub fn holds_m2_kg(&self) -> f64 {
        self.holds_m2_kg
    }

    /// Lets `dt` seconds pass in the `air` around it.
    pub fn step(&mut self, dt: f64, air: &Aloft) {
        let (density, wind) = (air.density_kg_m3, air.wind);
        let mut left_s = dt.max(0.0);
        while left_s > 0.0 {
            let step = left_s.min(STEP_S);
            left_s -= step;
            let through_air = self.velocity - wind;
            // Solved for the speed at the end of the step, so that no drag
            // is ever strong enough to turn it round.
            let slows = density * self.holds_m2_kg * through_air.length() * step;
            let mut velocity = wind + through_air / (1.0 + slows);
            velocity.y -= air.gravity_m_s2 * step;
            self.position += (self.velocity + velocity) * (0.5 * step);
            self.velocity = velocity;
        }
    }

    /// Bounces off a surface with the unit normal `normal`, keeping the
    /// share `bounce` of its speed into it. Returns true when it goes on,
    /// and false when it has come to rest.
    pub fn bounce(&mut self, normal: DVec3, bounce: f64) -> bool {
        let into = self.velocity.dot(normal).min(0.0);
        let along = self.velocity - normal * into;
        self.velocity = along * SLIDES_ON - normal * (into * bounce.clamp(0.0, 1.0));
        bounce > 0.0 && self.velocity.length() >= RESTS_BELOW_M_S
    }
}

/// How near the line from `from` to `to` comes to someone who stands with
/// their feet at `feet`, `height_m` tall and `radius_m` round, all in
/// metres: the share of the way along at which it reaches them and how high
/// up them that is, as a share of their height. `None` when it misses.
pub fn hits_person(
    from: DVec3,
    to: DVec3,
    feet: DVec3,
    height_m: f64,
    radius_m: f64,
) -> Option<(f64, f64)> {
    let way = to - from;
    let (dx, dz) = (from.x - feet.x, from.z - feet.z);
    // Where the line crosses the circle they stand in.
    let a = way.x * way.x + way.z * way.z;
    let b = dx * way.x + dz * way.z;
    let c = dx * dx + dz * dz - radius_m * radius_m;
    let share = if c <= 0.0 {
        0.0
    } else if a <= 1e-12 {
        return None;
    } else {
        let root = b * b - a * c;
        if root < 0.0 {
            return None;
        }
        (-b - root.sqrt()) / a
    };
    if !(0.0..=1.0).contains(&share) {
        return None;
    }
    let up = (from.y + way.y * share - feet.y) / height_m.max(1e-6);
    (0.0..=1.0).contains(&up).then_some((share, up))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ball(velocity: DVec3, drag: f64) -> Shot {
        Shot::new(DVec3::ZERO, velocity, 0.058, 0.0335, drag)
    }

    /// How far it goes before it is back at the height it left, in metres.
    fn range_m(mut shot: Shot, wind: DVec3) -> f64 {
        for _ in 0..6_000 {
            shot.step(1.0 / 60.0, &Aloft::on_earth(wind, 1.225));
            if shot.position.y < 0.0 {
                break;
            }
        }
        shot.position.x
    }

    #[test]
    fn an_arrow_goes_through_boards_and_a_car_door_and_a_rubber_ball_does_not() {
        let (arrow, ball, paint) = ((0.025, 0.004), (0.006, 0.01), (0.003, 0.0086));
        let (fence, door, hedge) = (Thin::Boards(0.018), Thin::Steel(0.0016), Thin::Leaves(0.5));
        let past_fence = speed_through(fence, arrow, 74.0).unwrap();
        assert!((40.0..74.0).contains(&past_fence), "{past_fence}");
        let past_door = speed_through(door, arrow, 74.0).unwrap();
        assert!(past_door < past_fence, "{past_door}");
        assert!(speed_through(door, arrow, 45.0).is_none(), "from far off");
        assert!(speed_through(fence, ball, 38.0).is_none());
        assert!(speed_through(door, ball, 38.0).is_none());
        assert!(speed_through(hedge, paint, 80.0).is_none());
        assert!(speed_through(hedge, arrow, 60.0).is_some());
    }

    #[test]
    fn without_drag_it_goes_as_far_as_the_books_say() {
        let v = 20.0;
        let at_45 = DVec3::new(1.0, 1.0, 0.0) * (v / std::f64::consts::SQRT_2);
        let far = range_m(ball(at_45, 0.0), DVec3::ZERO);
        let books = v * v / ow_nature::EARTH_GRAVITY_M_S2;
        assert!((far - books).abs() < 0.4, "{far} against {books}");
    }

    #[test]
    fn the_air_holds_it_back_and_the_wind_carries_it() {
        let off = DVec3::new(20.0, 20.0, 0.0);
        let still = range_m(ball(off, 0.55), DVec3::ZERO);
        assert!(still < range_m(ball(off, 0.0), DVec3::ZERO) * 0.85);
        let behind = range_m(ball(off, 0.55), DVec3::new(8.0, 0.0, 0.0));
        let ahead = range_m(ball(off, 0.55), DVec3::new(-8.0, 0.0, 0.0));
        assert!(ahead < still && still < behind);
        // Something as light and wide as a net soon hangs in the air.
        let mut net = Shot::new(DVec3::ZERO, DVec3::new(200.0, 0.0, 0.0), 0.01, 0.5, 1.0);
        net.step(1.0, &Aloft::on_earth(DVec3::ZERO, 1.225));
        assert!(net.velocity.x > 0.0 && net.velocity.x < 5.0);
    }

    #[test]
    fn it_bounces_lower_each_time_and_comes_to_rest() {
        let mut shot = ball(DVec3::new(6.0, -6.0, 0.0), 0.5);
        assert!(shot.bounce(DVec3::Y, 0.6));
        assert!((shot.velocity.y - 3.6).abs() < 1e-9 && shot.velocity.x < 6.0);
        let mut bounces = 1;
        while shot.bounce(DVec3::Y, 0.6) {
            shot.velocity.y = -shot.velocity.y;
            bounces += 1;
            assert!(bounces < 40);
        }
        assert!(!ball(DVec3::new(9.0, -9.0, 0.0), 0.5).bounce(DVec3::Y, 0.0));
    }

    #[test]
    fn a_line_finds_someone_and_where_on_them() {
        let feet = DVec3::new(10.0, 0.0, 0.0);
        let line = |y: f64, z: f64| {
            hits_person(
                DVec3::new(0.0, y, z),
                DVec3::new(20.0, y, z),
                feet,
                1.8,
                0.3,
            )
        };
        let (share, up) = line(1.7, 0.0).unwrap();
        assert!((share - 9.7 / 20.0).abs() < 1e-9 && up > 0.9);
        assert!(line(2.0, 0.0).is_none() && line(1.0, 0.4).is_none());
        // It stops short of them.
        let short = hits_person(DVec3::ZERO, DVec3::new(5.0, 0.5, 0.0), feet, 1.8, 0.3);
        assert!(short.is_none());
    }
}
