//! What a player can ride or wear that is not a car, and one of each as it is in the world.

use super::machine::Worked;
use super::rules::GearRules;
use crate::play::server::parts::Wear;
use ow_entity::{Entity, World};
use ow_flight::{Canopy, Flyer, Freefall, Helicopter, HelicopterMake, Jetpack, PlaneMake, Rigging};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_physics::BodyId;
use ow_scenario::PropKind;
use ow_session::{Appearance, NetId, PlayerActivity};
use ow_terrain::Ground;
use ow_vehicles::{
    Bike, Boat, Dinghy, Flight, FuelRules, JetSki, Leap, MachineKind, Paddleboard, Sub, Windsurfer,
};

/// How a player is off the ground without a vehicle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) enum Air {
    Freefall(Freefall),
    Wingsuit(Flyer),
    Parachute(Canopy),
    Jetpack(Jetpack),
    /// On a grappling line hooked at a place in the world, with this much
    /// line out, moving this fast in the player's local frame.
    Swinging {
        anchor: DVec3,
        length_m: f64,
        velocity: DVec3,
    },
}

impl Air {
    pub(in crate::play::server) fn activity(&self) -> PlayerActivity {
        match self {
            Self::Freefall(_) => PlayerActivity::Freefall,
            Self::Wingsuit(_) => PlayerActivity::Wingsuit,
            Self::Parachute(_) => PlayerActivity::Parachute,
            Self::Jetpack(_) => PlayerActivity::Jetpack,
            Self::Swinging { .. } => PlayerActivity::Swinging,
        }
    }

    /// Stops it going further into a wall that faces `normal`, and gives how
    /// fast it was going into it, in metres per second.
    pub(in crate::play::server) fn stop_against(&mut self, normal: DVec3) -> f64 {
        let velocity = match self {
            Self::Freefall(fall) => &mut fall.velocity,
            Self::Wingsuit(suit) => &mut suit.velocity,
            Self::Parachute(canopy) => &mut canopy.velocity,
            Self::Jetpack(pack) => &mut pack.velocity,
            Self::Swinging { velocity, .. } => velocity,
        };
        let into_m_s = (-velocity.dot(normal)).max(0.0);
        *velocity += normal * into_m_s;
        into_m_s
    }

    pub(in crate::play::server) fn velocity(&self) -> DVec3 {
        match self {
            Self::Freefall(fall) => fall.velocity,
            Self::Wingsuit(suit) => suit.velocity,
            Self::Parachute(canopy) => canopy.velocity,
            Self::Jetpack(pack) => pack.velocity,
            Self::Swinging { velocity, .. } => *velocity,
        }
    }
}

/// A vehicle moved by its own arithmetic.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) enum Craft {
    Plane {
        flyer: Flyer,
        make: PlaneMake,
        /// How its flaps, its wheels and its engines are.
        rigging: Rigging,
        throttle: f64,
        on_ground: bool,
        wrecked: bool,
    },
    Helicopter {
        machine: Helicopter,
        make: HelicopterMake,
        on_ground: bool,
        wrecked: bool,
    },
    Boat(Boat),
    Dinghy(Dinghy),
    JetSki(JetSki),
    /// A board somebody stands on with a paddle.
    Paddleboard(Paddleboard),
    /// A board somebody stands on who holds on to its sail.
    Windsurfer(Windsurfer),
    /// A kayak: a narrower hull that is paddled as a paddleboard is.
    Kayak(Paddleboard),
    Bike(Bike),
    /// A dirt bike, which leaves the ground over a hump.
    DirtBike(Bike),
    /// A bicycle: it moves as a motorcycle does, on its rider's legs.
    Cycle(Bike),
    /// A bicycle on hire from a dock.
    DockCycle(Bike),
    /// An electric scooter on hire.
    Scooter(Bike),
    /// A skateboard, for as long as somebody is on it.
    Skateboard(Bike),
    /// A pair of roller skates, for as long as somebody has them on.
    Skates(Bike),
    /// A horse, saddled.
    Horse {
        horse: Bike,
        /// Which coat it has, by its number.
        coat: u8,
        /// How it is off the ground, when it jumps.
        leap: Leap,
    },
    Sub(Sub),
    /// A machine that lifts or digs.
    Machine(Worked),
}

