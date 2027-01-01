//! A small motor boat.

use ow_math::DVec3;
use ow_rules::rule_struct;

/// The share of an engine's power a propeller turns into thrust.
const PROPELLER_SHARE: f64 = 0.5;
/// How quickly a boat that has run aground stops, per second.
const AGROUND_DRAG_PER_S: f64 = 6.0;
/// The speed at which the rudder has its full effect, in metres per second.
const RUDDER_SPEED_M_S: f64 = 4.0;
/// The acceleration of gravity, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;
/// The share of its speed that a turn of one radian costs.
const TURN_COSTS: f64 = 0.18;
/// How quickly a hull leans over and back up, per second.
const LEANS_PER_S: f64 = 3.0;
/// How much of the turn rate the engine's own thrust gives at a standstill.
const THRUST_STEER_SHARE: f64 = 0.35;
/// How quickly the hull takes up the height of the water, per second. A
/// swell is long and slow, and a small hull lies on it within centimetres.
const HEAVE_PER_S: f64 = 10.0;
/// Between these speeds a planing hull climbs out of the water, in metres per second.
const PLANES_M_S: (f64, f64) = (4.0, 9.0);
/// How high the bow stands while the hull climbs over its own wave, and once it planes, in
/// radians, and how much the trim adds to that while it planes.
const CLIMBS_RAD: f64 = 0.11;
const PLANES_RAD: f64 = 0.035;
const TRIM_RAD: f64 = 0.055;
/// How quickly the engine's leg goes up and down, in shares of its way from the middle per
/// second.
const TRIMS_PER_S: f64 = 0.7;
/// The trim at which the hull runs easiest, and the share of its drag that is gone there.
const EASIEST_TRIM: f64 = 0.55;
const EASIEST_LESS: f64 = 0.2;
/// With more trim than this the bow goes up and down: how far at most, in radians, and how
/// often, in radians of its swing per second. How much more drag that costs.
const BOUNCES_FROM: f64 = 0.72;
const BOUNCES_RAD: f64 = 0.06;
const BOUNCES_RAD_S: f64 = 7.5;
const BOUNCES_COST: f64 = 0.35;
/// How much more drag there is with the bow pressed down, and how much quicker it turns then;
/// with the bow up it turns as much slower.
const PRESSED_COST: f64 = 0.3;
const PRESSED_TURNS: f64 = 0.35;
/// How much of the engine's push is lost getting onto the plane with the bow held up.
const HANGS_COST: f64 = 0.35;

rule_struct! {
    /// One boat. The defaults are an open runabout with an outboard engine.
    pub struct BoatRules under "boat" {
        /// Mass with a driver and fuel, in kilograms.
        mass_kg: 900.0,
        /// Overall length in metres.
        length_m: 6.0,
        /// Overall width in metres.
        width_m: 2.2,
        /// Height from keel to the top of the hull, in metres.
        height_m: 1.3,
        /// How deep the hull sits in the water, in metres.
        draught_m: 0.45,
        /// The engine's greatest push, in newtons.
        thrust_n: 5_200.0,
        /// The share of that push available astern.
        astern_share: 0.35,
        /// The water's resistance going ahead, in newtons per (metre per
        /// second) squared.
        hull_drag_n_s2_per_m2: 16.0,
        /// What the wave it pushes before it adds to that until it planes, in newtons per metre
        /// per second: it brings the boat to a stop once the engine idles.
        wave_drag_n_s_per_m: 150.0,
        /// How quickly sideways drift dies away, per second.
        keel_grip_per_s: 2.5,
        /// How fast full helm turns the boat at speed, in radians per second.
        turn_rate_rad_s: 0.8,
        /// How hard its hull holds it in a turn, in times its weight: the faster it goes the
        /// wider it turns.
        turns_g: 0.85,
        /// How quickly it takes up a turn and comes out of it, per second.
        turns_in_per_s: 3.0,
        /// How far it leans into the hardest turn, in radians.
        leans_rad: 0.24,
        /// A boat taken off its berth goes back there once nobody steers it and every player is
        /// this far from it and from the berth, in metres.
        returns_m: 400.0,
    }
}

