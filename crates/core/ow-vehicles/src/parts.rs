//! The parts a vehicle is bolted together from, and how they come off it.
//!
//! Each part is held by fixings that stand so much of the blows that reach them: past one
//! limit the part hangs loose, past a second it comes off. What the vehicle can still do
//! without it follows from [`Parts::handling`].

use ow_math::{SeededRng, Vec3};
use ow_rules::rule_struct;

/// The most parts any vehicle has.
pub const MOST_PARTS: usize = 12;
/// How many bits say how one part is.
const BITS: u32 = 2;
/// The strain on the fixings of a part that is known only to hang loose or to be off, as a
/// share of the way past the limit.
const JUST_PAST: f64 = 1.02;
/// How far the fixings of one vehicle may be weaker or stronger than those of another, as
/// a share.
const VARIES: f64 = 0.2;
/// How much harder a blow is on a part that hangs loose already.
const LOOSE_FEELS: f64 = 1.5;

/// A vehicle made of parts that can come off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Build {
    /// A car on four wheels.
    Car,
    /// A motorcycle.
    Motorcycle,
    /// An open boat with an outboard motor.
    Boat,
    /// A light aeroplane on wheels.
    Aeroplane,
    /// The same on floats.
    Seaplane,
    /// A light helicopter on skids.
    Helicopter,
    /// A light jet with two engines at its tail.
    Jet,
    /// A heavy helicopter on wheels.
    HeavyHelicopter,
}

/// How a part is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Held {
    /// As it was made.
    #[default]
    Fast,
    /// It hangs by what is left of its fixings.
    Loose,
    /// It has come off.
    Off,
}

/// One part of a vehicle, and what holds it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartKind {
    /// What it is called.
    pub name: &'static str,
    /// What it weighs, in kilograms.
    pub mass_kg: f64,
    /// The share of the vehicle's whole strength that blows on this part may take before it
    /// hangs loose, and before it comes off.
    pub stands: (f64, f64),
    /// How much of a blow on the front, the back, the left, the right and from below
    /// reaches it, 0 to 1.
    pub feels: [f64; 5],
    /// What a new one costs, in dollars.
    pub dollars: f64,
}

const fn part(
    name: &'static str,
    mass_kg: f64,
    stands: (f64, f64),
    feels: [f64; 5],
    dollars: f64,
) -> PartKind {
    PartKind {
        name,
        mass_kg,
        stands,
        feels,
        dollars,
    }
}

/// The parts of a car by their numbers.
pub mod car_part {
    /// The hood over the engine.
    pub const HOOD: usize = 0;
    /// The lid of the trunk, or the door at the back.
    pub const TRUNK: usize = 1;
    /// The front bumper.
    pub const FRONT_BUMPER: usize = 2;
    /// The rear bumper.
    pub const REAR_BUMPER: usize = 3;
    /// The front door on the left.
    pub const LEFT_DOOR: usize = 4;
    /// The front door on the right.
    pub const RIGHT_DOOR: usize = 5;
    /// The mirror on the left.
    pub const LEFT_MIRROR: usize = 6;
    /// The mirror on the right.
    pub const RIGHT_MIRROR: usize = 7;
    /// The first of the wheels: front left, front right, rear left, rear right.
    pub const WHEELS: usize = 8;
}

/// The parts of a motorcycle by their numbers.
pub mod bike_part {
    /// The headlamp.
    pub const HEADLAMP: usize = 0;
    /// The front mudguard.
    pub const MUDGUARD: usize = 1;
    /// The exhaust pipe.
    pub const EXHAUST: usize = 2;
    /// The tail over the back wheel.
    pub const TAIL: usize = 3;
    /// The front wheel.
    pub const FRONT_WHEEL: usize = 4;
    /// The rear wheel.
    pub const REAR_WHEEL: usize = 5;
}

/// The parts of an open boat by their numbers.
pub mod boat_part {
    /// The outboard motor.
    pub const MOTOR: usize = 0;
    /// The windscreen.
    pub const WINDSCREEN: usize = 1;
    /// The deck over the bow.
    pub const FOREDECK: usize = 2;
    /// The first of the four seats.
    pub const SEATS: usize = 3;
}