impl Craft {
    /// Whether it is an aircraft that stands on the ground.
    pub(in crate::play::server) fn is_on_ground(&self) -> bool {
        matches!(
            self,
            Self::Plane {
                on_ground: true,
                ..
            } | Self::Helicopter {
                on_ground: true,
                ..
            }
        )
    }

    /// What it is as a scenario puts it out, if one can.
    pub(in crate::play::server) fn prop_kind(&self) -> Option<PropKind> {
        Some(match self {
            Self::Plane { make, .. } => match make {
                PlaneMake::Light => PropKind::Aeroplane,
                PlaneMake::Seaplane => PropKind::Seaplane,
                PlaneMake::Jet => PropKind::Jet,
            },
            Self::Helicopter { make, .. } => match make {
                HelicopterMake::Light => PropKind::Helicopter,
                HelicopterMake::Heavy => PropKind::HeavyHelicopter,
            },
            Self::Boat(_) => PropKind::Boat,
            Self::Dinghy(_) => PropKind::Dinghy,
            Self::JetSki(_) => PropKind::JetSki,
            Self::Paddleboard(_) => PropKind::Paddleboard,
            Self::Windsurfer(_) => PropKind::Windsurfer,
            Self::Kayak(_) => PropKind::Kayak,
            Self::Bike(_) => PropKind::Motorcycle,
            Self::DirtBike(_) => PropKind::DirtBike,
            Self::Cycle(_) | Self::DockCycle(_) => PropKind::Bicycle,
            Self::Scooter(_)
            | Self::Skateboard(_)
            | Self::Skates(_)
            | Self::Horse { .. }
            | Self::Sub(_)
            | Self::Machine(_) => return None,
        })
    }

    /// How it is off the ground or on one wheel, for what can be.
    pub(in crate::play::server) fn flight(&self) -> Option<&Flight> {
        match self {
            Self::Bike(bike) | Self::DirtBike(bike) | Self::Cycle(bike) | Self::DockCycle(bike) => {
                Some(&bike.flight)
            }
            _ => None,
        }
    }

    /// Whether it is a jet or a heavy helicopter, which need more room than the light ones.
    pub(in crate::play::server) fn is_large(&self) -> bool {
        matches!(
            self,
            Self::Plane {
                make: PlaneMake::Jet,
                ..
            } | Self::Helicopter {
                make: HelicopterMake::Heavy,
                ..
            }
        )
    }

    /// The machine it is, if it is one.
    pub(in crate::play::server) fn machine(&self) -> Option<&Worked> {
        match self {
            Self::Machine(worked) => Some(worked),
            _ => None,
        }
    }

    /// Whether it stands where it is for good: a crane on its foot.
    pub(in crate::play::server) fn is_rooted(&self) -> bool {
        self.machine().is_some_and(|it| it.machine.kind.is_crane())
    }

    /// The same to change it.
    pub(in crate::play::server) fn machine_mut(&mut self) -> Option<&mut Worked> {
        match self {
            Self::Machine(worked) => Some(worked),
            _ => None,
        }
    }

    /// Whether it comes out of the bag of whoever rides it, and goes back into it.
    pub(in crate::play::server) fn is_from_a_bag(&self) -> bool {
        matches!(self, Self::Skateboard(_) | Self::Skates(_))
    }

    /// Whether it is one that lies on the water: a boat, or an aeroplane on floats.
    pub(in crate::play::server) fn is_of_water(&self) -> bool {
        matches!(
            self,
            Self::Boat(_)
                | Self::Dinghy(_)
                | Self::JetSki(_)
                | Self::Paddleboard(_)
                | Self::Windsurfer(_)
                | Self::Kayak(_)
                | Self::Sub(_)
                | Self::Plane {
                    make: PlaneMake::Seaplane,
                    ..
                }
        )
    }

