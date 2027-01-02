//! Bees that have left their hive with their old queen and hang in a tree for an hour or a day.
//! They let people pass, and come after whoever stays right beside them. Somebody who keeps
//! bees takes them away in a box when a player calls.

use super::super::PlayServer;
use super::super::far_rescue::spots::aside;
use super::super::occasions::{APPEAR_WITHIN_M, Figure, SEEN_WITHIN_M, VANISH_BEYOND_M, nearest_m};
use super::super::open_ground::level;
use super::super::town::festive::way_to;
use super::super::wildlife::{cell_of, cell_rng, spot_of};
use super::{Offer, Surprise};
use crate::ServerContext;
use crate::play::server::Player;
use crate::surprise_mesh::BEES_M;
use ow_built::Nearby;
use ow_character::Mode;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_session::StandIn;
use ow_weather::civil_date;
use ow_wildlife::{BeeDeed, BeeMood, Swarm};
use std::collections::BTreeSet;
use std::f64::consts::TAU;

/// Which of the places of a square is theirs: none that other animals have.
const PLACE: u8 = 42;
/// How far from the spot of a square its tree may be, in metres, how high a tree has to be,
/// how high the bees hang, and how far from the middle of the trunk, all in metres.
const TREE_WITHIN_M: f64 = 60.0;
const TREE_HIGH_M: f32 = 4.5;
const HANG_M: f64 = 2.15;
const FROM_TRUNK_M: f64 = 0.42;
/// How high over the ground they fly after somebody, in metres.
const FLY_AT_M: f64 = 1.5;
/// From how near the middle of a player they can be reached, as a height over their feet, in
/// metres.
const CHEST_M: f64 = 1.2;
/// How near a player has to be to call somebody, in metres.
const CALLS_WITHIN_M: f64 = 12.0;
/// How far off whoever fetches them comes from, in metres, how fast they walk, in metres per
/// second, and how near they stand, in metres.
const COMES_FROM_M: (f64, f64) = (62.0, 130.0);
const WALKS_M_S: f64 = 1.7;
const STANDS_M: f64 = 1.1;
const SMOCK: [f32; 4] = [0.8, 0.8, 0.77, 1.0];
const BEES: [f32; 4] = [0.16, 0.075, 0.015, 1.0];

/// Whoever takes them away.
struct Keeper {
    /// When they come round the corner, in seconds from now.
    comes_in_s: f64,
    figure: Option<Figure>,
    from: Geodetic,
    works_s: f64,
    is_done: bool,
}

struct Hanging {
    cell: (i64, i64),
    bees: Figure,
    swarm: Swarm,
    /// Where they hang.
    tree: Geodetic,
    after: Option<PeerId>,
    keeper: Option<Keeper>,
    is_boxed: bool,
}

/// The swarm there is, if any.
#[derive(Default)]
pub(super) struct Swarms {
    now: Option<Hanging>,
    /// The squares whose bees have been taken away.
    gone: BTreeSet<(i64, i64)>,
}

impl Swarms {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

fn kind_of(mood: BeeMood) -> StandIn {
    match mood {
        BeeMood::Resting => StandIn::Bees,
        BeeMood::Restless => StandIn::BeesRestless,
        BeeMood::Roused => StandIn::BeesRoused,
    }
}

/// Whether bees can get at somebody.
fn can_sting(player: &Player) -> bool {
    player.world_known
        && player.driving.is_none()
        && player.air.is_none()
        && !player.is_carried()
        && player.character.mode != Mode::Swimming
        && player.character.is_alive()
}

impl PlayServer {
    /// The place in a tree near a spot where bees can hang: on the side of the trunk away from
    /// anything they would hang in.
    fn tree_for_bees(&self, spot: Geodetic, turned_rad: f64) -> Option<Geodetic> {
        let nearby = Nearby::new(spot, TREE_WITHIN_M);
        let trees = self.ground.built_tiles().flat_map(|tile| &tile.trees);
        let (_, foot) = trees
            .filter(|tree| tree.height_m > TREE_HIGH_M && nearby.has(tree.point))
            .map(|tree| {
                let foot = Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    f64::from(tree.base_m),
                );
                (way_to(spot, foot).0, foot)
            })
            .filter(|(away_m, _)| *away_m < TREE_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let (sin, cos) = turned_rad.sin_cos();
        let at = aside(foot, sin * FROM_TRUNK_M, cos * FROM_TRUNK_M);
        let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
        let is_free = self.is_clear_of_buildings(at, 1.2) && !self.town.is_driven(at);
        is_free.then_some(Geodetic {
            height_m: ground_m + HANG_M,
            ..at
        })
    }