impl BoatRules {
    /// An open runabout, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Faster and quicker on the helm.
    pub fn arcade() -> Self {
        Self {
            thrust_n: 12_000.0,
            turn_rate_rad_s: 1.4,
            ..Self::default()
        }
    }

    /// The speed the boat settles at with the throttle wide open, in metres
    /// per second.
    pub fn top_speed_m_s(&self) -> f64 {
        (self.thrust_n.max(0.0) / self.hull_drag_n_s2_per_m2.max(1e-6)).sqrt()
    }
}

/// What the driver asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BoatControls {
    /// Ahead (positive) or astern, -1 to 1.
    pub throttle: f64,
    /// Helm to starboard (positive, turning right) or port, -1 to 1.
    pub helm: f64,
    /// Which way the engine is tilted: 1 brings the bow up and -1 brings it down, and 0 leaves
    /// it as it is.
    pub trim: f64,
}

/// A boat on the water.
///
/// The frame is local, in metres: X east, Y up, Z south, so a heading of
/// zero points north along -Z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Boat {
    /// Where the middle of the hull is at the waterline, in metres.
    pub position: DVec3,
    /// The compass direction the bow points, in radians clockwise from north.
    pub heading_rad: f64,
    /// Speed ahead through the water, in metres per second; negative astern.
    pub speed_m_s: f64,
    /// Sideways drift to starboard, in metres per second.
    pub drift_m_s: f64,
    /// True when the hull is touching the bottom.
    pub aground: bool,
    /// How its engine is tilted, from -1, with the bow pressed down, to 1, with the bow up.
    pub trim: f64,
    /// How fast it turns, in radians per second clockwise.
    pub turning_rad_s: f64,
    /// How far it leans to starboard, in radians.
    pub heel_rad: f64,
    /// Where the bow is in its swing, in radians, when it has too much trim.
    bounce_rad: f64,
}

impl Boat {
    /// A boat lying still at a place.
    pub fn new(position: DVec3, heading_rad: f64) -> Self {
        Self {
            position,
            heading_rad,
            speed_m_s: 0.0,
            drift_m_s: 0.0,
            aground: false,
            trim: 0.0,
            turning_rad_s: 0.0,
            heel_rad: 0.0,
            bounce_rad: 0.0,
        }
    }

    /// How far the hull is out of the water on its own speed, 0 to 1.
    pub fn planes(&self) -> f64 {
        let (from, to) = PLANES_M_S;
        let share = ((self.speed_m_s - from) / (to - from)).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    }

    /// How much too far its bow is up, 0 to 1.
    fn bounces(&self) -> f64 {
        ((self.trim - BOUNCES_FROM) / (1.0 - BOUNCES_FROM)).clamp(0.0, 1.0) * self.planes()
    }

    /// How high the bow of a hull that planes stands on level water, in radians. It rears up
    /// as it climbs over its own wave, and then comes down to what the trim makes of it.
    pub fn bow_up_rad(&self) -> f64 {
        let planes = self.planes();
        let speed = (self.speed_m_s / PLANES_M_S.0).clamp(0.0, 1.0);
        let climbs = CLIMBS_RAD * speed * speed * (1.0 - planes);
        let runs = (PLANES_RAD + TRIM_RAD * self.trim) * planes;
        climbs + runs + BOUNCES_RAD * self.bounces() * self.bounce_rad.sin()
    }

    /// What the trim makes of the engine's push, of the water's drag and of the turn, as
    /// multiples of each.
    fn trimmed(&self) -> (f64, f64, f64) {
        let planes = self.planes();
        let (up, down) = (self.trim.max(0.0), (-self.trim).max(0.0));
        // Best a little over halfway up, and as it was with none.
        let short = (up - EASIEST_TRIM) / EASIEST_TRIM;
        let easier = EASIEST_LESS * (1.0 - short * short).max(0.0);
        let drag = 1.0 + planes * (PRESSED_COST * down - easier) + BOUNCES_COST * self.bounces();
        let push = 1.0 - HANGS_COST * up * (1.0 - planes);
        let turn = 1.0 + PRESSED_TURNS * planes * (down - up);
        (push, drag, turn)
    }