    /// What it is called to leave it: whoever sits astride gets off.
    pub(super) fn left_by(&self) -> &'static str {
        match self {
            Self::JetSki(_)
            | Self::Paddleboard(_)
            | Self::Windsurfer(_)
            | Self::Bike(_)
            | Self::DirtBike(_)
            | Self::Cycle(_)
            | Self::DockCycle(_)
            | Self::Scooter(_)
            | Self::Horse { .. } => "get off",
            Self::Machine(worked) => match worked.machine.kind {
                MachineKind::Forklift | MachineKind::Digger => "get out",
                MachineKind::PalletTruck => "step off",
                MachineKind::QuayCrane | MachineKind::TowerCrane => "step away",
            },
            _ => "get out",
        }
    }

    pub(super) fn activity(&self) -> PlayerActivity {
        match self {
            Self::Plane { .. } => PlayerActivity::Flying,
            Self::Helicopter { .. } => PlayerActivity::Helicopter,
            Self::Boat(_) => PlayerActivity::Boating,
            Self::Dinghy(_) => PlayerActivity::Sailing,
            Self::JetSki(_) => PlayerActivity::JetSkiing,
            Self::Paddleboard(_) => PlayerActivity::Paddling,
            Self::Windsurfer(_) => PlayerActivity::Windsurfing,
            Self::Kayak(_) => PlayerActivity::Kayaking,
            Self::Bike(_)
            | Self::DirtBike(_)
            | Self::Cycle(_)
            | Self::DockCycle(_)
            | Self::Scooter(_)
            | Self::Skateboard(_)
            | Self::Skates(_)
            | Self::Horse { .. } => PlayerActivity::Riding,
            Self::Sub(_) => PlayerActivity::Submerged,
            Self::Machine(_) => PlayerActivity::Operating,
        }
    }

    pub(in crate::play::server) fn velocity(&self) -> DVec3 {
        match self {
            Self::Plane { flyer, .. } => flyer.velocity,
            Self::Helicopter { machine, .. } => machine.flyer.velocity,
            Self::Boat(boat) => boat.velocity(),
            Self::Dinghy(dinghy) => dinghy.hull.velocity(),
            Self::JetSki(ski) => ski.hull.velocity(),
            Self::Paddleboard(board) | Self::Kayak(board) => board.hull.velocity(),
            Self::Windsurfer(surfer) => surfer.board.hull.velocity(),
            Self::Bike(bike)
            | Self::Cycle(bike)
            | Self::DockCycle(bike)
            | Self::Scooter(bike)
            | Self::Skateboard(bike)
            | Self::Skates(bike)
            | Self::DirtBike(bike)
            | Self::Horse { horse: bike, .. } => bike.velocity(),
            Self::Sub(sub) => sub.velocity(),
            Self::Machine(worked) => worked.velocity(),
        }
    }

    /// What it is, in words.
    pub(in crate::play::server) fn noun(&self) -> &'static str {
        match self {
            Self::Plane { make, .. } => match make {
                PlaneMake::Light => "an aeroplane",
                PlaneMake::Seaplane => "a seaplane",
                PlaneMake::Jet => "a jet",
            },
            Self::Helicopter { make, .. } => match make {
                HelicopterMake::Light => "a helicopter",
                HelicopterMake::Heavy => "a heavy helicopter",
            },
            Self::Boat(_) => "a boat",
            Self::Dinghy(_) => "a sailing dinghy",
            Self::JetSki(_) => "a jet ski",
            Self::Paddleboard(_) => "a paddleboard",
            Self::Windsurfer(_) => "a windsurfer",
            Self::Kayak(_) => "a kayak",
            Self::DirtBike(_) => "a dirt bike",
            Self::Bike(_) => "a motorcycle",
            Self::Cycle(_) => "a bicycle",
            Self::DockCycle(_) => "a hire bicycle",
            Self::Scooter(_) => "a scooter",
            Self::Skateboard(_) => "a skateboard",
            Self::Skates(_) => "a pair of skates",
            Self::Horse { .. } => "a horse",
            Self::Sub(_) => "a submersible",
            Self::Machine(worked) => match worked.machine.kind {
                MachineKind::Forklift => "a forklift",
                MachineKind::PalletTruck => "a pallet truck",
                MachineKind::Digger => "a digger",
                MachineKind::QuayCrane => "a quay crane",
                MachineKind::TowerCrane => "a tower crane",
            },
        }
    }

    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Plane { make, .. } => match make {
                PlaneMake::Light => "fly",
                PlaneMake::Seaplane => "fly the seaplane",
                PlaneMake::Jet => "fly the jet",
            },
            Self::Helicopter { make, .. } => match make {
                HelicopterMake::Light => "fly the helicopter",
                HelicopterMake::Heavy => "fly the heavy helicopter",
            },
            Self::Boat(_) => "take the boat",
            Self::Dinghy(_) => "sail the dinghy",
            Self::JetSki(_) => "ride the jet ski",
            Self::Paddleboard(_) => "stand up on the paddleboard",
            Self::Windsurfer(_) => "go windsurfing",
            Self::Kayak(_) => "take the kayak",
            Self::DirtBike(_) => "ride the dirt bike",
            Self::Bike(_) => "ride",
            Self::Cycle(_) | Self::DockCycle(_) => "ride the bicycle",
            Self::Scooter(_) => "ride the scooter",
            Self::Skateboard(_) => "ride the skateboard",
            Self::Skates(_) => "skate",
            Self::Horse { .. } => "mount the horse",
            Self::Sub(_) => "take the submersible",
            Self::Machine(worked) => worked_by(worked.machine.kind),
        }
    }
}

