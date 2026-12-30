//! Motorcycles and bicycles in traffic, and the people on them.
//!
//! Some of the places along a lane hold a motorcycle or a bicycle instead of
//! a car. A motorcycle goes as a car does. Someone on a bicycle keeps to the
//! edge of the road and off motorways, and cars pass them. Whoever is run
//! into falls off, lies where they come to rest, gets up, walks back and
//! rides on, unless what they rode is a wreck.

use super::{
    CarShape, InTheWay, Lane, Track, Traffic, TrafficCar, car_paint, car_transform, stood_on,
};
use crate::ServerContext;
use crate::garbage_truck_mesh::GARBAGE_TRUCK_M;
use crate::ice_cream_truck_mesh::ICE_CREAM_TRUCK_M;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::ragdoll::{Fall, Falling, Ragdoll};
use crate::play::server::town::Limp;
use crate::seats::{aboard, seat};
use crate::sweeper_mesh::SWEEPER_M;
use ow_agents::{Composure, ConflictRules};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3, hypot};
use ow_session::{Appearance, StandIn};
use ow_traffic::{RoadClass, TrafficRules};
use ow_vehicles::{CarKind, CarRules};

/// Mixed into the number of a place on a lane for what is ridden there.
const RIDE_SALT: u64 = 0x7269_6465;
/// How many times as heavy as a car a motorcycle and a bicycle are, each with
/// whoever is on it.
const MOTORCYCLE_WEIGHS: f64 = 0.2;
const BICYCLE_WEIGHS: f64 = 0.06;
/// How far short of a bin a garbage truck may stand and still reach it, in metres.
const AT_BINS_M: f64 = 1.0;
/// How far from the edge of the road the middle of a bicycle keeps, in
/// metres.
const FROM_EDGE_M: f64 = 0.9;
/// How far a motorcycle or a bicycle leans over when it lies on its side, in
/// radians, and how long it takes to fall, in seconds.
const LIES_RAD: f64 = 1.3;
const FALLS_IN_S: f64 = 0.4;
/// How much slower the head of someone run into is thrown than their legs, as
/// a share of the throw.
const STRUCK_LOW: f32 = -0.3;
/// How fast someone walks back to what they rode, in metres per second.
const WALKS_BACK_M_S: f64 = 1.5;
/// How near it they are when they get on again, in metres.
const GETS_ON_WITHIN_M: f64 = 0.6;
/// How far off the ground someone lying down is drawn, in metres: half the
/// depth of a body.
const LYING_LIFT_M: f64 = 0.2;

/// What people on motorcycles wear, mostly dark, and what people on bicycles
/// do.
const JACKETS: [[f32; 4]; 5] = [
    [0.03, 0.03, 0.035, 1.0],
    [0.05, 0.04, 0.03, 1.0],
    [0.04, 0.05, 0.08, 1.0],
    [0.3, 0.04, 0.03, 1.0],
    [0.1, 0.1, 0.11, 1.0],
];
const JERSEYS: [[f32; 4]; 6] = [
    [0.72, 0.8, 0.08, 1.0],
    [0.8, 0.22, 0.05, 1.0],
    [0.08, 0.35, 0.7, 1.0],
    [0.75, 0.75, 0.75, 1.0],
    [0.6, 0.06, 0.08, 1.0],
    [0.1, 0.45, 0.3, 1.0],
];

/// What goes along a lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ride {
    Car,
    Bus,
    GarbageTruck,
    /// A street sweeper.
    Sweeper,
    IceCreamTruck,
    Motorcycle,
    Bicycle,
    Ambulance,
    PoliceCar,
    FireEngine,
    /// A cab that a player has called.
    Cab,
}

/// How big each of them is, and whoever rides one.
#[derive(Debug, Clone, Copy)]
pub(in crate::play::server) struct Shapes {
    pub(super) car: CarShape,
    /// The rules of a saloon, from which those of every kind of car follow.
    made: CarRules,
    pub(super) motorcycle: CarShape,
    pub(super) bicycle: CarShape,
    /// The size of a person: width, height and depth, in metres.
    pub(super) person: Vec3,
}

impl Shapes {
    /// How big the car made from a number is.
    pub(super) fn of_car(&self, id: u64) -> CarShape {
        shape_of(Ride::Car.car_kind(id), &self.made)
    }
}

