//! Worlds that are kept from one run to the next, and everyone's place in them.
//!
//! A game of one's own is kept with the friends who came into it, and a dedicated server
//! with a folder for its world keeps everyone who was ever in it. Whoever leaves is put
//! aside as they were, with no end to it, and is put back when their device says hello
//! again, be it after the server was started anew.
//!
//! Vehicles stay where they were left. One that nobody is near is taken out of the world
//! and written down, and put out again when somebody comes by, so that the ground around it
//! need not be held.

use super::craft::Craft;
use super::garage::THEIRS_WITHIN_M;
use super::handover::kept_regard;
use super::{Parked, PlayServer, Player, town};
use crate::ServerContext;
use ow_agents::{Attention, LawRules, Regard};
use ow_bodies::{Injuries, Region};
use ow_geo::Geodetic;
use ow_inventory::Inventory;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_session::{
    KeptBearing, KeptCraft, KeptPlayer, MAX_KEPT_CRAFTS, MAX_KEPT_PLAYERS, MAX_OTHER_CARS,
    SaveGame, SavedCar,
};

/// A vehicle that was left and has nobody within this of it is written down, in metres. The
/// ground is not held as far as that around anyone.
const WRITTEN_DOWN_BEYOND_M: f64 = 600.0;
/// One that is written down is put out again for whoever comes within this of it, in metres.
pub(super) const PUT_OUT_WITHIN_M: f64 = 450.0;
/// So many cars that somebody drove and left may stand about, besides those by their homes.
/// On a busy server nobody is ever far from all of them, and every car there keeps what is
/// round it solid.
const MOST_LEFT_ABOUT: usize = 64;
/// A car is not towed away before the eyes of somebody nearer than this, in metres.
const TOWED_UNSEEN_M: f64 = 110.0;
/// How near the place for a new car one that is kept takes its place, in metres.
const IN_ITS_PLACE_M: f64 = 8.0;
/// How often it is looked which are, in ticks.
const LOOK_EVERY_TICKS: u64 = 120;

/// For whom a world is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lasting {
    /// For nobody but the one player whose save it is. The place of others is kept only for
    /// a short while after they leave.
    #[default]
    Briefly,
    /// For the player whose world it is, who comes first, and for the friends they let in.
    WithFriends,
    /// For everyone alike, on a dedicated server.
    ForAll,
}

/// How a player is, as it is kept.
fn bearing_of(injuries: &Injuries, heat: f64, (somebody, is_over): (u64, bool)) -> KeptBearing {
    KeptBearing {
        hurt: Region::ALL.map(|region| injuries.of(region).clamp(0.0, 1.0) as f32),
        heat: heat.max(0.0) as f32,
        somebody,
        is_over,
    }
}

/// What hurts of what was kept.
pub(super) fn injuries_of(bearing: &KeptBearing) -> Injuries {
    let mut injuries = Injuries::default();
    for (region, hurt) in Region::ALL.into_iter().zip(bearing.hurt) {
        injuries.harm(region, f64::from(hurt));
    }
    injuries
}

/// The attention of the law that goes on after a while away.
pub(super) fn attention_of(heat: f64, rules: &LawRules) -> Attention {
    let mut attention = Attention::default();
    let _ = attention.offend(heat, rules);
    attention
}

/// A car that somebody drove and left, and that others are about.
struct LeftCar {
    /// Its number among the cars.
    index: usize,
    /// When somebody last drove it, in seconds of the session.
    used_s: f64,
    /// Whether something lies in its boot.
    holds_things: bool,
    /// Whether nobody is near enough to see it go.
    is_unseen: bool,
}

/// Which of the cars that were left the town tows away: where there are more than it puts up
/// with, those left the longest, and those with something in the boot last.
fn to_be_towed(mut left: Vec<LeftCar>) -> Vec<usize> {
    let over = left.len().saturating_sub(MOST_LEFT_ABOUT);
    left.retain(|car| car.is_unseen);
    left.sort_by(|a, b| {
        (a.holds_things.cmp(&b.holds_things)).then_with(|| a.used_s.total_cmp(&b.used_s))
    });
    left.into_iter().take(over).map(|car| car.index).collect()
}

impl PlayServer {
    /// Whether the place of whoever leaves is kept for good.
    pub(super) fn is_lasting(&self) -> bool {
        self.config.lasting != Lasting::Briefly
    }

    /// The player whose own world it is, if it is somebody's.
    pub(super) fn host(&self) -> Option<PeerId> {
        self.host.filter(|host| self.players.contains_key(host))
    }

