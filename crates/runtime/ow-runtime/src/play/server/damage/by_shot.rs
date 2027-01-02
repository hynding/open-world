//! What something thrown or fired breaks: the lamps of street lights and the
//! windows of buildings.

use super::{Damage, StandingKey, Top};
use crate::ServerContext;
use crate::play::ground::{Open, Opened};
use crate::play::server::PlayServer;
use crate::play::server::breach::BuildingKey;
use crate::play::server::collapse::Opening;
use ow_built::{ShopWindow, WindowPane, room_thing, window_panes};
use ow_destruction::{
    Condition, LAMP_GLASS, Material, ObjectKey, ObjectKind, SHOP_GLASS, damage_from,
    impact_energy_j,
};
use ow_geo::{LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, Shape};
use ow_port_telemetry::Severity;
use ow_session::PrimitiveShape;
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// Something that passes a lamp nearer than this hits it, in metres.
const LAMP_REACH_M: f64 = 0.4;
/// How much glass must break for a lamp to go out, in kilograms: its cover is
/// thin.
const GLASS_KG: f64 = 0.15;
/// The glass that comes down: how many shards, how large each is in metres,
/// how fast they fly apart in metres per second, and their colour.
const SHARDS: usize = 3;
const SHARD_M: Vec3 = Vec3::new(0.09, 0.01, 0.06);
const SHARDS_FLY_M_S: f64 = 0.8;
const SHARD_COLOR: [f32; 4] = [0.6, 0.66, 0.66, 1.0];

/// How much glass must break for a shop window to go, in kilograms: what a
/// ball goes through, for the rest comes down after it.
const PANE_KG: f64 = 0.3;
/// The same for a window of a house or an office, whose panes are thinner.
const HOUSE_PANE_KG: f64 = 0.15;
const PANE_SHARDS: usize = 6;
/// The sections of a building's record that are shop windows.
const GLASS_BITS: u64 = 0b11 << SHOP_GLASS;
/// Windows farther than this from a shot's way are not asked about, in metres.
const WINDOW_WITHIN_M: f64 = 4.0;
/// How many windows of houses and offices are kept broken at most in all, for whoever joins is
/// told of each. Past that they hold.
const MOST_PANES: usize = 600;

/// Which window of a building one is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::play::server) enum Glass {
    /// That of a shop, by its section of the building's record.
    Shop(u32),
    /// Any other, by its number among the building's.
    Pane(u32),
}

/// A window as whoever records damage knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::play::server) struct PaneKey {
    pub(in crate::play::server) tile: TileId,
    pub(in crate::play::server) building: u32,
    pub(in crate::play::server) glass: Glass,
}

/// How far along a way, as a share of it, something goes in through the glass
/// of a window, if it does; or, where `both_ways`, out through it.
fn goes_through((from, to): (DVec3, DVec3), window: &ShopWindow, both_ways: bool) -> Option<f64> {
    let inward = window.up.cross(window.right);
    let way = to - from;
    let across = way.dot(inward);
    if across == 0.0 || (across < 0.0 && !both_ways) {
        return None;
    }
    let share = (window.middle - from).dot(inward) / across;
    let at = from + way * share.clamp(0.0, 1.0) - window.middle;
    let within = |half: DVec3| at.dot(half).abs() <= half.length_squared();
    ((0.0..=1.0).contains(&share) && within(window.right) && within(window.up)).then_some(share)
}

/// A window of a house or an office as if it were a shop's.
fn like_a_shops(building: u32, pane: &WindowPane) -> ShopWindow {
    ShopWindow {
        building,
        section: 0,
        middle: pane.middle,
        right: pane.right,
        up: pane.up,
    }
}

/// How far along the way from `from` to `to`, as a share of it, `at` is
/// passed within `reach_m` metres, if it is.
fn passes(from: DVec3, to: DVec3, at: DVec3, reach_m: f64) -> Option<f64> {
    let way = to - from;
    let share = ((at - from).dot(way) / way.length_squared().max(1e-12)).clamp(0.0, 1.0);
    ((from + way * share).distance(at) <= reach_m).then_some(share)
}

