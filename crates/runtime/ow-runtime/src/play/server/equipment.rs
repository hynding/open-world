//! What players hold and wear, throw and fire, put down and pick up.
//!
//! What is in the hand decides what the strike control does. A bat or a bar
//! is swung, a ball is thrown where the player looks, and a slingshot, a
//! paint marker or a net launcher fires what it takes. Whatever flies does
//! so under gravity, drag and the wind, bounces off what it hits and lies
//! where it comes to rest until someone picks it up. What it does to
//! whoever it hits is in `town::aim`.

use super::craft::GRIP_HEIGHT_M;
use super::damage::{PaneKey, StandingKey};
use super::heard_of;
use super::offered::Sight;
use super::shot_holes::{Holed, ShotHoles};
use super::town::goods::{Blow, Owed, Which};
use super::town::{Arrival, GOODS, ICE_CREAM_M, ORDER, PARCEL, Target, ice_cream_color};
use super::{CAR_REACH_M, PlayServer, Player, sea_map, terrain_at};
use crate::carried::facing_out;
use crate::{ServerContext, spawn_replicated};
use ow_destruction::Material;
use ow_entity::{Entity, World};
use ow_flight::{Shot, ShotRules, Thin, speed_through};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::{Brittle, Catalogue, Effect, Inventory, Item, Look, LookShape, Strike, WornAt};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, CarriedAt, NetId, PlayerInput, PrimitiveShape, Replicated, Throws};
use ow_sound::NoiseKind;
use ow_vehicles::{Held, has_flat_tyres, with_tyres_flat};
use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::f64::consts::FRAC_PI_2;

/// The name of an ice cream in the catalogue.
pub(super) const ICE_CREAM: &str = "ice-cream";
/// The glass of a window counts as this much before the wall it is set in, in metres, for it is
/// drawn and broken in the plane of the wall: which of the two was met first was up to
/// rounding, and a shot at a window could bounce off it.
const GLASS_BEFORE_WALL_M: f64 = 0.001;
/// How near something on the ground a player must be to pick it up, in metres.
const PICK_UP_REACH_M: f64 = 1.5;
/// How far in front of a player what they put down lands, in metres.
const PUT_DOWN_AHEAD_M: f64 = 0.6;
/// The most things that lie about at once. The oldest go first.
const LIE_AT_MOST: usize = 120;
/// The most marks of paint at once. The oldest go first.
const MARKS_AT_MOST: usize = 120;
/// The most things in the air at once.
const FLY_AT_MOST: usize = 80;
/// How far the holder may go before the server moves the place it keeps for
/// what they carry, in metres. Clients draw it on the holder either way.
const CARRIED_LAG_M: f64 = 5.0;
/// How wide a mark of paint is and how far it stands off, in metres.
const MARK_M: (f32, f32) = (0.16, 0.012);
/// How far off whatever it hit something bounces from, in metres.
const CLEAR_M: f64 = 0.01;
/// Something that hits a surface slower than this is not heard, in metres
/// per second.
const HEARD_ABOVE_M_S: f64 = 3.0;
/// The share of its speed a ball keeps when it has hit someone.
const KEPT_OFF_SOMEONE: f64 = 0.15;
/// How far beyond where something meets a fence, and a vehicle, its far side is looked for, how
/// thick either is at most to be gone through, and how thick the boards of a fence and the steel
/// of a door are, in metres.
const PANEL_REACHES_M: f64 = 1.6;
const PANEL_MOST_M: f64 = 1.4;
const VEHICLE_REACHES_M: f64 = 3.4;
const VEHICLE_MOST_M: f64 = 3.0;
/// How many other things may stand behind what a shot goes through, and how far past one of them
/// the search for the far side goes on, in metres.
const BEHIND_AT_MOST: usize = 6;
const PAST_M: f64 = 0.02;
const BOARDS_M: f64 = 0.018;
const DOOR_STEEL_M: f64 = 0.0008;
/// How near the side of a vehicle a place is on it, and how high over its wheels, in metres.
const HULL_WITHIN_M: f64 = 0.45;
const VEHICLE_HIGH_M: f64 = 3.0;
/// How slowly a car goes over spikes without harm, in metres per second, and
/// how near the height of the spikes a wheel's middle must be, in metres.
const SPIKES_LEAST_M_S: f64 = 0.5;
const WHEEL_NEAR_M: f64 = 0.7;
/// The share of its speed something keeps through a window it breaks, and how
/// far behind the glass it goes on from, in metres.
const KEPT_THROUGH_GLASS: f64 = 0.4;
const BEHIND_GLASS_M: f64 = 0.4;
/// How long somebody behind something low stays up over it after a throw, in seconds.
const THROWS_UP_S: f64 = 0.7;
/// How long a player is told something, in seconds.
const TOLD_FOR_S: f64 = 4.0;
/// How much wider, taller and deeper than someone a net round them is, in
/// metres.
const NET_ROOM_M: (f32, f32, f32) = (0.35, 0.1, 0.45);
/// What an item with no look of its own looks like: a small brown parcel.
const PLAIN: Look = Look {
    shape: LookShape::Model(Prop::Carton),
    size_m: [0.22, 0.14, 0.16],
    color: [0.45, 0.32, 0.18],
};

/// What has come of equipment in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct EquipmentWatch {
    /// How many things have been thrown by hand.
    pub thrown: u32,
    /// How many shots have been fired.
    pub fired: u32,
    /// How many people a thrown or fired thing has smarted.
    pub hits: u32,
    /// How many animals a thrown or fired thing has hit.
    pub animals_hit: u32,
    /// How many times an animal has fled from where one came down.
    pub startled: u32,
    /// How many people have been painted.
    pub painted: u32,
    /// How many marks of paint are on things now.
    pub marks: usize,
    /// How many holes there are in what was shot through now.
    pub holes: usize,
    /// How many people nets have caught.
    pub netted: u32,
    /// How many people pepper spray has stopped.
    pub stung: u32,
    /// How many times something went through a fence, a hedge or the side of a vehicle.
    pub went_through: u32,
    /// How many people players have taken hold of.
    pub taken_hold: u32,
    /// How many of those struggled free.
    pub struggled_free: u32,
    /// Where everything that lies about is.
    pub lying: Vec<Geodetic>,
    /// How many things are in the air.
    pub flying: usize,
    /// How many times something was picked up.
    pub picked_up: u32,
    /// How many cars have been mended by hand.
    pub mended: u32,
    /// How many cars have been painted by hand.
    pub cars_painted: u32,
    /// How many cars have driven over spikes and let their tyres down.
    pub tyres_let_down: u32,
    /// How many of them were in traffic.
    pub traffic_let_down: u32,
    /// How many things are drawn on players: held or worn.
    pub shown: usize,
}

/// Something in the air.
struct Flying {
    by: PeerId,
    item: String,
    shot: Shot,
    /// The frame it flies in.
    frame: LocalFrame,
    entity: Entity,
    bounce: f64,
    radius_m: f64,
    mass_kg: f64,
    /// What it does to whoever it hits; `None` once it has hit someone.
    strike: Option<Strike>,
    /// Whether it flies point first.
    points: bool,
    color: [f32; 4],
    since_s: f64,
    /// The shop it belongs to, if nobody has paid for it.
    owed: Option<Owed>,
}

/// Something that lies about for anyone to pick up.
struct Lying {
    item: String,
    count: u32,
    place: Geodetic,
    entity: Entity,
    until_s: f64,
    /// Where its middle is and how it is turned, and half its width and half
    /// its length in metres, if it has spikes.
    spikes: Option<(Transform, [f64; 2])>,
    /// Those of them that belong to a shop, where nobody has paid for them.
    owed: Vec<Owed>,
}

/// Someone in a net.
struct Wrapped {
    id: u64,
    item: String,
    entity: Entity,
    place: Geodetic,
}

/// Someone painted: their figure, the colour they were, and until when.
struct Painted {
    entity: Entity,
    was: [f32; 4],
    until_s: f64,
}

