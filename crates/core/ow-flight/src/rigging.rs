//! What a pilot lets down from a wing and takes in again: the flaps along its back edge, and
//! wheels that fold away.

use crate::wing::{FloatRules, PlaneRules, Wing};
use ow_rules::rule_struct;

/// The furthest notch of the lever of the flaps.
pub const FLAPS_FULL: u8 = 2;
/// How much faster than its flaps bear an aeroplane goes, as a share, when the air has pushed
/// them all the way in again.
const BLOWN_IN_OVER: f64 = 0.25;
/// Wheels that are out further than this carry an aeroplane, as a share.
const CARRIES_FROM: f64 = 0.95;

rule_struct! {
    /// The flaps of an aeroplane. Let down they give more lift at the same speed and hold it
    /// back.
    pub struct FlapRules under "flaps" {
        /// Lift coefficient that they add with the wing edge-on to the air, all the way down.
        lift: 0.55,
        /// How much higher the greatest lift coefficient is then.
        most_lift: 0.65,
        /// The drag coefficient they add then.
        drag: 0.065,
        /// How far down the first notch has them, the one for taking off, as a share.
        first_notch: 0.4 => (0.0, 1.0),
        /// How long they take from all the way in to all the way down, in seconds.
        moves_s: 5.0,
        /// A light aeroplane goes no faster with them all the way down, in metres per second.
        /// Above that the air pushes them in.
        light_bear_m_s: 48.0,
        /// The same for a jet.
        jet_bears_m_s: 100.0,
    }
}

rule_struct! {
    /// A light jet with two engines at its tail and wheels that fold away. The defaults are
    /// one for a crew of two and six passengers.
    pub struct JetRules under "jet" {
        /// Mass with a pilot and fuel, in kilograms.
        mass_kg: 5_200.0,
        /// Wing area in square metres.
        wing_area_m2: 23.0,
        /// Wing span in metres.
        span_m: 14.0,
        /// Overall length in metres.
        length_m: 14.4,
        /// Height from the wheels to the top of the fin, in metres.
        height_m: 4.3,
        /// Height of the balance point above the ground at rest on its wheels, in metres.
        gear_height_m: 1.5,
        /// The same when it lies on its belly, in metres.
        belly_height_m: 0.8,
        /// The greatest lift coefficient without flaps, with the wing about to stall.
        max_lift: 1.35,
        /// Drag coefficient when making no lift, with everything taken in.
        drag_at_zero_lift: 0.021,
        /// What the wheels add to it when they are down.
        wheels_drag: 0.022,
        /// What the air brakes on the wing add to it.
        brakes_drag: 0.075,
        /// The share of the wing's lift that they take away on the ground, which presses the
        /// wheels down so that they brake.
        brakes_dump: 0.7 => (0.0, 1.0),
        /// Thrust standing still at full throttle, in newtons.
        thrust_n: 23_000.0,
        /// The power that limits the thrust at speed, in watts.
        power_w: 2_600_000.0,
        /// How long the engines take from idling to full thrust, in seconds.
        spools_s: 5.0,
        /// How fast full pitch control turns the nose, in radians per second.
        pitch_rate_rad_s: 0.5,
        /// How fast full roll control banks, in radians per second.
        roll_rate_rad_s: 1.1,
        /// The steepest bank, in radians.
        max_bank_rad: 1.1,
        /// The fastest the wheels can meet the ground without harm, in metres per second
        /// downward.
        safe_touchdown_m_s: 3.5,
        /// How long the wheels take to fold away or come down, in seconds.
        folds_s: 6.0,
        /// The wheels do not come down at more than this, in metres per second.
        wheels_bear_m_s: 115.0,
        /// How hard the ground holds it back when it slides on its belly, as a share of its
        /// weight.
        belly_drag: 0.45,
    }
}