    /// What its engine gives now under these controls, in watts. A propeller
    /// turns only a part of that into thrust.
    pub fn power_w(&self, controls: &BoatControls, rules: &BoatRules) -> f64 {
        let throttle = controls.throttle.abs().min(1.0);
        throttle * rules.thrust_n.max(0.0) * self.speed_m_s.abs() / PROPELLER_SHARE
    }

    /// How the boat is moving over the ground, in metres per second.
    pub fn velocity(&self) -> DVec3 {
        let (sin, cos) = self.heading_rad.sin_cos();
        DVec3::new(sin, 0.0, -cos) * self.speed_m_s + DVec3::new(cos, 0.0, sin) * self.drift_m_s
    }

    /// Takes away the part of the boat's speed that runs into something
    /// with this level unit normal. What runs along it is kept.
    pub fn stop_against(&mut self, normal: DVec3) {
        let velocity = self.velocity();
        let into = velocity.dot(normal).min(0.0);
        let left = velocity - normal * into;
        let (sin, cos) = self.heading_rad.sin_cos();
        self.speed_m_s = left.dot(DVec3::new(sin, 0.0, -cos));
        self.drift_m_s = left.dot(DVec3::new(cos, 0.0, sin));
    }

    /// Advances the boat by `dt_seconds`.
    ///
    /// `surface_m` is the height of the water under the boat and `depth_m`
    /// how deep the water is there, both in metres. Where the water is
    /// shallower than the boat's draught it runs aground and can only back
    /// off.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &BoatRules,
        controls: &BoatControls,
        surface_m: f64,
        depth_m: f64,
    ) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let clean = |v: f64| {
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let throttle = clean(controls.throttle);
        let helm = clean(controls.helm);
        let trims = clean(controls.trim);
        let mass = rules.mass_kg.max(1.0);
        let count = (dt_seconds * 60.0).ceil().clamp(1.0, 120.0);
        let dt = dt_seconds / count;
        for _ in 0..count as u32 {
            self.aground = depth_m < rules.draught_m;
            self.trim = (self.trim + trims * TRIMS_PER_S * dt).clamp(-1.0, 1.0);
            self.bounce_rad = (self.bounce_rad + BOUNCES_RAD_S * dt) % std::f64::consts::TAU;
            let (push_share, drag_share, turn_share) = self.trimmed();
            let push = if throttle >= 0.0 {
                throttle * rules.thrust_n * push_share
            } else {
                throttle * rules.thrust_n * rules.astern_share
            };
            let wave = rules.wave_drag_n_s_per_m.max(0.0) * (1.0 - self.planes());
            let drag =
                drag_share * rules.hull_drag_n_s2_per_m2 * self.speed_m_s * self.speed_m_s.abs()
                    + wave * self.speed_m_s;
            let scrubbed = TURN_COSTS * self.turning_rad_s.abs() * self.speed_m_s;
            self.speed_m_s += ((push - drag) / mass - scrubbed) * dt;
            if self.aground {
                // The bottom holds the hull; only going astern gets it off.
                self.speed_m_s -= self.speed_m_s.max(0.0) * (AGROUND_DRAG_PER_S * dt).min(1.0);
                self.speed_m_s = self.speed_m_s.clamp(-1.0, 0.0);
            }
            self.drift_m_s -= self.drift_m_s * (rules.keel_grip_per_s * dt).min(1.0);

            // The rudder needs water moving past it; an outboard also
            // steers with its own thrust.
            let rudder = (self.speed_m_s / RUDDER_SPEED_M_S).clamp(-1.0, 1.0);
            let turn = helm
                * rules.turn_rate_rad_s
                * turn_share
                * (rudder + THRUST_STEER_SHARE * throttle * (1.0 - rudder.abs()));
            // As tightly as its hull holds on to the water.
            let most = rules.turns_g.max(0.0) * GRAVITY_M_S2 / self.speed_m_s.abs().max(0.1);
            let asked = turn.clamp(-most, most);
            self.turning_rad_s +=
                (asked - self.turning_rad_s) * (rules.turns_in_per_s.max(0.0) * dt).min(1.0);
            let turn = self.turning_rad_s;
            let over = turn * self.speed_m_s / (rules.turns_g.max(0.05) * GRAVITY_M_S2);
            let leans = rules.leans_rad * over.clamp(-1.0, 1.0) * self.planes();
            self.heel_rad += (leans - self.heel_rad) * (LEANS_PER_S * dt).min(1.0);
            // Turning throws the hull outward a little.
            self.drift_m_s -= turn * self.speed_m_s * 0.15 * dt;
            self.heading_rad = ow_math::wrap_angle(self.heading_rad + turn * dt);

            let velocity = self.velocity();
            self.position.x += velocity.x * dt;
            self.position.z += velocity.z * dt;
            self.position.y += (surface_m - self.position.y) * (HEAVE_PER_S * dt).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn run(boat: &mut Boat, seconds: f64, controls: BoatControls, depth_m: f64) {
        let rules = BoatRules::realistic();
        for _ in 0..(seconds / DT) as u32 {
            boat.step(DT, &rules, &controls, 0.0, depth_m);
        }
    }

    #[test]
    fn a_wall_takes_only_the_speed_that_runs_into_it() {
        let mut boat = Boat::new(DVec3::ZERO, std::f64::consts::FRAC_PI_4);
        boat.speed_m_s = 10.0;
        // North-east, at a wall that faces south.
        boat.stop_against(DVec3::Z);
        let left = boat.velocity();
        assert!(left.z.abs() < 1e-9 && (left.x - 50.0_f64.sqrt()).abs() < 1e-9);
        // Moving away from it costs nothing.
        boat.stop_against(DVec3::X);
        assert!((boat.velocity().x - left.x).abs() < 1e-9);
    }

    /// How fast a boat goes after half a minute with the throttle open and its trim held at
    /// `trim`, how high its bow is and how far it turns in 2 s from there.
    fn runs_with(trim: f64) -> (f64, f64, f64) {
        let mut boat = Boat::new(DVec3::ZERO, 0.0);
        boat.trim = trim;
        let mut ahead = BoatControls {
            throttle: 1.0,
            helm: 0.0,
            trim: 0.0,
        };
        run(&mut boat, 30.0, ahead, 20.0);
        let (speed, up) = (boat.speed_m_s, boat.bow_up_rad());
        ahead.helm = 1.0;
        run(&mut boat, 2.0, ahead, 20.0);
        (speed, up, boat.heading_rad)
    }

    #[test]
    fn trim_trades_speed_for_turning() {
        let (down, level, up, too_far) = (
            runs_with(-1.0),
            runs_with(0.0),
            runs_with(EASIEST_TRIM),
            runs_with(1.0),
        );
        assert!(up.0 > level.0 + 1.0, "{up:?} against {level:?}");
        assert!(down.0 < level.0 - 1.0, "{down:?} against {level:?}");
        assert!(too_far.0 < level.0, "{too_far:?} against {level:?}");
        assert!(down.1 < level.1 && level.1 < up.1);
        assert!(down.2 > level.2 && level.2 > up.2);
    }

    #[test]
    fn the_bow_rears_up_on_the_way_onto_the_plane() {
        let mut boat = Boat::new(DVec3::ZERO, 0.0);
        let bow_at = |boat: &mut Boat, speed_m_s: f64| {
            boat.speed_m_s = speed_m_s;
            boat.bow_up_rad()
        };
        assert_eq!(bow_at(&mut boat, 0.0), 0.0);
        let (climbs, planes) = (bow_at(&mut boat, 5.0), bow_at(&mut boat, 17.0));
        assert!(climbs > 2.0 * planes && planes > 0.0);
    }

    #[test]
    fn full_ahead_reaches_top_speed_going_north() {
        let mut boat = Boat::new(DVec3::ZERO, 0.0);
        run(
            &mut boat,
            30.0,
            BoatControls {
                throttle: 1.0,
                helm: 0.0,
                trim: 0.0,
            },
            20.0,
        );
        let top = BoatRules::realistic().top_speed_m_s();
        assert!((17.0..19.0).contains(&top), "{top}");
        assert!((boat.speed_m_s - top).abs() < 0.3, "{}", boat.speed_m_s);
        assert!(boat.position.z < -300.0 && boat.position.x.abs() < 1e-6);
    }

    #[test]
    fn closing_the_throttle_lets_the_water_stop_it() {
        let mut boat = Boat::new(DVec3::ZERO, 0.0);
        run(
            &mut boat,
            20.0,
            BoatControls {
                throttle: 1.0,
                helm: 0.0,
                trim: 0.0,
            },
            20.0,
        );
        run(&mut boat, 60.0, BoatControls::default(), 20.0);
        assert!(boat.speed_m_s < 1.0, "{}", boat.speed_m_s);
        assert!(boat.speed_m_s >= 0.0);
    }

    #[test]
    fn helm_to_starboard_turns_right_and_astern_is_slow() {
        let mut boat = Boat::new(DVec3::ZERO, 0.0);
        run(
            &mut boat,
            10.0,
            BoatControls {
                throttle: 1.0,
                helm: 0.0,
                trim: 0.0,
            },
            20.0,
        );
        run(
            &mut boat,
            1.0,
            BoatControls {
                throttle: 1.0,
                helm: 1.0,
                trim: 0.0,
            },
            20.0,
        );
        assert!(
            (0.25..0.6).contains(&boat.heading_rad),
            "{}",
            boat.heading_rad
        );
        assert!(boat.velocity().x > 3.0);
        // No harder than its hull holds on, leaning into it, and it comes out of it again.
        let pull_g = boat.turning_rad_s * boat.speed_m_s / GRAVITY_M_S2;
        assert!((0.6..0.9).contains(&pull_g), "{pull_g} g");
        assert!(boat.heel_rad > 0.1, "{boat:?}");
        run(&mut boat, 2.0, BoatControls::default(), 20.0);
        assert!(
            boat.turning_rad_s < 0.01 && boat.heel_rad < 0.05,
            "{boat:?}"
        );
        // Left to itself it lies nearly still before long.
        run(&mut boat, 25.0, BoatControls::default(), 20.0);
        assert!(boat.speed_m_s < 0.5, "{boat:?}");

        let mut astern = Boat::new(DVec3::ZERO, 0.0);
        run(
            &mut astern,
            30.0,
            BoatControls {
                throttle: -1.0,
                helm: 0.0,
                trim: 0.0,
            },
            20.0,
        );
        assert!(
            (-9.0..-5.0).contains(&astern.speed_m_s),
            "{}",
            astern.speed_m_s
        );
        assert!(astern.position.z > 100.0);
    }

    #[test]
    fn shallow_water_grounds_the_boat_until_it_backs_off() {
        let mut boat = Boat::new(DVec3::ZERO, 0.0);
        run(
            &mut boat,
            10.0,
            BoatControls {
                throttle: 1.0,
                helm: 0.0,
                trim: 0.0,
            },
            20.0,
        );
        let before = boat.position;
        run(
            &mut boat,
            3.0,
            BoatControls {
                throttle: 1.0,
                helm: 0.0,
                trim: 0.0,
            },
            0.2,
        );
        assert!(boat.aground);
        assert!(boat.speed_m_s.abs() < 1e-6, "{}", boat.speed_m_s);
        assert!(before.distance(boat.position) < 6.0);
        run(
            &mut boat,
            3.0,
            BoatControls {
                throttle: -1.0,
                helm: 0.0,
                trim: 0.0,
            },
            0.2,
        );
        assert!(boat.speed_m_s < -0.5, "{}", boat.speed_m_s);
    }

    #[test]
    fn the_hull_rides_the_surface() {
        let rules = BoatRules::realistic();
        let mut boat = Boat::new(DVec3::ZERO, 0.0);
        for _ in 0..120 {
            boat.step(DT, &rules, &BoatControls::default(), 0.8, 20.0);
        }
        assert!((boat.position.y - 0.8).abs() < 0.01, "{:?}", boat.position);
        boat.step(f64::NAN, &rules, &BoatControls::default(), 5.0, 20.0);
        assert!((boat.position.y - 0.8).abs() < 0.01);
    }
}