/// Something drawn on a player.
struct Shown {
    at: CarriedAt,
    item: String,
    entity: Entity,
    place: Geodetic,
}

/// What something carried looks like, and the name of what it is.
struct Drawn<'a> {
    item: &'a str,
    shape: PrimitiveShape,
    /// How large it is, in metres.
    size_m: Vec3,
    color: [f32; 4],
    /// How far its light reaches, in metres.
    lights_m: f32,
}

impl<'a> Drawn<'a> {
    fn of(item: &'a Item) -> Self {
        let look = item.look.unwrap_or(PLAIN);
        Self {
            item: &item.id,
            shape: shape_of_look(&look),
            size_m: Vec3::from_array(look.size_m),
            color: color_of_look(&look),
            lights_m: match item.effect {
                Effect::Light { reach_m } => reach_m as f32,
                _ => 0.0,
            },
        }
    }

    /// The ice cream somebody with the number `likes` eats.
    fn ice_cream(likes: u64) -> Self {
        Self {
            item: ICE_CREAM,
            shape: PrimitiveShape::IceCream,
            size_m: ICE_CREAM_M,
            color: ice_cream_color(likes),
            lights_m: 0.0,
        }
    }
}

/// Everything held, worn, in the air and lying about.
pub(super) struct Equipment {
    pub(super) rules: ShotRules,
    pub(super) watch: EquipmentWatch,
    shown: BTreeMap<PeerId, Vec<Shown>>,
    /// How long the ice cream lasts yet that each player eats, in seconds.
    eating_s: BTreeMap<PeerId, f64>,
    /// The second of play each player may throw or fire again.
    ready_s: BTreeMap<PeerId, f64>,
    flying: Vec<Flying>,
    lying: Vec<Lying>,
    /// Marks of paint, oldest first, and when each comes off.
    marks: Vec<(Entity, f64)>,
    pub(super) holes: ShotHoles,
    painted: Vec<Painted>,
    wrapped: Vec<Wrapped>,
}

/// Where a way through a body comes out of it: how far it is inside, in metres, and which way is
/// out there. The way goes in at the first of two world places, along the second, and is looked
/// at for `reaches_m`.
///
/// It is found by looking back from beyond. The ground, or another thing behind the body, may be
/// met first, and the search goes on past it.
fn far_side(
    physics: &dyn PhysicsPort,
    body: BodyId,
    (into, way): (DVec3, DVec3),
    reaches_m: f64,
) -> Option<(f64, Vec3)> {
    let back = (-way).as_vec3();
    let mut from_m = reaches_m;
    for _ in 0..BEHIND_AT_MOST {
        let hit = physics.raycast(into + way * from_m, back, from_m, None)?;
        from_m -= hit.distance_m;
        if hit.body == body {
            return Some((from_m, hit.normal));
        }
        from_m -= PAST_M;
        if from_m <= 0.0 {
            return None;
        }
    }
    None
}

fn color_of_look(look: &Look) -> [f32; 4] {
    let [red, green, blue] = look.color;
    [red, green, blue, 1.0]
}

fn shape_of_look(look: &Look) -> PrimitiveShape {
    match look.shape {
        LookShape::Box => PrimitiveShape::Cuboid,
        LookShape::Round => PrimitiveShape::Sphere,
        LookShape::Spade => PrimitiveShape::Spade,
        LookShape::Detector => PrimitiveShape::Detector,
        LookShape::Model(prop) => PrimitiveShape::Prop(prop),
    }
}

/// What is seen in the arms of somebody with these belongings: a box of goods takes both, and
/// what they bring to somebody is seen while they hold nothing else.
fn in_their_arms<'a>(inventory: &Inventory, catalogue: &'a Catalogue) -> Option<&'a Item> {
    let brought = |item: &str| {
        let has = inventory.count(item) > 0;
        has.then(|| catalogue.get(item)).flatten()
    };
    brought(GOODS)
        .or_else(|| inventory.held(catalogue))
        .or_else(|| brought(PARCEL))
        .or_else(|| brought(ORDER))
}

/// What an item looks like as it lies about.
pub(super) fn lying_look(item: &Item) -> Appearance {
    let look = item.look.unwrap_or(PLAIN);
    Appearance::Primitive {
        shape: shape_of_look(&look),
        size: Vec3::from_array(look.size_m),
        color: color_of_look(&look),
    }
}

/// Where something of `look` lies on ground at a place, facing a compass
/// direction in radians and tilted up to its right by so many.
fn lies_at(place: Geodetic, (heading_rad, tilt_rad): (f64, f64), look: &Look) -> Transform {
    let middle = Geodetic::new(
        place.latitude_rad,
        place.longitude_rad,
        place.height_m + f64::from(look.size_m[1]) * 0.5,
    );
    let level = PlayServer::person_transform(middle, heading_rad);
    level.with_rotation(level.rotation * Quat::from_rotation_z(tilt_rad as f32))
}

/// How something is turned that flies point first, ahead being -Z, along a velocity in a local
/// frame.
fn points_along(way: DVec3) -> Quat {
    let heading_rad = way.x.atan2(-way.z);
    let up_rad = way.y.atan2(way.x.hypot(way.z));
    Quat::from_rotation_y(-heading_rad as f32) * Quat::from_rotation_x(up_rad as f32)
}

impl Equipment {
    pub(super) fn new(rules: ShotRules) -> Self {
        Self {
            rules,
            watch: EquipmentWatch::default(),
            shown: BTreeMap::new(),
            eating_s: BTreeMap::new(),
            ready_s: BTreeMap::new(),
            flying: Vec::new(),
            lying: Vec::new(),
            marks: Vec::new(),
            holes: ShotHoles::default(),
            painted: Vec::new(),
            wrapped: Vec::new(),
        }
    }

    /// Has a player hold what they eat, if it is an ice cream, for `lasts_s` seconds.
    pub(super) fn eats(&mut self, peer: PeerId, item: &str, lasts_s: f64) {
        if item == ICE_CREAM {
            self.eating_s.insert(peer, lasts_s);
        }
    }

    /// Remembers that the figure `entity`, which was of the colour `was`, is
    /// painted until `until_s`.
    pub(super) fn paint(&mut self, entity: Entity, was: [f32; 4], until_s: f64) {
        match self.painted.iter_mut().find(|held| held.entity == entity) {
            // Painted over: it is the first colour that comes back.
            Some(held) => held.until_s = until_s,
            None => self.painted.push(Painted {
                entity,
                was,
                until_s,
            }),
        }
    }

    /// Lays `count` of an item at a place, turned to a compass direction and tilted, both in
    /// radians. Returns what it is drawn as.
    pub(super) fn lay(
        &mut self,
        item: &Item,
        count: u32,
        (place, turned): (Geodetic, (f64, f64)),
        seconds: f64,
        world: &mut World,
    ) -> Entity {
        let look = item.look.unwrap_or(PLAIN);
        let (entity, _) = spawn_replicated(world, lies_at(place, turned, &look), lying_look(item));
        self.lying.push(Lying {
            item: item.id.clone(),
            count,
            place,
            entity,
            owed: Vec::new(),
            until_s: seconds + self.rules.lies_s.max(0.0),
            spikes: (item.effect == Effect::Spikes).then(|| {
                let half = [look.size_m[0], look.size_m[2]].map(|size_m| f64::from(size_m) * 0.5);
                (lies_at(place, turned, &look), half)
            }),
        });
        if self.lying.len() > LIE_AT_MOST {
            world.despawn(self.lying.remove(0).entity);
        }
        entity
    }

    /// Has what was last laid down belong to shops, whose staff put it back after so many
    /// seconds of play.
    fn is_owed(&mut self, owed: Vec<Owed>, tidied_at_s: f64) {
        if let Some(lying) = self.lying.last_mut().filter(|_| !owed.is_empty()) {
            lying.until_s = lying.until_s.min(tidied_at_s);
            lying.owed = owed;
        }
    }

