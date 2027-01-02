//! A scenario on the server: the vehicles it puts out, the markers that
//! show where to go, and what is told and undone as attempts end.

use super::craft::{Craft, frame_under};
use super::town::apart;
use super::{CAR_COLOR, DECK_WAIT_TICKS, PlayConfig, PlayServer, Player, deck_under};
use crate::play::Digest;
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_flight::{HelicopterMake, PlaneMake};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_scenario::{Prop, PropKind, Scenario, ScenarioEvent};
use ow_session::{Appearance, AttemptStatus, Finish, NetId, PrimitiveShape};
use ow_vehicles::{Bike, Boat, Dinghy, JetSki, Paddleboard, Windsurfer};

/// How often the markers are looked over, in ticks: often enough to go along with somebody
/// who walks.
const MARKERS_EVERY_TICKS: u64 = 6;
/// A marker goes along with what it marks where that has moved no farther than this since, in
/// metres. Farther off it is another one.
const MARKER_GOES_M: f64 = 6.0;
/// How tall a marker stands and how wide it is, in metres. It is a slim
/// spindle, to be seen over roofs and not to hide what is behind it.
const MARKER_SIZE_M: (f32, f32) = (40.0, 0.9);
/// The colour of a marker, as linear red, green and blue.
const MARKER_COLOR: [f32; 4] = [1.0, 0.32, 0.02, 1.0];
/// How high over the ground a marker ends, in metres: whoever stands under it is to be seen.
const MARKER_OVER_M: f64 = 2.4;

/// Whether something is a marker that stands where a player is asked to go.
pub(crate) fn is_marker(appearance: &Appearance) -> bool {
    matches!(
        appearance,
        Appearance::Primitive { shape: PrimitiveShape::Sphere, size, color }
            if *color == MARKER_COLOR && size.y == MARKER_SIZE_M.0
    )
}
/// The least depth of water a boat is put out in, in metres.
const BOAT_NEEDS_M: f64 = 0.8;
/// How far from its place a vehicle may be found and still be left there
/// as the scenario begins again, in metres.
const IN_PLACE_M: f64 = 1.0;
/// How much room a player's own vehicle needs to any other, to the side and ahead, in metres,
/// and that one with wings or a rotor needs. How many places beside its own are tried for it.
const VEHICLE_ROOM_M: (f64, f64) = (3.5, 6.5);
const WINGS_ROOM_M: f64 = 14.0;
const VEHICLE_PLACES: u32 = 9;

/// The vehicle that was made for a prop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Made {
    /// The one with this identifier among the crafts.
    Craft(NetId),
    /// The one with this identifier among the cars.
    Car(NetId),
}

/// One vehicle the scenario puts out.
struct Placed {
    prop: Prop,
    /// Whether it has been dealt with: put out, or found to have nowhere
    /// to stand.
    dealt_with: bool,
    made: Option<Made>,
    /// The player it was put out for, where that is one of theirs and not the session's.
    owner: Option<PeerId>,
    /// Whether it is done with, and goes as soon as nobody is in it.
    going: bool,
    /// How many ticks it has waited for the deck it is to stand on.
    waited: u32,
}

impl Placed {
    fn new(prop: Prop, owner: Option<PeerId>) -> Self {
        Self {
            prop,
            dealt_with: false,
            made: None,
            owner,
            going: false,
            waited: 0,
        }
    }
}

/// A marker at a place a player is asked to go to.
struct Marker {
    /// Latitude and longitude, in degrees.
    at_deg: (f64, f64),
    entity: Entity,
}

/// What the session's scenario has put into the world.
pub(super) struct Stage {
    props: Vec<Placed>,
    markers: Vec<Marker>,
    ticks: u64,
}

/// A digest of what a session's times depend on: its scenario, and the rules it is
/// played by.
pub(super) fn course_of(config: &PlayConfig) -> u32 {
    course_by(&config.scenario, config)
}

/// A digest of what the times of a scenario depend on by the rules of a session. What it is
/// called and what its times are worth is no part of that.
pub(super) fn course_by(scenario: &Scenario, config: &PlayConfig) -> u32 {
    let mut digest = Digest::new();
    digest.text(&scenario.course().to_text());
    digest.text(&config.rules.to_text());
    digest.u64(u64::from(config.arcade));
    for it in &config.mods {
        digest.text(&it.text);
    }
    let whole = digest.value();
    (whole ^ whole >> 32) as u32
}