/// How big a kind of car is, where the rules `made` describe a saloon.
pub(in crate::play::server) fn shape_of(kind: CarKind, made: &CarRules) -> CarShape {
    let rules = kind.rules(made);
    CarShape {
        size: Vec3::new(
            rules.width_m as f32,
            rules.height_m as f32,
            rules.length_m as f32,
        ),
        ground_drop: ow_vehicles::Car::new(rules).rest_height_m(),
    }
}

impl Ride {
    /// What kind of car the one made from a number is; what is no car counts as a saloon.
    pub(super) fn car_kind(self, id: u64) -> CarKind {
        if self == Self::Car {
            let [r, g, b, _] = car_paint(id);
            CarKind::of_paint([r, g, b])
        } else {
            CarKind::Saloon
        }
    }

    /// What comes along a lane of a road of a class at a place with a number:
    /// always the same there.
    pub(super) fn at_place(id: u64, class: RoadClass, rules: &TrafficRules) -> Self {
        let lot = SeededRng::new(id).fork(RIDE_SALT).next_f64();
        let bicycles = match class {
            RoadClass::Motorway => 0.0,
            _ => rules.bicycle_share.clamp(0.0, 1.0),
        };
        if lot < bicycles {
            Self::Bicycle
        } else if lot < bicycles + rules.motorcycle_share.clamp(0.0, 1.0) {
            Self::Motorcycle
        } else {
            Self::Car
        }
    }

    /// Whether someone sits on it in the open, and can fall off.
    pub(super) fn is_ridden(self) -> bool {
        matches!(self, Self::Motorcycle | Self::Bicycle)
    }

    /// Whether it stands at stops of its own along the lanes, as a bus does.
    pub(super) fn has_stops(self) -> bool {
        matches!(self, Self::Bus | Self::GarbageTruck | Self::IceCreamTruck)
    }

    /// How far short of a stop it counts as at it once it stands, in metres.
    pub(super) fn at_stop_m(self) -> f64 {
        match self {
            Self::GarbageTruck => AT_BINS_M,
            Self::IceCreamTruck => super::ice_cream::AT_WINDOW_M,
            _ => super::buses::AT_STOP_M,
        }
    }

    /// How many times as heavy as a car it is.
    pub(super) fn weighs(self) -> f64 {
        match self {
            Self::Car | Self::PoliceCar | Self::Cab => 1.0,
            Self::Bus | Self::FireEngine | Self::GarbageTruck => super::BUS_WEIGHS,
            Self::IceCreamTruck | Self::Sweeper => super::emergency::AMBULANCE_WEIGHS,
            Self::Motorcycle => MOTORCYCLE_WEIGHS,
            Self::Bicycle => BICYCLE_WEIGHS,
            Self::Ambulance => super::emergency::AMBULANCE_WEIGHS,
        }
    }

    /// What it is, as a sentence names it.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Car => "a car",
            Self::Bus => "a bus",
            Self::GarbageTruck => "a garbage truck",
            Self::Sweeper => "a street sweeper",
            Self::IceCreamTruck => "an ice cream truck",
            Self::Motorcycle => "a motorcycle",
            Self::Bicycle => "a bicycle",
            Self::Ambulance => "an ambulance",
            Self::PoliceCar => "a police car",
            Self::FireEngine => "a fire engine",
            Self::Cab => "a cab",
        }
    }

    /// Its paint, from its number.
    pub(super) fn paint(self, id: u64) -> [f32; 4] {
        match self {
            Self::Bus => crate::bus_sign::bus_paint(None),
            Self::GarbageTruck => super::collection::TRUCK_PAINT,
            Self::Sweeper => super::sweeping::SWEEPER_PAINT,
            Self::IceCreamTruck => super::ice_cream::TRUCK_PAINT,
            Self::Ambulance => super::emergency::AMBULANCE_PAINT,
            Self::PoliceCar => super::emergency::POLICE_PAINT,
            Self::FireEngine => super::emergency::FIRE_ENGINE_PAINT,
            Self::Cab => super::cabs::CAB_PAINT,
            Self::Car => car_paint(id),
            Self::Motorcycle | Self::Bicycle => super::plain_paint(id),
        }
    }

    /// The fastest it goes, in metres per second.
    pub(super) fn fastest_m_s(self, rules: &TrafficRules) -> f64 {
        if self == Self::Bicycle {
            rules.bicycle_m_s.max(0.5)
        } else {
            f64::MAX
        }
    }

    /// How far right of the middle of a lane it keeps, in metres.
    pub(super) fn keeps_m(self, lane: &Lane) -> f64 {
        if self == Self::GarbageTruck {
            super::collection::keeps_m(lane, GARBAGE_TRUCK_M.x)
        } else if self == Self::Sweeper {
            super::collection::keeps_m(lane, SWEEPER_M.x)
        } else if self == Self::IceCreamTruck {
            // By the kerb, where whoever buys need not stand in the road.
            super::collection::keeps_m(lane, ICE_CREAM_TRUCK_M.x)
        } else if self == Self::Bicycle && lane.index + 1 == lane.of {
            (lane.half_wide_m - FROM_EDGE_M).max(0.0)
        } else {
            0.0
        }
    }

    /// The colour of the shirt of whoever rides it.
    fn shirt(self, id: u64) -> [f32; 4] {
        let of: &[[f32; 4]] = if self == Self::Motorcycle {
            &JACKETS
        } else {
            &JERSEYS
        };
        let pick = (id >> 8) % of.len() as u64;
        of.get(pick as usize).copied().unwrap_or([0.5; 4])
    }
}