    /// What of shops flies or lies about that nobody has paid for.
    pub(super) fn owed(&self) -> impl Iterator<Item = &Owed> {
        let flying = self.flying.iter().filter_map(|it| it.owed.as_ref());
        flying.chain(self.lying.iter().flat_map(|it| &it.owed))
    }

    /// Where something is that was thrown or lies about, by what it is drawn as, and whether it
    /// lies.
    pub(super) fn thrown_at(&self, entity: Entity) -> Option<(Geodetic, bool)> {
        let flying = self.flying.iter().find(|flying| flying.entity == entity);
        let in_the_air = flying.map(|it| {
            let at = it.frame.to_world(it.shot.position);
            (Geodetic::from_ecef(at), false)
        });
        in_the_air.or_else(|| {
            let lying = self.lying.iter().find(|lying| lying.entity == entity)?;
            Some((lying.place, true))
        })
    }

    /// Takes up what lies about, by what it is drawn as, which stays drawn: which item it is.
    pub(super) fn take_up(&mut self, entity: Entity) -> Option<String> {
        let index = self
            .lying
            .iter()
            .position(|lying| lying.entity == entity && lying.count == 1)?;
        Some(self.lying.remove(index).item)
    }

    /// The nearest thing on the ground a player can pick up.
    fn at_hand(&self, player: &Player) -> Option<usize> {
        self.lying
            .iter()
            .enumerate()
            .filter_map(|(index, lying)| {
                let far = PlayServer::reaches_down(player, lying.place, PICK_UP_REACH_M)?;
                Some((index, far))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }
}

/// What goes off when something in the hand is thrown or fired: its identifier, how fast,
/// in metres per second, and how long it is to the next, in seconds.
fn sent_by<'a>(held: &'a Item, rules: &ShotRules) -> Option<(&'a str, f64, f64)> {
    match (&held.launcher, &held.flight) {
        (Some(launcher), _) => Some((&launcher.shot, launcher.speed_m_s, launcher.every_s)),
        (None, Some(_)) => Some((&held.id, rules.throw_m_s.max(0.0), rules.throw_every_s)),
        (None, None) => None,
    }
}

/// How many pieces something breaks to, how wide each is, as a share of it, and at least, in
/// metres.
const PIECES: u32 = 4;
const PIECE_SHARE: f32 = 0.38;
const LEAST_PIECE_M: f32 = 0.03;
/// How loud something is at least that breaks, as the energy of an impact in joules.
const SHATTERS_J: f64 = 12.0;
/// The share of the speed of something thrown that what it meets on a shelf goes off with, and
/// the share it goes on with itself.
const KEPT_BY_A_GOOD: f32 = 0.3;
const KEPT_PAST_A_GOOD: f64 = 0.6;

/// What a shot met first.
enum Met {
    Someone(Target, f64),
    /// Something on a shelf.
    Good(Which),
    /// An animal, which nothing hurts.
    Animal,
    /// The lamp of a street light.
    Lamp(StandingKey),
    /// The window of a shop.
    Window(PaneKey),
    /// A surface with a unit normal in the shot's frame, and whose it is
    /// when it is a body's.
    Surface(DVec3, Option<BodyId>),
}

impl PlayServer {
    /// The colour a player is drawn in: paint, or what they wear, or their
    /// own.
    pub(super) fn color_of(&self, player: &Player, seconds: f64) -> [f32; 4] {
        if let Some((color, until_s)) = player.painted
            && seconds < until_s
        {
            return color;
        }
        if let Some((tried, false)) = player.fitted() {
            return super::looks::own_color(Some(&tried));
        }
        player
            .inventory
            .worn_at(WornAt::Body, &self.town.catalogue)
            .and_then(|item| item.look.as_ref())
            .map_or_else(
                || super::looks::own_color(player.guise.as_ref()),
                color_of_look,
            )
    }

    /// What the strike control would throw or fire for a player now, if anything.
    pub(super) fn throws(&self, player: &Player) -> Option<Throws> {
        if let Some(line) = self.line_throws(player) {
            return Some(line);
        }
        let rules = self.equipment.rules;
        let catalogue = &self.town.catalogue;
        let (sent, speed_m_s, _) = sent_by(player.inventory.held(catalogue)?, &rules)?;
        let item = catalogue.get(sent)?;
        let flight = item.flight.as_ref()?;
        let can = rules.enabled >= 0.5
            && Self::has_hands_free(player)
            && player.holds.is_none()
            && !player.fighter.bout.is_guarding()
            && player.inventory.count(&item.id) > 0;
        can.then(|| {
            let still = DVec3::ZERO;
            let shot = Shot::new(still, still, item.mass_kg, flight.radius_m, flight.drag);
            Throws {
                speed_m_s: speed_m_s as f32,
                holds_m2_kg: shot.holds_m2_kg() as f32,
                from_m: GRIP_HEIGHT_M as f32,
            }
        })
    }

    /// The strike control with something to throw or to fire in the hand:
    /// sends it off to where the player looks. Returns false when there is
    /// nothing of the kind in the hand and a blow is meant.
    pub(super) fn send_off(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.equipment.rules;
        let now = context.clock.simulated_seconds();
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let catalogue = &self.town.catalogue;
        let Some(held) = player.inventory.held(catalogue) else {
            return false;
        };
        let Some((sent, speed_m_s, every_s)) = sent_by(held, &rules) else {
            return false;
        };
        let by_hand = held.launcher.is_none();
        let Some(item) = catalogue.get(sent).cloned() else {
            return true;
        };
        let Some(flight) = item.flight else {
            return true;
        };
        // What comes off a shelf flies as what it is.
        let is_good = catalogue.good_of(&item);
        let ready_s = self.equipment.ready_s.get(&peer).copied().unwrap_or(0.0);
        if rules.enabled < 0.5
            || !Self::has_hands_free(player)
            || player.holds.is_some()
            || player.fighter.bout.is_guarding()
            || now < ready_s
            || self.equipment.flying.len() >= FLY_AT_MOST
        {
            return true;
        }
        if player.inventory.remove(&item.id, 1).is_err() {
            player.said = Some((
                format!(
                    "The {} is empty. It fires {}.",
                    held.name.to_lowercase(),
                    item.name.to_lowercase()
                ),
                now + TOLD_FOR_S,
            ));
            return true;
        }
        let owed = player.unpaid.part_with(&item.id, 1).pop();
        let heading_rad = f64::from(input.heading_rad);
        player.character.facing_rad = heading_rad;
        // From behind something they come up over it, or reach out round its end.
        player.character.comes_up(heading_rad, THROWS_UP_S);
        let frame = LocalFrame::at(Geodetic::new(
            player.place.latitude_rad,
            player.place.longitude_rad,
            0.0,
        ));
        let hand = DVec3::new(0.0, player.place.height_m + GRIP_HEIGHT_M, 0.0)
            + player.character.leans_out();
        let pitch = f64::from(input.pitch_rad);
        let aim = ow_character::heading_vector(heading_rad) * pitch.cos() + DVec3::Y * pitch.sin();
        let shot = Shot::new(
            hand,
            aim * speed_m_s + player.character.velocity_over_ground(),
            item.mass_kg,
            flight.radius_m,
            flight.drag,
        );
        let look = item.look.unwrap_or(PLAIN);
        let color = color_of_look(&look);
        let points = look.shape == LookShape::Model(Prop::Arrow);
        let turned = if points {
            points_along(shot.velocity)
        } else {
            Quat::IDENTITY
        };
        let (entity, _) = spawn_replicated(
            context.world,
            Transform::from_translation(frame.to_world(hand))
                .with_rotation(frame.orientation().as_quat() * turned),
            Appearance::Primitive {
                // A ball and an arrow fly as what they are, and anything else as a ball.
                shape: match look.shape {
                    LookShape::Model(prop @ (Prop::TennisBall | Prop::Arrow)) => {
                        PrimitiveShape::Prop(prop)
                    }
                    _ => is_good.map_or(PrimitiveShape::Sphere, PrimitiveShape::Prop),
                },
                size: if points || is_good.is_some() {
                    Vec3::from_array(look.size_m)
                } else {
                    Vec3::splat(flight.radius_m as f32 * 2.0)
                },
                color,
            },
        );
        self.equipment.ready_s.insert(peer, now + every_s.max(0.0));
        if by_hand {
            self.equipment.watch.thrown += 1;
        } else {
            self.equipment.watch.fired += 1;
            self.noise.make(NoiseKind::Hook, frame.to_world(hand), 0.0);
        }
        if by_hand {
            self.dog_sees_thrown(peer, &item.id, entity, now);
        }
        self.equipment.flying.push(Flying {
            by: peer,
            item: item.id,
            shot,
            frame,
            entity,
            bounce: flight.bounce,
            radius_m: flight.radius_m,
            mass_kg: item.mass_kg,
            strike: Some(flight.strike),
            points,
            color,
            since_s: now,
            owed,
        });
        true
    }