/// The parts of an aeroplane by their numbers.
pub mod plane_part {
    /// The outer half of the left wing.
    pub const LEFT_WING: usize = 0;
    /// The outer half of the right wing.
    pub const RIGHT_WING: usize = 1;
    /// The left half of the tailplane.
    pub const LEFT_TAIL: usize = 2;
    /// The right half of the tailplane.
    pub const RIGHT_TAIL: usize = 3;
    /// The fin.
    pub const FIN: usize = 4;
    /// The propeller, or the left engine of a jet.
    pub const PROPELLER: usize = 5;
    /// The left wheel, or the left float.
    pub const LEFT_GEAR: usize = 6;
    /// The right wheel, or the right float.
    pub const RIGHT_GEAR: usize = 7;
    /// The nose wheel. One on floats has none.
    pub const NOSE_GEAR: usize = 8;
    /// The right engine of a jet. Others have none.
    pub const RIGHT_ENGINE: usize = 9;
}

/// The parts of a helicopter by their numbers.
pub mod helicopter_part {
    /// The main rotor.
    pub const ROTOR: usize = 0;
    /// The small rotor on the tail.
    pub const TAIL_ROTOR: usize = 1;
    /// The fins of the tail.
    pub const FINS: usize = 2;
    /// The left skid, or the left wheel of a heavy one.
    pub const LEFT_SKID: usize = 3;
    /// The right skid, or the right wheel of a heavy one.
    pub const RIGHT_SKID: usize = 4;
}

const CAR: [PartKind; 12] = [
    part("hood", 18.0, (0.18, 0.5), [1.0, 0.0, 0.1, 0.1, 0.1], 420.0),
    part(
        "trunk lid",
        16.0,
        (0.18, 0.55),
        [0.0, 1.0, 0.1, 0.1, 0.1],
        380.0,
    ),
    part(
        "front bumper",
        8.0,
        (0.08, 0.27),
        [1.0, 0.0, 0.3, 0.3, 0.2],
        260.0,
    ),
    part(
        "rear bumper",
        8.0,
        (0.08, 0.27),
        [0.0, 1.0, 0.3, 0.3, 0.2],
        240.0,
    ),
    part(
        "left door",
        28.0,
        (0.14, 0.42),
        [0.15, 0.1, 1.0, 0.0, 0.0],
        510.0,
    ),
    part(
        "right door",
        28.0,
        (0.14, 0.42),
        [0.15, 0.1, 0.0, 1.0, 0.0],
        510.0,
    ),
    part(
        "left mirror",
        1.2,
        (0.03, 0.08),
        [0.2, 0.1, 1.0, 0.0, 0.0],
        90.0,
    ),
    part(
        "right mirror",
        1.2,
        (0.03, 0.08),
        [0.2, 0.1, 0.0, 1.0, 0.0],
        90.0,
    ),
    // A wheel comes off only when the car is all but a wreck: bumps leave it to be driven on.
    part(
        "front left wheel",
        19.0,
        (0.5, 0.72),
        [0.8, 0.0, 1.0, 0.0, 0.8],
        230.0,
    ),
    part(
        "front right wheel",
        19.0,
        (0.5, 0.72),
        [0.8, 0.0, 0.0, 1.0, 0.8],
        230.0,
    ),
    part(
        "rear left wheel",
        19.0,
        (0.5, 0.72),
        [0.0, 0.8, 1.0, 0.0, 0.8],
        230.0,
    ),
    part(
        "rear right wheel",
        19.0,
        (0.5, 0.72),
        [0.0, 0.8, 0.0, 1.0, 0.8],
        230.0,
    ),
];

const MOTORCYCLE: [PartKind; 6] = [
    part(
        "headlamp",
        1.5,
        (0.05, 0.16),
        [1.0, 0.0, 0.3, 0.3, 0.0],
        120.0,
    ),
    part(
        "front mudguard",
        1.8,
        (0.08, 0.24),
        [1.0, 0.0, 0.2, 0.2, 0.5],
        95.0,
    ),
    part(
        "exhaust",
        6.0,
        (0.12, 0.4),
        [0.5, 0.6, 0.2, 1.0, 1.0],
        310.0,
    ),
    part("tail", 2.5, (0.12, 0.38), [0.2, 1.0, 0.2, 0.2, 0.0], 140.0),
    part(
        "front wheel",
        13.0,
        (0.24, 0.55),
        [1.0, 0.0, 0.5, 0.5, 0.8],
        280.0,
    ),
    part(
        "rear wheel",
        16.0,
        (0.3, 0.7),
        [0.2, 1.0, 0.5, 0.5, 0.8],
        320.0,
    ),
];