impl JetRules {
    /// A light jet, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// More thrust, quicker controls and tougher wheels.
    pub fn arcade() -> Self {
        Self {
            thrust_n: 40_000.0,
            power_w: 5_000_000.0,
            spools_s: 2.0,
            pitch_rate_rad_s: 0.9,
            roll_rate_rad_s: 2.2,
            max_bank_rad: 1.4,
            safe_touchdown_m_s: 8.0,
            ..Self::default()
        }
    }

    /// Its size, its strength and how high it stands, as of any aeroplane.
    pub fn plane(&self) -> PlaneRules {
        PlaneRules {
            mass_kg: self.mass_kg,
            wing_area_m2: self.wing_area_m2,
            span_m: self.span_m,
            length_m: self.length_m,
            gear_height_m: self.gear_height_m,
            max_lift: self.max_lift,
            drag_at_zero_lift: self.drag_at_zero_lift,
            thrust_n: self.thrust_n,
            power_w: self.power_w,
            pitch_rate_rad_s: self.pitch_rate_rad_s,
            roll_rate_rad_s: self.roll_rate_rad_s,
            max_bank_rad: self.max_bank_rad,
            safe_touchdown_m_s: self.safe_touchdown_m_s,
        }
    }

    /// The wing these rules describe, with everything taken in.
    pub fn wing(&self) -> Wing {
        Wing {
            lift_at_zero: 0.2,
            brake_drag: self.brakes_drag,
            brake_dumps: self.brakes_dump,
            stability_per_s: 2.0,
            control_speed_m_s: 55.0,
            rolling_drag: 0.02,
            steer_rate_rad_s: 0.45,
            rotate_rad: 0.2,
            ..self.plane().wing()
        }
    }
}

/// Which aeroplane a wing belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlaneMake {
    /// A light aeroplane with a propeller, on wheels that stay where they are.
    #[default]
    Light,
    /// The same on floats.
    Seaplane,
    /// A light jet, whose wheels fold away.
    Jet,
}

impl PlaneMake {
    /// Whether it stands on floats.
    pub fn floats(self) -> bool {
        self == Self::Seaplane
    }

    /// Whether its wheels fold away.
    pub fn folds(self) -> bool {
        self == Self::Jet
    }
}

/// How the flaps and the wheels of an aeroplane are set, and how far they have got.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rigging {
    /// The notch the lever of the flaps is in: 0 for in, up to [`FLAPS_FULL`].
    pub flaps: u8,
    /// Whether the lever of the wheels is down.
    pub wheels: bool,
    /// How far down the flaps are, 0 to 1.
    pub flaps_out: f64,
    /// How far down the wheels are, 0 to 1.
    pub wheels_out: f64,
    /// How hard the engines run, as a share of all they can give. It follows the throttle.
    pub runs: f64,
}

impl Default for Rigging {
    /// Standing on its wheels with the flaps in and the engines stopped.
    fn default() -> Self {
        Self {
            flaps: 0,
            wheels: true,
            flaps_out: 0.0,
            wheels_out: 1.0,
            runs: 0.0,
        }
    }
}

/// Moves `from` towards `to` by no more than `by`.
fn towards(from: f64, to: f64, by: f64) -> f64 {
    from + (to - from).clamp(-by.max(0.0), by.max(0.0))
}

impl Rigging {
    /// That of one in the air with its wheels up.
    pub fn taken_in(runs: f64) -> Self {
        Self {
            wheels: false,
            wheels_out: 0.0,
            runs,
            ..Self::default()
        }
    }

    /// Puts the lever of the flaps one notch further down, and from the last one back to in.
    pub fn next_flaps(&mut self) {
        self.flaps = if self.flaps >= FLAPS_FULL {
            0
        } else {
            self.flaps + 1
        };
    }

    /// Whether the wheels are down far enough to stand on.
    pub fn carries(&self) -> bool {
        self.wheels_out >= CARRIES_FROM
    }

