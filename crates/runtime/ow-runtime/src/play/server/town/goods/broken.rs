//! Goods that fall off their shelves, and stands and furniture that are knocked over.
//!
//! Each kind of blow comes down to an energy and a push: a fist, a bat, a ball, somebody who
//! runs, a car, a blast. What falls flies as anything thrown does, and lies where it comes to
//! rest or breaks there, by what it is made of.

use super::{Goods, TOLD_FOR_S, Which, place_of};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::carpentry::from_box_m;
use crate::play::server::heard_of;
use crate::play::server::machines::linear;
use crate::play::server::town::halls::HallKey;
use crate::play::server::town::{REACH_HEIGHT_M, apart, given};
use ow_agents::Offence;
use ow_built::{furniture_number, good_number};
use ow_destruction::{Material, ObjectKey, ObjectKind, blast_kpa};
use ow_economy::{Customer, GoodsRules};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::Effect;
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::Shape;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape};
use ow_sound::NoiseKind;

/// Who is to blame for what nobody did.
const NOBODY: PeerId = PeerId(u64::MAX);
/// The energy of a blow with the bare hand and of one with a sledgehammer, in joules.
pub(in crate::play::server) const HAND_J: f64 = 70.0;
pub(in crate::play::server) const SLEDGE_J: f64 = 600.0;
/// How many joules of a blow sweep one more thing off a shelf.
const SWEEPS_J: f64 = 45.0;
/// How far a blow reaches, in metres, at which heights over the floor, and how thick it is.
pub(in crate::play::server) const BLOW_REACH_M: f64 = 1.25;
const BLOW_HEIGHTS_M: [f64; 3] = [1.15, 0.75, 0.35];
const BLOW_THICK_M: f64 = 0.3;
/// How far from where a blow lands things are swept off, in metres.
const SWEEPS_WITHIN_M: f64 = 0.55;
/// How near something thrown goes by a thing to knock it down, in metres.
const KNOCKS_WITHIN_M: f64 = 0.13;
/// How fast a blow sends what it meets off, in metres per second, and how much of that upward.
const SENDS_OFF_M_S: f32 = 1.8;
const SENDS_UP: f32 = 0.35;
/// How fast what falls over turns, in radians per second for each metre per second.
const TURNS_RAD_M: f32 = 1.2;
/// Nothing that falls over goes faster than this, in metres per second.
const TOPPLES_AT_MOST_M_S: f32 = 7.0;
/// Who runs at least so fast knocks light things over, in metres per second, this far ahead of
/// them, at this height, and within so many metres of that.
const RUNS_FROM_M_S: f32 = 3.6;
const RUNS_AHEAD_M: f64 = 0.45;
const RUNS_AT_M: f64 = 0.45;
const RUNS_WITHIN_M: f64 = 0.3;
/// How fast a car goes that knocks things over, in metres per second, how far before its
/// middle, and within so many metres of that.
const DRIVES_FROM_M_S: f32 = 1.5;
const DRIVES_AHEAD_M: f64 = 1.6;
const DRIVES_WITHIN_M: f64 = 1.1;
/// How far from a place a room's door is at most for what stands at the place to be in it, in
/// metres.
const ROOM_WITHIN_M: f64 = 45.0;
/// How near a seat is to the foot of what it is on, in metres.
const SEAT_WITHIN_M: f64 = 0.7;
/// How fast what falls gets faster, in metres per second squared.
const G_M_S2: f64 = 9.81;
/// What furniture weighs for the room it takes when it lies about, in kilograms for each cubic
/// metre.
const LOOSE_KG_M3: f32 = 60.0;

/// Something that stands on the floor of a room and can be knocked over, by its place in the
/// lists there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) enum Standing {
    Stand(usize),
    Furniture(usize),
}

/// What it is, where it is and how it lies there.
struct Stood {
    prop: Prop,
    color: [u8; 3],
    foot: DVec3,
    middle: Transform,
    /// Its number among the things of its tile.
    number: u32,
}