    /// The number a player's things are kept under: 0 for the one whose world it is, and
    /// `None` for one who cannot be known again.
    pub(super) fn kept_under(&self, peer: PeerId, context: &ServerContext<'_>) -> Option<u64> {
        if self.host == Some(peer) {
            return Some(0);
        }
        let members = context.world.resource::<crate::Members>()?;
        let token = members.of(peer)?.token;
        (token != 0).then_some(token)
    }

    /// A share of a player's whole health, as it is kept.
    fn health_share(&self, health: f64) -> f32 {
        (health / self.character_rules.health.max(1.0)).clamp(0.0, 1.0) as f32
    }

    /// Someone who is in the world, as they are kept.
    fn kept_player(&self, peer: PeerId, player: &Player, token: u64, seconds: f64) -> KeptPlayer {
        let place = self.kept_place(player);
        // Whoever practises has put all that is theirs aside.
        let aside = player.practice.as_deref();
        let own = player.own_inventory();
        KeptPlayer {
            token,
            latitude_rad: place.latitude_rad,
            longitude_rad: place.longitude_rad,
            height_m: player.world_known.then_some(place.height_m),
            facing_rad: aside.map_or(player.character.facing_rad, |it| it.facing_rad),
            health: self.health_share(aside.map_or(player.character.health, |it| it.health)),
            bearing: bearing_of(
                aside.map_or(&player.fighter.injuries, |it| &it.injuries),
                aside.map_or(&player.attention, |it| &it.attention).heat(),
                (player.somebody, player.is_over),
            ),
            stunts: player.stunts.bests.0,
            money_cents: own.money_cents,
            belongings: Self::own_belongings(player),
            stolen: own.all_stolen(),
            in_use: own.in_use().map(str::to_owned).collect(),
            errand: player.errand.as_ref().map(|errand| errand.kept(seconds)),
            regard: kept_regard(aside.map_or(&player.regard, |it| &it.regard)),
            homes: player.homes.clone(),
            company: self.company_of(peer, seconds),
            missions: self.kept_missions(player, false),
            work: player.work.kept(seconds),
            last_here_s: self.world_time(seconds).unix_seconds,
            group: None,
        }
    }

    /// Someone who has left, as they are kept.
    fn kept_parked(&self, parked: &Parked, token: u64, seconds: f64) -> KeptPlayer {
        KeptPlayer {
            token,
            latitude_rad: parked.place.latitude_rad,
            longitude_rad: parked.place.longitude_rad,
            height_m: parked.deck_m,
            facing_rad: parked.facing_rad,
            health: self.health_share(parked.health),
            bearing: bearing_of(&parked.injuries, parked.heat, parked.fate),
            stunts: parked.stunts.0,
            money_cents: parked.inventory.money_cents,
            belongings: parked.inventory.everything(),
            stolen: parked.inventory.all_stolen(),
            in_use: parked.inventory.in_use().map(str::to_owned).collect(),
            errand: parked.errand.as_ref().map(|errand| errand.kept(seconds)),
            regard: kept_regard(&parked.regard),
            homes: parked.homes.clone(),
            company: parked.brings.clone(),
            missions: parked.missions.clone(),
            work: parked.work.kept(seconds),
            last_here_s: parked.last_here_s,
            group: None,
        }
    }

    /// Puts someone aside who was kept, until they come.
    fn park_kept(&mut self, kept: KeptPlayer, seconds: f64) {
        // Whoever helps carry it arrives a moment later.
        let mut inventory = Inventory::new(kept.money_cents, f64::INFINITY);
        let belongings = kept.belongings.iter();
        inventory.bring(
            belongings.map(|(item, count)| (item.as_str(), *count)),
            &self.town.catalogue,
        );
        inventory.capacity_kg = self.starting_inventory().capacity_kg;
        for (item, count) in &kept.stolen {
            inventory.mark_stolen(item, *count);
        }
        inventory.take_up(kept.in_use.iter().map(String::as_str), &self.town.catalogue);
        // Nobody is kept down for good, but whose life has ended.
        let full = self.character_rules.health;
        let health = if kept.health > 0.0 || kept.bearing.is_over {
            f64::from(kept.health) * full
        } else {
            full
        };
        let regard = kept.regard.iter();
        self.parked.insert(
            kept.token,
            Parked {
                place: Geodetic::new(kept.latitude_rad, kept.longitude_rad, 0.0),
                deck_m: kept.height_m,
                facing_rad: kept.facing_rad,
                health,
                injuries: injuries_of(&kept.bearing),
                fate: (kept.bearing.somebody, kept.bearing.is_over),
                heat: kept.bearing.heat.into(),
                stunts: ow_games::StuntBests(kept.stunts),
                inventory,
                errand: kept
                    .errand
                    .map(|errand| town::Errand::taken_up(errand, seconds)),
                regard: Regard::kept(regard.map(|(id, thinks)| (*id, f64::from(*thinks)))),
                homes: kept.homes,
                brings: kept.company,
                missions: kept.missions,
                work: town::Work::taken_up(kept.work, seconds),
                car: None,
                brought: None,
                rode: None,
                rides_with: 0,
                left_s: seconds,
                last_here_s: kept.last_here_s,
                until_s: f64::INFINITY,
                handed: false,
            },
        );
    }