const BOAT: [PartKind; 7] = [
    // It tips up on its bracket when the hull stops, so what lies ahead seldom takes it off.
    part(
        "outboard motor",
        90.0,
        (0.2, 0.5),
        [0.3, 1.0, 0.5, 0.5, 0.8],
        2_400.0,
    ),
    part(
        "windscreen",
        9.0,
        (0.08, 0.25),
        [1.0, 0.1, 0.4, 0.4, 0.2],
        180.0,
    ),
    part(
        "foredeck",
        24.0,
        (0.2, 0.55),
        [1.0, 0.0, 0.3, 0.3, 0.5],
        350.0,
    ),
    part(
        "helm seat",
        11.0,
        (0.3, 0.8),
        [0.8, 0.8, 0.8, 0.8, 0.8],
        160.0,
    ),
    part("seat", 11.0, (0.3, 0.8), [0.8, 0.8, 0.8, 0.8, 0.8], 160.0),
    part(
        "rear seat",
        11.0,
        (0.28, 0.65),
        [0.8, 0.8, 0.8, 0.8, 0.8],
        160.0,
    ),
    part(
        "rear seat",
        11.0,
        (0.28, 0.65),
        [0.8, 0.8, 0.8, 0.8, 0.8],
        160.0,
    ),
];

const AEROPLANE: [PartKind; 9] = [
    part(
        "left wing tip",
        48.0,
        (0.18, 0.5),
        [0.8, 0.0, 1.0, 0.1, 0.5],
        4_200.0,
    ),
    part(
        "right wing tip",
        48.0,
        (0.18, 0.5),
        [0.8, 0.0, 0.1, 1.0, 0.5],
        4_200.0,
    ),
    part(
        "left tailplane",
        11.0,
        (0.25, 0.65),
        [0.4, 1.0, 0.8, 0.0, 0.5],
        1_300.0,
    ),
    part(
        "right tailplane",
        11.0,
        (0.25, 0.65),
        [0.4, 1.0, 0.0, 0.8, 0.5],
        1_300.0,
    ),
    part("fin", 13.0, (0.3, 0.75), [0.4, 1.0, 0.6, 0.6, 0.3], 1_500.0),
    part(
        "propeller",
        17.0,
        (0.1, 0.25),
        [1.0, 0.0, 0.2, 0.2, 0.4],
        2_800.0,
    ),
    part(
        "left main wheel",
        14.0,
        (0.12, 0.35),
        [0.5, 0.2, 1.0, 0.3, 1.0],
        700.0,
    ),
    part(
        "right main wheel",
        14.0,
        (0.12, 0.35),
        [0.5, 0.2, 0.3, 1.0, 1.0],
        700.0,
    ),
    part(
        "nose wheel",
        9.0,
        (0.1, 0.28),
        [1.0, 0.0, 0.3, 0.3, 1.0],
        650.0,
    ),
];

const HELICOPTER: [PartKind; 5] = [
    part(
        "main rotor",
        80.0,
        (0.15, 0.3),
        [1.0, 0.8, 1.0, 1.0, 0.7],
        9_000.0,
    ),
    part(
        "tail rotor",
        6.0,
        (0.15, 0.4),
        [0.5, 1.0, 0.8, 0.5, 0.7],
        2_600.0,
    ),
    part(
        "tail fins",
        9.0,
        (0.25, 0.6),
        [0.5, 1.0, 0.6, 0.6, 0.6],
        1_200.0,
    ),
    part(
        "left skid",
        16.0,
        (0.18, 0.5),
        [0.5, 0.2, 1.0, 0.0, 1.0],
        900.0,
    ),
    part(
        "right skid",
        16.0,
        (0.18, 0.5),
        [0.5, 0.2, 0.0, 1.0, 1.0],
        900.0,
    ),
];