/// What tells a course from itself when the laws of the world changed while it was gone
/// over: what is timed then is no match for what is timed under the same laws throughout.
pub(super) fn mixed(course: u32) -> u32 {
    let mut digest = Digest::new();
    digest.text("mixed");
    digest.u64(u64::from(course));
    let whole = digest.value();
    (whole ^ whole >> 32) as u32
}

impl Stage {
    /// Whether something only marks a place to go to.
    pub(super) fn is_marker(&self, entity: Entity) -> bool {
        self.markers.iter().any(|marker| marker.entity == entity)
    }

    pub(super) fn new(props: &[Prop]) -> Self {
        Self {
            props: props.iter().map(|prop| Placed::new(*prop, None)).collect(),
            markers: Vec::new(),
            ticks: 0,
        }
    }

    /// Has vehicles put out for one player.
    pub(super) fn add_props(&mut self, owner: PeerId, props: &[Prop]) {
        let props = props.iter().map(|prop| Placed::new(*prop, Some(owner)));
        self.props.extend(props);
    }

    /// The identifiers of the vehicles that are out for one player.
    pub(super) fn put_out_for(&self, owner: PeerId) -> Vec<NetId> {
        let own = self.props.iter();
        own.filter(|placed| placed.owner == Some(owner) && !placed.going)
            .filter_map(|placed| match placed.made? {
                Made::Craft(id) | Made::Car(id) => Some(id),
            })
            .collect()
    }

    /// Whether a vehicle was put out for one player, for as long as they follow something.
    pub(super) fn is_for_now(&self, id: NetId) -> bool {
        self.props.iter().any(|placed| {
            placed.owner.is_some()
                && matches!(placed.made, Some(Made::Craft(it) | Made::Car(it)) if it == id)
        })
    }

    /// The boats that are out to be towed, and the player each is for, where it is for one.
    pub(super) fn towed(&self) -> Vec<(Option<PeerId>, NetId)> {
        let out = self.props.iter();
        out.filter(|placed| placed.prop.is_towed && !placed.going)
            .filter_map(|placed| match placed.made {
                Some(Made::Craft(id)) => Some((placed.owner, id)),
                _ => None,
            })
            .collect()
    }

    /// Has a vehicle that is gone be put out once more.
    pub(super) fn put_out_anew(&mut self, id: NetId) {
        for placed in &mut self.props {
            if matches!(placed.made, Some(Made::Craft(it) | Made::Car(it)) if it == id) {
                (placed.made, placed.dealt_with, placed.waited) = (None, false, 0);
            }
        }
    }

    /// Has the vehicles put out for one player be those of another.
    pub(super) fn pass_props(&mut self, from: PeerId, to: PeerId) {
        for placed in &mut self.props {
            if placed.owner == Some(from) && !placed.going {
                placed.owner = Some(to);
            }
        }
    }

    /// Where vehicles are still to be put out, so that the ground there
    /// is asked for.
    pub(super) fn awaited(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.props
            .iter()
            .filter(|placed| !placed.dealt_with)
            .map(|placed| place_of(&placed.prop))
    }
}

/// How long a player is told that there is no room for their vehicle, in seconds.
const TOLD_FOR_S: f64 = 8.0;

/// Whether a vehicle is put out on the water, and on no deck.
fn floats(kind: PropKind) -> bool {
    match kind {
        PropKind::Boat
        | PropKind::Dinghy
        | PropKind::JetSki
        | PropKind::Paddleboard
        | PropKind::Windsurfer
        | PropKind::Kayak
        | PropKind::Seaplane => true,
        PropKind::Car
        | PropKind::Motorcycle
        | PropKind::DirtBike
        | PropKind::Bicycle
        | PropKind::Aeroplane
        | PropKind::Helicopter
        | PropKind::Jet
        | PropKind::HeavyHelicopter => false,
    }
}

/// Where a prop goes, at no height.
fn place_of(prop: &Prop) -> Geodetic {
    Geodetic::from_degrees(prop.latitude_deg, prop.longitude_deg, 0.0)
}