/// Who or what knocks things about, and how hard.
#[derive(Clone, Copy)]
pub(in crate::play::server) struct Blow {
    pub(in crate::play::server) by: PeerId,
    pub(in crate::play::server) energy_j: f64,
    /// The velocity it sends things off with, in metres per second.
    pub(in crate::play::server) push: Vec3,
}

impl Goods {
    fn stood(&self, key: HallKey, which: Standing) -> Option<Stood> {
        let room = self.rooms.get(&key)?;
        let (prop, color, foot, heading_rad, number) = match which {
            Standing::Stand(index) => {
                let stand = room.stands.get(index)?;
                let island = stand.island?;
                let (number, _) = good_number(key.1, stand.stand, 0)?;
                (
                    island.prop,
                    island.color,
                    island.foot,
                    island.heading_rad,
                    number,
                )
            }
            Standing::Furniture(index) => {
                let one = room.furniture.get(index)?;
                let number = furniture_number(key.1, one.index)?;
                (one.prop, one.color, one.foot, one.heading_rad, number)
            }
        };
        let place = Geodetic::from_ecef(foot);
        let level = PlayServer::person_transform(place, heading_rad);
        let up = LocalFrame::at(place).up * (f64::from(prop.size_m().y) * 0.5);
        Some(Stood {
            prop,
            color,
            foot,
            middle: Transform::from_translation(foot + up).with_rotation(level.rotation),
            number,
        })
    }

    /// What of the rooms could be knocked over near a place, in metres.
    fn standing(&self, at: DVec3) -> impl Iterator<Item = (HallKey, Standing)> + '_ {
        let rooms = self.rooms.iter();
        let near = rooms.filter(move |(_, room)| room.door.distance(at) < ROOM_WITHIN_M);
        near.flat_map(|(key, room)| {
            let islands = room.stands.iter().enumerate();
            let islands = islands.filter(|(_, stand)| stand.island.is_some());
            let furniture = 0..room.furniture.len();
            islands
                .map(|(index, _)| (*key, Standing::Stand(index)))
                .chain(furniture.map(|index| (*key, Standing::Furniture(index))))
        })
    }
}

impl PlayServer {
    /// What stands nearest to a place, within so many metres of it, and can be knocked over.
    fn standing_near(&self, at: DVec3, within_m: f64) -> Option<(HallKey, Standing)> {
        let goods = &self.town.goods;
        let near = goods.standing(at).filter_map(|(key, which)| {
            let stood = goods.stood(key, which)?;
            // Most are far off, which the distance of their feet says.
            let size = stood.prop.size_m();
            let wide_m = f64::from(size.length());
            if stood.foot.distance(at) > wide_m + within_m {
                return None;
            }
            let (away_m, _) = from_box_m(at, &stood.middle, size);
            let is_up = || !self.is_down_in_record(key, stood.number);
            (away_m <= within_m && is_up()).then_some((away_m, (key, which)))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, it)| it)
    }

    fn is_down_in_record(&self, (tile, _): HallKey, number: u32) -> bool {
        ow_built::is_fallen(self.damage.room_record(tile, number))
    }