impl Craft {
    /// An aeroplane of this make standing with its balance point `height_m` metres up.
    pub(in crate::play::server) fn parked_plane(
        make: PlaneMake,
        height_m: f64,
        heading_rad: f64,
    ) -> Self {
        Self::Plane {
            flyer: Flyer {
                position: DVec3::new(0.0, height_m, 0.0),
                velocity: DVec3::ZERO,
                heading_rad,
                pitch_rad: 0.0,
                bank_rad: 0.0,
            },
            make,
            rigging: Rigging::default(),
            throttle: 0.0,
            on_ground: true,
            wrecked: false,
        }
    }

    /// A helicopter of this make standing with its rotor still and its balance point
    /// `height_m` metres up.
    pub(in crate::play::server) fn parked_helicopter(
        make: HelicopterMake,
        height_m: f64,
        heading_rad: f64,
    ) -> Self {
        Self::Helicopter {
            machine: Helicopter::new(DVec3::new(0.0, height_m, 0.0), heading_rad),
            make,
            on_ground: true,
            wrecked: false,
        }
    }

    /// The compass direction it points, in radians.
    pub(in crate::play::server) fn heading_rad(&self) -> f64 {
        match self {
            Self::Plane { flyer, .. } => flyer.heading_rad,
            Self::Helicopter { machine, .. } => machine.flyer.heading_rad,
            Self::Boat(boat)
            | Self::Dinghy(Dinghy { hull: boat, .. })
            | Self::JetSki(JetSki { hull: boat, .. })
            | Self::Paddleboard(Paddleboard { hull: boat, .. })
            | Self::Kayak(Paddleboard { hull: boat, .. })
            | Self::Windsurfer(Windsurfer {
                board: Dinghy { hull: boat, .. },
                ..
            }) => boat.heading_rad,
            Self::Bike(bike)
            | Self::DirtBike(bike)
            | Self::Cycle(bike)
            | Self::DockCycle(bike)
            | Self::Scooter(bike)
            | Self::Skateboard(bike)
            | Self::Skates(bike)
            | Self::Horse { horse: bike, .. } => bike.heading_rad,
            Self::Sub(sub) => sub.heading_rad,
            Self::Machine(worked) => worked.machine.heading_rad,
        }
    }