    /// Has bees hang where they are due near a player, and takes away what nobody is near.
    pub(super) fn look_for_bees(
        &mut self,
        asked: Option<Surprise>,
        context: &mut ServerContext<'_>,
    ) {
        let players = self.watchers();
        self.surprises.bees.now.take_if(|hanging| {
            let keeper = hanging
                .keeper
                .as_ref()
                .and_then(|keeper| keeper.figure.as_ref());
            let away_m = nearest_m(&players, hanging.tree.to_ecef());
            let keeper_m = keeper.map(|keeper| nearest_m(&players, keeper.place.to_ecef()));
            let is_over = if hanging.is_boxed {
                keeper_m.is_none_or(|away_m| away_m > SEEN_WITHIN_M)
            } else {
                away_m > VANISH_BEYOND_M
            };
            if is_over {
                if !hanging.is_boxed {
                    context.world.despawn(hanging.bees.entity);
                }
                if let Some(keeper) = keeper {
                    context.world.despawn(keeper.entity);
                }
            }
            is_over
        });
        if self.surprises.bees.now.is_some() {
            return;
        }
        let is_asked = asked == Some(Surprise::Bees);
        let rules = self.surprises.rules.bees;
        let seconds = context.clock.simulated_seconds();
        let hours = self.local_hours(seconds);
        let month = civil_date((hours / 24.0).floor() as i64).month;
        let when = (month, hours.rem_euclid(24.0));
        let mut cells = BTreeSet::new();
        for player in &players {
            let (row, column) = cell_of(Geodetic::from_ecef(*player));
            for d_row in -1..=1 {
                for d_column in -1..=1 {
                    cells.insert((row + d_row, column + d_column));
                }
            }
        }
        for cell in cells {
            if self.surprises.bees.gone.contains(&cell) && !is_asked {
                continue;
            }
            let mut rng = cell_rng((cell.0, cell.1, PLACE));
            let mut spot = spot_of((cell.0, cell.1, PLACE), &mut rng);
            if let Some(player) = players.first().filter(|_| is_asked) {
                let (sin, cos) = self.surprises.rng.range(0.0, TAU).sin_cos();
                spot = aside(Geodetic::from_ecef(*player), sin * 35.0, cos * 35.0);
            }
            let (lot, turned_rad) = (rng.next_f64(), rng.range(0.0, TAU));
            let weather = self.weather_near(level(spot).origin);
            let air = (weather.temperature_c, weather.rain_mm_h);
            let is_out = rules.is_out(lot, when, air);
            if (!is_out && !is_asked) || nearest_m(&players, level(spot).origin) > 400.0 {
                continue;
            }
            let Some(tree) = self.tree_for_bees(spot, turned_rad) else {
                continue;
            };
            let away_m = nearest_m(&players, tree.to_ecef());
            // Only one that is asked for comes before the eyes of a player.
            let least_m = if is_asked { 8.0 } else { SEEN_WITHIN_M * 0.5 };
            if !(least_m..APPEAR_WITHIN_M).contains(&away_m) {
                continue;
            }
            let look = (StandIn::Bees, BEES_M, BEES);
            self.surprises.bees.now = Some(Hanging {
                cell,
                bees: Figure::new(context.world, look, (tree, turned_rad)),
                swarm: Swarm::default(),
                tree,
                after: None,
                keeper: None,
                is_boxed: false,
            });
            Self::log_occasion("bees hang in a tree", tree, context);
            return;
        }
    }