const JET: [PartKind; 10] = [
    part(
        "left wing tip",
        130.0,
        (0.2, 0.55),
        [0.8, 0.0, 1.0, 0.1, 0.5],
        38000.0,
    ),
    part(
        "right wing tip",
        130.0,
        (0.2, 0.55),
        [0.8, 0.0, 0.1, 1.0, 0.5],
        38000.0,
    ),
    part(
        "left tailplane",
        36.0,
        (0.25, 0.65),
        [0.4, 1.0, 0.8, 0.0, 0.5],
        14000.0,
    ),
    part(
        "right tailplane",
        36.0,
        (0.25, 0.65),
        [0.4, 1.0, 0.0, 0.8, 0.5],
        14000.0,
    ),
    part("fin", 48.0, (0.3, 0.75), [0.4, 1.0, 0.6, 0.6, 0.3], 16000.0),
    part(
        "left engine",
        290.0,
        (0.3, 0.6),
        [0.3, 1.0, 0.9, 0.1, 0.3],
        90000.0,
    ),
    part(
        "left main wheel",
        62.0,
        (0.15, 0.4),
        [0.5, 0.2, 1.0, 0.3, 1.0],
        8000.0,
    ),
    part(
        "right main wheel",
        62.0,
        (0.15, 0.4),
        [0.5, 0.2, 0.3, 1.0, 1.0],
        8000.0,
    ),
    part(
        "nose wheel",
        34.0,
        (0.12, 0.32),
        [1.0, 0.0, 0.3, 0.3, 1.0],
        6500.0,
    ),
    part(
        "right engine",
        290.0,
        (0.3, 0.6),
        [0.3, 1.0, 0.1, 0.9, 0.3],
        90000.0,
    ),
];

const HEAVY_HELICOPTER: [PartKind; 5] = [
    part(
        "main rotor",
        420.0,
        (0.15, 0.3),
        [1.0, 0.8, 1.0, 1.0, 0.7],
        60000.0,
    ),
    part(
        "tail rotor",
        42.0,
        (0.15, 0.4),
        [0.5, 1.0, 0.8, 0.5, 0.7],
        14000.0,
    ),
    part(
        "tail fins",
        38.0,
        (0.25, 0.6),
        [0.5, 1.0, 0.6, 0.6, 0.6],
        7000.0,
    ),
    part(
        "left main wheel",
        70.0,
        (0.18, 0.5),
        [0.5, 0.2, 1.0, 0.0, 1.0],
        5000.0,
    ),
    part(
        "right main wheel",
        70.0,
        (0.18, 0.5),
        [0.5, 0.2, 0.0, 1.0, 1.0],
        5000.0,
    ),
];

impl Build {
    /// The parts it has, by their numbers.
    pub fn parts(self) -> &'static [PartKind] {
        match self {
            Self::Car => &CAR,
            Self::Motorcycle => &MOTORCYCLE,
            Self::Boat => &BOAT,
            Self::Aeroplane => &AEROPLANE,
            Self::Seaplane => &AEROPLANE[..plane_part::NOSE_GEAR],
            Self::Helicopter => &HELICOPTER,
            Self::Jet => &JET,
            Self::HeavyHelicopter => &HEAVY_HELICOPTER,
        }
    }

    /// What a part is called.
    pub fn part_name(self, number: usize) -> &'static str {
        match (self, number) {
            (Self::Seaplane, plane_part::LEFT_GEAR) => "left float",
            (Self::Seaplane, plane_part::RIGHT_GEAR) => "right float",
            _ => self.parts().get(number).map_or("part", |part| part.name),
        }
    }
}

rule_struct! {
    /// How vehicles come apart.
    pub struct PartRules under "parts" {
        /// 1 lets parts hang loose and come off; 0 keeps every vehicle in one piece.
        enabled: 1.0,
        /// How much more than as shipped the fixings of every part stand.
        strength: 1.0,
        /// How far a part that hangs loose is dragged along before it comes off, in
        /// kilometres. 0 has it hang on for ever.
        hangs_km: 1.5,
        /// What new parts cost, as a share of what they do as shipped.
        price: 0.2,
    }
}

/// How each part of a vehicle is held: two bits for each, which is how they are sent and
/// saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Parts(u32);

impl Parts {
    /// Nothing is loose and nothing is missing.
    pub const WHOLE: Self = Self(0);

    /// The bits that stand for them.
    pub fn bits(self) -> u32 {
        self.0
    }

    /// What such bits stand for, or nothing when they say what cannot be.
    pub fn from_bits(bits: u32) -> Option<Self> {
        let is_sound =
            bits >> (MOST_PARTS as u32 * BITS) == 0 && bits & (bits >> 1) & 0x55_5555 == 0;
        is_sound.then_some(Self(bits))
    }

    /// How a part is held.
    pub fn held(self, number: usize) -> Held {
        if number >= MOST_PARTS {
            return Held::Fast;
        }
        match (self.0 >> (number as u32 * BITS)) & 3 {
            0 => Held::Fast,
            1 => Held::Loose,
            _ => Held::Off,
        }
    }