    /// How wide and how long the hull of a boat is, in metres. Nothing for what is none.
    pub(in crate::play::server) fn hull_size_m(&self, gear: &GearRules) -> Option<(f64, f64)> {
        match self {
            Self::Boat(_) => Some((gear.boat.width_m, gear.boat.length_m)),
            Self::Dinghy(_) => Some((gear.dinghy.width_m, gear.dinghy.length_m)),
            Self::JetSki(_) => Some((gear.jet_ski.width_m, gear.jet_ski.length_m)),
            Self::Paddleboard(_) => Some((gear.paddleboard.width_m, gear.paddleboard.length_m)),
            Self::Windsurfer(_) => Some((gear.windsurfer.width_m, gear.windsurfer.length_m)),
            Self::Kayak(_) => Some((gear.kayak.width_m, gear.kayak.length_m)),
            _ => None,
        }
    }

    /// How heavy what [`Self::hull_size_m`] measures is, in kilograms.
    pub(in crate::play::server) fn hull_mass_kg(&self, gear: &GearRules) -> f64 {
        match self {
            Self::Boat(_) => gear.boat.mass_kg,
            Self::Dinghy(_) => gear.dinghy.mass_kg,
            Self::JetSki(_) => gear.jet_ski.mass_kg,
            Self::Paddleboard(_) => gear.paddleboard.mass_kg,
            Self::Kayak(_) => gear.kayak.mass_kg,
            _ => 0.0,
        }
    }

    /// Leaves a boat this share of its speed through the water, 0 to 1.
    pub(in crate::play::server) fn slow_hull(&mut self, keeps: f64) {
        let hull = match self {
            Self::Boat(hull)
            | Self::Dinghy(Dinghy { hull, .. })
            | Self::JetSki(JetSki { hull, .. })
            | Self::Paddleboard(Paddleboard { hull, .. })
            | Self::Kayak(Paddleboard { hull, .. }) => hull,
            _ => return,
        };
        hull.speed_m_s *= keeps;
        hull.drift_m_s *= keeps;
    }

    /// How high its place is above the ground it stands on, in metres.
    pub(in crate::play::server) fn stands_m(&self, gear: &GearRules) -> f64 {
        match self {
            Self::Plane { make, rigging, .. } => gear.stands_m(*make, rigging),
            Self::Helicopter { make, .. } => gear.helicopter_of(*make).gear_height_m,
            _ => 0.0,
        }
    }

    /// One like it that lies at a place on the sea and faces so. Only a boat or a jet ski is
    /// asked for.
    pub(in crate::play::server) fn moored_anew(self, place: Geodetic, heading_rad: f64) -> Self {
        let up = DVec3::new(0.0, place.height_m, 0.0);
        match self {
            Self::JetSki(_) => Self::JetSki(JetSki::new(up, heading_rad)),
            _ => Self::Boat(Boat::new(up, heading_rad)),
        }
    }

    /// Leaves the engine idling, for what keeps its throttle where it is
    /// put.
    pub(super) fn close_throttle(&mut self) {
        if let Self::Plane { throttle, .. } = self {
            *throttle = 0.0;
        }
    }
}

/// What it is called to take the controls of a machine.
pub(in crate::play::server) fn worked_by(kind: MachineKind) -> &'static str {
    match kind {
        MachineKind::Forklift => "drive the forklift",
        MachineKind::PalletTruck => "take the pallet truck",
        MachineKind::Digger => "work the digger",
        MachineKind::QuayCrane | MachineKind::TowerCrane => "work the crane",
    }
}

