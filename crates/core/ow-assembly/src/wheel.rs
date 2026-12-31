//! A big fairground wheel: how it is built, and how it is run.
//!
//! The wheel turns about a level axle on two pairs of legs, with cars
//! hanging round its rim. A motor turns it at a steady rate. When someone
//! wants to get on or off, the operator slows it so that the right car
//! stops at the bottom, holds it there a while and sets it going again.
//! Without power the brake holds it, and a small standby engine brings
//! down whoever asks to get off.

use crate::wheel_parties::Operator;
use crate::{Assembly, Connection, Part, Piece, WheelParties};
use ow_math::Vec3;
use ow_rules::rule_struct;
use std::f64::consts::{FRAC_PI_2, TAU};

rule_struct! {
    /// How a big wheel is run.
    pub struct WheelRules under "wheel" {
        /// 1 has the wheel run and lets people on; 0 leaves it standing.
        enabled: 1.0,
        /// How many times it goes round in a minute.
        turns_per_min: 2.5,
        /// How quickly it gains and loses speed, in radians per second
        /// each second.
        ease_rad_s2: 0.06,
        /// How long it is held for someone to get on or off, in seconds.
        hold_s: 4.0,
        /// How fast the standby engine turns it with the power out, as a
        /// share of its usual rate.
        standby_share: 0.3,
        /// How near the foot of the wheel someone must be to get on, in
        /// metres.
        reach_m: 5.0,
        /// The share of its cars that townspeople take at the busiest hours,
        /// 0 to 1, of those that rides have by the hour.
        townspeople_share: 0.8,
        /// How long they stay on, at least, in seconds.
        ride_s: 180.0,
        /// How long the wheel turns between two stops for them, at least, in
        /// seconds.
        stops_every_s: 25.0,
    }
}

/// How near the bottom counts as at the bottom, in radians.
const AT_BOTTOM_RAD: f64 = 1e-3;
/// The slowest the wheel creeps to a stop, in radians per second.
const CREEP_RAD_S: f64 = 0.004;

/// The size and colours of a big wheel.
#[derive(Debug, Clone, PartialEq)]
pub struct WheelShape {
    /// How many cars hang round it.
    pub cars: usize,
    /// How far the cars' pivots are from the axle, in metres.
    pub radius_m: f32,
    /// How high the axle is, in metres.
    pub hub_m: f32,
    /// How far apart the wheel's two rims are, in metres.
    pub width_m: f32,
    /// How far a car's floor is below its pivot, in metres.
    pub floor_m: f32,
    /// The colours of the cars, taken in turn, as linear red, green, blue
    /// and alpha.
    pub car_colors: Vec<[f32; 4]>,
    /// The colour of the wheel and its legs.
    pub frame_color: [f32; 4],
    /// The colour of the lamps along the spokes.
    pub lamp_color: [f32; 4],
}

impl Default for WheelShape {
    /// About the size of the wheel on Santa Monica Pier: 20 cars, 26 m
    /// from the deck to the top.
    fn default() -> Self {
        Self {
            cars: 20,
            radius_m: 11.2,
            hub_m: 13.7,
            width_m: 1.7,
            floor_m: 1.9,
            car_colors: vec![[0.72, 0.06, 0.05, 1.0], [0.9, 0.62, 0.05, 1.0]],
            frame_color: [0.78, 0.8, 0.83, 1.0],
            lamp_color: [1.0, 0.62, 0.3, 1.0],
        }
    }
}

/// Where a wheel is in its turn, enough for another computer to show it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WheelState {
    /// How far round it is, in radians, 0 up to a full turn.
    pub angle_rad: f64,
    /// How fast it is turning, in radians per second.
    pub rate_rad_s: f64,
    /// Whether it has power, and so whether its lamps are lit.
    pub powered: bool,
    /// The townspeople on it.
    pub parties: WheelParties,
}

impl WheelState {
    /// Where it was or will be some seconds from now if it keeps turning
    /// as it is.
    pub fn after(mut self, seconds: f64) -> Self {
        self.angle_rad = (self.angle_rad + self.rate_rad_s * seconds).rem_euclid(TAU);
        self.parties = self.parties.after(seconds);
        self
    }
}

/// A big wheel being run.
#[derive(Debug, Clone, PartialEq)]
pub struct BigWheel {
    shape: WheelShape,
    state: WheelState,
    /// The cars someone wants stopped at the bottom.
    calls: Vec<usize>,
    /// The car it is slowing for.
    next: Option<usize>,
    /// The car held at the bottom, and for how many more seconds.
    held: Option<(usize, f64)>,
    /// Who looks after the townspeople.
    pub(crate) operator: Operator,
}

