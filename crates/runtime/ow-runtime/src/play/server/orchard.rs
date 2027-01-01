//! Fruit that players pick from the trees in gardens and streets.
//!
//! Whoever stands under the crown of a tree that bears, while its fruit is ripe, picks one with
//! the use control. A tree has so many within reach in a day, and as many again the next day. What
//! was picked is forgotten with the session.

use super::damage::StandingKey;
use super::offered::Sight;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_character::Mode;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use std::collections::BTreeMap;

/// How far outside the crown somebody can stand and still reach in, in metres.
const ARM_M: f64 = 0.7;
/// How far the widest crown of a tree that bears reaches, in metres.
const WIDEST_M: f64 = 9.0;
/// How much higher or lower than the foot of the tree they may stand, in metres.
const UP_OR_DOWN_M: f64 = 2.0;
/// How long word of it is shown, in seconds.
const TOLD_FOR_S: f64 = 2.0;
const SECONDS_PER_DAY: f64 = 86_400.0;
const YEAR_DAYS: f64 = 365.2425;

/// What has been picked in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OrchardWatch {
    /// How many pieces of fruit were picked.
    pub picked: u32,
}

/// What has been picked from the trees.
#[derive(Default)]
pub(super) struct Orchard {
    /// By tree: the day of the last one, counted from 1970, and how many that day.
    picked: BTreeMap<StandingKey, (i64, u32)>,
    watch: OrchardWatch,
}

impl Orchard {
    /// How many were picked from a tree on a day.
    fn picked_on(&self, tree: StandingKey, day: i64) -> u32 {
        match self.picked.get(&tree) {
            Some((last, count)) if *last == day => *count,
            _ => 0,
        }
    }
}

/// One of a fruit as somebody says it: `an orange`.
fn one_of(fruit: &str) -> &'static str {
    match fruit {
        "orange" => "an orange",
        "lemon" => "a lemon",
        "avocado" => "an avocado",
        "fig" => "a fig",
        "peach" => "a peach",
        "pomegranate" => "a pomegranate",
        "olives" => "some olives",
        "acorn" => "an acorn",
        _ => "a fruit",
    }
}

impl PlayServer {
    /// The day of the year by the world's clock, counted from its turn, 0 to 366.
    pub(super) fn day_of_year(&self, seconds: f64) -> f64 {
        self.days(seconds).rem_euclid(YEAR_DAYS)
    }

    /// Days since the start of 1970 by the world's clock.
    pub(super) fn days(&self, seconds: f64) -> f64 {
        self.world_time(seconds).unix_seconds / SECONDS_PER_DAY
    }

    /// The nearest tree with something ripe left to pick that a player stands under, and what
    /// that is.
    fn fruit_tree(&self, player: &Player, seconds: f64) -> Option<(StandingKey, &'static str)> {
        let most = self.refresh_rules.oranges.max(0.0) as u32;
        if most == 0 || player.character.mode != Mode::OnFoot || !Self::has_hands_free(player) {
            return None;
        }
        let days = self.days(seconds);
        let here = player.place.to_ecef();
        let up = here.normalize_or(here);
        let mut nearest: Option<(f64, StandingKey, &'static str)> = None;
        for (key, foot) in self.damage.planted() {
            let apart = here - foot;
            let high_m = apart.dot(up);
            let far_m = (apart - up * high_m).length();
            if high_m.abs() > UP_OR_DOWN_M || far_m > WIDEST_M + ARM_M {
                continue;
            }
            let tiles = self.ground.built_tiles();
            let tree = tiles
                .filter(|tile| tile.id == key.0)
                .find_map(|tile| tile.trees.get(key.1.index as usize));
            let bears = tree.filter(|tree| {
                tree.is_of_age()
                    && tree.species.is_ripe(days.rem_euclid(YEAR_DAYS))
                    && far_m <= f64::from(tree.crown_radius_m) + ARM_M
            });
            if let Some(fruit) = bears.and_then(|tree| tree.species.fruit())
                && nearest.is_none_or(|(least_m, ..)| far_m < least_m)
                && self.orchard.picked_on(key, days.floor() as i64) < most
            {
                nearest = Some((far_m, key, fruit.name));
            }
        }
        nearest.map(|(_, key, fruit)| (key, fruit))
    }

    /// The tree a player could pick from.
    pub(super) fn fruit_sight(&self, player: &Player, seconds: f64) -> Option<Sight> {
        let (key, _) = self.fruit_tree(player, seconds)?;
        let (_, foot) = self.damage.planted().find(|(other, _)| *other == key)?;
        let mut tiles = self.ground.built_tiles();
        let tile = tiles.find(|tile| tile.id == key.0)?;
        let tree = tile.trees.get(key.1.index as usize)?;
        let wide_m = f64::from(tree.crown_radius_m) * 2.0;
        let size_m = (wide_m, f64::from(tree.height_m), wide_m);
        Some(Sight::spot(ow_geo::Geodetic::from_ecef(foot), 0.0, size_m))
    }

    /// What the use control would do under a tree that bears.
    pub(super) fn fruit_prompt(&self, player: &Player, seconds: f64) -> Option<String> {
        self.fruit_tree(player, seconds)
            .map(|(_, fruit)| format!("Press E to pick {}", one_of(fruit)))
    }

    /// The use control under a tree that bears. Returns whether the press was used up.
    pub(super) fn pick_fruit(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let found = self
            .players
            .get(&peer)
            .and_then(|player| self.fruit_tree(player, seconds));
        let Some((key, fruit)) = found else {
            return false;
        };
        let day = self.days(seconds).floor() as i64;
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let added = player.inventory.add(fruit, 1, &self.town.catalogue);
        let words = match added {
            Ok(()) => format!("You pick {}.", one_of(fruit)),
            Err(_) => format!("You have no room for {}.", one_of(fruit)),
        };
        player.said = Some((words, seconds + TOLD_FOR_S));
        if added.is_err() {
            return true;
        }
        let count = self.orchard.picked_on(key, day) + 1;
        self.orchard.picked.insert(key, (day, count));
        self.orchard.watch.picked += 1;
        context.world.insert_resource(self.orchard.watch);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player picked {}", one_of(fruit)),
        );
        true
    }
}
