//! The kinds of car, and how each differs from the one the rules describe.

use crate::CarRules;
use ow_math::Vec3;

/// What kind of car a car is. The paint it was made in says which, so that it stays the
/// kind it is wherever it is saved, sent or handed on to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CarKind {
    /// With a boot behind the cabin: the car the rules describe.
    #[default]
    Saloon,
    /// Short and light, with a door at the back.
    Hatchback,
    /// High and heavy, with a long cabin and all four wheels driven.
    Estate,
    /// With an open bed behind a short cabin, driven at the back.
    Pickup,
    /// Electric: heavy, low in balance, and driven at the back.
    Electric,
    /// Low and strong, driven at the back.
    Sports,
    /// A delivery van.
    Van,
    /// A truck with a box behind its cab.
    BoxTruck,
    /// A truck that lifts one end of another car and takes it along.
    TowTruck,
    /// A long truck with a flat bed that winches a whole car up onto it.
    CarCarrier,
    /// An electric cart for two without doors, as golfers have.
    GolfCart,
    /// An open trailer with a drawbar, which goes nowhere by itself.
    Trailer,
}

/// What sports cars, delivery vans and box trucks are painted, in linear red, green and
/// blue. The shares of the three are no other car's.
pub const SPORTS_PAINTS: [[f32; 3]; 4] = [
    [0.86, 0.66, 0.02],
    [0.78, 0.17, 0.01],
    [0.02, 0.13, 0.6],
    [0.6, 0.012, 0.02],
];
/// The paints of delivery vans.
pub const VAN_PAINTS: [[f32; 3]; 3] = [[0.84, 0.88, 0.86], [0.24, 0.17, 0.1], [0.1, 0.24, 0.36]];
/// The paints of box trucks.
pub const BOX_TRUCK_PAINTS: [[f32; 3]; 2] = [[0.8, 0.86, 0.9], [0.74, 0.42, 0.06]];
/// The paints of tow trucks.
pub const TOW_TRUCK_PAINTS: [[f32; 3]; 2] = [[0.7, 0.03, 0.05], [0.05, 0.3, 0.16]];
/// The paints of car carriers.
pub const CAR_CARRIER_PAINTS: [[f32; 3]; 2] = [[0.9, 0.5, 0.1], [0.12, 0.34, 0.5]];
/// The paints of golf carts.
pub const GOLF_CART_PAINTS: [[f32; 3]; 2] = [[0.78, 0.79, 0.68], [0.03, 0.2, 0.09]];
/// The paints of trailers.
pub const TRAILER_PAINTS: [[f32; 3]; 2] = [[0.07, 0.065, 0.055], [0.3, 0.32, 0.4]];

/// How far the shares of two colours may be apart that are the same paint.
const SAME_SHARE: f32 = 0.0015;
/// The steps the shares of a paint are counted in, and how many numbers come of them.
const STEPS: f32 = 64.0;
const NUMBERS: u32 = 7;

