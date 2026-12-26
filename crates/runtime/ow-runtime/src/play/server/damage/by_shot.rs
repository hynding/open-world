//! What something thrown or fired breaks: the lamps of street lights and the
//! windows of shops.

use super::{Damage, StandingKey, Top};
use crate::ServerContext;
use crate::play::ground::Open;
use crate::play::server::PlayServer;
use ow_built::ShopWindow;
use ow_destruction::{
    LAMP_GLASS, Material, ObjectKey, ObjectKind, SHOP_GLASS, damage_from, impact_energy_j,
};
use ow_geo::{LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::Shape;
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
const PANE_SHARDS: usize = 6;
/// The sections of a building's record that are shop windows.
const GLASS_BITS: u64 = 0b11 << SHOP_GLASS;
/// Windows farther than this from a shot's way are not asked about, in metres.
const WINDOW_WITHIN_M: f64 = 4.0;
/// A shop window as whoever records damage knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play::server) struct PaneKey {
    pub(in crate::play::server) tile: TileId,
    pub(in crate::play::server) building: u32,
    pub(in crate::play::server) section: u32,
}

/// How far along a way, as a share of it, something goes in through the glass
/// of a window, if it does.
fn goes_through((from, to): (DVec3, DVec3), window: &ShopWindow) -> Option<f64> {
    let inward = window.up.cross(window.right);
    let way = to - from;
    let across = way.dot(inward);
    if across <= 0.0 {
        return None;
    }
    let share = (window.middle - from).dot(inward) / across;
    let at = from + way * share.clamp(0.0, 1.0) - window.middle;
    let within = |half: DVec3| at.dot(half).abs() <= half.length_squared();
    ((0.0..=1.0).contains(&share) && within(window.right) && within(window.up)).then_some(share)
}

/// How far along the way from `from` to `to`, as a share of it, `at` is
/// passed within `reach_m` metres, if it is.
fn passes(from: DVec3, to: DVec3, at: DVec3, reach_m: f64) -> Option<f64> {
    let way = to - from;
    let share = ((at - from).dot(way) / way.length_squared().max(1e-12)).clamp(0.0, 1.0);
    ((from + way * share).distance(at) <= reach_m).then_some(share)
}

impl Damage {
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
        let _ = self.offend(by, self.town.law.push_heat, context);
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

    /// The first whole shop window that something on its way from `from` to
    /// `to` in `frame` goes through, and how far along that is, as a share of
    /// the way.
    pub(in crate::play::server) fn window_met(
        &self,
        frame: &LocalFrame,
        (from, to): (DVec3, DVec3),
    ) -> Option<(f64, PaneKey)> {
        let (from, to) = (frame.to_world(from), frame.to_world(to));
        let near_m = from.distance(to) + WINDOW_WITHIN_M;
        self.ground
            .built_worked()
            .flat_map(|(tile, worked)| worked.windows.iter().map(|window| (tile.id, window)))
            .filter(|(_, window)| window.middle.distance(from) < near_m)
            .filter_map(|(tile, window)| {
                let share = goes_through((from, to), window)?;
                let pane = PaneKey {
                    tile,
                    building: window.building,
                    section: window.section,
                };
                self.is_whole(pane).then_some((share, pane))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Whether a shop window has its glass.
    fn is_whole(&self, pane: PaneKey) -> bool {
        let key = ObjectKey::new(ObjectKind::Building, pane.building);
        let condition = self.damage.book.condition(pane.tile, key);
        !condition.wall_is_lost(pane.section)
    }

    /// Breaks a shop window at `at`, in Earth-centred metres, heard as an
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
        let key = ObjectKey::new(ObjectKind::Building, pane.building);
        let mut condition = self.damage.book.condition(pane.tile, key);
        condition.lose_wall(pane.section);
        self.damage.book.set(pane.tile, key, condition);
        self.damage.windows_broken += 1;
        if shards {
            self.noise
                .make(NoiseKind::Broke(Material::Glass), at, energy_j);
            let seed = u64::from(pane.building) ^ u64::from(pane.section) << 32;
            self.shatter(at, (PANE_SHARDS, 0.7), seed, context);
        }
        true
    }

    /// A shop window is hit at `at`, in Earth-centred metres, by something so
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
        if damage_from(energy_j, speed_m_s, Material::Glass, PANE_KG, rules) < 1.0 {
            self.noise.make(NoiseKind::Ball, at, 0.0);
            return false;
        }
        self.break_window(pane, at, energy_j, true, context);
        self.let_through_broken_windows();
        let _ = self.offend(by, self.town.law.push_heat, context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "something thrown broke a shop window",
        );
        true
    }

    /// How many shops have walls with holes where their windows were.
    pub(super) fn shops_let_through(&self) -> usize {
        let stand = self.ground.standing_open();
        stand.filter(|(_, record)| record & GLASS_BITS != 0).count()
    }

    /// Has the walls of shops let things through where their windows are
    /// broken, as the damage book has them.
    pub(in crate::play::server) fn let_through_broken_windows(&mut self) {
        let mut broken: BTreeMap<TileId, Open> = BTreeMap::new();
        for tile in self.ground.built_tiles() {
            let Some(damage) = self.damage.book.tile(tile.id) else {
                continue;
            };
            let open: Open = damage
                .iter()
                .filter(|(key, _)| key.kind == ObjectKind::Building)
                .map(|(key, condition)| (key.index, condition.lost_walls & GLASS_BITS))
                .filter(|(_, glass)| *glass != 0)
                .collect();
            if !open.is_empty() {
                broken.insert(tile.id, open);
            }
        }
        self.ground.let_through(broken);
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
        assert_eq!(goes_through(way(0.5, 1.0), &window), Some(0.5));
        assert_eq!(goes_through(way(1.5, 1.0), &window), None);
        assert_eq!(goes_through(way(0.5, -1.0), &window), None);
    }

    #[test]
    fn what_goes_by_too_far_off_does_not_meet_it() {
        let (from, to) = (DVec3::ZERO, DVec3::new(10.0, 0.0, 0.0));
        let meets = |aside_m: f64| passes(from, to, DVec3::new(5.0, aside_m, 0.0), 0.4);
        assert_eq!(meets(0.3), Some(0.5));
        assert_eq!(meets(0.5), None);
    }
}