    /// What a shot meets first on its way from `from` to `to`, and how far
    /// along, as a share of the way.
    fn meets(
        &self,
        flying: &Flying,
        (from, to): (DVec3, DVec3),
        context: &ServerContext<'_>,
    ) -> Option<(f64, Met)> {
        let someone = flying
            .strike
            .and_then(|strike| self.shot_meets(flying.by, &flying.frame, (from, to), strike))
            .map(|(share, target, up)| (share, Met::Someone(target, up)));
        let good = (flying.strike.is_some())
            .then(|| {
                let (from, to) = (flying.frame.to_world(from), flying.frame.to_world(to));
                self.good_on_way(from, to)
            })
            .flatten()
            .map(|(share, which)| (share, Met::Good(which)));
        let animal = self
            .wildlife
            .shot_meets(&flying.frame, (from, to))
            .map(|share| (share, Met::Animal));
        let lamp = flying
            .strike
            .is_some()
            .then(|| self.damage.lamp_met(&flying.frame, (from, to)))
            .flatten()
            .map(|(share, key)| (share, Met::Lamp(key)));
        let way = to - from;
        let far = way.length();
        let window = flying
            .strike
            .is_some_and(|strike| strike != Strike::Paint)
            .then(|| self.window_met(&flying.frame, (from, to)))
            .flatten()
            // It is in the same plane as the wall it is in, and is what is met there.
            .map(|(share, pane)| {
                (
                    share - GLASS_BEFORE_WALL_M / far.max(1e-9),
                    Met::Window(pane),
                )
            })
            .map(|(share, met)| (share.max(0.0), met));
        let physics = context.ports.physics.as_ref();
        let solid = (far > 1e-9)
            .then(|| {
                let own = self.players.get(&flying.by).and_then(|player| player.body);
                physics.raycast(
                    flying.frame.to_world(from),
                    flying.frame.direction_to_world(way / far).as_vec3(),
                    far,
                    own,
                )
            })
            .flatten()
            // A player is met by where they stand, and only if the rules
            // say so.
            .filter(|hit| {
                !self
                    .players
                    .values()
                    .any(|player| player.body == Some(hit.body))
                    && !self.wildlife.is_an_animal(hit.body)
            })
            .map(|hit| {
                let normal = flying.frame.direction_to_local(hit.normal.as_dvec3());
                (hit.distance_m / far, Met::Surface(normal, Some(hit.body)))
            });
        // The terrain from its own data, so that nothing falls through it.
        let ground = {
            let over = |at: DVec3| {
                let place = Geodetic::from_ecef(flying.frame.to_world(at));
                let (height_m, normal) = terrain_at(&self.ground, place)?;
                Some((place.height_m - height_m, normal.as_dvec3()))
            };
            over(to)
                .filter(|(above, _)| *above <= 0.0)
                .map(|(below, normal)| {
                    let above = over(from).map_or(0.0, |(above, _)| above.max(0.0));
                    (
                        above / (above - below).max(1e-9),
                        Met::Surface(normal, None),
                    )
                })
        };
        [someone, good, animal, lamp, window, solid, ground]
            .into_iter()
            .flatten()
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Has the animals near where something has come down hard flee from it.
    fn startle(&mut self, at: DVec3) {
        let within_m = self.equipment.rules.startles_m;
        self.equipment.watch.startled += self.wildlife.startle(at, within_m);
    }

    /// Whether something at a place is under the sea.
    fn is_under_water(&self, place: Geodetic, seconds: f64) -> bool {
        let Some(floor_m) = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)
        else {
            return false;
        };
        let depth_m = self.config.ocean.level_m() - floor_m;
        if depth_m <= 0.02 {
            return false;
        }
        let (east, north) = sea_map(place);
        place.height_m
            < self
                .config
                .ocean
                .height_over_m(east, north, seconds, depth_m)
    }