    /// Whether a player can call somebody who takes bees away.
    pub(super) fn bee_offer(&self, player: &Player) -> Option<Offer> {
        let hanging = self.surprises.bees.now.as_ref()?;
        let is_calm = hanging.swarm.mood() != BeeMood::Roused;
        let (away_m, _) = way_to(player.place, hanging.tree);
        let is_near = away_m < CALLS_WITHIN_M;
        (is_near && is_calm && hanging.keeper.is_none() && !hanging.is_boxed)
            .then_some(Offer::CallKeeper)
    }

    pub(super) fn call_keeper(&mut self) -> String {
        let comes_in_s = self.surprises.rules.bees.keeper_comes_s.max(0.0);
        let Some(hanging) = &mut self.surprises.bees.now else {
            return String::new();
        };
        hanging.keeper = Some(Keeper {
            comes_in_s,
            figure: None,
            from: hanging.tree,
            works_s: 0.0,
            is_done: false,
        });
        "A beekeeper is on the way. Do not go too close to the bees.".to_owned()
    }

    pub(super) fn bees_go_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let watch = &mut self.surprises.watch;
        (watch.bees, watch.beekeeper) = (None, None);
        let Some(mut hanging) = self.surprises.bees.now.take() else {
            return;
        };
        if !hanging.is_boxed {
            self.bees_mind(&mut hanging, dt, context);
        }
        self.keeper_goes_on(&mut hanging, dt, context);
        let watch = &mut self.surprises.watch;
        watch.bees = (!hanging.is_boxed).then(|| (hanging.bees.place, hanging.swarm.mood()));
        let keeper = hanging.keeper.as_ref();
        watch.beekeeper = keeper
            .and_then(|keeper| keeper.figure.as_ref())
            .map(|figure| figure.place);
        self.surprises.bees.now = Some(hanging);
    }

    /// What the bees make of whoever is about.
    fn bees_mind(&mut self, hanging: &mut Hanging, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.surprises.rules.bees;
        let from = |at: DVec3, player: &Player| {
            let chest = Geodetic {
                height_m: player.place.height_m + CHEST_M,
                ..player.place
            };
            chest.to_ecef().distance(at)
        };
        let tree = hanging.tree.to_ecef();
        let near = self
            .players
            .iter()
            .filter(|(_, player)| can_sting(player))
            .map(|(peer, player)| (from(tree, player), *peer))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let near_m = near.map_or(f64::MAX, |(away_m, _)| away_m);
        // They go after whoever roused them, as far as they go.
        let fly = hanging.bees.place.to_ecef();
        let after = hanging
            .after
            .and_then(|peer| Some((peer, self.players.get(&peer)?)))
            .filter(|(_, player)| {
                // They do not follow anybody into a building.
                can_sting(player)
                    && from(tree, player) < rules.chases_within_m
                    && self.is_clear_of_buildings(player.place, 0.0)
            })
            .map(|(peer, player)| (peer, player.place, from(fly, player)));
        let was = hanging.swarm.mood();
        let deed = hanging
            .swarm
            .step(dt, near_m, after.map(|(_, _, away_m)| away_m), &rules);
        match deed {
            BeeDeed::Rises => {
                hanging.after = near.map(|(_, peer)| peer);
                if let Some(peer) = hanging.after {
                    self.tell_player(peer, "The bees are coming after you. Run!", context);
                }
            }
            BeeDeed::Stings => {
                if let Some((peer, ..)) = after {
                    self.is_stung(peer, context);
                }
            }
            BeeDeed::Settles => hanging.after = None,
            BeeDeed::Nothing => {}
        }
        let mood = hanging.swarm.mood();
        if was == BeeMood::Resting
            && mood == BeeMood::Restless
            && let Some((_, peer)) = near
        {
            self.tell_player(peer, "The bees grow restless. Step back.", context);
        }
        hanging.bees.becomes(kind_of(mood), context.world);
        let to = match (mood, after) {
            (BeeMood::Roused, Some((_, place, _))) => Geodetic {
                height_m: place.height_m + FLY_AT_M,
                ..place
            },
            _ => hanging.tree,
        };
        let way = to.to_ecef() - hanging.bees.place.to_ecef();
        let left_m = way.length();
        if left_m > 0.01 {
            let step_m = (rules.chases_m_s * dt).min(left_m);
            let next = hanging.bees.place.to_ecef() + way * (step_m / left_m);
            let heading_rad = hanging.bees.heading_rad;
            let next = if left_m <= step_m {
                to
            } else {
                Geodetic::from_ecef(next)
            };
            hanging.bees.is_at(next, heading_rad, context.world);
        }
    }