impl Damage {
    /// What a length of fence or hedge is made of whose body this is, if it is one that
    /// something fast can go through, and which one it is.
    pub(in crate::play::server) fn thin_panel(
        &self,
        body: BodyId,
    ) -> Option<(StandingKey, Material)> {
        let mut trunks = self.trunks.iter();
        let (key, trunk) = trunks.find(|(_, trunk)| trunk.body == Some(body))?;
        let Top::Panel(side) = trunk.top else {
            return None;
        };
        let material = side.material();
        matches!(material, Material::Wood | Material::Plant).then_some((*key, material))
    }

    /// Whether a length of fence still stands.
    pub(in crate::play::server) fn panel_stands(&self, key: &StandingKey) -> bool {
        self.trunks.contains_key(key) && !self.book.condition(key.0, key.1).is_destroyed()
    }

    /// Where the lamp of a street light is, in Earth-centred metres, if what
    /// stands there has one that is whole.
    fn whole_lamp(&self, key: &StandingKey) -> Option<DVec3> {
        let trunk = self.trunks.get(key)?;
        let Top::Lamp((east_m, north_m)) = trunk.top else {
            return None;
        };
        if self.book.condition(key.0, key.1).wall_is_lost(LAMP_GLASS) {
            return None;
        }
        let frame = LocalFrame::at(trunk.foot);
        Some(frame.to_world(DVec3::new(east_m, trunk.height_m, -north_m)))
    }