    /// One tick of a thing in the air. Returns whether it flies on.
    fn step_flying(
        &mut self,
        flying: &mut Flying,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let now = context.clock.simulated_seconds();
        let from = flying.shot.position;
        let wind = self.wind_at(GRIP_HEIGHT_M);
        flying.shot.step(dt, &self.nature().aloft(wind, from.y));
        let met = self.meets(flying, (from, flying.shot.position), context);
        let mut rests = false;
        if let Some((share, met)) = met {
            let going = flying.shot.velocity;
            let at = from + (flying.shot.position - from) * share.clamp(0.0, 1.0);
            flying.shot.position = at;
            match met {
                Met::Someone(target, up_share) => {
                    let arrival = Arrival {
                        target,
                        up_share,
                        heading_rad: going.x.atan2(-going.z),
                        strike: flying.strike.take().unwrap_or(Strike::Paint),
                        color: flying.color,
                    };
                    let caught = self.shot_lands(flying.by, &arrival, context);
                    match arrival.strike {
                        Strike::Paint | Strike::Sting { .. } => return false,
                        Strike::Hold { .. } => {
                            if let Some(caught) = caught {
                                self.wrap(&flying.item, caught, context.world);
                                return false;
                            }
                        }
                        Strike::Smart { .. } => {}
                    }
                    // Off them, and down.
                    flying.shot.velocity = going * -KEPT_OFF_SOMEONE;
                    flying.shot.position =
                        at - going.normalize_or(DVec3::ZERO) * (flying.radius_m + CLEAR_M);
                }
                Met::Good(which) => {
                    let push = flying.frame.direction_to_world(going).as_vec3() * KEPT_BY_A_GOOD;
                    let blow = Blow {
                        by: flying.by,
                        energy_j: 0.0,
                        push,
                    };
                    self.good_falls(which, blow, context);
                    flying.shot.velocity = going * KEPT_PAST_A_GOOD;
                }
                Met::Animal => {
                    self.equipment.watch.animals_hit += 1;
                    self.startle(flying.frame.to_world(at));
                    if matches!(
                        flying.strike.take(),
                        Some(Strike::Paint | Strike::Sting { .. })
                    ) {
                        return false;
                    }
                    flying.shot.velocity = going * -KEPT_OFF_SOMEONE;
                    flying.shot.position =
                        at - going.normalize_or(DVec3::ZERO) * (flying.radius_m + CLEAR_M);
                }
                Met::Lamp(key) => {
                    let blow = (flying.mass_kg, going.length());
                    self.lamp_is_hit(flying.by, key, blow, context);
                    // It has met the one lamp it could break.
                    flying.strike = None;
                    flying.shot.velocity = going * -KEPT_OFF_SOMEONE;
                    flying.shot.position =
                        at - going.normalize_or(DVec3::ZERO) * (flying.radius_m + CLEAR_M);
                }
                Met::Window(pane) => {
                    let blow = (flying.mass_kg, going.length());
                    let place = flying.frame.to_world(at);
                    self.startle(place);
                    if self.window_is_hit(flying.by, pane, place, blow, context) {
                        // On into the shop, slower, and no longer a danger. The
                        // wall is there until it has been made again, so it
                        // starts from behind that.
                        flying.strike = None;
                        flying.shot.velocity = going * KEPT_THROUGH_GLASS;
                        flying.shot.position =
                            at + going.normalize_or(DVec3::ZERO) * BEHIND_GLASS_M;
                    } else {
                        flying.shot.velocity = going * -KEPT_OFF_SOMEONE;
                        flying.shot.position =
                            at - going.normalize_or(DVec3::ZERO) * (flying.radius_m + CLEAR_M);
                    }
                }
                Met::Surface(normal, body) => {
                    if going.length() > HEARD_ABOVE_M_S {
                        self.startle(flying.frame.to_world(at));
                    }
                    if matches!(flying.strike, Some(Strike::Sting { .. })) {
                        return false;
                    }
                    if let Some(body) = body
                        && self.shot_passes(flying, (at, going, normal), body, context)
                    {
                        return true;
                    }
                    if let Some(body) = body {
                        let push = going * flying.mass_kg;
                        let push = flying.frame.direction_to_world(push).as_vec3();
                        // Only what is loose is moved by it.
                        let _ = context.ports.physics.apply_impulse(body, push);
                    }
                    if flying.strike == Some(Strike::Paint) {
                        if !body.is_some_and(|body| self.is_loose(body)) {
                            self.leave_mark(flying, at, normal, now, context.world);
                        }
                        return false;
                    }
                    let world_at = flying.frame.to_world(at);
                    let velocity = flying.frame.direction_to_world(going);
                    if flying.strike.is_some() {
                        let thrown = (flying.mass_kg, velocity);
                        self.room_is_hit((flying.by, world_at), thrown, context);
                    }
                    if self.shatters(flying, (at, normal), going.length(), context) {
                        return false;
                    }
                    if going.length() > HEARD_ABOVE_M_S {
                        let item = self.town.catalogue.get(&flying.item);
                        let kind = item.map_or(NoiseKind::Ball, heard_of::lands);
                        let energy_j = 0.5 * flying.mass_kg * going.length_squared();
                        self.noise.make(kind, world_at, energy_j);
                    }
                    flying.shot.position = at + normal * (flying.radius_m + CLEAR_M);
                    rests = !flying.shot.bounce(normal, flying.bounce);
                }
            }
        }
        let place = Geodetic::from_ecef(flying.frame.to_world(flying.shot.position));
        if self.is_under_water(place, now) {
            self.noise.make(NoiseKind::Splash, place.to_ecef(), 0.0);
            return false;
        }
        if rests || now - flying.since_s > self.equipment.rules.flies_s {
            let lies = self.comes_down(&flying.item, place, now, context.world);
            let tidied_at_s = now + self.town.goods.rules.tidied_after_s.max(0.0);
            let owed = flying.owed.take().into_iter().collect();
            self.equipment.is_owed(owed, tidied_at_s);
            self.pets.goes_on_after(flying.entity, lies);
            return false;
        }
        if let Some(transform) = context.world.get_mut::<Transform>(flying.entity) {
            transform.translation = flying.frame.to_world(flying.shot.position);
            if flying.points {
                let way = flying.shot.velocity;
                let turned = points_along(way);
                transform.rotation = flying.frame.orientation().as_quat() * turned;
            }
        }
        true
    }

    /// Has something go through what it has met at `at`, in its frame, at the velocity `going`,
    /// where `normal` points out of it, if that is thin and it is hard and fast enough. Returns whether it is on the far side.
    fn shot_passes(
        &mut self,
        flying: &mut Flying,
        (at, going, normal): (DVec3, DVec3, DVec3),
        body: BodyId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let is_solid = matches!(flying.strike, Some(Strike::Smart { .. }));
        if self.equipment.rules.goes_through < 0.5 || !is_solid {
            return false;
        }
        let way = going.normalize_or(DVec3::ZERO);
        let here = flying.frame.to_world(at);
        let way_out = flying.frame.direction_to_world(way);
        let place = Geodetic::from_ecef(here);
        let panel = self.damage.thin_panel(body);
        let (reaches_m, most_m, is_vehicle) = match panel {
            Some(_) => (PANEL_REACHES_M, PANEL_MOST_M, false),
            None if self.is_side_of_vehicle(place) => (VEHICLE_REACHES_M, VEHICLE_MOST_M, true),
            None => return false,
        };
        let physics = context.ports.physics.as_ref();
        let Some((thick_m, out_of)) = far_side(physics, body, (here, way_out), reaches_m)
            .filter(|(thick_m, _)| (0.0..=most_m).contains(thick_m))
        else {
            return false;
        };
        let (thin, material) = match panel {
            Some((_, Material::Plant)) => (Thin::Leaves(thick_m), Material::Plant),
            Some((_, material)) => (Thin::Boards(BOARDS_M), material),
            // In at one side and out at the other.
            None => (Thin::Steel(DOOR_STEEL_M * 2.0), Material::Steel),
        };
        let speed_m_s = going.length();
        let Some(left_m_s) = speed_through(thin, (flying.mass_kg, flying.radius_m), speed_m_s)
        else {
            return false;
        };
        flying.shot.velocity = way * left_m_s;
        flying.shot.position = at + way * (thick_m + flying.radius_m + CLEAR_M);
        self.equipment.watch.went_through += 1;
        let of = match panel {
            // Leaves close behind it.
            Some((_, Material::Plant)) => None,
            Some((key, _)) => Some(Holed::Panel(key)),
            None => self
                .drawn_as(body)
                .and_then(|entity| context.world.get::<Replicated>(entity))
                .map(|shown| Holed::Vehicle(body, shown.id)),
        };
        if let Some(of) = of {
            let into = flying.frame.direction_to_world(normal).as_vec3();
            let sides = [(here, into), (here + way_out * thick_m, out_of)];
            let until_s = context.clock.simulated_seconds() + self.equipment.rules.holes_s.max(0.0);
            let physics = context.ports.physics.as_ref();
            let holes = &mut self.equipment.holes;
            holes.pierce(
                of,
                sides,
                (flying.radius_m, until_s),
                physics,
                context.world,
            );
        }
        let lost_j = 0.5 * flying.mass_kg * (speed_m_s * speed_m_s - left_m_s * left_m_s);
        self.noise
            .make(NoiseKind::Struck(Material::Wood, material), here, lost_j);
        self.startle(here);
        let what = if is_vehicle {
            "the side of a vehicle"
        } else {
            "a fence or a hedge"
        };
        let line =
            format!("something fired goes through {what}, {speed_m_s:.0} to {left_m_s:.0} m/s");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        true
    }

    /// What the vehicle with a body is drawn as.
    fn drawn_as(&self, body: BodyId) -> Option<Entity> {
        let ours = self.cars.iter().find(|unit| unit.body == body);
        let crafts = || self.crafts.iter().find(|unit| unit.solid == Some(body));
        ours.map(|unit| unit.entity)
            .or_else(|| self.traffic.drawn_as(body))
            .or_else(|| crafts().map(|unit| unit.entity))
    }

    /// Whether a place is at the side of a car, whoever drives it.
    fn is_side_of_vehicle(&self, place: Geodetic) -> bool {
        let hulls = self.all_hulls();
        hulls.iter().any(|(_, hull)| {
            let up_m = place.height_m - hull.place.height_m;
            hull.off_m(place) < HULL_WITHIN_M && (0.0..VEHICLE_HIGH_M).contains(&up_m)
        })
    }