impl BigWheel {
    /// A wheel at rest with its first car level with the axle.
    pub fn new(shape: WheelShape) -> Self {
        Self {
            shape,
            state: WheelState {
                powered: true,
                ..WheelState::default()
            },
            calls: Vec::new(),
            next: None,
            held: None,
            operator: Operator::default(),
        }
    }

    /// Its size and colours.
    pub fn shape(&self) -> &WheelShape {
        &self.shape
    }

    /// Where it is in its turn.
    pub fn state(&self) -> WheelState {
        self.state
    }

    pub(crate) fn state_mut(&mut self) -> &mut WheelState {
        &mut self.state
    }

    /// Asks for a car to be stopped at the bottom.
    pub fn call(&mut self, car: usize) {
        if car < self.shape.cars && !self.calls.contains(&car) && self.held_car() != Some(car) {
            self.calls.push(car);
        }
    }

    /// The car held at the bottom now, if one is.
    pub fn held_car(&self) -> Option<usize> {
        self.held.map(|(car, _)| car)
    }

    /// How much further it must turn for a car to be at the bottom, in
    /// radians, 0 up to a full turn.
    fn to_bottom_rad(&self, car: usize) -> f64 {
        let at = self.state.angle_rad + car as f64 * TAU / self.shape.cars.max(1) as f64;
        (-FRAC_PI_2 - at).rem_euclid(TAU)
    }

    /// The first car that can still be stopped at the bottom, skipping
    /// those that are taken.
    pub fn next_car(&self, rules: &WheelRules, taken: impl Fn(usize) -> bool) -> Option<usize> {
        if let Some((car, _)) = self.held
            && !taken(car)
        {
            return Some(car);
        }
        let needed = self.stopping_rad(rules);
        (0..self.shape.cars)
            .filter(|car| !taken(*car))
            .min_by(|a, b| {
                self.reach_rad(*a, needed)
                    .total_cmp(&self.reach_rad(*b, needed))
            })
    }

    /// How much further it turns before it can stop, in radians.
    fn stopping_rad(&self, rules: &WheelRules) -> f64 {
        self.state.rate_rad_s.powi(2) / (2.0 * rules.ease_rad_s2.max(1e-3))
    }

    /// How much further it turns before a car can be stopped at the
    /// bottom: a full turn more if there is no longer room to stop.
    fn reach_rad(&self, car: usize, needed_rad: f64) -> f64 {
        let to = self.to_bottom_rad(car);
        if to < needed_rad { to + TAU } else { to }
    }

    /// Runs the wheel for a step. Returns the car that has just stopped
    /// at the bottom, if one has.
    pub fn step(&mut self, dt_s: f64, rules: &WheelRules, powered: bool) -> Option<usize> {
        self.state.powered = powered;
        if let Some((car, left)) = self.held {
            self.held = (left > dt_s).then_some((car, left - dt_s));
            return None;
        }
        if self.next.is_none() {
            let needed = self.stopping_rad(rules);
            self.next = self.calls.iter().copied().min_by(|a, b| {
                self.reach_rad(*a, needed)
                    .total_cmp(&self.reach_rad(*b, needed))
            });
        }
        let usual = rules.turns_per_min.max(0.0) * TAU / 60.0;
        let ease = rules.ease_rad_s2.max(1e-3);
        let running = rules.enabled >= 0.5;
        let mut wanted = match (powered && running, self.next.is_some()) {
            (true, _) => usual,
            // The standby engine turns it only for someone who asks.
            (false, true) => usual * rules.standby_share.clamp(0.0, 1.0),
            (false, false) => 0.0,
        };
        let mut left = f64::INFINITY;
        if let Some(car) = self.next {
            left = self.to_bottom_rad(car);
            if left < self.stopping_rad(rules) - AT_BOTTOM_RAD - self.state.rate_rad_s * dt_s {
                // It cannot stop in time, so it goes round again.
                left += TAU;
            }
            wanted = wanted.min((2.0 * ease * left).sqrt()).max(CREEP_RAD_S);
        }
        let change = (wanted - self.state.rate_rad_s).clamp(-ease * dt_s * 1.5, ease * dt_s);
        self.state.rate_rad_s = (self.state.rate_rad_s + change).max(0.0);
        let turn = self.state.rate_rad_s * dt_s;
        if turn + AT_BOTTOM_RAD >= left {
            self.state.angle_rad = (self.state.angle_rad + left).rem_euclid(TAU);
            self.state.rate_rad_s = 0.0;
            let car = self.next.take()?;
            self.calls.retain(|called| *called != car);
            self.held = Some((car, rules.hold_s.max(0.0)));
            return Some(car);
        }
        self.state.angle_rad = (self.state.angle_rad + turn).rem_euclid(TAU);
        None
    }