impl PlayServer {
    /// A vehicle at rest at a prop's place, or `None` when the place does
    /// not suit it or it is a car, which is made by the physics.
    fn craft_for(&self, prop: &Prop, ground_m: f64, sea_m: f64) -> Option<(Craft, Geodetic)> {
        let heading = prop.heading_deg.to_radians();
        let at = place_of(prop);
        let up = |height_m: f64| DVec3::new(0.0, height_m, 0.0);
        let (craft, height_m) = match prop.kind {
            PropKind::Car => return None,
            PropKind::Boat if sea_m - ground_m < BOAT_NEEDS_M => return None,
            PropKind::Boat => (Craft::Boat(Boat::new(up(sea_m), heading)), sea_m),
            PropKind::Dinghy
            | PropKind::JetSki
            | PropKind::Paddleboard
            | PropKind::Windsurfer
            | PropKind::Kayak
            | PropKind::Seaplane
                if sea_m - ground_m < BOAT_NEEDS_M =>
            {
                return None;
            }
            PropKind::Seaplane => {
                let stands_m = self.gear.floats.stands_m;
                (
                    Craft::parked_plane(PlaneMake::Seaplane, sea_m + stands_m, heading),
                    sea_m + stands_m,
                )
            }
            PropKind::Dinghy => (Craft::Dinghy(Dinghy::new(up(sea_m), heading)), sea_m),
            PropKind::JetSki => (Craft::JetSki(JetSki::new(up(sea_m), heading)), sea_m),
            PropKind::Paddleboard => {
                let board = Paddleboard::new(up(sea_m), heading);
                (Craft::Paddleboard(board), sea_m)
            }
            PropKind::Windsurfer => {
                let board = Windsurfer::new(up(sea_m), heading);
                (Craft::Windsurfer(board), sea_m)
            }
            PropKind::Kayak => {
                let kayak = Paddleboard::new(up(sea_m), heading);
                (Craft::Kayak(kayak), sea_m)
            }
            _ if ground_m < sea_m => return None,
            PropKind::DirtBike => (Craft::DirtBike(Bike::new(heading)), ground_m),
            PropKind::Motorcycle => (Craft::Bike(Bike::new(heading)), ground_m),
            PropKind::Bicycle => (Craft::Cycle(Bike::new(heading)), ground_m),
            PropKind::Helicopter | PropKind::HeavyHelicopter => {
                let make = if prop.kind == PropKind::Helicopter {
                    HelicopterMake::Light
                } else {
                    HelicopterMake::Heavy
                };
                let height_m = ground_m + self.gear.helicopter_of(make).gear_height_m;
                (Craft::parked_helicopter(make, height_m, heading), height_m)
            }
            PropKind::Aeroplane | PropKind::Jet => {
                let make = if prop.kind == PropKind::Jet {
                    PlaneMake::Jet
                } else {
                    PlaneMake::Light
                };
                let height_m = ground_m + self.gear.plane_of(make).gear_height_m;
                (Craft::parked_plane(make, height_m, heading), height_m)
            }
        };
        let place = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
        Some((craft, place))
    }

    /// True when the scenario puts out vehicles. The ones a session has
    /// around its start then stay away, and the loose things with them: they
    /// would stand in the way of the scenario's, or be taken for them.
    pub(super) fn scenario_brings_its_own(&self) -> bool {
        !self.config.scenario.props.is_empty() && self.config.load.is_none()
    }

    /// The deck a prop is to stand on, if it says it stands on one and one is there: its
    /// height in metres above the ellipsoid.
    fn deck_for(&self, prop: &Prop, ground_m: f64, physics: &dyn PhysicsPort) -> Option<f64> {
        let deck_m = prop.deck_m.filter(|_| !floats(prop.kind))?;
        deck_under(physics, place_of(prop), deck_m, ground_m)
    }