    /// The first whole lamp of a street light that something on its way from
    /// `from` to `to` in `frame` meets, and how far along that is, as a share
    /// of the way.
    pub(in crate::play::server) fn lamp_met(
        &self,
        frame: &LocalFrame,
        (from, to): (DVec3, DVec3),
    ) -> Option<(f64, StandingKey)> {
        self.trunks
            .keys()
            .filter_map(|key| {
                let lamp = frame.to_local(self.whole_lamp(key)?);
                Some((passes(from, to, lamp, LAMP_REACH_M)?, *key))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl PlayServer {
    /// A street lamp is hit by something so heavy, in kilograms, and so fast,
    /// in metres per second, that `by` threw or fired. If that is enough for
    /// its glass it goes out, and the police hear of it.
    pub(in crate::play::server) fn lamp_is_hit(
        &mut self,
        by: PeerId,
        key: StandingKey,
        (mass_kg, speed_m_s): (f64, f64),
        context: &mut ServerContext<'_>,
    ) {
        let Some(lamp) = self.damage.whole_lamp(&key) else {
            return;
        };
        let energy_j = impact_energy_j(mass_kg, speed_m_s);
        let rules = &self.damage.rules;
        if damage_from(energy_j, speed_m_s, Material::Glass, GLASS_KG, rules) < 1.0 {
            self.noise.make(NoiseKind::Ball, lamp, 0.0);
            return;
        }
        let mut condition = self.damage.book.condition(key.0, key.1);
        condition.lose_wall(LAMP_GLASS);
        self.damage.book.set(key.0, key.1, condition);
        self.damage.lamps_broken += 1;
        self.noise
            .make(NoiseKind::Broke(Material::Glass), lamp, energy_j);
        let seed = u64::from(key.1.index) ^ u64::from(key.0.x) << 32;
        self.shatter(lamp, (SHARDS, 0.2), seed, context);
        let _ = self.offend_if_seen(by, ow_agents::Offence::Damage, context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "something thrown put a street lamp out",
        );
    }

    /// Has this many shards of glass come down from about a place, within a
    /// distance of it in metres.
    fn shatter(
        &mut self,
        from: DVec3,
        (shards, within_m): (usize, f64),
        seed: u64,
        context: &mut ServerContext<'_>,
    ) {
        let frame = LocalFrame::at_ecef(from);
        let mut rng = SeededRng::new(seed);
        for _ in 0..shards {
            let mut any = || rng.range(-1.0, 1.0);
            let aside = DVec3::new(any(), -0.5, any());
            self.damage.throw(
                context,
                Transform::from_translation(from + frame.direction_to_world(aside * within_m))
                    .with_rotation(frame.orientation().as_quat()),
                Shape::Cuboid {
                    half_extents_m: SHARD_M * 0.5,
                },
                (PrimitiveShape::Cuboid, SHARD_M, SHARD_COLOR),
                (Material::Glass, Material::Glass.density_kg_m3() as f32),
                frame.direction_to_world(aside * SHARDS_FLY_M_S).as_vec3(),
                aside.as_vec3() * 6.0,
            );
        }
    }

    /// The first whole window that something on its way from `from` to
    /// `to` in `frame` goes through, and how far along that is, as a share of
    /// the way.
    pub(in crate::play::server) fn window_met(
        &self,
        frame: &LocalFrame,
        (from, to): (DVec3, DVec3),
    ) -> Option<(f64, PaneKey)> {
        let (from, to) = (frame.to_world(from), frame.to_world(to));
        let near_m = from.distance(to) + WINDOW_WITHIN_M;
        let shops = self
            .ground
            .built_worked()
            .flat_map(|(tile, worked)| worked.windows.iter().map(|window| (tile.id, window)))
            .filter(|(_, window)| window.middle.distance(from) < near_m)
            .filter_map(|(tile, window)| {
                let share = goes_through((from, to), window, false)?;
                let pane = PaneKey {
                    tile,
                    building: window.building,
                    glass: Glass::Shop(window.section),
                };
                Some((share, pane))
            });
        let others = self
            .panes_near(from, from.distance(to))
            .into_iter()
            .filter_map(|(pane, window)| {
                // Whoever is in a house with its door open can throw things out.
                let is_open = self.ground.stands_open(pane.tile, pane.building);
                Some((goes_through((from, to), &window, is_open)?, pane))
            });
        shops
            .chain(others)
            .filter(|(_, pane)| self.is_whole(*pane))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The windows of the houses and offices whose walls may be within a distance of a place,
    /// in Earth-centred metres.
    pub(in crate::play::server) fn panes_near(
        &self,
        at: DVec3,
        within_m: f64,
    ) -> Vec<(PaneKey, ShopWindow)> {
        let mut found = Vec::new();
        for (tile, worked) in self.ground.built_worked() {
            for (building, reach) in (0_u32..).zip(&worked.reaches) {
                let is_near = reach
                    .is_some_and(|(middle, reach_m)| middle.distance(at) <= reach_m + within_m);
                if !is_near {
                    continue;
                }
                for pane in window_panes(tile, building) {
                    let half_m = pane.right.length().hypot(pane.up.length());
                    if pane.middle.distance(at) <= half_m + within_m {
                        let key = PaneKey {
                            tile: tile.id,
                            building,
                            glass: Glass::Pane(pane.number),
                        };
                        found.push((key, like_a_shops(building, &pane)));
                    }
                }
            }
        }
        found
    }

    /// Whether a window has its glass.
    fn is_whole(&self, pane: PaneKey) -> bool {
        match pane.glass {
            Glass::Shop(section) => {
                let key = ObjectKey::new(ObjectKind::Building, pane.building);
                let condition = self.damage.book.condition(pane.tile, key);
                !condition.wall_is_lost(section) && !condition.is_destroyed()
            }
            Glass::Pane(number) => {
                let of = ObjectKey::new(ObjectKind::Building, pane.building);
                let is_whole = ObjectKey::window(pane.building, number)
                    .is_some_and(|key| self.damage.book.condition(pane.tile, key).is_as_built());
                is_whole && !self.damage.book.condition(pane.tile, of).is_destroyed()
            }
        }
    }

    /// Breaks a window at `at`, in Earth-centred metres, heard as an
    /// impact of `energy_j` joules, with glass coming down when `shards` are to
    /// be seen. Returns whether it was whole. Whoever calls this then has the
    /// walls let things through.
    pub(in crate::play::server) fn break_window(
        &mut self,
        pane: PaneKey,
        at: DVec3,
        energy_j: f64,
        shards: bool,
        context: &mut ServerContext<'_>,
    ) -> bool {
        if !self.is_whole(pane) {
            return false;
        }
        let number = match pane.glass {
            Glass::Shop(section) => {
                let key = ObjectKey::new(ObjectKind::Building, pane.building);
                let mut condition = self.damage.book.condition(pane.tile, key);
                condition.lose_wall(section);
                self.damage.book.set(pane.tile, key, condition);
                section
            }
            Glass::Pane(number) => {
                let Some(key) = ObjectKey::window(pane.building, number) else {
                    return false;
                };
                if self.damage.panes_broken >= MOST_PANES {
                    return false;
                }
                self.damage.panes_broken += 1;
                self.damage.book.set(pane.tile, key, Condition::IN_PIECES);
                number
            }
        };
        self.damage.windows_broken += 1;
        self.burglar_alarm((pane.tile, pane.building), context);
        if shards {
            self.noise
                .make(NoiseKind::Broke(Material::Glass), at, energy_j);
            let seed = u64::from(pane.building) ^ u64::from(number) << 32;
            self.shatter(at, (PANE_SHARDS, 0.7), seed, context);
        }
        true
    }

    /// A window is hit at `at`, in Earth-centred metres, by something so
    /// heavy, in kilograms, and so fast, in metres per second, that `by` threw
    /// or fired. Returns whether it broke. The police hear of it if it did.
    pub(in crate::play::server) fn window_is_hit(
        &mut self,
        by: PeerId,
        pane: PaneKey,
        at: DVec3,
        (mass_kg, speed_m_s): (f64, f64),
        context: &mut ServerContext<'_>,
    ) -> bool {
        let energy_j = impact_energy_j(mass_kg, speed_m_s);
        let rules = &self.damage.rules;
        let glass_kg = match pane.glass {
            Glass::Shop(_) => PANE_KG,
            Glass::Pane(_) => HOUSE_PANE_KG,
        };
        if damage_from(energy_j, speed_m_s, Material::Glass, glass_kg, rules) < 1.0 {
            self.noise.make(NoiseKind::Ball, at, 0.0);
            return false;
        }
        if !self.break_window(pane, at, energy_j, true, context) {
            return false;
        }
        self.let_through_broken_windows();
        let _ = self.offend_at_building(by, (pane.tile, pane.building), context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            match pane.glass {
                Glass::Shop(_) => "something thrown broke a shop window",
                Glass::Pane(_) => "something thrown broke a window",
            },
        );
        true
    }

    /// How many shops have walls with holes where their windows were.
    pub(super) fn shops_let_through(&self) -> usize {
        let stand = self.ground.standing_open();
        stand
            .filter(|opened| opened.record & GLASS_BITS != 0)
            .count()
    }

    /// How many windows of houses and offices have holes in the walls where they were.
    pub(super) fn panes_let_through(&self) -> usize {
        self.ground
            .standing_open()
            .map(|opened| opened.panes.len())
            .sum()
    }

    /// Has the walls of buildings let things through where their windows are
    /// broken or they have come down, as the damage book has them.
    pub(in crate::play::server) fn let_through_broken_windows(&mut self) {
        let mut broken: BTreeMap<TileId, Open> = BTreeMap::new();
        let mut torn: BTreeMap<BuildingKey, u64> = BTreeMap::new();
        let mut opened_by = BTreeMap::new();
        for tile in self.ground.built_tiles() {
            let Some(damage) = self.damage.book.tile(tile.id) else {
                continue;
            };
            let mut open: BTreeMap<u32, Opened> = BTreeMap::new();
            for (key, condition) in damage.iter() {
                let in_a_room = (key.kind == ObjectKind::Prop && condition.is_destroyed())
                    .then(|| room_thing(key.index))
                    .flatten();
                if let Some((building, _)) = in_a_room {
                    let opened = open.entry(building).or_default();
                    opened.building = building;
                    opened.gone.push(key.index);
                    continue;
                }
                let (building, gone, pane) = match key.as_window() {
                    Some((building, number)) => (building, 0, Some(number)),
                    None if key.kind == ObjectKind::Building => {
                        let record = condition.record();
                        let gone = if ow_built::is_fallen(record) {
                            1 << ow_built::FALLEN
                        } else {
                            // Most are as they were the last time.
                            let at = (tile.id, key.index);
                            let last = self.collapses.opened.get(&at).copied();
                            let opening = last.filter(|last| last.record == record);
                            let opening = opening.unwrap_or_else(|| {
                                let of = tile.buildings.get(key.index as usize);
                                Opening::of(of, record)
                            });
                            opened_by.insert(at, opening);
                            if opening.is_torn {
                                torn.insert(at, record);
                            }
                            record & GLASS_BITS | opening.bays
                        };
                        (key.index, gone, None)
                    }
                    None => continue,
                };
                if gone == 0 && pane.is_none() {
                    continue;
                }
                let opened = open.entry(building).or_default();
                opened.building = building;
                opened.record |= gone;
                opened.panes.extend(pane);
            }
            if !open.is_empty() {
                broken.insert(tile.id, open.into_values().collect());
            }
        }
        self.collapses.opened = opened_by;
        self.ground.let_through(broken, torn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_breaks_the_glass_and_a_paint_ball_does_not() {
        let rules = ow_destruction::DestructionRules::default();
        let share = |mass_kg: f64, speed_m_s: f64| {
            let energy_j = impact_energy_j(mass_kg, speed_m_s);
            damage_from(energy_j, speed_m_s, Material::Glass, GLASS_KG, &rules)
        };
        // A rubber ball from a slingshot after some metres, and a tennis ball
        // thrown by hand.
        assert!(share(0.006, 25.0) >= 1.0 && share(0.058, 12.0) >= 1.0);
        assert!(share(0.003, 12.0) < 1.0);
    }

    #[test]
    fn a_throw_breaks_a_shop_window_and_a_lob_does_not() {
        let rules = ow_destruction::DestructionRules::default();
        let share = |mass_kg: f64, speed_m_s: f64| {
            let energy_j = impact_energy_j(mass_kg, speed_m_s);
            damage_from(energy_j, speed_m_s, Material::Glass, PANE_KG, &rules)
        };
        assert!(share(0.006, 36.0) >= 1.0 && share(0.058, 16.0) >= 1.0);
        assert!(share(0.058, 6.0) < 1.0);
    }

    #[test]
    fn only_what_comes_in_through_the_glass_goes_through_it() {
        let window = ShopWindow {
            building: 0,
            section: SHOP_GLASS,
            middle: DVec3::ZERO,
            right: DVec3::new(1.2, 0.0, 0.0),
            up: DVec3::new(0.0, 0.9, 0.0),
        };
        let way = |x: f64, z: f64| (DVec3::new(x, 0.0, z), DVec3::new(x, 0.0, -z));
        assert_eq!(goes_through(way(0.5, 1.0), &window, false), Some(0.5));
        assert_eq!(goes_through(way(1.5, 1.0), &window, false), None);
        assert_eq!(goes_through(way(0.5, -1.0), &window, false), None);
        assert_eq!(goes_through(way(0.5, -1.0), &window, true), Some(0.5));
    }

    #[test]
    fn what_goes_by_too_far_off_does_not_meet_it() {
        let (from, to) = (DVec3::ZERO, DVec3::new(10.0, 0.0, 0.0));
        let meets = |aside_m: f64| passes(from, to, DVec3::new(5.0, aside_m, 0.0), 0.4);
        assert_eq!(meets(0.3), Some(0.5));
        assert_eq!(meets(0.5), None);
    }
}