/// Whoever rides a motorcycle or a bicycle in traffic.
pub(super) struct Rider {
    pub(super) entity: Entity,
    /// Where they sit, from where what they ride is.
    seat: Transform,
    shirt: [f32; 4],
    /// How they fare off it, once they have been run into.
    pub(super) fallen: Option<Fallen>,
}

/// Someone who has come off what they rode.
pub(super) struct Fallen {
    composure: Composure,
    /// A fall that has not begun yet.
    fall: Option<Fall>,
    /// Their parts while they lie limp or get up from it.
    ragdoll: Option<Ragdoll>,
    place: Geodetic,
    heading_rad: f64,
    /// How long ago they came off, in seconds.
    since_s: f64,
}

impl Rider {
    /// Puts someone on something of a size at a place.
    pub(super) fn on(
        ride: Ride,
        id: u64,
        shape: CarShape,
        person_m: Vec3,
        at: &Transform,
        world: &mut World,
    ) -> Option<Self> {
        if !ride.is_ridden() {
            return None;
        }
        let seat = seat(StandIn::Bike, shape.size, shape.ground_drop, 0, 0.0)?;
        let shirt = ride.shirt(id);
        let look = Appearance::Figure {
            kind: StandIn::Riding,
            size: person_m,
            color: shirt,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let (entity, _) = crate::spawn_replicated(world, aboard(at, &seat), look);
        Some(Self {
            entity,
            seat,
            shirt,
            fallen: None,
        })
    }

    /// Moves them with what they ride, unless they are off it.
    pub(super) fn go_with(&self, at: &Transform, world: &mut World) {
        if self.fallen.is_none()
            && let Some(shown) = world.get_mut::<Transform>(self.entity)
        {
            *shown = aboard(at, &self.seat);
        }
    }

    /// Everything that is drawn of them.
    pub(super) fn entities(&self) -> impl Iterator<Item = Entity> + '_ {
        let limbs = self
            .fallen
            .as_ref()
            .and_then(|fallen| fallen.ragdoll.as_ref())
            .map_or(&[][..], Ragdoll::limbs);
        std::iter::once(self.entity).chain(limbs.iter().copied())
    }

    /// Takes them out of the world.
    pub(super) fn vanish(self, physics: &mut dyn ow_port_physics::PhysicsPort, world: &mut World) {
        if let Some(ragdoll) = self.fallen.and_then(|fallen| fallen.ragdoll) {
            ragdoll.end(physics, world);
        }
        world.despawn(self.entity);
    }

    /// Draws them in a pose.
    fn hold(&self, pose: StandIn, world: &mut World) {
        if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(self.entity) {
            *kind = pose;
        }
    }
}

impl TrafficCar {
    /// Whether somebody has come off it.
    pub(super) fn is_riderless(&self) -> bool {
        self.rider
            .as_ref()
            .is_some_and(|rider| rider.fallen.is_some())
    }

    /// Throws whoever rides it off, at `velocity` in metres per second in the
    /// world's frame, if the rules let what struck them at `struck_at_m_s`
    /// knock anyone down. Returns whether they fell.
    pub(super) fn throw_rider(
        &mut self,
        struck_at_m_s: f64,
        velocity: DVec3,
        rules: &ConflictRules,
    ) -> bool {
        let (place, heading_rad) = (self.place, self.heading_rad);
        let Some(rider) = self.rider.as_mut().filter(|r| r.fallen.is_none()) else {
            return false;
        };
        let mut composure = Composure::Calm;
        if !composure.knock(struck_at_m_s, rules) {
            return false;
        }
        let up = LocalFrame::at(place).up;
        let mut from = place;
        from.height_m += rider.seat.translation.y.max(0.0);
        rider.fallen = Some(Fallen {
            composure,
            fall: Some(Fall {
                velocity: (velocity + up * rules.lift_m_s.max(0.0)).as_vec3(),
                topple: STRUCK_LOW,
                facing_rad: heading_rad,
            }),
            ragdoll: None,
            place: from,
            heading_rad,
            since_s: 0.0,
        });
        true
    }