    /// Where a player's own vehicle can stand: in its place, or beside it where another
    /// vehicle is there already, such as the same one of somebody who tries the same.
    fn clear_of_vehicles(&self, prop: Prop) -> Prop {
        let frame = LocalFrame::at(place_of(&prop));
        let near = |place: Geodetic| {
            let at = frame.to_local(place.to_ecef());
            DVec3::new(at.x, 0.0, at.z)
        };
        let cars = self.cars.iter().filter(|unit| !unit.gone);
        let others: Vec<DVec3> = cars
            .map(|unit| near(unit.place))
            .chain(self.crafts.iter().map(|unit| near(unit.place)))
            .collect();
        let ahead = ow_character::heading_vector(prop.heading_deg.to_radians());
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let has_wings = matches!(
            prop.kind,
            PropKind::Aeroplane | PropKind::Seaplane | PropKind::Helicopter
        );
        let (side_m, ahead_m) = if has_wings {
            (WINGS_ROOM_M, WINGS_ROOM_M)
        } else {
            VEHICLE_ROOM_M
        };
        // Along the kerb first, where a street goes on and a pavement would not.
        let places = (0..VEHICLE_PLACES).map(|number| {
            let out = f64::from(number.div_ceil(4));
            match number % 4 {
                1 => -ahead * (out * ahead_m),
                2 => ahead * (out * ahead_m),
                3 => right * (out * side_m),
                _ => -right * (out * side_m),
            }
        });
        let is_clear = |at: &DVec3| {
            others.iter().all(|other| {
                let off = *other - *at;
                off.dot(right).abs() >= side_m * 0.9 || off.dot(ahead).abs() >= ahead_m * 0.9
            })
        };
        match places.into_iter().find(is_clear) {
            Some(shift) if shift != DVec3::ZERO => {
                let place = Geodetic::from_ecef(frame.to_world(shift));
                Prop {
                    latitude_deg: place.latitude_rad.to_degrees(),
                    longitude_deg: place.longitude_rad.to_degrees(),
                    ..prop
                }
            }
            _ => prop,
        }
    }

    /// Is done with the vehicles that were put out for a player: each goes as soon as nobody
    /// is in it.
    pub(super) fn leave_props(&mut self, owner: PeerId) {
        for placed in &mut self.stage.props {
            placed.going |= placed.owner == Some(owner);
        }
    }

    /// Takes away the vehicles that are done with.
    fn clear_props(&mut self, context: &mut ServerContext<'_>) {
        let mut index = 0;
        while let Some(placed) = self.stage.props.get(index) {
            let is_kept = !placed.going
                || match placed.made {
                    Some(Made::Craft(id)) => {
                        let place = self.crafts.iter().position(|unit| unit.net_id == id);
                        match place.and_then(|place| Some((place, self.crafts.get(place)?))) {
                            Some((_, unit)) if unit.rider.is_some() => true,
                            Some((place, _)) => {
                                self.send_off_craft(place, context);
                                false
                            }
                            None => false,
                        }
                    }
                    Some(Made::Car(id)) => {
                        let place = self
                            .cars
                            .iter()
                            .position(|unit| unit.net_id == id && !unit.gone);
                        match place.and_then(|place| Some((place, self.cars.get(place)?))) {
                            Some((_, unit)) if unit.driver.is_some() => true,
                            Some((place, _)) => {
                                self.send_off_car(place, context);
                                false
                            }
                            None => false,
                        }
                    }
                    None => false,
                };
            if is_kept {
                index += 1;
            } else {
                self.stage.props.remove(index);
            }
        }
    }