    /// The same with one part held so.
    pub fn with(self, number: usize, held: Held) -> Self {
        if number >= MOST_PARTS {
            return self;
        }
        let at = number as u32 * BITS;
        Self(self.0 & !(3 << at) | (held as u32) << at)
    }

    /// The numbers of the parts that are held so.
    pub fn that_are(self, held: Held) -> impl Iterator<Item = usize> {
        (0..MOST_PARTS).filter(move |number| self.held(*number) == held)
    }

    /// Whether a part has come off.
    pub fn is_off(self, number: usize) -> bool {
        self.held(number) == Held::Off
    }

    /// How the four wheels of a car are held: front left, front right, rear left, rear
    /// right.
    pub fn wheels(self) -> [Held; 4] {
        std::array::from_fn(|wheel| self.held(car_part::WHEELS + wheel))
    }

    /// What a vehicle can still do with its parts like this. The wheels of a car are not
    /// counted: [`Car`](crate::Car) goes on each of them by itself.
    pub fn handling(self, build: Build) -> Handling {
        let mut left = Handling::default();
        if self == Self::WHOLE {
            return left;
        }
        // What is left of something with this part loose, and without it.
        let of = |number: usize, loose: f64, off: f64| match self.held(number) {
            Held::Fast => 1.0,
            Held::Loose => loose,
            Held::Off => off,
        };
        match build {
            Build::Car => {
                use car_part::{FRONT_BUMPER, HOOD, LEFT_DOOR, REAR_BUMPER, RIGHT_DOOR, TRUNK};
                // What stands out into the air holds a car back more than a hole does.
                for number in [
                    HOOD,
                    TRUNK,
                    LEFT_DOOR,
                    RIGHT_DOOR,
                    FRONT_BUMPER,
                    REAR_BUMPER,
                ] {
                    left.drag *= of(number, 1.22, 1.08);
                }
            }
            Build::Motorcycle => {
                use bike_part::{EXHAUST, FRONT_WHEEL, REAR_WHEEL};
                left.power =
                    of(EXHAUST, 0.95, 0.85) * of(FRONT_WHEEL, 0.6, 0.0) * of(REAR_WHEEL, 0.5, 0.0);
                left.grip = of(FRONT_WHEEL, 0.6, 0.25) * of(REAR_WHEEL, 0.7, 0.3);
                // On its forks or its frame it scrapes to a stop.
                left.scrapes = 1.0 - of(FRONT_WHEEL, 0.96, 0.5).min(of(REAR_WHEEL, 0.96, 0.5));
            }
            Build::Boat => {
                left.power = of(boat_part::MOTOR, 0.45, 0.0);
                left.steering = of(boat_part::MOTOR, 0.6, 0.35);
                left.drag = of(boat_part::FOREDECK, 1.15, 1.3);
            }
            Build::Aeroplane | Build::Seaplane | Build::Jet => {
                use plane_part::*;
                let wings = [LEFT_WING, RIGHT_WING].map(|wing| of(wing, 0.93, 0.62));
                left.lift = (wings[0] + wings[1]) * 0.5;
                // It falls towards the wing that is the shorter.
                left.rolls = ((wings[1] - wings[0]) * -ROLLS_FOR_LIFT).clamp(-1.0, 1.0);
                left.power = if build == Build::Jet {
                    (of(PROPELLER, 0.55, 0.0) + of(RIGHT_ENGINE, 0.55, 0.0)) * 0.5
                } else {
                    of(PROPELLER, 0.55, 0.0)
                };
                left.steering = (of(LEFT_TAIL, 0.8, 0.45) + of(RIGHT_TAIL, 0.8, 0.45)) * 0.5;
                left.tracks = of(FIN, 0.8, 0.25);
                for number in [LEFT_WING, RIGHT_WING, LEFT_GEAR, RIGHT_GEAR] {
                    left.drag *= of(number, 1.25, 1.1);
                }
                let gear = [LEFT_GEAR, RIGHT_GEAR, NOSE_GEAR].map(|gear| of(gear, 0.97, 0.7));
                left.scrapes = 1.0 - gear.into_iter().fold(1.0, f64::min);
            }
            Build::Helicopter | Build::HeavyHelicopter => {
                use helicopter_part::{FINS, ROTOR, TAIL_ROTOR};
                left.lift = of(ROTOR, 0.85, 0.0);
                left.power = of(ROTOR, 0.85, 0.0);
                left.steering = of(TAIL_ROTOR, 0.4, 0.0);
                // Nothing holds the body against the turning of the rotor.
                left.rolls = 1.0 - of(TAIL_ROTOR, 0.85, 0.0);
                left.tracks = of(FINS, 0.8, 0.5);
            }
        }
        left
    }
}