    /// Follows whoever has come off it for `dt` seconds.
    fn step_fallen(
        &mut self,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
        rules: &ConflictRules,
        limp: &mut Limp<'_>,
    ) {
        let gets_on = self.wreck_s.is_none() && self.halted_s <= 0.0;
        let (place, heading_rad, slope_rad) = (self.place, self.heading_rad, self.slope_rad);
        let Some(rider) = self.rider.as_mut() else {
            return;
        };
        let Some(mut fallen) = rider.fallen.take() else {
            return;
        };
        fallen.since_s += dt;
        if let Some(fall) = fallen.fall.take() {
            rider.hold(StandIn::Person, world);
            fallen.go_limp(rider, &fall, limp, world);
        }
        let back_on = fallen.step(dt, place, ground, rules, limp, world);
        fallen.draw(rider.entity, rules, world);
        let on_it = back_on && gets_on;
        // On its side while nobody holds it up.
        let share = if on_it {
            0.0
        } else {
            (fallen.since_s / FALLS_IN_S).min(1.0)
        };
        let upright = car_transform(stood_on(place, self.ground_drop), heading_rad, slope_rad);
        let leans = DQuat::from_rotation_z(-LIES_RAD * share).as_quat();
        let at = upright.with_rotation(upright.rotation * leans);
        if let Some(shown) = world.get_mut::<Transform>(self.entity) {
            *shown = at;
        }
        if let Some(body) = self.body {
            let _ = limp.physics.set_body_transform(body, at);
        }
        if on_it {
            rider.hold(StandIn::Riding, world);
            rider.go_with(&at, world);
        } else {
            rider.fallen = Some(fallen);
        }
    }
}

impl Fallen {
    fn go_limp(&mut self, rider: &Rider, fall: &Fall, limp: &mut Limp<'_>, world: &mut World) {
        if limp.room == 0 {
            return;
        }
        let who = Falling {
            plan: &limp.plan,
            entity: rider.entity,
            color: rider.shirt,
            person: true,
            feet: PlayServer::person_transform(self.place, fall.facing_rad),
            velocity: fall.velocity,
            topple: fall.topple,
        };
        self.ragdoll = Ragdoll::start(&who, &limp.rules, limp.physics, world);
        limp.room -= usize::from(self.ragdoll.is_some());
    }

    /// One tick of tumbling, lying, getting up and walking back to `home`.
    /// Returns whether they are there.
    fn step(
        &mut self,
        dt: f64,
        home: Geodetic,
        ground: &GroundTiles,
        rules: &ConflictRules,
        limp: &mut Limp<'_>,
        world: &mut World,
    ) -> bool {
        let under = |at: Geodetic| ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
        let was_flat = self.composure.is_flat();
        let tumbles = self.ragdoll.as_ref().is_some_and(|r| !r.is_still());
        // Nobody gets up before they have come to rest.
        if !(tumbles && self.composure.is_about_to_rise(dt)) {
            self.composure.pass(dt, rules);
        }
        if self.composure.is_flat() {
            let under_m = under(self.place);
            if let Some(ragdoll) = self.ragdoll.as_mut() {
                let water = under_m
                    .filter(|under| *under < limp.sea_m)
                    .map(|_| (limp.sea_m, limp.gravity_m_s2));
                ragdoll.step(dt, under_m, water, &limp.rules, limp.physics, world);
                self.place = ragdoll.place();
                return false;
            }
        } else if let Some(ragdoll) = self.ragdoll.as_mut().filter(|_| was_flat) {
            ragdoll.gather(limp.physics);
        }
        if let Some(under_m) = under(self.place) {
            self.place.height_m = under_m;
        }
        if self.composure.is_down() {
            return false;
        }
        if let Some(ragdoll) = self.ragdoll.take() {
            ragdoll.end(limp.physics, world);
        }
        let frame = LocalFrame::at(self.place);
        let way = frame.to_local(home.to_ecef());
        let left_m = hypot(way.x, way.z);
        if left_m <= GETS_ON_WITHIN_M {
            return true;
        }
        let step_m = (WALKS_BACK_M_S * dt).min(left_m) / left_m;
        let on = frame.to_world(DVec3::new(way.x * step_m, 0.0, way.z * step_m));
        self.place = Geodetic::from_ecef(on);
        self.heading_rad = way.x.atan2(-way.z);
        false
    }