    fn is_stung(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let full = self.character_rules.health;
        // Stings hurt, and never take the last of anyone's health.
        let least = self.town.strike.health_least.clamp(0.0, 1.0) * full;
        let harm = self.surprises.rules.bees.sting_harm.max(0.0) * full;
        if let Some(player) = self.players.get_mut(&peer) {
            let left = (player.character.health - harm).max(least);
            player.character.health = player.character.health.min(left);
        }
        self.surprises.watch.stings += 1;
        self.tell_player(peer, "A bee stung you. Get away from the tree!", context);
    }

    /// Whoever takes the bees away comes, works and goes.
    fn keeper_goes_on(&mut self, hanging: &mut Hanging, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.surprises.rules.bees;
        let Some(keeper) = &mut hanging.keeper else {
            return;
        };
        keeper.comes_in_s -= dt;
        if keeper.comes_in_s > 0.0 {
            return;
        }
        let Some(figure) = &mut keeper.figure else {
            let players = self.watchers();
            let ways = self.town.footways_near(hanging.tree, COMES_FROM_M);
            let unseen = |at: &Geodetic| nearest_m(&players, at.to_ecef()) > SEEN_WITHIN_M;
            let from = ways.into_iter().filter(unseen).min_by(|a, b| {
                way_to(hanging.tree, *a)
                    .0
                    .total_cmp(&way_to(hanging.tree, *b).0)
            });
            // Where no path is known they come from any side nobody looks at.
            let around = (0..12).map(|side| {
                let (sin, cos) = (f64::from(side) / 12.0 * TAU).sin_cos();
                let away_m = COMES_FROM_M.0 + 10.0;
                aside(hanging.tree, sin * away_m, cos * away_m)
            });
            let from = from.or_else(|| around.into_iter().find(unseen));
            let Some(from) = from else {
                keeper.comes_in_s = 5.0;
                return;
            };
            let height_m = self.ground.height_m(from.latitude_rad, from.longitude_rad);
            let from = Geodetic {
                height_m: height_m.unwrap_or(from.height_m),
                ..from
            };
            let person = self.person_size();
            let look = (StandIn::Beekeeper, person, SMOCK);
            let faces_rad = way_to(from, hanging.tree).1;
            keeper.from = from;
            keeper.figure = Some(Figure::new(context.world, look, (from, faces_rad)));
            return;
        };
        let to = if keeper.is_done {
            keeper.from
        } else {
            hanging.tree
        };
        let (away_m, way_rad) = way_to(figure.place, to);
        if away_m > STANDS_M {
            let (sin, cos) = way_rad.sin_cos();
            let step_m = (WALKS_M_S * dt).min(away_m - STANDS_M + 1e-3);
            let next = aside(figure.place, sin * step_m, cos * step_m);
            figure.goes(next, way_rad, &self.ground, context.world);
            return;
        }
        if keeper.is_done || hanging.swarm.mood() == BeeMood::Roused {
            return;
        }
        keeper.works_s += dt;
        if keeper.works_s < rules.keeper_works_s {
            return;
        }
        keeper.is_done = true;
        hanging.is_boxed = true;
        context.world.despawn(hanging.bees.entity);
        self.surprises.bees.gone.insert(hanging.cell);
        self.surprises.watch.swarms_boxed += 1;
        let tree = hanging.tree;
        self.tell_near(
            tree,
            "The bees are in the box. Thank you for calling instead of chasing them off.",
            context,
        );
    }
}