impl CarKind {
    /// Every kind.
    pub const ALL: &'static [Self] = &[
        Self::Saloon,
        Self::Hatchback,
        Self::Estate,
        Self::Pickup,
        Self::Electric,
        Self::Sports,
        Self::Van,
        Self::BoxTruck,
        Self::TowTruck,
        Self::CarCarrier,
        Self::GolfCart,
        Self::Trailer,
    ];

    /// The kind of a car that was made in a paint of so much red, green and blue. Only
    /// their shares count: a dented and sooty car is the kind it was.
    pub fn of_paint([r, g, b]: [f32; 3]) -> Self {
        let sum = (r + g + b).max(1e-3);
        let shares = [r / sum, g / sum, b / sum];
        let is_one_of = |paints: &[[f32; 3]]| {
            paints.iter().any(|paint| {
                let whole: f32 = paint.iter().sum();
                paint
                    .iter()
                    .zip(shares)
                    .all(|(part, share)| (part / whole - share).abs() < SAME_SHARE)
            })
        };
        let of_their_own: [(&[[f32; 3]], Self); 7] = [
            (&SPORTS_PAINTS, Self::Sports),
            (&VAN_PAINTS, Self::Van),
            (&BOX_TRUCK_PAINTS, Self::BoxTruck),
            (&TOW_TRUCK_PAINTS, Self::TowTruck),
            (&CAR_CARRIER_PAINTS, Self::CarCarrier),
            (&GOLF_CART_PAINTS, Self::GolfCart),
            (&TRAILER_PAINTS, Self::Trailer),
        ];
        let own = of_their_own
            .into_iter()
            .find(|(paints, _)| is_one_of(paints));
        if let Some((_, kind)) = own {
            return kind;
        }
        let [red, green, _] = shares.map(|share| (share * STEPS).round() as u32);
        match (red * 31 + green * 17) % NUMBERS {
            0 | 3 => Self::Estate,
            1 => Self::Hatchback,
            4 => Self::Electric,
            5 => Self::Pickup,
            _ => Self::Saloon,
        }
    }

    /// The kind of a car of a width, height and length in metres.
    pub fn of_size(size_m: Vec3) -> Self {
        if size_m.z < 3.0 {
            Self::GolfCart
        } else if size_m.z > 7.5 {
            Self::CarCarrier
        } else if size_m.y > 2.9 {
            Self::BoxTruck
        } else if size_m.y > 2.1 && size_m.z > 5.9 {
            Self::TowTruck
        } else if size_m.y < 1.1 {
            Self::Trailer
        } else if size_m.y > 2.1 {
            Self::Van
        } else if size_m.y < 1.32 {
            Self::Sports
        } else if size_m.y < 1.5 {
            Self::Saloon
        } else if size_m.z < 4.25 {
            Self::Hatchback
        } else if size_m.z > 4.8 {
            Self::Pickup
        } else if size_m.y < 1.66 {
            Self::Electric
        } else {
            Self::Estate
        }
    }

    /// How many times as wide, high and long as the car the rules describe it is.
    fn larger(self) -> Vec3 {
        match self {
            Self::Saloon => Vec3::ONE,
            Self::Hatchback => Vec3::new(1.0, 1.06, 0.93),
            Self::Estate => Vec3::new(1.0, 1.2, 1.04),
            Self::Pickup => Vec3::new(1.02, 1.19, 1.12),
            Self::Electric => Vec3::new(1.0, 1.1, 1.0),
            Self::Sports => Vec3::new(1.05, 0.84, 1.0),
            Self::Van => Vec3::new(1.13, 1.72, 1.27),
            Self::BoxTruck => Vec3::new(1.26, 2.2, 1.6),
            Self::TowTruck => Vec3::new(1.2, 1.6, 1.4),
            Self::CarCarrier => Vec3::new(1.3, 1.72, 1.9),
            Self::GolfCart => Vec3::new(0.68, 1.26, 0.57),
            Self::Trailer => Vec3::new(1.08, 0.7, 0.8),
        }
    }

    /// The width, height and length of one, in metres, where the rules describe a car of
    /// `size_m`.
    pub fn size_m(self, size_m: Vec3) -> Vec3 {
        let by = self.larger();
        Vec3::new(size_m.x * by.x, size_m.y * by.y, size_m.z * by.z)
    }

    /// Whether an electric motor drives it.
    pub fn is_electric(self) -> bool {
        matches!(self, Self::Electric | Self::GolfCart)
    }

    /// Whether it carries goods in a closed box.
    pub fn is_large(self) -> bool {
        matches!(self, Self::Van | Self::BoxTruck)
    }

    /// Whether it needs more of a kerb than a car does: it is longer, or something has to get
    /// to its front.
    pub fn needs_room(self) -> bool {
        matches!(
            self,
            Self::BoxTruck | Self::TowTruck | Self::CarCarrier | Self::Trailer
        )
    }

    /// Whether somebody can drive it.
    pub fn is_driven(self) -> bool {
        self != Self::Trailer
    }

    /// Whether parts of it come off in a crash.
    pub fn comes_apart(self) -> bool {
        !matches!(self, Self::GolfCart | Self::Trailer)
    }

    /// Whether whoever is in it is open to view.
    pub fn is_open(self) -> bool {
        self == Self::GolfCart
    }

    /// How many times as heavy as a saloon it is.
    pub fn weighs(self) -> f64 {
        let saloon = CarRules::default();
        self.rules(&saloon).mass_kg / saloon.mass_kg
    }

    /// What it is, as a sentence names it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Saloon | Self::Hatchback | Self::Electric => "this car",
            Self::Estate => "this SUV",
            Self::Pickup => "this pickup",
            Self::Sports => "this sports car",
            Self::Van => "this van",
            Self::BoxTruck => "this truck",
            Self::TowTruck => "this tow truck",
            Self::CarCarrier => "this car carrier",
            Self::GolfCart => "this golf cart",
            Self::Trailer => "this trailer",
        }
    }

    /// The rules a car of this kind goes by, where `made` describes a saloon.
    pub fn rules(self, made: &CarRules) -> CarRules {
        let by = self.larger();
        let sized = CarRules {
            width_m: made.width_m * f64::from(by.x),
            height_m: made.height_m * f64::from(by.y),
            length_m: made.length_m * f64::from(by.z),
            ..*made
        };
        // The springs carry what they have to as far down as those of a saloon.
        let heavier = |by: f64| CarRules {
            mass_kg: made.mass_kg * by,
            spring_n_per_m: made.spring_n_per_m * by,
            damper_n_s_per_m: made.damper_n_s_per_m * by,
            brake_force_n: made.brake_force_n * by,
            ..sized
        };
        match self {
            Self::Saloon => *made,
            Self::Hatchback => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 0.84,
                wheelbase_m: made.wheelbase_m * 0.95,
                front_weight_share: made.front_weight_share + 0.03,
                ..heavier(0.87)
            },
            Self::Estate => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 1.3,
                rear_drive: 0.45,
                balance_height_m: made.balance_height_m * 1.27,
                wheel_radius_m: made.wheel_radius_m * 1.12,
                wheelbase_m: made.wheelbase_m * 1.03,
                front_weight_share: 0.54,
                drag_area_m2: made.drag_area_m2 * 1.3,
                ..heavier(1.3)
            },
            Self::Pickup => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 1.65,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 1.3,
                wheel_radius_m: made.wheel_radius_m * 1.18,
                wheelbase_m: made.wheelbase_m * 1.2,
                drag_area_m2: made.drag_area_m2 * 1.45,
                tyre_grip: made.tyre_grip * 0.94,
                stability: made.stability * 0.8,
                ..heavier(1.5)
            },
            Self::Electric => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 1.5,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 0.9,
                wheelbase_m: made.wheelbase_m * 1.07,
                front_weight_share: 0.49,
                drag_area_m2: made.drag_area_m2 * 0.85,
                ..heavier(1.34)
            },
            Self::Sports => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 2.1,
                red_line_rpm: made.red_line_rpm * 1.15,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 0.87,
                track_m: made.track_m * 1.05,
                front_weight_share: 0.47,
                tyre_grip: made.tyre_grip * 1.15,
                brake_force_n: made.brake_force_n * 1.3,
                spring_n_per_m: made.spring_n_per_m * 1.45,
                damper_n_s_per_m: made.damper_n_s_per_m * 1.35,
                drag_area_m2: made.drag_area_m2 * 0.95,
                steer_rate_rad_s: made.steer_rate_rad_s * 1.2,
                stability: made.stability * 0.45,
                mass_kg: made.mass_kg * 1.08,
                ..sized
            },
            Self::Van => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 1.75,
                red_line_rpm: made.red_line_rpm * 0.75,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 1.5,
                wheel_radius_m: made.wheel_radius_m * 1.1,
                wheelbase_m: made.wheelbase_m * 1.36,
                track_m: made.track_m * 1.1,
                front_weight_share: 0.52,
                drag_area_m2: made.drag_area_m2 * 2.4,
                tyre_grip: made.tyre_grip * 0.88,
                ..heavier(1.75)
            },
            Self::BoxTruck => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 3.6,
                red_line_rpm: made.red_line_rpm * 0.46,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 1.95,
                wheel_radius_m: made.wheel_radius_m * 1.32,
                suspension_travel_m: made.suspension_travel_m * 1.2,
                wheelbase_m: made.wheelbase_m * 1.6,
                track_m: made.track_m * 1.24,
                front_weight_share: 0.42,
                drag_area_m2: made.drag_area_m2 * 6.2,
                tyre_grip: made.tyre_grip * 0.75,
                max_steer_rad: made.max_steer_rad * 1.15,
                steer_rate_rad_s: made.steer_rate_rad_s * 0.6,
                // Air brakes: for its weight half as strong as those of a car.
                brake_force_n: made.brake_force_n * 2.3,
                ..heavier(4.4)
            },
            Self::TowTruck => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 3.2,
                red_line_rpm: made.red_line_rpm * 0.55,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 1.6,
                wheel_radius_m: made.wheel_radius_m * 1.26,
                suspension_travel_m: made.suspension_travel_m * 1.3,
                wheelbase_m: made.wheelbase_m * 1.45,
                track_m: made.track_m * 1.18,
                // Weight in front, for what hangs on it behind.
                front_weight_share: 0.55,
                drag_area_m2: made.drag_area_m2 * 3.0,
                tyre_grip: made.tyre_grip * 0.85,
                steer_rate_rad_s: made.steer_rate_rad_s * 0.7,
                max_steer_rad: made.max_steer_rad * 1.1,
                ..heavier(2.9)
            },
            Self::CarCarrier => CarRules {
                engine_torque_n_m: made.engine_torque_n_m * 3.6,
                red_line_rpm: made.red_line_rpm * 0.5,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 1.6,
                wheel_radius_m: made.wheel_radius_m * 1.26,
                suspension_travel_m: made.suspension_travel_m * 1.3,
                wheelbase_m: made.wheelbase_m * 1.9,
                track_m: made.track_m * 1.28,
                front_weight_share: 0.42,
                drag_area_m2: made.drag_area_m2 * 3.4,
                tyre_grip: made.tyre_grip * 0.8,
                steer_rate_rad_s: made.steer_rate_rad_s * 0.65,
                max_steer_rad: made.max_steer_rad * 1.25,
                brake_force_n: made.brake_force_n * 2.5,
                ..heavier(3.7)
            },
            Self::GolfCart => CarRules {
                // It gives up at 24 km/h or so.
                red_line_rpm: made.red_line_rpm * 0.28,
                engine_torque_n_m: made.engine_torque_n_m * 0.09,
                drag_area_m2: made.drag_area_m2 * 1.7,
                rolling_resistance: made.rolling_resistance * 2.0,
                rear_drive: 1.0,
                balance_height_m: made.balance_height_m * 0.87,
                wheel_radius_m: made.wheel_radius_m * 0.75,
                wheelbase_m: made.wheelbase_m * 0.63,
                track_m: made.track_m * 0.62,
                front_weight_share: 0.42,
                tyre_grip: made.tyre_grip * 0.85,
                ..heavier(0.4)
            },
            Self::Trailer => CarRules {
                engine_torque_n_m: 0.0,
                // Two axles close together under its middle, and none of them steers.
                wheelbase_m: made.wheelbase_m * 0.32,
                front_weight_share: 0.5,
                max_steer_rad: 0.0,
                steers_into_slide: 0.0,
                stability: 0.0,
                balance_height_m: made.balance_height_m * 1.08,
                wheel_radius_m: made.wheel_radius_m * 0.95,
                drag_area_m2: made.drag_area_m2 * 0.7,
                ..heavier(0.48)
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dented_car_stays_the_kind_it_is_and_its_size_says_which() {
        let made = CarRules::realistic();
        let size = Vec3::new(
            made.width_m as f32,
            made.height_m as f32,
            made.length_m as f32,
        );
        let mut kinds = Vec::new();
        let mixed = (0..60_u8).map(|step| {
            let step = f32::from(step);
            [0.2 + step * 0.01, 0.4, 0.8 - step * 0.009]
        });
        for paint in mixed
            .chain(SPORTS_PAINTS)
            .chain(VAN_PAINTS)
            .chain(BOX_TRUCK_PAINTS)
            .chain(TOW_TRUCK_PAINTS)
            .chain(CAR_CARRIER_PAINTS)
            .chain(GOLF_CART_PAINTS)
            .chain(TRAILER_PAINTS)
        {
            let kind = CarKind::of_paint(paint);
            assert_eq!(CarKind::of_paint(paint.map(|part| part * 0.25)), kind);
            assert_eq!(CarKind::of_size(kind.size_m(size)), kind);
            let rules = kind.rules(&made);
            assert!((rules.length_m as f32 - kind.size_m(size).z).abs() < 1e-4);
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        assert_eq!(kinds.len(), CarKind::ALL.len(), "{kinds:?}");
    }
}
