//! The cranes over building sites. Every client draws their arms from the map; near the players
//! the server has each one as a machine of its own, which can be worked, and clients draw that
//! instead.

use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::craft::{Craft, Worked};
use ow_geo::{Geodetic, TileId};
use ow_math::DVec3;
use ow_session::NetId;
use ow_vehicles::{MachineKind, hangs_from};

/// How near somebody is when a crane becomes one that can be worked, and how far everybody has
/// gone when it is one of the map again, in metres.
const NEAR_M: f64 = 260.0;
const FAR_M: f64 = 340.0;
/// How often that is looked at, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How far under the arm what is below the hook is felt for from, in metres: past the arm.
const UNDER_ARM_M: f64 = 1.0;
/// How far over what is below it a hook stays, in metres.
const HOOK_STAYS_OVER_M: f64 = 0.25;

impl PlayServer {
    /// Puts up the cranes that players have come near, and takes down those they have left.
    pub(super) fn look_for_cranes(&mut self, context: &mut ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS)
            || self.gear.machine.enabled < 0.5
        {
            return;
        }
        let watchers = self.watchers();
        let nearest_m = |at: DVec3| {
            let far = watchers.iter().map(|watcher| watcher.distance(at));
            far.fold(f64::INFINITY, f64::min)
        };
        let mut wanted: Vec<((TileId, usize), ow_built::SiteCrane, Geodetic)> = Vec::new();
        let mut known: Vec<(TileId, usize)> = Vec::new();
        for (tile, work) in self.ground.built_worked() {
            for (number, crane) in work.cranes.iter().enumerate() {
                let key = (tile.id, number);
                let at = Geodetic::from_degrees(
                    crane.point.latitude_deg,
                    crane.point.longitude_deg,
                    f64::from(crane.base_m),
                );
                known.push(key);
                if !self.machines.over_sites.contains_key(&key) && nearest_m(at.to_ecef()) < NEAR_M
                {
                    wanted.push((key, *crane, at));
                }
            }
        }
        for (key, id) in self.machines.over_sites.clone() {
            let index = self.crafts.iter().position(|unit| unit.net_id == id);
            let Some((index, unit)) = index.and_then(|at| Some((at, self.crafts.get(at)?))) else {
                self.machines.over_sites.remove(&key);
                continue;
            };
            let is_used = unit.rider.is_some() || self.machines.held_by(id).is_some();
            let is_left = nearest_m(unit.place.to_ecef()) > FAR_M;
            if !is_used && (is_left || !known.contains(&key)) {
                self.send_off_craft(index, context);
                self.machines.over_sites.remove(&key);
            }
        }
        for (key, crane, at) in wanted {
            let jib_m = f64::from(crane.jib_m);
            let worked = Worked::at_rest(MachineKind::TowerCrane, crane.heading_rad, jib_m);
            let index = self.add_craft(context, Craft::Machine(worked), at, crane.heading_rad);
            if let Some(unit) = self.crafts.get(index) {
                self.machines.over_sites.insert(key, unit.net_id);
            }
        }
    }

    /// Where there has to be something to lift, far as it may be from any player: under the
    /// cranes over building sites, and under the hook of each.
    pub(in crate::play::server) fn crane_places(&self) -> impl Iterator<Item = Geodetic> + '_ {
        let cranes = self.crafts.iter().filter_map(|unit| {
            let machine = &unit.craft.machine()?.machine;
            let tip = hangs_from(machine.kind, &machine.joints)?;
            (machine.kind == MachineKind::TowerCrane).then_some((unit.place, machine, tip))
        });
        cranes.flat_map(|(place, machine, tip)| {
            let at = super::stands::standing(place, machine.heading_rad);
            let hook = tip - DVec3::Y * machine.joints[2].abs();
            let under = at.translation + at.rotation.as_dquat() * hook;
            [place, Geodetic::from_ecef(under)]
        })
    }

    /// Whether a machine is a crane that stands over a building site of the map.
    pub(super) fn is_over_a_site(&self, id: NetId) -> bool {
        self.machines.over_sites.values().any(|of| *of == id)
    }

    /// Winds up the line of a crane whose hook would be in what is below it.
    pub(super) fn keep_hooks_up(&mut self, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_ref();
        if !physics.capabilities().collisions {
            return;
        }
        for unit in &mut self.crafts {
            let (net_id, place) = (unit.net_id, unit.place);
            let Craft::Machine(worked) = &mut unit.craft else {
                continue;
            };
            let machine = &mut worked.machine;
            let is_still = machine.going.iter().all(|fast| *fast == 0.0);
            if machine.kind != MachineKind::TowerCrane
                || is_still
                || self.machines.held.iter().any(|held| held.by == net_id)
            {
                continue;
            }
            let Some(tip) = hangs_from(machine.kind, &machine.joints) else {
                continue;
            };
            let at = super::stands::standing(place, machine.heading_rad);
            let up = place.up();
            let from = at.translation + at.rotation.as_dquat() * tip - up * UNDER_ARM_M;
            let long_m = machine.joints[2].abs();
            let hit = physics.raycast(from, (-up).as_vec3(), long_m, None);
            if let Some(hit) = hit {
                let most_m = hit.distance_m + UNDER_ARM_M - HOOK_STAYS_OVER_M;
                machine.joints[2] = long_m.min(most_m.max(UNDER_ARM_M));
            }
        }
    }
}