/// How hard an aeroplane falls to one side for each share of its lift that is missing there,
/// against full use of its stick.
const ROLLS_FOR_LIFT: f64 = 2.1;

/// What a vehicle can do with parts of it loose or missing, against what it did whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Handling {
    /// The share of its thrust that is left.
    pub power: f64,
    /// The share of its hold on the ground that is left.
    pub grip: f64,
    /// The share of its lift that is left.
    pub lift: f64,
    /// How well it answers to being steered, as a share.
    pub steering: f64,
    /// How well it keeps to the way it points, as a share.
    pub tracks: f64,
    /// How many times its drag it has.
    pub drag: f64,
    /// How hard it turns over by itself, against what its controls can do: to the right
    /// when above 0. A helicopter turns round instead.
    pub rolls: f64,
    /// How hard what it stands on scrapes over the ground, as a share of its weight.
    pub scrapes: f64,
}

impl Default for Handling {
    fn default() -> Self {
        Self {
            power: 1.0,
            grip: 1.0,
            lift: 1.0,
            steering: 1.0,
            tracks: 1.0,
            drag: 1.0,
            rolls: 0.0,
            scrapes: 0.0,
        }
    }
}

/// The fixings of all the parts of one vehicle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fixings {
    build: Build,
    /// How much of a vehicle's strength the blows on each part would have taken.
    strain: [f64; MOST_PARTS],
    /// How much more or less than others of its kind each stands.
    stands: [f64; MOST_PARTS],
    parts: Parts,
    /// Whether nothing of it ever comes off.
    is_one_piece: bool,
}

impl Fixings {
    /// Those of a vehicle whose parts are held like this. No two seeds give fixings that
    /// are quite as strong.
    pub fn new(build: Build, seed: u64, parts: Parts) -> Self {
        let from = SeededRng::new(seed);
        let stands = std::array::from_fn(|number| {
            from.fork(number as u64).range(1.0 - VARIES, 1.0 + VARIES)
        });
        let mut fixings = Self {
            build,
            strain: [0.0; MOST_PARTS],
            stands,
            parts: Parts::WHOLE,
            is_one_piece: false,
        };
        for (number, kind) in build.parts().iter().enumerate() {
            let held = parts.held(number);
            fixings.parts = fixings.parts.with(number, held);
            fixings.strain[number] = match held {
                Held::Fast => 0.0,
                Held::Loose => kind.stands.0 * stands[number] * JUST_PAST,
                Held::Off => kind.stands.1 * stands[number] * JUST_PAST,
            };
        }
        fixings
    }

    /// Those of a vehicle that is built in one piece, such as a trailer: no blow takes
    /// anything off it.
    pub fn one_piece(build: Build) -> Self {
        Self {
            is_one_piece: true,
            ..Self::new(build, 0, Parts::WHOLE)
        }
    }

    /// How the parts are held now.
    pub fn parts(&self) -> Parts {
        self.parts
    }

    /// Which vehicle they are of.
    pub fn build(&self) -> Build {
        self.build
    }

    /// Takes a blow that costs the vehicle `share` of its strength, from something that
    /// lies `towards` in the vehicle's own axes, and gives the parts that came off, by
    /// their numbers.
    pub fn struck(&mut self, towards: Vec3, share: f64, rules: &PartRules) -> Vec<usize> {
        let far = towards.x.abs().max(towards.y.abs()).max(towards.z.abs());
        if far <= 0.0 || !share.is_finite() || share <= 0.0 {
            return Vec::new();
        }
        let [x, y, z] = (towards / far).to_array().map(f64::from);
        let sides = [-z, z, -x, x, -y];
        self.strained(rules, |kind, held| {
            let felt = sides.iter().zip(kind.feels);
            let felt = felt.map(|(side, feels)| side.max(0.0) * feels);
            let more = if held == Held::Loose {
                LOOSE_FEELS
            } else {
                1.0
            };
            felt.fold(0.0, f64::max) * share * more
        })
    }