    /// Puts out the scenario's vehicles, each once its ground is here.
    fn put_out_props(&mut self, sea_m: f64, context: &mut ServerContext<'_>) {
        for index in 0..self.stage.props.len() {
            let (prop, owner, waited) = match self.stage.props.get(index) {
                Some(placed) if !placed.dealt_with && !placed.going => {
                    (placed.prop, placed.owner, placed.waited)
                }
                _ => continue,
            };
            let at = place_of(&prop);
            let Some(ground_m) = self
                .ground
                .surface_m(at.latitude_rad, at.longitude_rad, f64::MAX / 4.0)
                .filter(|_| self.ground.is_ready_at(at.latitude_rad, at.longitude_rad))
            else {
                continue;
            };
            let prop = if owner.is_some() {
                self.clear_of_vehicles(prop)
            } else {
                prop
            };
            let at = place_of(&prop);
            let deck_m = self.deck_for(&prop, ground_m, context.ports.physics.as_ref());
            // A deck comes with the town around it, and the physics may show it a little later.
            let is_high = prop
                .deck_m
                .is_some_and(|deck_m| !floats(prop.kind) && deck_m > ground_m + IN_PLACE_M);
            if is_high && deck_m.is_none() {
                let has_town = self
                    .ground
                    .has_town_around(at.latitude_rad, at.longitude_rad);
                if !has_town || waited < DECK_WAIT_TICKS {
                    if let Some(placed) = self.stage.props.get_mut(index) {
                        placed.waited += u32::from(has_town);
                    }
                    continue;
                }
            }
            let ground_m = deck_m.unwrap_or(ground_m);
            let heading = prop.heading_deg.to_radians();
            let made = if prop.kind == PropKind::Car {
                self.put_car(at, deck_m, heading, 1.0, CAR_COLOR, context)
                    .and_then(|car| self.cars.get(car))
                    .map(|unit| Made::Car(unit.net_id))
            } else {
                self.craft_for(&prop, ground_m, sea_m)
                    .map(|(craft, place)| self.add_craft(context, craft, place, heading))
                    .inspect(|craft| {
                        if prop.lies_low {
                            self.swamp_craft(*craft);
                        }
                    })
                    .and_then(|craft| self.crafts.get(craft))
                    .map(|unit| Made::Craft(unit.net_id))
            };
            if made.is_none() {
                context.ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!(
                        "the scenario's {} has nowhere to stand at {}, {}",
                        prop.kind.word(),
                        prop.latitude_deg,
                        prop.longitude_deg
                    ),
                );
                if let Some(player) = owner.and_then(|owner| self.players.get_mut(&owner)) {
                    let words = format!("There is no room for the {} here", prop.kind.name());
                    let until = context.clock.simulated_seconds() + TOLD_FOR_S;
                    player.said = Some((words, until));
                }
            }
            if let Some(placed) = self.stage.props.get_mut(index) {
                placed.prop = prop;
                placed.dealt_with = true;
                placed.made = made;
            }
        }
    }

    /// Puts the scenario's vehicles that nobody is in back where they
    /// began: the session's own, or those put out for one player.
    pub(super) fn put_back_props(
        &mut self,
        owner: Option<PeerId>,
        sea_m: f64,
        context: &mut ServerContext<'_>,
    ) {
        let placed: Vec<(Prop, Made)> = self
            .stage
            .props
            .iter()
            .filter(|placed| placed.owner == owner && !placed.going)
            .filter_map(|placed| Some((placed.prop, placed.made?)))
            .collect();
        for (prop, made) in placed {
            // What is broken is not put back: another one comes.
            if self.takes_harmed(made, context) {
                continue;
            }
            let at = place_of(&prop);
            let Some(ground_m) =
                self.ground
                    .surface_m(at.latitude_rad, at.longitude_rad, f64::MAX / 4.0)
            else {
                continue;
            };
            let ground_m = self
                .deck_for(&prop, ground_m, context.ports.physics.as_ref())
                .unwrap_or(ground_m);
            let away = |place: Geodetic| {
                Geodetic::new(at.latitude_rad, at.longitude_rad, place.height_m)
                    .to_ecef()
                    .distance(place.to_ecef())
                    > IN_PLACE_M
            };
            let turned = |frame: &LocalFrame| {
                let heading = prop.heading_deg.to_radians();
                (frame.orientation() * DQuat::from_rotation_y(-heading)).as_quat()
            };
            match made {
                Made::Craft(id) => {
                    let home = self.craft_for(&prop, ground_m, sea_m);
                    let unit = self.crafts.iter_mut().find(|unit| unit.net_id == id);
                    if let (Some((craft, place)), Some(unit)) = (home, unit)
                        && unit.rider.is_none()
                        && away(unit.place)
                    {
                        unit.craft = craft;
                        unit.place = place;
                        if let Some(transform) = context.world.get_mut::<Transform>(unit.entity) {
                            let frame = frame_under(place);
                            transform.translation = place.to_ecef();
                            transform.rotation = turned(&frame);
                        }
                    }
                }
                Made::Car(id) => {
                    let Some(index) = self
                        .cars
                        .iter()
                        .position(|unit| unit.net_id == id && !unit.gone && unit.driver.is_none())
                    else {
                        continue;
                    };
                    let Some(unit) = self.cars.get_mut(index).filter(|unit| away(unit.place))
                    else {
                        continue;
                    };
                    let rest_m = f64::from(unit.car.rest_height_m()) + 0.05;
                    let place = Geodetic::new(at.latitude_rad, at.longitude_rad, ground_m + rest_m);
                    let frame = LocalFrame::at(place);
                    let transform =
                        Transform::from_translation(frame.origin).with_rotation(turned(&frame));
                    let physics = context.ports.physics.as_mut();
                    let _ = physics.set_body_transform(unit.body, transform);
                    let _ = physics.set_body_velocity(unit.body, Vec3::ZERO, Vec3::ZERO);
                    unit.place = place;
                    unit.heading_rad = prop.heading_deg.to_radians();
                    unit.car.speed_m_s = 0.0;
                    unit.health = 1.0;
                    self.car_put_down_going(index, Vec3::ZERO);
                }
            }
        }
    }

    /// Takes away a vehicle that was harmed and that nobody is in, for the same to be put out
    /// anew. Whether it did.
    fn takes_harmed(&mut self, made: Made, context: &mut ServerContext<'_>) -> bool {
        match made {
            Made::Craft(id) => {
                let is_harmed = |unit: &super::craft::CraftUnit| {
                    unit.net_id == id
                        && unit.rider.is_none()
                        && self.craft_mending_cents(unit).is_some()
                };
                let Some(index) = self.crafts.iter().position(is_harmed) else {
                    return false;
                };
                self.send_off_craft(index, context);
                self.stage.put_out_anew(id);
            }
            Made::Car(id) => {
                let is_harmed = |unit: &super::CarUnit| {
                    unit.net_id == id
                        && !unit.gone
                        && unit.driver.is_none()
                        && self.mending_cents(unit) > 0
                };
                let Some(index) = self.cars.iter().position(is_harmed) else {
                    return false;
                };
                self.send_off_car(index, context);
                self.stage.put_out_anew(id);
            }
        }
        true
    }

    /// Stands a marker at every place a player is asked to go to, and
    /// takes away those nobody is.
    fn mark_targets(&mut self, sea_m: f64, context: &mut ServerContext<'_>) {
        let mut wanted: Vec<((f64, f64), f64)> = Vec::new();
        let seconds = context.clock.simulated_seconds();
        for (peer, player) in &self.players {
            let work = self.work_told(*peer, player, seconds);
            if let Some((latitude, longitude)) =
                player.marked(self.on_mission(player), work.as_ref(), &self.missions)
                && !wanted.iter().any(|(at, _)| *at == (latitude, longitude))
            {
                wanted.push(((latitude, longitude), player.place.height_m));
            }
        }
        for marker in &mut self.stage.markers {
            let was = Geodetic::from_degrees(marker.at_deg.0, marker.at_deg.1, 0.0);
            let is_near = |(at, _): &&((f64, f64), f64)| {
                apart(was, Geodetic::from_degrees(at.0, at.1, 0.0)).0 <= MARKER_GOES_M
            };
            if let Some((at, _)) = wanted.iter().find(is_near) {
                marker.at_deg = *at;
            }
        }
        self.stage.markers.retain(|marker| {
            let kept = wanted.iter().any(|(at, _)| *at == marker.at_deg);
            if !kept {
                context.world.despawn(marker.entity);
            }
            kept
        });
        for (at_deg, near_m) in wanted {
            let at = Geodetic::from_degrees(at_deg.0, at_deg.1, 0.0);
            // Until the ground there is known it stands as high as the
            // player does.
            let foot_m = self
                .ground
                .surface_m(at.latitude_rad, at.longitude_rad, f64::MAX / 4.0)
                .unwrap_or(near_m)
                .max(sea_m);
            let (tall, wide) = MARKER_SIZE_M;
            let middle = Geodetic::new(
                at.latitude_rad,
                at.longitude_rad,
                foot_m + MARKER_OVER_M + f64::from(tall) * 0.5,
            );
            let frame = LocalFrame::at(middle);
            let transform = Transform::from_translation(frame.origin)
                .with_rotation(frame.orientation().as_quat());
            let standing = self
                .stage
                .markers
                .iter()
                .find(|marker| marker.at_deg == at_deg);
            match standing {
                Some(marker) => {
                    if let Some(held) = context.world.get_mut::<Transform>(marker.entity) {
                        *held = transform;
                    }
                }
                None => {
                    // A round shape: a client takes boxes to be solid.
                    let look = Appearance::Primitive {
                        shape: PrimitiveShape::Sphere,
                        size: Vec3::new(wide, tall, wide),
                        color: MARKER_COLOR,
                    };
                    let (entity, _) = spawn_replicated(context.world, transform, look);
                    self.stage.markers.push(Marker { at_deg, entity });
                }
            }
        }
    }

    /// How a player's attempt stands, for them to be told; nothing where
    /// nothing is timed.
    pub(super) fn attempt(&self, player: &Player) -> Option<AttemptStatus> {
        let runner = &player.runner;
        // Whoever practises can leave that as a challenge is left.
        let scenario = runner.scenario();
        let is_told = scenario.timing.is_timed() || player.practice.is_some();
        is_told.then(|| AttemptStatus {
            id: runner.scenario().id.clone(),
            course: player
                .chosen
                .as_ref()
                .map_or(self.course, |chosen| chosen.course),
            chosen: player.chosen.is_some(),
            clock_s: runner.clock_s() as f32,
            finish: runner.outcome().map(|outcome| Finish {
                seconds: outcome.seconds as f32,
                medal: outcome.medal,
            }),
        })
    }

    /// Readies a player for another attempt. What the script kept is
    /// forgotten, and in a scenario that begins in the sky whoever is not in
    /// a vehicle is back up there, as they could not get there themselves.
    fn begin_again(&mut self, peer: PeerId) {
        let (mut start, mut heading_rad) = (self.config.start, self.config.heading_rad);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.kept.clear();
        let own_start = player.runner.scenario().start;
        if let (Some(_), Some(own)) = (&player.chosen, own_start) {
            start = Geodetic::from_degrees(own.latitude_deg, own.longitude_deg, 0.0);
            heading_rad = own.heading_deg.to_radians();
        }
        let in_the_sky = player.aloft_m.is_some_and(|aloft_m| aloft_m > 0.0);
        if in_the_sky && !player.is_carried() && player.driving.is_none() && player.riding.is_none()
        {
            // Put up there as they were at first, once the ground is here.
            self.put_at(peer, start, heading_rad);
        }
    }

    /// Puts a player on the ground at a place given in degrees, unless they
    /// ride, drive or are carried. They stand there once the ground has come.
    pub(super) fn send_player(&mut self, peer: PeerId, latitude: f64, longitude: f64) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if player.is_carried()
            || player.driving.is_some()
            || player.riding.is_some()
            || player.lifts.is_some()
            || player.air.is_some()
            || !player.character.is_alive()
        {
            return false;
        }
        player.place = Geodetic::from_degrees(latitude, longitude, 0.0);
        player.character.velocity = DVec3::ZERO;
        player.deck_m = None;
        player.world_known = false;
        true
    }

    /// One tick of the scenario's own things.
    pub(super) fn step_stage(&mut self, context: &mut ServerContext<'_>) {
        let sea_m = self.config.ocean.level_m();
        self.clear_props(context);
        self.put_out_props(sea_m, context);

        let mut news: Vec<(PeerId, ScenarioEvent)> = Vec::new();
        for (peer, player) in &mut self.players {
            news.extend(player.news.drain(..).map(|event| (*peer, event)));
        }
        for (peer, event) in news {
            let Some(player) = self.players.get(&peer) else {
                continue;
            };
            let owner = player.chosen.is_some().then_some(peer);
            let title = &player.runner.scenario().title;
            let line = match &event {
                // Missions are followed by a runner of their own.
                ScenarioEvent::StepDone(_)
                | ScenarioEvent::Does(_)
                | ScenarioEvent::Ended(_)
                | ScenarioEvent::By(_)
                | ScenarioEvent::Left => continue,
                ScenarioEvent::Finished(None) => format!("a player finished \"{title}\""),
                ScenarioEvent::Finished(Some(outcome)) => format!(
                    "a player finished \"{title}\" in {:.1} s: {}",
                    outcome.seconds,
                    outcome.medal.map_or("no medal", |medal| medal.word())
                ),
                ScenarioEvent::Failed(reason) => {
                    format!("a player failed \"{title}\": {reason}")
                }
                ScenarioEvent::Again => format!("\"{title}\" can be tried again"),
            };
            context.ports.telemetry.log(Severity::Info, "play", &line);
            if let ScenarioEvent::Finished(Some(outcome)) = event {
                self.challenge_finished(peer, outcome, context);
            }
            if matches!(event, ScenarioEvent::Failed(_) | ScenarioEvent::Again) {
                self.begin_again(peer);
                self.put_back_props(owner, sea_m, context);
                // The script is the session's scenario's.
                if owner.is_none() {
                    self.tell_script_again(peer, context);
                }
            }
            self.stage.ticks = 0;
        }

        if self.stage.ticks.is_multiple_of(MARKERS_EVERY_TICKS) {
            self.mark_targets(sea_m, context);
        }
        self.stage.ticks += 1;
    }
}