    /// Lets everything move on for `dt` seconds at `airspeed_m_s` metres per second with the
    /// throttle at `throttle`, 0 to 1.
    pub fn step(
        &mut self,
        dt: f64,
        make: PlaneMake,
        (flaps, jet): (&FlapRules, &JetRules),
        airspeed_m_s: f64,
        throttle: f64,
    ) {
        let bears_m_s = if make == PlaneMake::Jet {
            flaps.jet_bears_m_s
        } else {
            flaps.light_bear_m_s
        }
        .max(1.0);
        let asked = match self.flaps {
            0 => 0.0,
            1 => flaps.first_notch,
            _ => 1.0,
        };
        // Less far down they bear more.
        let over = (airspeed_m_s / bears_m_s - 1.0) / BLOWN_IN_OVER;
        let most = (1.0 - over).clamp(0.0, 1.0);
        self.flaps_out = towards(
            self.flaps_out,
            asked.min(most),
            dt / flaps.moves_s.max(0.01),
        );
        if make == PlaneMake::Jet {
            let wheels = f64::from(u8::from(self.wheels));
            self.wheels_out = towards(self.wheels_out, wheels, dt / jet.folds_s.max(0.01));
            self.runs = towards(self.runs, throttle, dt / jet.spools_s.max(0.01));
        } else {
            self.wheels = true;
            self.wheels_out = 1.0;
            self.runs = throttle;
        }
    }

    /// The same wing with the flaps and the wheels as they are.
    pub fn rigged(&self, wing: Wing, make: PlaneMake, flaps: &FlapRules, jet: &JetRules) -> Wing {
        let out = self.flaps_out.clamp(0.0, 1.0);
        let wheels_drag = if make == PlaneMake::Jet {
            jet.wheels_drag * self.wheels_out
        } else {
            0.0
        };
        let on_belly = make == PlaneMake::Jet && !self.carries();
        Wing {
            lift_at_zero: wing.lift_at_zero + flaps.lift * out,
            max_lift: wing.max_lift + flaps.most_lift * out,
            // The last of their way down holds back the most.
            drag_at_zero_lift: wing.drag_at_zero_lift + flaps.drag * out * out + wheels_drag,
            rolling_drag: if on_belly {
                jet.belly_drag
            } else {
                wing.rolling_drag
            },
            wheel_brake: if on_belly { 0.0 } else { wing.wheel_brake },
            steer_rate_rad_s: if on_belly { 0.0 } else { wing.steer_rate_rad_s },
            rotate_rad: if on_belly { 0.0 } else { wing.rotate_rad },
            ..wing
        }
    }
}

/// The rules of every aeroplane.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Aeroplanes {
    /// The light one.
    pub light: PlaneRules,
    /// What floats do to it.
    pub floats: FloatRules,
    /// The jet.
    pub jet: JetRules,
    /// The flaps of all of them.
    pub flaps: FlapRules,
}

impl Aeroplanes {
    /// The size and the strength of one of them on its wheels or its floats.
    pub fn of(&self, make: PlaneMake) -> PlaneRules {
        match make {
            PlaneMake::Light => self.light,
            PlaneMake::Seaplane => self.floats.under(&self.light),
            PlaneMake::Jet => self.jet.plane(),
        }
    }

    /// How high the balance point of one is over what it stands on with its wheels as they
    /// are, in metres.
    pub fn stands_m(&self, make: PlaneMake, rigging: &Rigging) -> f64 {
        let on_wheels_m = self.of(make).gear_height_m;
        if make == PlaneMake::Jet {
            let on_belly_m = self.jet.belly_height_m.min(on_wheels_m);
            on_belly_m + (on_wheels_m - on_belly_m) * rigging.wheels_out.clamp(0.0, 1.0)
        } else {
            on_wheels_m
        }
    }