    /// Where the middle of a car's floor is, in metres from the foot of
    /// the wheel, when the wheel is at an angle in radians: X along the
    /// wheel, Y up, Z along the axle.
    pub fn car_floor_m(&self, car: usize, angle_rad: f64) -> Vec3 {
        let at = angle_rad + car as f64 * TAU / self.shape.cars.max(1) as f64;
        let radius = f64::from(self.shape.radius_m);
        Vec3::new(
            (at.cos() * radius) as f32,
            self.shape.hub_m + (at.sin() * radius) as f32 - self.shape.floor_m,
            0.0,
        )
    }

    /// Where the feet of someone sitting on the bench of a car are, in metres
    /// from the middle of its floor. They face the post, along -X.
    pub fn seat_m(&self) -> Vec3 {
        Vec3::X * (car_width_m(&self.shape) * BENCH_OUT_SHARE)
    }

    /// Where the feet of someone on the bench across from [`BigWheel::seat_m`]
    /// are. They face the post, along X.
    pub fn seat_across_m(&self) -> Vec3 {
        -self.seat_m()
    }

    /// The parts the wheel is made of. The first stands still, the second
    /// is the wheel itself, turned by drive 0 in radians, and the rest
    /// are its cars.
    pub fn assembly(&self) -> Assembly {
        let shape = &self.shape;
        let mut parts = vec![
            Part {
                name: "legs".to_owned(),
                on: None,
                at: Vec3::ZERO,
                connection: Connection::Fixed,
                pieces: legs(shape),
            },
            Part {
                name: "wheel".to_owned(),
                on: Some(0),
                at: Vec3::Y * shape.hub_m,
                connection: Connection::Axle {
                    axis: Vec3::Z,
                    drive: 0,
                },
                pieces: rim(shape),
            },
        ];
        for car in 0..shape.cars {
            let at = angle_of(car, shape.cars);
            let color = shape
                .car_colors
                .get(car % shape.car_colors.len().max(1))
                .copied()
                .unwrap_or(shape.frame_color);
            parts.push(Part {
                name: format!("car {}", car + 1),
                on: Some(1),
                at: Vec3::new(at.cos(), at.sin(), 0.0) * shape.radius_m,
                connection: Connection::Hangs,
                pieces: car_pieces(shape, color),
            });
        }
        // Every part above is on one before it, so this cannot fail.
        Assembly::new(parts).unwrap_or_default()
    }
}

/// How far round the wheel a car hangs, in radians.
fn angle_of(car: usize, cars: usize) -> f32 {
    (car as f64 * TAU / cars.max(1) as f64) as f32
}

/// The legs, the axle and the step people get on from.
fn legs(shape: &WheelShape) -> Vec<Piece> {
    /// How far apart a pair of legs stands, as a share of the height.
    const SPREAD: f32 = 0.42;
    /// How thick a leg is, in metres.
    const LEG_M: f32 = 0.45;
    let mut pieces = Vec::new();
    let hub = Vec3::Y * shape.hub_m;
    let out = shape.width_m * 0.5 + 0.75;
    for side in [-1.0, 1.0] {
        let top = hub + Vec3::Z * (side * out);
        for way in [-1.0, 1.0] {
            let foot = Vec3::new(way * shape.hub_m * SPREAD, 0.0, side * (out + 1.2));
            pieces.push(Piece::bar(foot, top, LEG_M, shape.frame_color));
        }
        // A brace between the legs, a third of the way up.
        let (low, share) = (shape.hub_m / 3.0, SPREAD * 2.0 / 3.0);
        let z = side * (out + 0.8);
        pieces.push(Piece::bar(
            Vec3::new(-shape.hub_m * share, low, z),
            Vec3::new(shape.hub_m * share, low, z),
            LEG_M * 0.5,
            shape.frame_color,
        ));
    }
    pieces.push(Piece::bar(
        hub - Vec3::Z * out,
        hub + Vec3::Z * out,
        0.5,
        shape.frame_color,
    ));
    let step = (shape.hub_m - shape.radius_m - shape.floor_m).max(0.1);
    pieces.push(Piece::block(
        Vec3::new(0.0, step * 0.25, 0.0),
        Vec3::new(5.0, step * 0.5, shape.width_m + 3.0),
        [0.32, 0.24, 0.17, 1.0],
    ));
    pieces
}