    /// Drags what hangs loose along for so many metres, and gives the parts that came off.
    pub fn dragged(&mut self, metres: f64, rules: &PartRules) -> Vec<usize> {
        let hangs_m = rules.hangs_km * 1_000.0;
        let none_hangs = self.parts.that_are(Held::Loose).next().is_none();
        if none_hangs || hangs_m <= 0.0 || !metres.is_finite() || metres <= 0.0 {
            return Vec::new();
        }
        self.strained(rules, |kind, held| match held {
            Held::Loose => (kind.stands.1 - kind.stands.0) * metres / hangs_m,
            _ => 0.0,
        })
    }

    /// Strains each part by so much, and gives the parts that came off.
    fn strained(&mut self, rules: &PartRules, by: impl Fn(&PartKind, Held) -> f64) -> Vec<usize> {
        let mut off = Vec::new();
        if rules.enabled < 0.5 || self.is_one_piece {
            return off;
        }
        let strength = rules.strength.max(1e-3);
        for (number, kind) in self.build.parts().iter().enumerate() {
            let held = self.parts.held(number);
            if held == Held::Off {
                continue;
            }
            self.strain[number] += by(kind, held) / strength;
            let now = self.held_at(number, kind).max(held);
            self.parts = self.parts.with(number, now);
            if now == Held::Off {
                off.push(number);
            }
        }
        off
    }

    fn held_at(&self, number: usize, kind: &PartKind) -> Held {
        let strain = self.strain[number] / self.stands[number];
        if strain >= kind.stands.1 {
            Held::Off
        } else if strain >= kind.stands.0 {
            Held::Loose
        } else {
            Held::Fast
        }
    }

    /// Takes a part off at once, whatever holds it. Says whether it was still on.
    pub fn tear_off(&mut self, number: usize) -> bool {
        let kinds = self.build.parts();
        let Some(kind) = kinds.get(number).filter(|_| !self.is_one_piece) else {
            return false;
        };
        let was_on = !self.parts.is_off(number);
        self.strain[number] = kind.stands.1 * self.stands[number] * JUST_PAST;
        self.parts = self.parts.with(number, Held::Off);
        was_on
    }

    /// Puts everything back as it was made.
    pub fn mend(&mut self) {
        self.strain = [0.0; MOST_PARTS];
        self.parts = Parts::WHOLE;
    }

    /// Fastens what hangs loose. What has come off stays off.
    pub fn fasten_loose(&mut self) {
        for number in self.parts.that_are(Held::Loose) {
            self.strain[number] = 0.0;
            self.parts = self.parts.with(number, Held::Fast);
        }
    }

    /// What the new parts cost that it needs, in dollars. Something loose is put back for a
    /// quarter of that.
    pub fn new_parts_dollars(&self, rules: &PartRules) -> f64 {
        const PUT_BACK: f64 = 0.25;
        let kinds = self.build.parts().iter().enumerate();
        let dollars: f64 = kinds
            .map(|(number, kind)| match self.parts.held(number) {
                Held::Fast => 0.0,
                Held::Loose => kind.dollars * PUT_BACK,
                Held::Off => kind.dollars,
            })
            .sum();
        dollars * rules.price.max(0.0)
    }
}

impl PartialOrd for Held {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Held {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (*self as u8).cmp(&(*other as u8))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILDS: [Build; 8] = [
        Build::Car,
        Build::Motorcycle,
        Build::Boat,
        Build::Aeroplane,
        Build::Seaplane,
        Build::Helicopter,
        Build::Jet,
        Build::HeavyHelicopter,
    ];
    const AHEAD: Vec3 = Vec3::new(0.0, 0.0, -1.0);

    #[test]
    fn nothing_comes_off_what_is_one_piece() {
        let mut fixings = Fixings::one_piece(Build::Car);
        let off = fixings.struck(Vec3::Z, 5.0, &PartRules::default());
        assert!(off.is_empty() && !fixings.tear_off(0));
        assert_eq!(fixings.parts(), Parts::WHOLE);
    }

    #[test]
    fn every_part_can_come_off_and_its_state_reads_back() {
        for build in BUILDS {
            assert!(build.parts().len() <= MOST_PARTS);
            for (number, kind) in build.parts().iter().enumerate() {
                assert!(
                    kind.stands.0 < kind.stands.1 && kind.stands.0 > 0.0,
                    "{kind:?}"
                );
                assert!(kind.feels.iter().any(|feels| *feels >= 0.8), "{kind:?}");
                for held in [Held::Fast, Held::Loose, Held::Off] {
                    let parts = Parts::WHOLE.with(number, held);
                    assert_eq!(parts.held(number), held);
                    assert_eq!(Parts::from_bits(parts.bits()), Some(parts));
                    let again = Fixings::new(build, 7, parts);
                    assert_eq!(again.parts(), parts);
                }
            }
        }
        assert_eq!(Parts::from_bits(3), None);
        assert_eq!(Parts::from_bits(1 << 24), None);
    }