    /// The wing of one with its flaps and wheels as they are.
    pub fn wing(&self, make: PlaneMake, rigging: &Rigging, in_water: bool) -> Wing {
        let mut wing = if make == PlaneMake::Jet {
            self.jet.wing()
        } else {
            self.of(make).wing()
        };
        if in_water && make.floats() {
            wing = self.floats.in_water(wing);
        }
        rigging.rigged(wing, make, &self.flaps, &self.jet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FlightControls, FlightReport, Flyer};
    use ow_math::DVec3;
    use ow_nature::Aloft;

    const DT: f64 = 1.0 / 60.0;

    /// One aeroplane with somebody at its controls.
    struct Flown {
        make: PlaneMake,
        flyer: Flyer,
        rigging: Rigging,
        rules: Aeroplanes,
        is_over_ground: bool,
    }

    impl Flown {
        fn standing(make: PlaneMake) -> Self {
            let (rules, rigging) = (Aeroplanes::default(), Rigging::default());
            let at = DVec3::new(0.0, rules.stands_m(make, &rigging), 0.0);
            Self {
                make,
                flyer: Flyer::new(at, DVec3::ZERO, 0.0),
                rigging,
                rules,
                is_over_ground: true,
            }
        }

        fn aloft(make: PlaneMake, speed_m_s: f64) -> Self {
            Self {
                flyer: Flyer::new(
                    DVec3::new(0.0, 900.0, 0.0),
                    DVec3::new(0.0, 0.0, -speed_m_s),
                    0.0,
                ),
                rigging: Rigging {
                    wheels: !make.folds(),
                    wheels_out: if make.folds() { 0.0 } else { 1.0 },
                    ..Rigging::default()
                },
                is_over_ground: false,
                ..Self::standing(make)
            }
        }

        fn step(&mut self, controls: FlightControls) -> FlightReport {
            let airspeed_m_s = self.flyer.velocity.length();
            let rules = (&self.rules.flaps, &self.rules.jet);
            self.rigging
                .step(DT, self.make, rules, airspeed_m_s, controls.throttle);
            let wing = self.rules.wing(self.make, &self.rigging, false);
            let controls = FlightControls {
                throttle: self.rigging.runs,
                ..controls
            };
            let air = Aloft::on_earth(DVec3::ZERO, 1.2);
            let ground = self
                .is_over_ground
                .then(|| self.rules.stands_m(self.make, &self.rigging));
            self.flyer.step(DT, &wing, &controls, &air, ground)
        }

        /// Runs along until it is off the ground: how far, in metres, and at what airspeed.
        fn takes_off(&mut self, pitch: f64) -> (f64, f64) {
            let full = FlightControls {
                pitch,
                throttle: 1.0,
                ..FlightControls::default()
            };
            for _ in 0..(90.0 / DT) as u32 {
                let report = self.step(full);
                if !report.on_ground {
                    return (-self.flyer.position.z, report.airspeed_m_s);
                }
            }
            (f64::INFINITY, 0.0)
        }

        /// Flies as slowly as holds its height and gives the airspeed it stalls at.
        fn stalls_at(&mut self) -> f64 {
            let height_m = self.flyer.position.y;
            for _ in 0..(200.0 / DT) as u32 {
                let sinks = height_m - self.flyer.position.y - 3.0 * self.flyer.velocity.y;
                let report = self.step(FlightControls {
                    pitch: (sinks * 0.1).clamp(-1.0, 1.0),
                    ..FlightControls::default()
                });
                if report.stalled {
                    return report.airspeed_m_s;
                }
            }
            0.0
        }
    }

    #[test]
    fn a_jet_waits_for_its_engines_and_leaves_a_short_runway() {
        let mut jet = Flown::standing(PlaneMake::Jet);
        jet.rigging.flaps = 1;
        let full = FlightControls {
            throttle: 1.0,
            ..FlightControls::default()
        };
        for _ in 0..60 {
            jet.step(full);
        }
        assert!(
            (0.15..0.25).contains(&jet.rigging.runs),
            "{:?}",
            jet.rigging
        );
        let (run_m, airspeed_m_s) = jet.takes_off(0.6);
        assert!((250.0..800.0).contains(&run_m), "{run_m} m");
        assert!((40.0..65.0).contains(&airspeed_m_s), "{airspeed_m_s} m/s");
    }

    #[test]
    fn a_jet_is_several_times_as_fast_as_a_light_aeroplane_and_slower_with_its_wheels_down() {
        let fastest = |make, wheels| {
            let mut flown = Flown::aloft(make, 60.0);
            flown.rigging.wheels = wheels;
            let height_m = flown.flyer.position.y;
            for _ in 0..(150.0 / DT) as u32 {
                let low = height_m - flown.flyer.position.y - 3.0 * flown.flyer.velocity.y;
                flown.step(FlightControls {
                    pitch: (low * 0.02).clamp(-1.0, 1.0),
                    throttle: 1.0,
                    ..FlightControls::default()
                });
            }
            assert!((flown.flyer.position.y - height_m).abs() < 80.0);
            flown.flyer.velocity.length()
        };
        let clean = fastest(PlaneMake::Jet, false);
        assert!((180.0..230.0).contains(&clean), "{clean} m/s");
        let with_wheels = fastest(PlaneMake::Jet, true);
        assert!(with_wheels < clean * 0.9, "{with_wheels} of {clean} m/s");
        assert!(fastest(PlaneMake::Light, true) * 2.5 < clean);
    }

    #[test]
    fn flaps_let_it_fly_slower() {
        for (make, from_m_s) in [(PlaneMake::Light, 34.0), (PlaneMake::Jet, 70.0)] {
            let stalls_at = |flaps| {
                let mut flown = Flown::aloft(make, from_m_s);
                flown.rigging.flaps = flaps;
                flown.rigging.flaps_out = f64::from(flaps) * 0.5;
                flown.stalls_at()
            };
            let (clean, full) = (stalls_at(0), stalls_at(FLAPS_FULL));
            assert!(
                full > 10.0 && full < clean * 0.9,
                "{make:?}: {full} {clean}"
            );
        }
    }

    #[test]
    fn the_air_pushes_flaps_in_that_are_down_at_speed() {
        let mut rigging = Rigging {
            flaps: FLAPS_FULL,
            ..Rigging::default()
        };
        let (flaps, jet) = (FlapRules::default(), JetRules::default());
        let mut at = |airspeed_m_s| {
            for _ in 0..600 {
                rigging.step(DT, PlaneMake::Jet, (&flaps, &jet), airspeed_m_s, 0.0);
            }
            rigging.flaps_out
        };
        assert_eq!(at(60.0), 1.0);
        assert_eq!(at(140.0), 0.0);
        assert_eq!(at(60.0), 1.0);
    }

    #[test]
    fn the_lever_of_the_flaps_goes_round() {
        let mut rigging = Rigging::default();
        let notches: Vec<u8> = (0..4)
            .map(|_| {
                rigging.next_flaps();
                rigging.flaps
            })
            .collect();
        assert_eq!(notches, [1, 2, 0, 1]);
    }

    #[test]
    fn on_its_belly_it_lies_lower_and_soon_lies_still() {
        let mut jet = Flown::standing(PlaneMake::Jet);
        jet.rigging = Rigging::taken_in(0.0);
        let low_m = jet.rules.stands_m(PlaneMake::Jet, &jet.rigging);
        assert!(low_m < jet.rules.jet.gear_height_m);
        jet.flyer.position.y = low_m;
        jet.flyer.velocity = DVec3::new(0.0, 0.0, -50.0);
        for _ in 0..(20.0 / DT) as u32 {
            jet.step(FlightControls::default());
        }
        assert!(jet.flyer.velocity.length() < 0.01, "{:?}", jet.flyer);
        let slid_m = -jet.flyer.position.z;
        assert!((150.0..500.0).contains(&slid_m), "{slid_m} m");
    }
}