/// The two rims, the spokes with their lamps, and the bars the cars hang on.
fn rim(shape: &WheelShape) -> Vec<Piece> {
    /// How many lamps there are along a spoke.
    const LAMPS: usize = 6;
    let mut pieces = Vec::new();
    let half = shape.width_m * 0.5;
    for car in 0..shape.cars {
        let (at, next) = (angle_of(car, shape.cars), angle_of(car + 1, shape.cars));
        let out = Vec3::new(at.cos(), at.sin(), 0.0);
        let after = Vec3::new(next.cos(), next.sin(), 0.0);
        for side in [-half, half] {
            let z = Vec3::Z * side;
            pieces.push(Piece::bar(
                z,
                out * shape.radius_m + z,
                0.12,
                shape.frame_color,
            ));
            for share in [1.0, 0.62] {
                let radius = shape.radius_m * share;
                pieces.push(Piece::bar(
                    out * radius + z,
                    after * radius + z,
                    0.14,
                    shape.frame_color,
                ));
            }
            for lamp in 1..=LAMPS {
                let along = shape.radius_m * lamp as f32 / LAMPS as f32;
                pieces.push(
                    Piece::block(
                        out * along + z + Vec3::Z * (side.signum() * 0.1),
                        Vec3::new(0.2, 0.2, 0.1),
                        shape.lamp_color,
                    )
                    .lit(),
                );
            }
        }
        let end = out * shape.radius_m;
        pieces.push(Piece::bar(
            end - Vec3::Z * half,
            end + Vec3::Z * half,
            0.1,
            shape.frame_color,
        ));
    }
    pieces
}

/// The benches of a car: how high they are, in metres, and how far from the
/// post and how deep, as shares of the car's width.
const BENCH_HIGH_M: f32 = 0.42;
const BENCH_OUT_SHARE: f32 = 0.31;
const BENCH_DEEP_SHARE: f32 = 0.22;

/// How wide a car is, in metres.
fn car_width_m(shape: &WheelShape) -> f32 {
    (shape.width_m - 0.25).max(0.5)
}