/// One such vehicle in the world.
pub(in crate::play::server) struct CraftUnit {
    pub(in crate::play::server) craft: Craft,
    pub(in crate::play::server) entity: Entity,
    pub(in crate::play::server) net_id: NetId,
    pub(in crate::play::server) rider: Option<PeerId>,
    pub(in crate::play::server) place: Geodetic,
    /// How full its tank is, 0 to 1, if it has one.
    pub(in crate::play::server) fuel: f64,
    /// What is under its wheels, if it has two and somebody rides it.
    pub(in crate::play::server) ground: Ground,
    /// What others stand on and come up against, if it is a boat with a deck.
    pub(in crate::play::server) solid: Option<BodyId>,
    /// How whole it is.
    pub(in crate::play::server) wear: Wear,
    /// The second of play at which somebody last got on, if anyone has.
    pub(in crate::play::server) used_s: Option<f64>,
    /// What colour it was before a fire blackened it.
    pub(in crate::play::server) painted: Option<[f32; 4]>,
    /// How deep it has gone down, in metres, if it is a boat that burnt
    /// out or took in water.
    pub(in crate::play::server) sunk_m: Option<f64>,
    /// Whether it stays at that depth, as a boat does that has taken in water.
    pub(in crate::play::server) lies_low: bool,
    /// Where it was put out and the compass direction it faced there, in radians.
    pub(in crate::play::server) moored: (Geodetic, f64),
}

impl CraftUnit {
    /// Whether it is an aircraft that will not fly again until it is mended.
    pub(in crate::play::server) fn is_wrecked(&self) -> bool {
        matches!(
            self.craft,
            Craft::Plane { wrecked: true, .. } | Craft::Helicopter { wrecked: true, .. }
        )
    }

    /// Puts it back as it was made.
    pub(in crate::play::server) fn mend(&mut self) {
        self.wear.health = 1.0;
        if let Some(fixings) = &mut self.wear.fixings {
            fixings.mend();
        }
        if let Craft::Plane { wrecked, .. } | Craft::Helicopter { wrecked, .. } = &mut self.craft {
            *wrecked = false;
        }
        if let Craft::Plane { rigging, .. } = &mut self.craft {
            *rigging = Rigging::default();
        }
    }

    /// Gives it back the paint a fire took.
    pub(in crate::play::server) fn repaint(&mut self, world: &mut World) {
        if let Some(paint) = self.painted.take()
            && let Some(Appearance::Figure { color, .. }) = world.get_mut::<Appearance>(self.entity)
        {
            *color = paint;
        }
    }

    /// How much its tank holds, in litres. Nothing for what burns no petrol.
    pub(in crate::play::server) fn tank_l(&self, rules: &FuelRules) -> Option<f64> {
        let holds_l = match self.craft {
            Craft::Bike(_) | Craft::DirtBike(_) => rules.bike_tank_l,
            Craft::Boat(_) => rules.boat_tank_l,
            Craft::JetSki(_) => rules.jet_ski_tank_l,
            Craft::Plane { make, .. } => match make {
                PlaneMake::Light | PlaneMake::Seaplane => rules.plane_tank_l,
                PlaneMake::Jet => rules.jet_tank_l,
            },
            Craft::Helicopter { make, .. } => match make {
                HelicopterMake::Light => rules.helicopter_tank_l,
                HelicopterMake::Heavy => rules.heavy_helicopter_tank_l,
            },
            Craft::Dinghy(_)
            | Craft::Paddleboard(_)
            | Craft::Windsurfer(_)
            | Craft::Kayak(_)
            | Craft::Cycle(_)
            | Craft::DockCycle(_)
            | Craft::Scooter(_)
            | Craft::Skateboard(_)
            | Craft::Skates(_)
            | Craft::Horse { .. }
            | Craft::Machine(_)
            | Craft::Sub(_) => return None,
        };
        rules.is_burnt().then_some(holds_l.max(1.0))
    }

    /// Whether it has a tank with nothing in it, or is on hire and nobody pays
    /// for it any more.
    pub(in crate::play::server) fn is_dry(&self, rules: &FuelRules) -> bool {
        let is_hired = matches!(self.craft, Craft::Scooter(_) | Craft::DockCycle(_));
        self.fuel <= 0.0 && (is_hired || self.tank_l(rules).is_some())
    }

    /// Takes what an engine that gives `power_w` watts burnt in `dt` seconds
    /// out of the tank.
    pub(super) fn burn(&mut self, power_w: f64, dt: f64, rules: &FuelRules) {
        if let Some(holds_l) = self.tank_l(rules) {
            self.fuel = (self.fuel - rules.burnt_l(power_w, dt) / holds_l).max(0.0);
        }
    }
}