    /// Puts aside everyone who was in the save a session is carried on from, and has the
    /// lobby let them in again.
    pub(super) fn park_everyone(&mut self, context: &mut ServerContext<'_>) {
        let Some(save) = &mut self.config.load else {
            return;
        };
        let players = std::mem::take(&mut save.players);
        let seconds = context.clock.simulated_seconds();
        let tokens = players.iter().map(|player| player.token).collect();
        context.world.insert_resource(crate::KnownDevices(tokens));
        let groups = players.iter();
        let groups = groups.filter_map(|player| Some((player.token, player.group.clone()?)));
        let groups = crate::KeptGroups(groups.collect());
        context.world.insert_resource(groups);
        for player in players {
            self.park_kept(player, seconds);
        }
    }

    /// Lets go of whoever has been away the longest when there are more than a save holds.
    pub(super) fn forget_the_longest_away(&mut self) {
        while self.parked.len() > MAX_KEPT_PLAYERS {
            let longest = self
                .parked
                .iter()
                .min_by(|a, b| a.1.last_here_s.total_cmp(&b.1.last_here_s))
                .map(|(token, _)| *token);
            let Some(token) = longest else {
                return;
            };
            self.parked.remove(&token);
        }
    }

    /// The session as it would be saved now: a player's own, of whoever is first in it, or
    /// a server's, which has everyone among the others. `None` for a player's own with
    /// nobody in it.
    pub(super) fn game_as_kept(&self, context: &ServerContext<'_>) -> Option<SaveGame> {
        let seconds = context.clock.simulated_seconds();
        let groups = context.world.resource::<crate::Groups>();
        let is_a_servers = self.config.lasting == Lasting::ForAll;
        let one = if is_a_servers {
            None
        } else {
            let host = self
                .host()
                .and_then(|host| self.players.get_key_value(&host));
            Some(host.or_else(|| self.players.iter().next())?)
        };
        let of = match one {
            Some((peer, player)) => self.kept_player(*peer, player, 0, seconds),
            None => KeptPlayer {
                latitude_rad: self.config.start.latitude_rad,
                longitude_rad: self.config.start.longitude_rad,
                facing_rad: self.config.heading_rad,
                health: 1.0,
                ..KeptPlayer::default()
            },
        };
        let mut players: Vec<KeptPlayer> = Vec::new();
        if self.is_lasting() {
            for (peer, player) in &self.players {
                if one.is_some_and(|(one, _)| one == peer) {
                    continue;
                }
                if let Some(token) = self.kept_under(*peer, context).filter(|token| *token != 0) {
                    players.push(KeptPlayer {
                        group: groups.and_then(|groups| groups.handed(*peer)),
                        ..self.kept_player(*peer, player, token, seconds)
                    });
                }
            }
        }
        let away = self.parked.iter();
        players.extend(
            away.filter(|(_, parked)| parked.until_s == f64::INFINITY)
                .map(|(token, parked)| KeptPlayer {
                    group: groups.and_then(|groups| groups.handed_of_gone(*token)),
                    ..self.kept_parked(parked, *token, seconds)
                }),
        );
        let (car, other_cars) = self.cars_as_kept(is_a_servers);
        Some(SaveGame {
            world_seconds: self.world_time(seconds).unix_seconds,
            weather_seed: self.config.weather_seed,
            state: self.config.state.clone(),
            latitude_rad: of.latitude_rad,
            longitude_rad: of.longitude_rad,
            height_m: of.height_m,
            facing_rad: of.facing_rad,
            health: of.health,
            money_cents: of.money_cents,
            belongings: of.belongings,
            stolen: of.stolen,
            in_use: of.in_use,
            errand: of.errand,
            regard: of.regard,
            homes: of.homes,
            company: of.company,
            damage: self.damage_as_kept(),
            car,
            other_cars,
            crafts: self.crafts_as_kept(),
            missions: of.missions,
            built: self.carpentry.kept(),
            work: of.work,
            is_a_servers,
            bearing: of.bearing,
            stunts: of.stunts,
            players,
            pets: self.kept_pets(),
            marks: self.mending.marks(),
            garden: self.garden_as_kept(),
            bridges: self.bridges.kept(),
            life: self.life_number,
            ended_lives: Vec::new(),
            taken: self.takings.kept(self.days(seconds).floor() as i64),
            faults: self.supplies.kept(),
        })
    }