    /// Draws them where they are: limb by limb, flat on their back or on
    /// their feet.
    fn draw(&self, entity: Entity, rules: &ConflictRules, world: &mut World) {
        let feet = PlayServer::person_transform(self.place, self.heading_rad);
        if let Some(ragdoll) = &self.ragdoll {
            if let Some(share) = self.composure.risen_share(rules) {
                ragdoll.show_rising(share, &feet, world);
            }
            return;
        }
        let Some(shown) = world.get_mut::<Transform>(entity) else {
            return;
        };
        *shown = if self.composure.is_flat() {
            let mut place = self.place;
            place.height_m += LYING_LIFT_M;
            let upright = PlayServer::person_transform(place, self.heading_rad);
            let back = DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2).as_quat();
            upright.with_rotation(upright.rotation * back)
        } else {
            feet
        };
    }
}

impl Traffic {
    /// How many riders lie limp or are getting up from it.
    pub(in crate::play::server) fn limp_count(&self) -> usize {
        self.cars
            .iter()
            .filter_map(|car| car.rider.as_ref()?.fallen.as_ref())
            .filter(|fallen| fallen.ragdoll.is_some())
            .count()
    }

    /// The riders on the road by themselves, as drivers meet them.
    pub(super) fn riders_in_the_way(&self) -> impl Iterator<Item = InTheWay> + '_ {
        self.cars
            .iter()
            .filter_map(|car| car.rider.as_ref()?.fallen.as_ref())
            .map(|fallen| InTheWay {
                half_m: None,
                place: fallen.place,
                track: Track::None,
                parked: false,
                driven: false,
                moving: false,
                speed_m_s: 0.0,
                heading_rad: None,
            })
    }
}

impl PlayServer {
    /// The sizes of what goes along the roads: what players drive and ride.
    pub(in crate::play::server) fn traffic_shapes(&self) -> Shapes {
        let car = &self.car_rules;
        let (motorcycle, bicycle) = (&self.gear.bike, &self.gear.bicycle);
        let shape = |width: f64, height: f64, length: f64, ground_drop: f32| CarShape {
            size: Vec3::new(width as f32, height as f32, length as f32),
            ground_drop,
        };
        Shapes {
            car: shape_of(CarKind::Saloon, car),
            made: *car,
            motorcycle: shape(
                motorcycle.width_m,
                motorcycle.height_m,
                motorcycle.length_m,
                0.0,
            ),
            bicycle: shape(bicycle.width_m, bicycle.height_m, bicycle.length_m, 0.0),
            person: match self.person_appearance() {
                Appearance::Figure { size, .. } => size,
                _ => Vec3::ONE,
            },
        }
    }

    /// Follows the riders who have come off for `dt` seconds.
    pub(super) fn step_fallen_riders(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if !self.traffic.cars.iter().any(TrafficCar::is_riderless) {
            return;
        }
        let rules = self.town.conflict;
        let most = self.ragdoll_rules.most.max(0.0) as usize;
        let mut limp = Limp {
            plan: self.person_plan(),
            rules: self.ragdoll_rules,
            room: most.saturating_sub(self.limp_count()),
            sea_m: self.config.ocean.level_m(),
            gravity_m_s2: self.gear.nature.gravity_m_s2,
            physics: context.ports.physics.as_mut(),
        };
        for car in &mut self.traffic.cars {
            car.step_fallen(dt, &self.ground, context.world, &rules, &mut limp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_places_hold_cars_and_no_bicycle_goes_on_a_motorway() {
        let rules = TrafficRules::default();
        let count = |class, ride| {
            (0..4000_u64)
                .filter(|id| Ride::at_place(id * 7919, class, &rules) == ride)
                .count()
        };
        assert_eq!(count(RoadClass::Motorway, Ride::Bicycle), 0);
        assert!(count(RoadClass::Motorway, Ride::Motorcycle) > 40);
        assert!(count(RoadClass::Street, Ride::Bicycle) > 60);
        assert!(count(RoadClass::Street, Ride::Car) > 3000);
    }
}