    #[test]
    fn a_harder_blow_costs_more_and_only_on_its_side() {
        let rules = PartRules::default();
        let after = |share: f64, towards: Vec3| {
            let mut car = Fixings::new(Build::Car, 3, Parts::WHOLE);
            let off = car.struck(towards, share, &rules);
            assert_eq!(off, car.parts().that_are(Held::Off).collect::<Vec<_>>());
            car.parts()
        };
        assert_eq!(after(0.02, AHEAD), Parts::WHOLE);
        let light = after(0.13, AHEAD);
        assert_eq!(light.held(car_part::FRONT_BUMPER), Held::Loose);
        assert_eq!(light.held(car_part::HOOD), Held::Fast);
        let hard = after(0.9, AHEAD);
        for part in [car_part::HOOD, car_part::FRONT_BUMPER, car_part::WHEELS] {
            assert_eq!(hard.held(part), Held::Off);
        }
        for part in [car_part::TRUNK, car_part::REAR_BUMPER, car_part::WHEELS + 3] {
            assert_eq!(hard.held(part), Held::Fast);
        }
        let left = after(0.6, Vec3::new(-1.0, 0.0, 0.1));
        assert_eq!(left.held(car_part::LEFT_DOOR), Held::Off);
        assert_eq!(left.held(car_part::RIGHT_DOOR), Held::Fast);
    }

    #[test]
    fn what_hangs_loose_falls_off_down_the_road_and_mending_puts_it_back() {
        let rules = PartRules::default();
        let mut car = Fixings::new(Build::Car, 3, Parts::WHOLE);
        car.struck(AHEAD, 0.13, &rules);
        let price = car.new_parts_dollars(&rules);
        assert!(price > 0.0);
        let mut off = Vec::new();
        for _ in 0..200 {
            off.extend(car.dragged(10.0, &rules));
        }
        assert_eq!(off, [car_part::FRONT_BUMPER]);
        assert!(car.new_parts_dollars(&rules) > price);
        car.mend();
        assert_eq!(car.parts(), Parts::WHOLE);
        assert_eq!(car.new_parts_dollars(&rules), 0.0);
        assert!(car.dragged(1.0e6, &rules).is_empty());
    }

    #[test]
    fn with_the_rule_off_nothing_comes_off() {
        let rules = PartRules {
            enabled: 0.0,
            ..PartRules::default()
        };
        let mut car = Fixings::new(Build::Car, 3, Parts::WHOLE);
        assert!(car.struck(AHEAD, 1.0, &rules).is_empty());
        assert_eq!(car.parts(), Parts::WHOLE);
    }

    #[test]
    fn what_is_missing_is_felt() {
        for build in BUILDS {
            assert_eq!(Parts::WHOLE.handling(build), Handling::default());
        }
        let off = |number| Parts::WHOLE.with(number, Held::Off);
        assert_eq!(off(boat_part::MOTOR).handling(Build::Boat).power, 0.0);
        assert_eq!(
            off(bike_part::REAR_WHEEL).handling(Build::Motorcycle).power,
            0.0
        );
        // Without its left wing tip an aeroplane rolls to the left, and can be held.
        let plane = off(plane_part::LEFT_WING).handling(Build::Aeroplane);
        assert!(plane.rolls < -0.5 && plane.rolls > -1.0, "{plane:?}");
        assert!(plane.lift < 0.9 && plane.lift > 0.7);
        assert!(off(plane_part::RIGHT_WING).handling(Build::Aeroplane).rolls > 0.5);
        assert_eq!(
            off(helicopter_part::ROTOR).handling(Build::Helicopter).lift,
            0.0
        );
        assert_eq!(
            off(helicopter_part::TAIL_ROTOR)
                .handling(Build::Helicopter)
                .rolls,
            1.0
        );
        // A jet flies on with one of its engines.
        let jet = off(plane_part::RIGHT_ENGINE).handling(Build::Jet);
        assert_eq!(jet.power, 0.5);
        assert!(off(car_part::HOOD).handling(Build::Car).drag > 1.0);
    }
}