    /// Whether a vehicle at a place would be missed: one that somebody has used, one by a
    /// house that is owned, or one near a player.
    fn would_be_missed(&self, used: Option<f64>, at: DVec3) -> bool {
        let mut players = self.players.values();
        used.is_some()
            || players.any(|player| player.place.to_ecef().distance(at) <= THEIRS_WITHIN_M)
            || self.is_by_a_home(at)
    }

    /// The first car and the others as they are kept, the last used first. The first of a
    /// server goes among the others once it has been driven off, so that whoever starts there
    /// finds another.
    fn cars_as_kept(&self, is_a_servers: bool) -> (Option<SavedCar>, Vec<SavedCar>) {
        let start = self.config.start.to_ecef();
        let mut here = self.cars.iter().filter(|unit| !unit.gone).peekable();
        let is_first = |at: DVec3| !is_a_servers || at.distance(start) <= THEIRS_WITHIN_M;
        // What was written down since is not the first any more.
        let first = here
            .next_if(|unit| unit.is_first && is_first(unit.place.to_ecef()))
            .map(|unit| self.saved_car(unit));
        let mut others: Vec<(f64, SavedCar)> = here
            .filter(|unit| self.would_be_missed(unit.used_s, unit.place.to_ecef()))
            .filter(|unit| !self.yards.owns(unit.net_id) && !self.stage.is_for_now(unit.net_id))
            .map(|unit| (unit.used_s.unwrap_or_default(), self.saved_car(unit)))
            .collect();
        others.sort_by(|a, b| b.0.total_cmp(&a.0));
        let others = others.into_iter().map(|(_, car)| car);
        let written_down = self.cars_due.iter().rev().cloned();
        (
            first,
            others.chain(written_down).take(MAX_OTHER_CARS).collect(),
        )
    }

    /// The motorcycles, boats and aircraft as they are kept, the last used first. A
    /// helicopter that waits on a helipad is the pad's, a scooter or a dock's bicycle is only
    /// on hire, and a horse belongs to its stables as what waits in a yard does to it.
    fn crafts_as_kept(&self) -> Vec<KeptCraft> {
        let mut here: Vec<(f64, KeptCraft)> = self
            .crafts
            .iter()
            .filter(|unit| {
                let at = unit.place.to_ecef();
                self.would_be_missed(unit.used_s, at)
                    && !self.is_anothers(&unit.craft, at)
                    && !self.yards.owns(unit.net_id)
                    && !self.stage.is_for_now(unit.net_id)
            })
            .filter_map(|unit| Some((unit.used_s.unwrap_or_default(), self.kept_craft(unit)?)))
            .collect();
        here.sort_by(|a, b| b.0.total_cmp(&a.0));
        here.into_iter()
            .map(|(_, craft)| craft)
            .chain(self.crafts_due.iter().rev().copied())
            .take(MAX_KEPT_CRAFTS)
            .collect()
    }

    /// Whether somebody is near enough to a place, given in radians, for what was written down
    /// there to be put out.
    pub(super) fn is_come_by(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        let height_m = self.config.start.height_m;
        let at = Geodetic::new(latitude_rad, longitude_rad, height_m).to_ecef();
        let start = self.config.start.to_ecef();
        // Whoever has just come in is by the start and not in the world yet.
        let arriving = self.players.values().any(|player| !player.world_known);
        self.watchers()
            .into_iter()
            .chain(arriving.then_some(start))
            .any(|watcher| watcher.distance(at) <= PUT_OUT_WITHIN_M)
    }

    /// Whether no new car is put out at a place for the start: one that is kept waits there,
    /// or a player goes on with their own game and has cars elsewhere.
    pub(super) fn has_a_car_already(&self, at: Geodetic) -> bool {
        let Some(save) = &self.config.load else {
            return false;
        };
        let is_there = |car: &SavedCar| {
            let car = Geodetic::new(car.latitude_rad, car.longitude_rad, at.height_m);
            car.to_ecef().distance(at.to_ecef()) <= IN_ITS_PLACE_M
        };
        let is_from_outside = save.is_a_servers || self.config.arrives;
        !self.cars_due.is_empty() && (!is_from_outside || self.cars_due.iter().any(is_there))
    }