    /// Has something fall from a place with a velocity, both in the world's axes, in metres and
    /// metres per second: it lies where it comes to rest, or breaks there.
    pub(super) fn let_fall(
        &mut self,
        by: PeerId,
        item: &Item,
        (at, velocity): (DVec3, Vec3),
        owed: Option<Owed>,
        context: &mut ServerContext<'_>,
    ) {
        let now = context.clock.simulated_seconds();
        let Some(flight) = item.flight else {
            return;
        };
        let place = Geodetic::from_ecef(at);
        if self.equipment.flying.len() >= FLY_AT_MOST {
            self.comes_down(&item.id, place, now, context.world);
            let tidied_at_s = now + self.town.goods.rules.tidied_after_s.max(0.0);
            self.equipment
                .is_owed(owed.into_iter().collect(), tidied_at_s);
            return;
        }
        let frame = LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0));
        let shot = Shot::new(
            frame.to_local(at),
            frame.direction_to_local(velocity.as_dvec3()),
            item.mass_kg,
            flight.radius_m,
            flight.drag,
        );
        let turned = frame.orientation().as_quat();
        let transform = Transform::from_translation(at).with_rotation(turned);
        let (entity, _) = spawn_replicated(context.world, transform, lying_look(item));
        self.equipment.flying.push(Flying {
            by,
            item: item.id.clone(),
            shot,
            frame,
            entity,
            bounce: flight.bounce,
            radius_m: flight.radius_m,
            mass_kg: item.mass_kg,
            strike: None,
            points: false,
            color: color_of_look(&item.look.unwrap_or(PLAIN)),
            since_s: now,
            owed,
        });
    }

    /// Has something that comes down so fast break to pieces, if it is of the kind that does.
    /// Returns whether it did.
    fn shatters(
        &mut self,
        flying: &mut Flying,
        (at, normal): (DVec3, DVec3),
        speed_m_s: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(item) = self.town.catalogue.get(&flying.item) else {
            return false;
        };
        let Some(breaks) = item.breaks.filter(|it| speed_m_s >= it.breaks_at_m_s()) else {
            return false;
        };
        let size = Vec3::from_array(item.look.unwrap_or(PLAIN).size_m);
        let material = match breaks {
            Brittle::Glass => Some(Material::Glass),
            Brittle::Pottery => Some(Material::Masonry),
            Brittle::Plastic => Some(Material::Plastic),
            Brittle::Wood => Some(Material::Wood),
            Brittle::Food => None,
        };
        let now = context.clock.simulated_seconds();
        let world_at = flying.frame.to_world(at);
        let energy_j = 0.5 * flying.mass_kg * speed_m_s * speed_m_s;
        self.noise
            .make(heard_of::breaks(breaks), world_at, energy_j.max(SHATTERS_J));
        match material {
            Some(material) => {
                let out = flying.frame.direction_to_world(normal).as_vec3();
                let turned = flying.frame.orientation().as_quat();
                let wide_m = size.x.max(size.y).max(size.z) * PIECE_SHARE;
                let wide_m = wide_m.max(LEAST_PIECE_M);
                let size = Vec3::new(wide_m, wide_m * 0.35, wide_m * 0.8);
                for number in 0..PIECES {
                    let way = Quat::from_axis_angle(out, number as f32 * TAU / PIECES as f32);
                    let along = way.rotate(out.any_orthonormal());
                    let from = world_at + (out * 0.06 + along * wide_m).as_dvec3();
                    self.damage.throw(
                        context,
                        Transform::from_translation(from).with_rotation(way * turned),
                        Shape::Cuboid {
                            half_extents_m: size * 0.5,
                        },
                        (PrimitiveShape::Cuboid, size, flying.color),
                        (material, material.density_kg_m3() as f32),
                        along * 1.1 + out * 1.0,
                        along.cross(out) * 6.0,
                    );
                }
            }
            None => {
                self.leave_mark(flying, at, normal, now, context.world);
            }
        }
        self.has_broken(flying.by, flying.owed.take(), now);
        true
    }

    /// Whether a body is one that moves about, which a mark would not go with.
    fn is_loose(&self, body: BodyId) -> bool {
        self.props.iter().any(|prop| prop.body == body)
            || self.cars.iter().any(|unit| unit.body == body)
    }

    /// Lays one of an item on whatever is under a place.
    /// Returns what it is drawn as.
    pub(super) fn comes_down(
        &mut self,
        item: &str,
        place: Geodetic,
        seconds: f64,
        world: &mut World,
    ) -> Option<Entity> {
        let item = self.town.catalogue.get(item).cloned()?;
        let mut place = place;
        if let Some(ground_m) =
            self.ground
                .surface_m(place.latitude_rad, place.longitude_rad, place.height_m)
        {
            place.height_m = ground_m;
        }
        let lies = (place, (0.0, 0.0));
        Some(self.equipment.lay(&item, 1, lies, seconds, world))
    }

    /// Leaves a mark of paint on a surface.
    fn leave_mark(
        &mut self,
        flying: &Flying,
        at: DVec3,
        normal: DVec3,
        now: f64,
        world: &mut World,
    ) {
        let out = flying.frame.direction_to_world(normal);
        let turned = facing_out(out.as_vec3());
        let (entity, _) = spawn_replicated(
            world,
            Transform::from_translation(flying.frame.to_world(at)).with_rotation(turned),
            Appearance::Primitive {
                shape: PrimitiveShape::Sphere,
                size: Vec3::new(MARK_M.0, MARK_M.1, MARK_M.0),
                color: flying.color,
            },
        );
        let marks = &mut self.equipment.marks;
        marks.push((entity, now + self.equipment.rules.paint_s.max(0.0)));
        if marks.len() > MARKS_AT_MOST {
            world.despawn(marks.remove(0).0);
        }
    }

    /// Draws a net round someone it has caught.
    fn wrap(&mut self, item: &str, (id, _, net_id): (u64, Entity, NetId), world: &mut World) {
        let Some(place) = self.still_held(id) else {
            return;
        };
        let color = self
            .town
            .catalogue
            .get(item)
            .and_then(|item| item.look.as_ref())
            .map_or([0.5, 0.5, 0.5, 1.0], color_of_look);
        let size = self.person_size() + Vec3::new(NET_ROOM_M.0, NET_ROOM_M.1, NET_ROOM_M.2);
        let (entity, _) = spawn_replicated(
            world,
            Self::person_transform(place, 0.0),
            Appearance::Carried {
                by: net_id,
                at: CarriedAt::Around,
                shape: PrimitiveShape::Sphere,
                size,
                // Mostly holes.
                color: [color[0], color[1], color[2], 0.45],
                lights_m: 0.0,
            },
        );
        self.equipment.wrapped.push(Wrapped {
            id,
            item: item.to_owned(),
            entity,
            place,
        });
    }

    /// One tick of everything held, worn, in the air and lying about.
    pub(super) fn step_equipment(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let now = context.clock.simulated_seconds();
        let mut flying = std::mem::take(&mut self.equipment.flying);
        let mut ways: Vec<(DVec3, DVec3)> = Vec::new();
        flying.retain_mut(|thing| {
            let entity = thing.entity;
            let at = |world: &World| world.get::<Transform>(entity).map(|at| at.translation);
            let from = at(context.world);
            let flies = self.step_flying(thing, dt, context);
            ways.extend(from.zip(at(context.world)));
            if !flies {
                context.world.despawn(thing.entity);
            }
            flies
        });
        self.equipment.flying = flying;
        self.burst_balloons(&ways, context.world);

        // Nets fall off those who are free of them.
        for mut net in std::mem::take(&mut self.equipment.wrapped) {
            if let Some(place) = self.still_held(net.id) {
                net.place = place;
                self.equipment.wrapped.push(net);
            } else {
                context.world.despawn(net.entity);
                self.comes_down(&net.item, net.place, now, context.world);
            }
        }
        self.let_tyres_down(dt, context);
        let world = &mut *context.world;
        let mut tidied = Vec::new();
        self.equipment.lying.retain_mut(|lying| {
            let stays = now < lying.until_s;
            if !stays {
                world.despawn(lying.entity);
                tidied.append(&mut lying.owed);
            }
            stays
        });
        // Whoever keeps the shop puts it back where it belongs.
        for owed in tidied {
            self.back_on_shelf(&owed);
        }
        self.equipment.marks.retain(|(entity, until_s)| {
            let stays = now < *until_s;
            if !stays {
                world.despawn(*entity);
            }
            stays
        });
        self.equipment.painted.retain(|painted| {
            now < painted.until_s || !Self::wash(painted.entity, painted.was, world)
        });
        self.show_carried(dt, world);
        let physics = context.ports.physics.as_ref();
        let holes = &mut self.equipment.holes;
        holes.step(now, &self.damage, physics, world);

        let equipment = &mut self.equipment;
        equipment.watch.marks = equipment.marks.len();
        equipment.watch.holes = equipment.holes.count();
        equipment.watch.flying = equipment.flying.len();
        equipment.watch.shown = equipment.shown.values().map(Vec::len).sum();
        equipment.watch.lying = equipment.lying.iter().map(|lying| lying.place).collect();
        world.insert_resource(equipment.watch.clone());
    }

    /// Lets down the tyres of the cars that drive over spikes. The spikes
    /// stay where they lie.
    fn let_tyres_down(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let spikes: Vec<(Transform, [f64; 2])> = self
            .equipment
            .lying
            .iter()
            .filter_map(|l| l.spikes)
            .collect();
        if spikes.is_empty() {
            return;
        }
        let is_over = |at: DVec3, goes_m_s: f64| {
            goes_m_s >= SPIKES_LEAST_M_S
                && spikes.iter().any(|(strip, half)| {
                    // As far as the wheel comes in a tick, or it could step over.
                    let along_m = half[1] + goes_m_s * dt * 0.5;
                    let off = (at - strip.translation).as_vec3();
                    let off = strip.rotation.inverse().rotate(off).as_dvec3();
                    off.x.abs() <= half[0] && off.z.abs() <= along_m && off.y.abs() < WHEEL_NEAR_M
                })
        };
        for at in self.traffic.let_tyres_down(is_over) {
            self.equipment.watch.tyres_let_down += 1;
            self.equipment.watch.traffic_let_down += 1;
            self.noise.make(NoiseKind::Burst, at, 0.0);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "traffic drove over spikes and goes on with flat tyres",
            );
        }
        let mut over = Vec::new();
        for (index, unit) in self.cars.iter().enumerate() {
            let goes_m_s = f64::from(unit.car.speed_m_s.abs());
            if unit.gone || has_flat_tyres(unit.stages) {
                continue;
            }
            let Ok(state) = context.ports.physics.body_state(unit.body) else {
                continue;
            };
            let car = state.transform;
            let on_spikes = |wheel: Vec3| {
                let at = car.translation + car.rotation.rotate(wheel).as_dvec3();
                is_over(at, goes_m_s)
            };
            if unit.car.wheel_centers().into_iter().any(on_spikes) {
                over.push((index, car.translation));
            }
        }
        for (index, at) in over {
            self.set_tyres_flat(index, true);
            self.equipment.watch.tyres_let_down += 1;
            self.noise.make(NoiseKind::Burst, at, 0.0);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a car drove over spikes and its tyres are flat",
            );
        }
    }

    /// What is drawn on a player: what they hold and wear.
    pub(super) fn drawn_on(&self, peer: PeerId) -> impl Iterator<Item = Entity> + '_ {
        let shown = self.equipment.shown.get(&peer);
        shown.into_iter().flatten().map(|thing| thing.entity)
    }

    /// The nets round people within `within_m` metres of any of `viewers`,
    /// given in Earth-centred metres.
    pub(super) fn nets_near<'a>(
        &'a self,
        viewers: &'a [DVec3],
        within_m: f64,
    ) -> impl Iterator<Item = Entity> + 'a {
        self.equipment
            .wrapped
            .iter()
            .filter(move |net| {
                let at = net.place.to_ecef();
                viewers.iter().any(|eye| eye.distance(at) <= within_m)
            })
            .map(|net| net.entity)
    }

    /// Keeps what is drawn on each player in step with what they hold and
    /// wear. What is worn on the body is drawn as the figure's own colour. Whoever eats an
    /// ice cream has that in their hand, until it is gone or they need the hand.
    fn show_carried(&mut self, dt: f64, world: &mut World) {
        let catalogue = &self.town.catalogue;
        let players = &self.players;
        self.equipment.shown.retain(|peer, shown| {
            let here = players.contains_key(peer);
            if !here {
                for thing in shown {
                    world.despawn(thing.entity);
                }
            }
            here
        });
        self.equipment
            .ready_s
            .retain(|peer, _| players.contains_key(peer));
        self.equipment.eating_s.retain(|peer, left_s| {
            *left_s -= dt;
            *left_s > 0.0 && players.get(peer).is_some_and(Self::has_hands_free)
        });
        for (peer, player) in players {
            let eats = self.equipment.eating_s.contains_key(peer);
            let held = in_their_arms(&player.inventory, catalogue).filter(|_| !eats);
            let shown = self.equipment.shown.entry(*peer).or_default();
            // A metal detector is held down to the ground, and all else up.
            let (down, up) = match held.map(Drawn::of) {
                Some(thing) if thing.shape == PrimitiveShape::Detector => (Some(thing), None),
                other => (None, other),
            };
            for (at, item) in [
                (CarriedAt::Hand, up),
                (CarriedAt::Down, down),
                (
                    CarriedAt::Raised,
                    eats.then(|| Drawn::ice_cream(player.net_id.0)),
                ),
                (
                    CarriedAt::Head,
                    player
                        .inventory
                        .worn_at(WornAt::Head, catalogue)
                        .map(Drawn::of),
                ),
                (
                    CarriedAt::Legs,
                    player
                        .inventory
                        .worn_at(WornAt::Legs, catalogue)
                        .map(Drawn::of),
                ),
            ] {
                let index = shown.iter().position(|thing| thing.at == at);
                let wanted = item.as_ref().map(|item| item.item);
                if let Some(index) = index {
                    let Some(thing) = shown.get_mut(index) else {
                        continue;
                    };
                    if Some(thing.item.as_str()) == wanted {
                        if thing.place.to_ecef().distance(player.place.to_ecef()) > CARRIED_LAG_M {
                            thing.place = player.place;
                            if let Some(transform) = world.get_mut::<Transform>(thing.entity) {
                                *transform = Self::person_transform(player.place, 0.0);
                            }
                        }
                        continue;
                    }
                    world.despawn(thing.entity);
                    shown.remove(index);
                }
                let Some(item) = item else {
                    continue;
                };
                let (entity, _) = spawn_replicated(
                    world,
                    Self::person_transform(player.place, 0.0),
                    Appearance::Carried {
                        by: player.net_id,
                        at,
                        shape: item.shape,
                        size: item.size_m,
                        color: item.color,
                        lights_m: item.lights_m,
                    },
                );
                shown.push(Shown {
                    at,
                    item: item.item.to_owned(),
                    entity,
                    place: player.place,
                });
            }
        }
    }

    /// Puts all of the line `line` of what a player carries on the ground
    /// in front of them. Returns what to say about it, or `None` when there
    /// is no such line.
    pub(super) fn put_down(
        &mut self,
        peer: PeerId,
        line: usize,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let player = self.players.get_mut(&peer)?;
        let stack = player.inventory.stacks().get(line)?.clone();
        let item = self.town.catalogue.get(&stack.item)?.clone();
        if !Self::has_hands_free(player) {
            return Some("Not here: stand on the ground first.".to_owned());
        }
        if player.keeps_lent(&stack.item) {
            return Some(super::practice::ONLY_LENT.to_owned());
        }
        player.inventory.remove(&stack.item, stack.count).ok()?;
        let owed = player.unpaid.part_with(&stack.item, stack.count);
        let facing_rad = player.character.facing_rad;
        let frame = LocalFrame::at(player.place);
        let ahead = ow_character::heading_vector(facing_rad) * PUT_DOWN_AHEAD_M;
        let mut place = Geodetic::from_ecef(frame.to_world(ahead));
        place.height_m = self
            .ground
            .surface_m(
                place.latitude_rad,
                place.longitude_rad,
                player.place.height_m,
            )
            // Not down a drop, or up onto a wall.
            .filter(|ground_m| (ground_m - player.place.height_m).abs() < 1.0)
            .unwrap_or(player.place.height_m);
        // What is wide lies as the ground does under its two ends.
        let half_m = f64::from(item.look.unwrap_or(PLAIN).size_m[0]) * 0.5;
        let right = ow_character::heading_vector(facing_rad + FRAC_PI_2) * half_m;
        let frame = LocalFrame::at(place);
        let [left_m, right_m] = [-right, right].map(|end| {
            let at = Geodetic::from_ecef(frame.to_world(end));
            self.ground
                .surface_m(at.latitude_rad, at.longitude_rad, place.height_m)
                .map_or(0.0, |ground_m| ground_m - place.height_m)
                .clamp(-half_m, half_m)
        });
        let tilt_rad = (right_m - left_m).atan2(half_m * 2.0);
        // Over whatever rises between them, so that no end is under it.
        place.height_m += (f64::midpoint(left_m, right_m)).max(0.0);
        self.equipment.lay(
            &item,
            stack.count,
            (place, (facing_rad, tilt_rad)),
            context.clock.simulated_seconds(),
            context.world,
        );
        let tidied_after_s = self.town.goods.rules.tidied_after_s.max(0.0);
        let tidied_at_s = context.clock.simulated_seconds() + tidied_after_s;
        self.equipment.is_owed(owed, tidied_at_s);
        Some(format!("{}: on the ground.", item.name))
    }

    /// What the use control would pick up.
    pub(super) fn lying_prompt(&self, player: &Player) -> Option<String> {
        let lying = self.equipment.lying.get(self.equipment.at_hand(player)?)?;
        let name = self.town.catalogue.get(&lying.item)?.name.to_lowercase();
        Some(if lying.count > 1 {
            format!("Press E to pick up {} {name}", lying.count)
        } else {
            format!("Press E to pick up the {name}")
        })
    }

    /// What those words are about.
    pub(super) fn lying_sight(&self, player: &Player) -> Option<Sight> {
        let lying = self.equipment.lying.get(self.equipment.at_hand(player)?)?;
        Some(Sight::Entity(lying.entity))
    }

    /// Picks up what lies nearest, or as much of it as can be carried.
    /// Returns false when nothing is at hand.
    pub(super) fn pick_up(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let now = context.clock.simulated_seconds();
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let Some(index) = self.equipment.at_hand(player) else {
            return false;
        };
        let Some(lying) = self.equipment.lying.get_mut(index) else {
            return false;
        };
        let name = self
            .town
            .catalogue
            .get(&lying.item)
            .map_or(lying.item.clone(), |item| item.name.clone());
        let (mut taken, mut owes) = (0, false);
        while lying.count > 0
            && player
                .inventory
                .add(&lying.item, 1, &self.town.catalogue)
                .is_ok()
        {
            lying.count -= 1;
            taken += 1;
            // What is the player's own comes up first.
            if lying.owed.len() > lying.count as usize
                && let Some(owed) = lying.owed.pop()
            {
                player.unpaid.takes(owed);
                owes = true;
            }
        }
        let said = if taken == 0 {
            format!("{name}: too much to carry.")
        } else {
            self.equipment.watch.picked_up += 1;
            if owes {
                format!("{name}: still to be paid for at the counter.")
            } else {
                format!("{name}: yours. Press I to see what you carry.")
            }
        };
        player.said = Some((said, now + TOLD_FOR_S));
        if lying.count == 0 {
            let lying = self.equipment.lying.remove(index);
            context.world.despawn(lying.entity);
        }
        true
    }

    /// What the strike control would do with what is in a player's hand.
    pub(super) fn hand_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        let held = player.inventory.held(&self.town.catalogue)?;
        if self.equipment.rules.enabled < 0.5 || !Self::has_hands_free(player) {
            return None;
        }
        let name = &held.name;
        if held.effect == Effect::Build {
            let left = player.inventory.count(&held.id);
            let kind = player.builds.name();
            return Some(format!(
                "{name}: {left} left. R puts up {kind} or takes it down. Q changes it"
            ));
        }
        if matches!(
            held.effect,
            Effect::Sow(_) | Effect::Plant(_) | Effect::Water
        ) {
            return Some(match (held.effect, self.bed_state(peer, player)) {
                // What grows there is told of first.
                (Effect::Water, Some(state)) => format!("{state}. R waters it"),
                (Effect::Water, None) => format!("{name}. R waters what you grow"),
                (Effect::Sow(_), _) => format!("{name}. R digs a bed and sows it"),
                _ => format!("{name}. R plants it"),
            });
        }
        if held.effect == Effect::Mould {
            return Some(format!("{name}. R adds a bucketful to a sandcastle"));
        }
        if held.effect == Effect::Line {
            return Some(self.line_prompt(peer, name));
        }
        if held.effect == Effect::Look {
            return Some(format!("{name}. R looks through them"));
        }
        if held.effect == Effect::Fell {
            return self.chop_prompt(player, name);
        }
        if let Some(launcher) = &held.launcher {
            return Some(match player.inventory.count(&launcher.shot) {
                0 => format!("{name}: empty"),
                left => format!("{name}: {left} left. Press R to fire"),
            });
        }
        held.flight
            .is_some()
            .then(|| format!("{name}: press R to throw"))
    }

    /// Mends the nearest damaged car a player stands by with `item`, which
    /// gives it back the share `share` of its strength and is used up.
    /// Returns what to say about it.
    pub(super) fn mend_by_hand(&mut self, peer: PeerId, item: &Item, share: f64) -> String {
        let name = &item.name;
        let tune = self.garage.tune;
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let here = player.place.to_ecef();
        let near = self
            .cars
            .iter_mut()
            .filter(|unit| !unit.gone && !unit.is_sound())
            // It has no new parts in it, for what is only missing some.
            .filter(|unit| {
                unit.health < 1.0
                    || has_flat_tyres(unit.stages)
                    || unit.fixings.parts().that_are(Held::Loose).next().is_some()
            })
            .map(|unit| (unit.away_m(here), unit))
            .filter(|(far, _)| *far <= CAR_REACH_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, unit)) = near.filter(|_| Self::has_hands_free(player)) else {
            return format!("{name}: for a damaged car or a broken fence. Stand by one.");
        };
        if player
            .inventory
            .use_item(&item.id, &self.town.catalogue)
            .is_err()
        {
            return format!("{name}: you have none.");
        }
        unit.health = (unit.health + share.max(0.0)).min(1.0);
        unit.fixings.fasten_loose();
        unit.stages = with_tyres_flat(unit.stages, false);
        unit.car.rules = tune.tuned(&unit.made, unit.stages);
        self.equipment.watch.mended += 1;
        format!(
            "{name}: used. The car has {:.0}% of its strength.",
            (unit.health * 100.0).floor()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_lies_flat_on_whatever_it_is_on() {
        for out in [
            Vec3::Y,
            Vec3::X,
            Vec3::new(0.0, 0.6, -0.8),
            Vec3::new(0.6, -0.8, 0.0),
        ] {
            let turned = facing_out(out).rotate(Vec3::Y);
            assert!((turned - out).length() < 1e-5, "{turned:?} for {out:?}");
        }
    }

    #[test]
    fn someone_painted_twice_gets_their_first_colour_back() {
        let mut world = World::new();
        let entity = world.spawn();
        let mut equipment = Equipment::new(ShotRules::default());
        equipment.paint(entity, [0.1; 4], 5.0);
        equipment.paint(entity, [0.9; 4], 8.0);
        assert_eq!(equipment.painted.len(), 1);
        assert_eq!(equipment.painted[0].was, [0.1; 4]);
        assert_eq!(equipment.painted[0].until_s, 8.0);
    }
}
