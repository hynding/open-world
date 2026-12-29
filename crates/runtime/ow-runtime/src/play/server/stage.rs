//! A scenario on the server: the vehicles it puts out, the markers that
//! show where to go, and what is told and undone as attempts end.

use super::craft::{Craft, frame_under};
use super::{CAR_COLOR, PlayConfig, PlayServer, Player};
use crate::play::Digest;
use crate::{ServerContext, spawn_replicated};
use ow_character::Character;
use ow_entity::Entity;
use ow_flight::Flyer;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_scenario::{Prop, PropKind, ScenarioEvent};
use ow_session::{Appearance, AttemptStatus, Finish, NetId, PrimitiveShape};
use ow_vehicles::{Bike, Boat, Dinghy, JetSki, Paddleboard, Windsurfer};

/// How often the markers are looked over, in ticks.
const MARKERS_EVERY_TICKS: u64 = 30;
/// How tall a marker stands and how wide it is, in metres. It is a slim
/// spindle, to be seen over roofs and not to hide what is behind it.
const MARKER_SIZE_M: (f32, f32) = (40.0, 0.9);
/// The colour of a marker, as linear red, green and blue.
const MARKER_COLOR: [f32; 4] = [1.0, 0.32, 0.02, 1.0];
/// The least depth of water a boat is put out in, in metres.
const BOAT_NEEDS_M: f64 = 0.8;
/// How far from its place a vehicle may be found and still be left there
/// as the scenario begins again, in metres.
const IN_PLACE_M: f64 = 1.0;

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
    let mut digest = Digest::new();
    digest.text(&config.scenario.to_text());
    digest.text(&config.rules.to_text());
    digest.u64(u64::from(config.arcade));
    for it in &config.mods {
        digest.text(&it.text);
    }
    let whole = digest.value();
    (whole ^ whole >> 32) as u32
}

impl Stage {
    pub(super) fn new(props: &[Prop]) -> Self {
        Self {
            props: props
                .iter()
                .map(|prop| Placed {
                    prop: *prop,
                    dealt_with: false,
                    made: None,
                })
                .collect(),
            markers: Vec::new(),
            ticks: 0,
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
            | PropKind::Seaplane
                if sea_m - ground_m < BOAT_NEEDS_M =>
            {
                return None;
            }
            PropKind::Seaplane => {
                let stands_m = self.gear.floats.stands_m;
                (
                    Craft::moored_seaplane(up(sea_m), stands_m, heading),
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
            _ if ground_m < sea_m => return None,
            PropKind::Motorcycle => (Craft::Bike(Bike::new(heading)), ground_m),
            PropKind::Bicycle => (Craft::Cycle(Bike::new(heading)), ground_m),
            PropKind::Helicopter => {
                let height_m = ground_m + self.gear.helicopter.gear_height_m;
                (Craft::parked_helicopter(height_m, heading), height_m)
            }
            PropKind::Aeroplane => {
                let height_m = ground_m + self.gear.plane.gear_height_m;
                let flyer = Flyer {
                    position: up(height_m),
                    velocity: DVec3::ZERO,
                    heading_rad: heading,
                    pitch_rad: 0.0,
                    bank_rad: 0.0,
                };
                let parked = Craft::Plane {
                    flyer,
                    floats: false,
                    throttle: 0.0,
                    on_ground: true,
                    wrecked: false,
                };
                (parked, height_m)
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

    /// Puts out the scenario's vehicles, each once its ground is here.
    fn put_out_props(&mut self, sea_m: f64, context: &mut ServerContext<'_>) {
        for index in 0..self.stage.props.len() {
            let prop = match self.stage.props.get(index) {
                Some(placed) if !placed.dealt_with => placed.prop,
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
            let heading = prop.heading_deg.to_radians();
            let made = if prop.kind == PropKind::Car {
                self.put_car(at, None, heading, 1.0, CAR_COLOR, context)
                    .and_then(|car| self.cars.get(car))
                    .map(|unit| Made::Car(unit.net_id))
            } else {
                self.craft_for(&prop, ground_m, sea_m)
                    .map(|(craft, place)| self.add_craft(context, craft, place, heading))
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
            }
            if let Some(placed) = self.stage.props.get_mut(index) {
                placed.dealt_with = true;
                placed.made = made;
            }
        }
    }

    /// Puts the scenario's vehicles that nobody is in back where they
    /// began.
    fn put_back_props(&mut self, sea_m: f64, context: &mut ServerContext<'_>) {
        let placed: Vec<(Prop, Made)> = self
            .stage
            .props
            .iter()
            .filter_map(|placed| Some((placed.prop, placed.made?)))
            .collect();
        for (prop, made) in placed {
            let at = place_of(&prop);
            let Some(ground_m) =
                self.ground
                    .surface_m(at.latitude_rad, at.longitude_rad, f64::MAX / 4.0)
            else {
                continue;
            };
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

    /// Stands a marker at every place a player is asked to go to, and
    /// takes away those nobody is.
    fn mark_targets(&mut self, sea_m: f64, context: &mut ServerContext<'_>) {
        let mut wanted: Vec<((f64, f64), f64)> = Vec::new();
        for player in self.players.values() {
            if let Some((latitude, longitude, _)) = player.runner.target()
                && !wanted.iter().any(|(at, _)| *at == (latitude, longitude))
            {
                wanted.push(((latitude, longitude), player.place.height_m));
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
                foot_m + f64::from(tall) * 0.5,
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
        runner.scenario().timing.is_timed().then(|| AttemptStatus {
            id: runner.scenario().id.clone(),
            course: self.course,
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
        let start = self.config.start;
        let in_the_sky = self.config.aloft_m.is_some_and(|aloft_m| aloft_m > 0.0);
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.kept.clear();
        if in_the_sky && !player.is_carried() && player.driving.is_none() && player.riding.is_none()
        {
            let mut fresh =
                Character::new(DVec3::ZERO, self.config.heading_rad, &self.character_rules);
            fresh.health = player.character.health;
            player.character = fresh;
            player.place = start;
            player.air = None;
            // Put up there as they were at first, once the ground is here.
            player.world_known = false;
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
        self.put_out_props(sea_m, context);

        let mut news: Vec<(PeerId, ScenarioEvent)> = Vec::new();
        for (peer, player) in &mut self.players {
            news.extend(player.news.drain(..).map(|event| (*peer, event)));
        }
        for (peer, event) in news {
            let title = &self.config.scenario.title;
            let line = match &event {
                ScenarioEvent::StepDone(_) => continue,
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
            if matches!(event, ScenarioEvent::Failed(_) | ScenarioEvent::Again) {
                self.begin_again(peer);
                self.put_back_props(sea_m, context);
                self.tell_script_again(peer, context);
            }
            self.stage.ticks = 0;
        }

        if self.stage.ticks.is_multiple_of(MARKERS_EVERY_TICKS) {
            self.mark_targets(sea_m, context);
        }
        self.stage.ticks += 1;
    }
}