/// A round car under a canopy, hanging from its pivot.
fn car_pieces(shape: &WheelShape, color: [f32; 4]) -> Vec<Piece> {
    let floor = -shape.floor_m;
    let wide = car_width_m(shape);
    let bench = Vec3::new(wide * BENCH_DEEP_SHARE, BENCH_HIGH_M, wide * 0.6);
    let pale = [0.86, 0.86, 0.84, 1.0];
    vec![
        // The tub: a floor and a low wall that flares out as it rises.
        Piece::drum(
            Vec3::Y * (floor - 0.12),
            Vec3::new(wide, 0.24, wide),
            1.0,
            shape.frame_color,
        ),
        Piece::block(
            Vec3::new(wide * 0.45, floor + 0.35, 0.0),
            Vec3::new(0.08, 0.7, wide * 0.62),
            color,
        ),
        Piece::block(
            Vec3::new(-wide * 0.45, floor + 0.35, 0.0),
            Vec3::new(0.08, 0.7, wide * 0.62),
            color,
        ),
        Piece::block(
            Vec3::new(0.0, floor + 0.35, wide * 0.45),
            Vec3::new(wide * 0.62, 0.7, 0.08),
            color,
        ),
        Piece::block(
            Vec3::new(0.0, floor + 0.35, -wide * 0.45),
            Vec3::new(wide * 0.62, 0.7, 0.08),
            color,
        ),
        // A bench on either side of the post.
        Piece::block(
            Vec3::new(wide * BENCH_OUT_SHARE, floor + BENCH_HIGH_M / 2.0, 0.0),
            bench,
            pale,
        ),
        Piece::block(
            Vec3::new(-wide * BENCH_OUT_SHARE, floor + BENCH_HIGH_M / 2.0, 0.0),
            bench,
            pale,
        ),
        // The post it hangs by, and the canopy over it.
        Piece::drum(
            Vec3::Y * (floor * 0.5),
            Vec3::new(0.09, shape.floor_m, 0.09),
            1.0,
            pale,
        ),
        Piece::drum(
            Vec3::Y * 0.2,
            Vec3::new(wide * 1.25, 0.5, wide * 1.25),
            0.08,
            color,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn run(wheel: &mut BigWheel, rules: &WheelRules, seconds: f64, powered: bool) -> Vec<usize> {
        (0..(seconds / DT) as usize)
            .filter_map(|_| wheel.step(DT, rules, powered))
            .collect()
    }

    #[test]
    fn it_turns_at_its_rate() {
        let rules = WheelRules::default();
        let mut wheel = BigWheel::new(WheelShape::default());
        assert!(run(&mut wheel, &rules, 30.0, true).is_empty());
        let rate = wheel.state().rate_rad_s;
        assert!((rate - 2.5 * TAU / 60.0).abs() < 1e-9, "{rate}");
        let before = wheel.state();
        run(&mut wheel, &rules, 2.0, true);
        let guessed = before.after(2.0).angle_rad;
        assert!((guessed - wheel.state().angle_rad).abs() < 1e-6);
    }

    #[test]
    fn a_called_car_stops_at_the_bottom_and_the_wheel_goes_on() {
        let rules = WheelRules::default();
        let mut wheel = BigWheel::new(WheelShape::default());
        run(&mut wheel, &rules, 17.3, true);
        for car in 0..wheel.shape().cars {
            wheel.call(car);
            let mut steps = 0;
            while wheel.step(DT, &rules, true) != Some(car) {
                steps += 1;
                assert!(steps < 60 * 60, "car {car} never came down");
            }
            assert_eq!(wheel.state().rate_rad_s, 0.0);
            let floor = wheel.car_floor_m(car, wheel.state().angle_rad);
            assert!(floor.x.abs() < 0.02, "car {car} stopped at {floor:?}");
            assert!((floor.y - 0.6).abs() < 0.01, "{floor:?}");
            assert_eq!(wheel.held_car(), Some(car));
            // Held for a while, and then on its way again.
            run(&mut wheel, &rules, rules.hold_s + 3.0, true);
            assert_eq!(wheel.held_car(), None);
            assert!(wheel.state().rate_rad_s > 0.05);
        }
    }

    #[test]
    fn it_never_jerks() {
        let rules = WheelRules::default();
        let mut wheel = BigWheel::new(WheelShape::default());
        run(&mut wheel, &rules, 20.0, true);
        let car = wheel.next_car(&rules, |_| false).unwrap();
        wheel.call(car);
        let mut before = wheel.state().rate_rad_s;
        for _ in 0..600 {
            wheel.step(DT, &rules, true);
            let now = wheel.state().rate_rad_s;
            assert!((now - before).abs() < 0.02, "{before} to {now}");
            before = now;
        }
    }

    #[test]
    fn the_next_car_is_one_there_is_room_to_stop_for() {
        let rules = WheelRules::default();
        let mut wheel = BigWheel::new(WheelShape::default());
        run(&mut wheel, &rules, 20.0, true);
        let car = wheel.next_car(&rules, |_| false).unwrap();
        wheel.call(car);
        let mut seconds = 0.0;
        while wheel.step(DT, &rules, true).is_none() {
            seconds += DT;
        }
        assert!(seconds < 9.0, "{seconds} s");
        let other = wheel.next_car(&rules, |taken| taken == car).unwrap();
        assert_ne!(other, car);
    }

    #[test]
    fn without_power_it_stops_and_only_the_standby_engine_moves_it() {
        let rules = WheelRules::default();
        let mut wheel = BigWheel::new(WheelShape::default());
        run(&mut wheel, &rules, 20.0, true);
        run(&mut wheel, &rules, 10.0, false);
        let stopped = wheel.state();
        assert_eq!(stopped.rate_rad_s, 0.0);
        assert!(!stopped.powered);
        run(&mut wheel, &rules, 10.0, false);
        assert_eq!(wheel.state(), stopped);
        wheel.call(3);
        assert_eq!(run(&mut wheel, &rules, 120.0, false), vec![3]);
    }

    #[test]
    fn its_parts_are_where_its_cars_are() {
        let wheel = BigWheel::new(WheelShape::default());
        let machine = wheel.assembly();
        assert_eq!(machine.parts().len(), 22);
        let placed = machine.placed(&[1.3]);
        for car in 0..20 {
            let floor = wheel.car_floor_m(car, 1.3);
            let hangs = placed[car + 2].at - Vec3::Y * wheel.shape().floor_m;
            assert!((floor - hangs).length() < 1e-4, "{floor:?} {hangs:?}");
        }
    }

    #[test]
    fn a_bar_runs_from_end_to_end() {
        for to in [
            Vec3::new(3.0, 1.0, -2.0),
            Vec3::new(-1.0, 4.0, 0.5),
            Vec3::new(1.0, 1.0, 6.0),
        ] {
            let from = Vec3::ONE;
            let piece = Piece::bar(from, to, 0.1, [1.0; 4]);
            let end = piece.center + piece.rotation.rotate(Vec3::X * piece.size.x * 0.5);
            assert!((end - to).length() < 1e-4, "{end:?} {to:?}");
        }
    }
}