    /// The goods on their stands near a place, the nearest first.
    fn goods_near(&self, at: DVec3, within_m: f64) -> Vec<(f64, Which)> {
        let mut found = Vec::new();
        for (key, room) in &self.town.goods.rooms {
            if room.door.distance(at) > ROOM_WITHIN_M {
                continue;
            }
            for (number, stand) in room.stands.iter().enumerate() {
                for (index, good) in stand.goods.iter().enumerate() {
                    let away_m = good.at.distance(at);
                    if away_m <= within_m && self.is_on_stand(*key, stand, good) {
                        found.push((away_m, (*key, number, index)));
                    }
                }
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found
    }

    /// The first good something meets that flies from one place to another, and how far along,
    /// as a share of the way.
    pub(in crate::play::server) fn good_on_way(
        &self,
        from: DVec3,
        to: DVec3,
    ) -> Option<(f64, Which)> {
        let goods = &self.town.goods;
        if goods.rooms.is_empty() || goods.rules.enabled < 0.5 {
            return None;
        }
        let way = to - from;
        let far_m2 = way.length_squared().max(1e-9);
        let mut first: Option<(f64, Which)> = None;
        for (key, room) in &goods.rooms {
            if room.door.distance(from) > ROOM_WITHIN_M {
                continue;
            }
            for (number, stand) in room.stands.iter().enumerate() {
                for (index, good) in stand.goods.iter().enumerate() {
                    let share = ((good.at - from).dot(way) / far_m2).clamp(0.0, 1.0);
                    if (from + way * share).distance(good.at) < KNOCKS_WITHIN_M
                        && first.is_none_or(|(least, _)| share < least)
                        && self.is_on_stand(*key, stand, good)
                    {
                        first = Some((share, (*key, number, index)));
                    }
                }
            }
        }
        first
    }

    /// Has one good fall off its stand.
    pub(in crate::play::server) fn good_falls(
        &mut self,
        which: Which,
        blow: Blow,
        context: &mut ServerContext<'_>,
    ) {
        let Some((stand, good)) = self.town.goods.good(which) else {
            return;
        };
        let (good, island) = (*good, stand.island);
        let Some(place) = place_of(which.0, stand, &good) else {
            return;
        };
        let item = self.town.catalogue.good(good.prop).cloned();
        let player = self.players.get(&blow.by);
        let owed = (item.as_ref()).and_then(|item| self.owed_for(player, which, item));
        self.take_off_stand(place);
        self.town.goods.watch.fallen += 1;
        let up = LocalFrame::at_ecef(good.at).up;
        let mut at = good.at;
        if let Some(island) = island {
            // What is on a table is solid until that has been worked out anew.
            let top_m = f64::from(island.prop.size_m().y) + 0.06;
            at += up * (top_m - (at - island.foot).dot(up)).max(0.0);
        } else {
            let level = blow.push.as_dvec3() - up * blow.push.as_dvec3().dot(up);
            at += level.normalize_or(DVec3::ZERO) * 0.1;
        }
        match item {
            Some(item) => self.let_fall(blow.by, &item, (at, blow.push), owed, context),
            None => {
                let size = good.prop.size_m();
                let look = Appearance::Primitive {
                    shape: PrimitiveShape::Prop(good.prop),
                    size,
                    color: linear(good.color),
                };
                let lies = Transform::from_translation(at);
                let of = (Material::Wood, LOOSE_KG_M3);
                let shape = Shape::Cuboid {
                    half_extents_m: size * 0.5,
                };
                self.damage
                    .throw_look(context, lies, shape, look, of, blow.push, Vec3::ZERO);
            }
        }
    }

    /// Something that stands in a room takes a blow, and goes over when it has had enough.
    /// Returns whether it did.
    pub(in crate::play::server) fn standing_is_hit(
        &mut self,
        (key, which): (HallKey, Standing),
        blow: Blow,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(stood) = self.town.goods.stood(key, which) else {
            return false;
        };
        let foot = Geodetic::from_ecef(stood.foot);
        let sits = |at: Geodetic| {
            let (away_m, up_m) = apart(foot, at);
            away_m < SEAT_WITHIN_M && up_m.abs() < REACH_HEIGHT_M
        };
        let mut players = self.players.values();
        if players.any(|player| player.sits.is_some() && sits(player.place))
            || self.town.halls.is_sat_on(key, foot, SEAT_WITHIN_M)
        {
            return false;
        }
        let size = stood.prop.size_m();
        let mass_kg = GoodsRules::furniture_kg(size.to_array());
        let share = self.town.goods.rules.topple_share(blow.energy_j, mass_kg);
        let object = ObjectKey::new(ObjectKind::Prop, stood.number);
        let mut condition = self.damage.book.condition(key.0, object);
        let is_down = condition.hit(share);
        if is_down {
            self.spill(key, which, blow, context);
            // What fell is in the record too.
            condition = self.damage.book.condition(key.0, object);
            condition.hit(1.0);
        }
        self.damage.book.set(key.0, object, condition);
        let middle = stood.middle.translation;
        let of = heard_of::made_of(stood.prop);
        if !is_down {
            let kind = NoiseKind::Struck(Material::Wood, of);
            self.noise.make(kind, middle, blow.energy_j.min(SLEDGE_J));
            return false;
        }
        let up = LocalFrame::at(foot).up.as_vec3();
        let speed_m_s = blow.push.length().min(TOPPLES_AT_MOST_M_S);
        let push = blow.push.normalize_or(Vec3::ZERO) * speed_m_s;
        let look = Appearance::Primitive {
            shape: PrimitiveShape::Prop(stood.prop),
            size,
            color: linear(stood.color),
        };
        // Clear of the floor, and of the box it was until that has been worked out anew.
        let lies = Transform::from_translation(middle + (up * 0.05).as_dvec3())
            .with_rotation(stood.middle.rotation);
        let shape = Shape::Cuboid {
            half_extents_m: size * 0.47,
        };
        let spin = up.cross(push) * TURNS_RAD_M;
        self.damage
            .throw_look(context, lies, shape, look, (of, LOOSE_KG_M3), push, spin);
        // What lifted its middle is what it comes down with.
        let falls_j = mass_kg * G_M_S2 * f64::from(size.y) * 0.5;
        self.noise.make(NoiseKind::GoesOver, middle, falls_j);
        if let Standing::Furniture(index) = which
            && let Some(room) = self.town.goods.rooms.get_mut(&key)
        {
            room.furniture.remove(index);
            self.town.halls.lose_seats(key, foot, SEAT_WITHIN_M);
        }
        self.town.goods.watch.toppled += 1;
        self.let_through_broken_windows();
        let name = stood.prop.word().replace('-', " ");
        let line = format!("something stood in a room and was knocked over: {name}");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        self.minds_harm(blow.by, key, context);
        true
    }

    /// Has what is on a stand fall off it with it.
    fn spill(
        &mut self,
        key: HallKey,
        which: Standing,
        blow: Blow,
        context: &mut ServerContext<'_>,
    ) {
        let Standing::Stand(index) = which else {
            return;
        };
        let most = self.town.goods.rules.most_fall.max(0.0) as usize;
        let stand = self
            .town
            .goods
            .rooms
            .get(&key)
            .and_then(|room| room.stands.get(index));
        let Some(stand) = stand else {
            return;
        };
        let left = (0..stand.goods.len()).filter(|good| {
            let good = stand.goods.get(*good);
            good.is_some_and(|good| self.is_on_stand(key, stand, good))
        });
        let left: Vec<usize> = left.take(most).collect();
        for good in left {
            self.good_falls((key, index, good), blow, context);
        }
    }

    /// Whoever minds a room says something to a player who knocked something over in it, and the
    /// law hears of it.
    fn minds_harm(&mut self, peer: PeerId, key: HallKey, context: &mut ServerContext<'_>) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let shop = (self.town.goods.rooms.get(&key)).and_then(|room| self.shop_of(room.shop?));
        if let Some((index, _)) = shop
            && matches!(self.customer_of(player, index), Customer::Owner(_))
        {
            return;
        }
        let who = match shop {
            Some((_, unit)) => {
                (unit.at_work).map(|_| (given(&unit.keeper).to_owned(), unit.counter))
            }
            None => (self.town.halls.desk_of(key)).map(|(who, .., at)| (given(who).to_owned(), at)),
        };
        let words = match who {
            Some((who, at)) => {
                self.noise.make(NoiseKind::HeyThere, at.to_ecef(), 0.0);
                let law = self.offend(peer, Offence::Damage, context);
                format!("{who}: Hey! Stop that!{law}")
            }
            None => {
                let law = self.offend_if_seen(peer, Offence::Damage, context);
                format!("That was not yours.{law}")
            }
        };
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((words, until_s));
        }
    }

    /// A player's blow lands on goods or furniture, if any are before them. Returns whether it
    /// did.
    pub(in crate::play::server) fn strike_room(
        &mut self,
        peer: PeerId,
        heading_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        if self.town.goods.rooms.is_empty() || self.town.goods.rules.enabled < 0.5 {
            return false;
        }
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let held = player.inventory.held(&self.town.catalogue);
        let swing = player.inventory.swing(&self.town.catalogue);
        let energy_j = if held.is_some_and(|item| item.effect == Effect::Demolish) {
            SLEDGE_J
        } else {
            HAND_J * swing.harm_times
        };
        let reach_m = BLOW_REACH_M + swing.reach_m;
        let frame = LocalFrame::at(player.place);
        let ahead = frame.direction_to_world(ow_character::heading_vector(heading_rad));
        let at = |along_m: f64, height_m: f64| frame.origin + frame.up * height_m + ahead * along_m;
        let steps = (reach_m / BLOW_THICK_M) as u32;
        let standing = BLOW_HEIGHTS_M.iter().find_map(|height_m| {
            (1..=steps).find_map(|step| {
                let at = at(f64::from(step) * BLOW_THICK_M, *height_m);
                self.standing_near(at, BLOW_THICK_M * 0.5)
            })
        });
        let lands = at(reach_m * 0.75, BLOW_HEIGHTS_M[0]);
        let most = 1 + (energy_j / SWEEPS_J) as usize;
        let swept: Vec<Which> = (self.goods_near(lands, SWEEPS_WITHIN_M).into_iter())
            .take(most.min(self.town.goods.rules.most_fall.max(0.0) as usize))
            .map(|(_, which)| which)
            .collect();
        if standing.is_none() && swept.is_empty() {
            return false;
        }
        let hard = (energy_j / HAND_J).sqrt() as f32;
        let push = (ahead.as_vec3() + frame.up.as_vec3() * SENDS_UP) * SENDS_OFF_M_S * hard;
        let blow = Blow {
            by: peer,
            energy_j,
            push,
        };
        for (number, which) in swept.into_iter().enumerate() {
            // Each goes its own way a little.
            let aside = frame.up.cross(ahead).as_vec3() * (number as f32 % 3.0 - 1.0) * 0.5;
            let blow = Blow {
                push: push * 0.6 + aside,
                ..blow
            };
            self.good_falls(which, blow, context);
        }
        if let Some(standing) = standing {
            self.standing_is_hit(standing, blow, context);
        }
        true
    }

    /// Something thrown by somebody has come against something solid at a place: what stands
    /// there may go over.
    pub(in crate::play::server) fn room_is_hit(
        &mut self,
        (by, at): (PeerId, DVec3),
        (mass_kg, velocity): (f64, DVec3),
        context: &mut ServerContext<'_>,
    ) {
        if self.town.goods.rooms.is_empty() || self.town.goods.rules.enabled < 0.5 {
            return;
        }
        if let Some(standing) = self.standing_near(at, KNOCKS_WITHIN_M) {
            let blow = Blow {
                by,
                energy_j: 0.5 * mass_kg * velocity.length_squared(),
                push: (velocity * 0.15).as_vec3(),
            };
            self.standing_is_hit(standing, blow, context);
        }
    }

    /// Players who run and cars that are driven into what stands in a room knock it over.
    pub(super) fn run_into_furniture(&mut self, context: &mut ServerContext<'_>) {
        if self.town.goods.rooms.is_empty() {
            return;
        }
        let run_over_kg = self.town.goods.rules.run_over_kg;
        let mut met = Vec::new();
        for (peer, player) in &self.players {
            if player.speed_m_s < RUNS_FROM_M_S || !player.is_on_own_feet() {
                continue;
            }
            let frame = LocalFrame::at(player.place);
            let ahead = ow_character::heading_vector(player.character.facing_rad);
            let ahead = frame.direction_to_world(ahead);
            let at = frame.origin + frame.up * RUNS_AT_M + ahead * RUNS_AHEAD_M;
            let Some((key, which)) = self.standing_near(at, RUNS_WITHIN_M) else {
                continue;
            };
            let Some(stood) = self.town.goods.stood(key, which) else {
                continue;
            };
            if GoodsRules::furniture_kg(stood.prop.size_m().to_array()) <= run_over_kg {
                let push = ahead.as_vec3() * player.speed_m_s * 0.7;
                // Whoever bumps into a chair in a hall did not mean to; in a shop they pay.
                let is_shop = (self.town.goods.rooms.get(&key)).is_some_and(|it| it.shop.is_some());
                let by = if is_shop { *peer } else { NOBODY };
                met.push((by, (key, which), push));
            }
        }
        let physics = context.ports.physics.as_ref();
        for unit in self.cars.iter().filter(|unit| !unit.gone) {
            let here = unit.place.to_ecef();
            let mut rooms = self.town.goods.rooms.values();
            if !rooms.any(|room| room.door.distance(here) < ROOM_WITHIN_M) {
                continue;
            }
            let Ok(state) = physics.body_state(unit.body) else {
                continue;
            };
            let velocity = state.linear_velocity;
            if velocity.length() < DRIVES_FROM_M_S {
                continue;
            }
            let ahead = velocity.normalize_or(Vec3::ZERO).as_dvec3();
            let at = state.transform.translation + ahead * DRIVES_AHEAD_M;
            if let Some(standing) = self.standing_near(at, DRIVES_WITHIN_M) {
                met.push((unit.driver.unwrap_or(NOBODY), standing, velocity * 0.8));
            }
        }
        for (by, standing, push) in met {
            let energy_j = f64::MAX;
            let blow = Blow { by, energy_j, push };
            self.standing_is_hit(standing, blow, context);
        }
    }

    /// Has a blast sweep the rooms near it.
    pub(in crate::play::server) fn blast_rooms(
        &mut self,
        middle: DVec3,
        energy_j: f64,
        context: &mut ServerContext<'_>,
    ) {
        let least_kpa = self.town.goods.rules.blown_kpa;
        let push = |at: DVec3| {
            let kpa = blast_kpa(energy_j, at.distance(middle));
            let m_s = self.blasts.rules.throws_at_m_s(kpa) as f32;
            (kpa >= least_kpa).then(|| crate::play::server::blast::outward(middle, at) * m_s)
        };
        let goods = &self.town.goods;
        let all = goods.standing(middle).filter_map(|(key, which)| {
            let stood = goods.stood(key, which)?;
            Some(((key, which), push(stood.middle.translation)?))
        });
        // From the back of each list, for what goes over leaves it.
        let mut over: Vec<_> = all.collect();
        over.reverse();
        let falls: Vec<(Which, Vec3)> = self
            .goods_near(middle, ROOM_WITHIN_M)
            .into_iter()
            .filter_map(|(_, which)| Some((which, push(goods.good(which)?.1.at)?)))
            .collect();
        for (which, push) in falls {
            let blow = Blow {
                by: NOBODY,
                energy_j,
                push,
            };
            self.good_falls(which, blow, context);
        }
        for (standing, push) in over {
            let blow = Blow {
                by: NOBODY,
                energy_j: f64::MAX,
                push,
            };
            self.standing_is_hit(standing, blow, context);
        }
    }

    /// Has goods fall off their shelves in an earthquake, whose ground moves at most this fast,
    /// in metres per second.
    pub(in crate::play::server) fn shake_rooms(
        &mut self,
        peak_m_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let share = self.town.goods.rules.shaken_share(peak_m_s);
        let most = self.town.goods.rules.most_fall.max(0.0) as usize;
        let mut rng = SeededRng::new(context.clock.tick().0);
        let mut falls: Vec<Which> = Vec::new();
        for (key, room) in &self.town.goods.rooms {
            for (number, stand) in room.stands.iter().enumerate() {
                let goods = stand.goods.iter().enumerate();
                let loose = goods.filter(|_| rng.next_f64() < share);
                let loose = loose.filter(|(_, good)| self.is_on_stand(*key, stand, good));
                falls.extend(loose.take(most).map(|(index, _)| (*key, number, index)));
            }
        }
        for which in falls {
            let way_rad = rng.range(0.0, std::f64::consts::TAU);
            let push = (self.town.goods.good(which)).map_or(Vec3::ZERO, |(_, good)| {
                let frame = LocalFrame::at_ecef(good.at);
                let way = frame.direction_to_world(ow_character::heading_vector(way_rad));
                (way * peak_m_s.min(1.5)).as_vec3()
            });
            let blow = Blow {
                by: NOBODY,
                energy_j: 0.0,
                push,
            };
            self.good_falls(which, blow, context);
        }
    }
}