    /// Whether something to ride goes back to whoever it belongs to.
    pub(super) fn is_anothers(&self, craft: &Craft, at: DVec3) -> bool {
        self.pads.put_out_at(at)
            || matches!(
                craft,
                Craft::Scooter(_) | Craft::DockCycle(_) | Craft::Horse { .. }
            )
    }

    /// Takes the vehicles out of the world that somebody left and nobody is near any more,
    /// and writes them down to be put out again when somebody comes by.
    pub(super) fn write_down_vehicles(&mut self, context: &mut ServerContext<'_>) {
        if !self.world_spawned || !context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            return;
        }
        let watchers = self.watchers();
        if watchers.is_empty() && self.config.lasting != Lasting::ForAll {
            return;
        }
        let is_beyond = |place: Geodetic, metres: f64| {
            let at = place.to_ecef();
            let mut watchers = watchers.iter();
            watchers.all(|watcher| watcher.distance(at) > metres)
        };
        let is_far = |place: Geodetic| is_beyond(place, WRITTEN_DOWN_BEYOND_M);
        // The one somebody drove last can be sent for by phone, or they are to be back at
        // its wheel.
        let rejoin_s = self.lobby_rules.rejoin_seconds;
        let seconds = context.clock.simulated_seconds();
        let waits_for: Vec<usize> = self
            .parked
            .values()
            .filter(|parked| seconds - parked.left_s <= rejoin_s)
            .filter_map(|parked| parked.car)
            .collect();
        let (far, about): (Vec<usize>, Vec<usize>) = (0..self.cars.len())
            .filter(|index| {
                let unit = &self.cars[*index];
                let mut players = self.players.values();
                !unit.gone
                    && unit.driver.is_none()
                    && unit.used_s.is_some()
                    && !unit.mending
                    && !self.yards.owns(unit.net_id)
                    && unit.charging.is_none()
                    && !waits_for.contains(index)
                    && !players.any(|player| player.phone.drove == Some(unit.net_id))
            })
            .partition(|index| is_far(self.cars[*index].place));
        let left = about.into_iter().filter_map(|index| {
            let unit = &self.cars[index];
            (!self.is_by_a_home(unit.place.to_ecef())).then(|| LeftCar {
                index,
                used_s: unit.used_s.unwrap_or_default(),
                holds_things: !unit.boot.everything().is_empty(),
                is_unseen: is_beyond(unit.place, TOWED_UNSEEN_M),
            })
        });
        for index in to_be_towed(left.collect()) {
            self.send_off_car(index, context);
        }
        for index in far {
            let car = self.saved_car(&self.cars[index]);
            self.send_off_car(index, context);
            // A wreck is towed away for good.
            if car.health > 0.0 {
                self.cars_due.push(car);
            }
        }
        let far: Vec<usize> = (0..self.crafts.len())
            .filter(|index| {
                let unit = &self.crafts[*index];
                unit.rider.is_none()
                    && unit.used_s.is_some()
                    && is_far(unit.place)
                    && !self.berths.sent_out(unit.entity)
                    && !self.is_anothers(&unit.craft, unit.place.to_ecef())
                    && !self.yards.owns(unit.net_id)
            })
            .collect();
        // From the last, as the numbers of those after it change.
        for index in far.into_iter().rev() {
            let Some(kept) = self.kept_craft(&self.crafts[index]) else {
                continue;
            };
            self.send_off_craft(index, context);
            self.crafts_due.push(kept);
        }
        // No more than a save holds: the longest left go.
        let over = self.cars_due.len().saturating_sub(MAX_OTHER_CARS);
        self.cars_due.drain(..over);
        let over = self.crafts_due.len().saturating_sub(MAX_KEPT_CRAFTS);
        self.crafts_due.drain(..over);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(count: usize) -> Vec<LeftCar> {
        (0..count)
            .map(|index| LeftCar {
                index,
                used_s: 1_000.0 - index as f64,
                holds_things: false,
                is_unseen: true,
            })
            .collect()
    }

    #[test]
    fn those_left_the_longest_are_towed_when_there_are_too_many() {
        assert!(to_be_towed(left(MOST_LEFT_ABOUT)).is_empty());
        let last = MOST_LEFT_ABOUT + 1;
        assert_eq!(to_be_towed(left(last + 1)), [last, last - 1]);
    }

    #[test]
    fn one_that_is_seen_stays_and_one_with_things_in_it_goes_last() {
        let mut cars = left(MOST_LEFT_ABOUT + 2);
        let last = cars.len() - 1;
        cars[last].is_unseen = false;
        cars[last - 1].holds_things = true;
        assert_eq!(to_be_towed(cars), [last - 2, last - 3]);
    }
}
