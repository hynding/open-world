//! Small things that happen to people in the street: somebody drops their wallet, or a dog has
//! run off from whoever it belongs to. A player can bring either back, or not.

use super::super::town::festive::{given_name, way_to};
use super::super::{PlayServer, Player};
use super::{Figure, Offer, SEEN_WITHIN_M, VANISH_BEYOND_M, is_in_reach, nearest_m};
use crate::ServerContext;
use crate::occasion_mesh::WALLET_M;
use crate::play::server::offered::Sight;
use ow_agents::{Deed, compass_words, identity};
use ow_character::Mode;
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_session::StandIn;
use std::collections::BTreeMap;

/// How far from a player somebody is who drops a wallet, in metres.
const DROPS_AT_M: (f64, f64) = (5.0, 24.0);
/// How near one has to be to a wallet, to whoever lost it and to a dog, in metres.
const WALLET_REACH_M: f64 = 1.7;
const OWNER_REACH_M: f64 = 3.0;
const DOG_REACH_M: f64 = 2.4;
/// How far a player may be from whoever lost a wallet before they lose them, in metres.
const LOSES_BEYOND_M: f64 = 110.0;
/// How far from a player a dog is that has run off, and how far from it whoever looks for it,
/// in metres.
const DOG_AT_M: (f64, f64) = (62.0, 95.0);
const LOOKS_AT_M: (f64, f64) = (45.0, 130.0);
/// From how near a player notices a dog that is alone, and how near its owner has to be to see
/// it come, in metres.
const NOTICED_WITHIN_M: f64 = 22.0;
const HOME_WITHIN_M: f64 = 6.0;
const CALLS_WITHIN_M: f64 = 28.0;
/// How near a dog keeps to whoever it goes with, in metres, and how fast it runs at most, in
/// metres per second.
const KEEPS_M: f64 = 1.7;
const RUNS_M_S: f64 = 7.0;
/// How fast it comes on for each metre it is behind, per second.
const COMES_ON_PER_S: f64 = 1.6;
/// How long nothing is looked for after nobody was there for it, in seconds.
const AGAIN_AFTER_S: f64 = 20.0;
const DOG_M: Vec3 = Vec3::new(0.24, 0.48, 0.78);
/// The colours of dogs and of the shirts of those who look for them.
const COATS: [[f32; 4]; 4] = [
    [0.42, 0.24, 0.1, 1.0],
    [0.05, 0.045, 0.04, 1.0],
    [0.62, 0.55, 0.45, 1.0],
    [0.3, 0.14, 0.06, 1.0],
];
const SHIRT: [f32; 4] = [0.75, 0.45, 0.05, 1.0];
const NAMES: [&str; 8] = [
    "Biscuit", "Pepper", "Luna", "Waffles", "Otis", "Hazel", "Ziggy", "Clover",
];

/// A wallet somebody has dropped.
struct Wallet {
    /// What lies in the street, until it is picked up.
    lies: Option<Figure>,
    owner: u64,
    cents: i64,
    left_s: f64,
}

/// A dog that has run off.
struct LostDog {
    dog: Figure,
    owner: Figure,
    name: &'static str,
    /// Whether it goes with the player, and whether it is back.
    follows: bool,
    is_back: bool,
    /// Whether the player was told of it, and has been called to.
    is_noticed: bool,
    is_called: bool,
}

/// What has happened near one player.
struct Near {
    wallet_in_s: f64,
    dog_in_s: f64,
    wallet: Option<Wallet>,
    dog: Option<LostDog>,
}

/// What people have lost.
pub(super) struct Lost {
    rng: SeededRng,
    near: BTreeMap<PeerId, Near>,
}

impl Lost {
    pub(super) fn new(rng: SeededRng) -> Self {
        Self {
            rng,
            near: BTreeMap::new(),
        }
    }

    /// How long it is until something happens again that does every so often, in seconds.
    fn waits_s(&mut self, every_s: f64) -> f64 {
        if every_s > 0.0 {
            every_s * self.rng.range(0.5, 1.5)
        } else {
            f64::INFINITY
        }
    }
}

impl PlayServer {
    /// Has somebody drop something near a player whose time it is, and takes away what is over.
    pub(super) fn look_for_finds(&mut self, players: &[DVec3], context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let rules = self.occasions.finds;
        let here: Vec<(PeerId, Geodetic, bool)> = self
            .players
            .iter()
            .map(|(peer, player)| {
                let walks = player.world_known
                    && player.driving.is_none()
                    && player.riding.is_none()
                    && player.character.mode == Mode::OnFoot;
                (*peer, player.place, walks)
            })
            .collect();
        for (peer, place, walks) in here {
            if !self.occasions.lost.near.contains_key(&peer) {
                let first_s = |wait_s: f64| {
                    if wait_s.is_finite() {
                        rules.not_before_s + wait_s * 0.3
                    } else {
                        wait_s
                    }
                };
                let near = Near {
                    wallet_in_s: seconds
                        + first_s(self.occasions.lost.waits_s(rules.wallet_every_s)),
                    dog_in_s: seconds + first_s(self.occasions.lost.waits_s(rules.dog_every_s)),
                    wallet: None,
                    dog: None,
                };
                self.occasions.lost.near.insert(peer, near);
            }
            let Some(near) = self.occasions.lost.near.get(&peer) else {
                continue;
            };
            if near.wallet.is_none() && walks && seconds >= near.wallet_in_s {
                self.drops_wallet(peer, place, seconds, context);
            }
            let Some(near) = self.occasions.lost.near.get(&peer) else {
                continue;
            };
            if near.dog.is_none() && walks && seconds >= near.dog_in_s {
                self.runs_off(peer, place, players, seconds, context);
            }
        }
        // What nobody is near any more is taken away, and what a player leaves behind.
        let gone: Vec<PeerId> = self
            .occasions
            .lost
            .near
            .keys()
            .filter(|peer| !self.players.contains_key(peer))
            .copied()
            .collect();
        for peer in gone {
            if let Some(near) = self.occasions.lost.near.remove(&peer) {
                let wallet = near.wallet.and_then(|wallet| wallet.lies);
                let dog = near.dog.map(|lost| [lost.dog, lost.owner]);
                for figure in wallet.into_iter().chain(dog.into_iter().flatten()) {
                    context.world.despawn(figure.entity);
                }
            }
        }
        for near in self.occasions.lost.near.values_mut() {
            near.dog.take_if(|lost| {
                let away_m = [&lost.dog, &lost.owner]
                    .map(|figure| nearest_m(players, figure.place.to_ecef()));
                let away_m = away_m[0].min(away_m[1]);
                let is_over = away_m > VANISH_BEYOND_M || (lost.is_back && away_m > SEEN_WITHIN_M);
                if is_over {
                    context.world.despawn(lost.dog.entity);
                    context.world.despawn(lost.owner.entity);
                }
                is_over
            });
        }
    }

    fn drops_wallet(
        &mut self,
        peer: PeerId,
        place: Geodetic,
        seconds: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.occasions.finds;
        let somebody = self.town.passer_by(place, DROPS_AT_M);
        let lost = &mut self.occasions.lost;
        let next_s = if somebody.is_some() {
            lost.waits_s(rules.wallet_every_s)
        } else {
            AGAIN_AFTER_S
        };
        let dollars = lost
            .rng
            .range(
                rules.wallet_least_dollars,
                rules.wallet_most_dollars.max(rules.wallet_least_dollars),
            )
            .round();
        let turned_rad = lost.rng.range(0.0, 6.0);
        let Some(near) = lost.near.get_mut(&peer) else {
            return;
        };
        near.wallet_in_s = seconds + next_s;
        let Some((owner, name, at)) = somebody else {
            return;
        };
        let look = (StandIn::Wallet, WALLET_M, COATS[0]);
        near.wallet = Some(Wallet {
            lies: Some(Figure::new(context.world, look, (at, turned_rad))),
            owner,
            cents: (dollars * 100.0) as i64,
            left_s: rules.wallet_for_s,
        });
        Self::log_occasion("somebody drops a wallet", at, context);
        self.tell_of_occasion(peer, format!("{name} has dropped a wallet."), context);
    }

    fn runs_off(
        &mut self,
        peer: PeerId,
        place: Geodetic,
        players: &[DVec3],
        seconds: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.occasions.finds;
        let person = self.person_size();
        let spots = self.town.footways_near(place, DOG_AT_M);
        let lost = &mut self.occasions.lost;
        let unseen = |at: &Geodetic| nearest_m(players, at.to_ecef()) > SEEN_WITHIN_M;
        let spots: Vec<Geodetic> = spots.into_iter().filter(unseen).collect();
        let dog_at = (!spots.is_empty()).then(|| spots[lost.rng.index(spots.len())]);
        let looks: Vec<Geodetic> = dog_at
            .map(|at| self.town.footways_near(at, LOOKS_AT_M))
            .unwrap_or_default()
            .into_iter()
            .filter(unseen)
            .collect();
        let owner_at = (!looks.is_empty()).then(|| looks[lost.rng.index(looks.len())]);
        let next_s = if owner_at.is_some() {
            lost.waits_s(rules.dog_every_s)
        } else {
            AGAIN_AFTER_S
        };
        let (coat, name) = (
            COATS[lost.rng.index(COATS.len())],
            NAMES[lost.rng.index(NAMES.len())],
        );
        let turned_rad = lost.rng.range(0.0, 6.0);
        let Some(near) = lost.near.get_mut(&peer) else {
            return;
        };
        near.dog_in_s = seconds + next_s;
        let (Some(dog_at), Some(owner_at)) = (dog_at, owner_at) else {
            return;
        };
        near.dog = Some(LostDog {
            dog: Figure::new(
                context.world,
                (StandIn::Dog, DOG_M, coat),
                (dog_at, turned_rad),
            ),
            owner: Figure::new(
                context.world,
                (StandIn::Person, person, SHIRT),
                (owner_at, way_to(owner_at, dog_at).1),
            ),
            name,
            follows: false,
            is_back: false,
            is_noticed: false,
            is_called: false,
        });
        Self::log_occasion("a dog has run off and is", dog_at, context);
    }

    /// Has dogs follow, and time run out for wallets.
    pub(super) fn finds_go_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut told: Vec<(PeerId, String)> = Vec::new();
        let mut kept: Vec<(PeerId, u64)> = Vec::new();
        let mut paid: Vec<(PeerId, i64)> = Vec::new();
        let reward = (self.occasions.finds.dog_reward_dollars.max(0.0) * 100.0).round() as i64;
        for (peer, near) in &mut self.occasions.lost.near {
            let Some(player) = self.players.get(peer) else {
                continue;
            };
            if let Some(wallet) = &mut near.wallet {
                wallet.left_s -= dt;
                let is_lost = self
                    .town
                    .whereabouts(wallet.owner)
                    .is_none_or(|at| way_to(player.place, at).0 > LOSES_BEYOND_M);
                let is_over = wallet.left_s <= 0.0 || (is_lost && wallet.lies.is_none());
                if is_over {
                    if let Some(lies) = &wallet.lies {
                        // Nobody picked it up: whoever lost it has come back for it.
                        context.world.despawn(lies.entity);
                    } else {
                        kept.push((*peer, wallet.owner));
                        paid.push((*peer, wallet.cents));
                        told.push((
                            *peer,
                            format!(
                                "{} is gone. You keep the {} that was in the wallet.",
                                given_name(wallet.owner),
                                money_text(wallet.cents)
                            ),
                        ));
                    }
                    near.wallet = None;
                }
            }
            let Some(lost) = &mut near.dog else {
                continue;
            };
            let (away_m, _) = way_to(lost.dog.place, player.place);
            if !lost.is_noticed && away_m < NOTICED_WITHIN_M {
                lost.is_noticed = true;
                told.push((*peer, "A dog runs about here all by itself.".to_owned()));
            }
            if !lost.follows {
                continue;
            }
            let to = if lost.is_back {
                lost.owner.place
            } else {
                player.place
            };
            let (away_m, way_rad) = way_to(lost.dog.place, to);
            if away_m > KEEPS_M {
                let speed_m_s = ((away_m - KEEPS_M) * COMES_ON_PER_S + 0.6).min(RUNS_M_S);
                let next = super::from_there(lost.dog.place, way_rad, (0.0, speed_m_s * dt));
                lost.dog.goes(next, way_rad, &self.ground, context.world);
            }
            let (from_owner_m, way_rad) = way_to(lost.owner.place, lost.dog.place);
            if lost.is_back {
                continue;
            }
            if !lost.is_called && from_owner_m < CALLS_WITHIN_M {
                lost.is_called = true;
                let at = lost.owner.place;
                lost.owner.goes(at, way_rad, &self.ground, context.world);
                told.push((*peer, format!("Somebody calls: {}! Over here!", lost.name)));
            }
            if from_owner_m < HOME_WITHIN_M {
                lost.is_back = true;
                self.occasions.watch.dogs_brought += 1;
                paid.push((*peer, reward));
                told.push((
                    *peer,
                    format!(
                        "You found {}! Thank you so much. Take this: {}.",
                        lost.name,
                        money_text(reward)
                    ),
                ));
            }
        }
        for (peer, cents) in paid {
            if let Some(player) = self.players.get_mut(&peer) {
                player.inventory.money_cents += cents;
            }
        }
        for (peer, owner) in kept {
            self.occasions.watch.given_back.1 += 1;
            self.note_deed(peer, owner, Deed::Saw);
        }
        for (peer, said) in told {
            self.tell_of_occasion(peer, said, context);
        }
    }

    pub(super) fn find_offer(&self, peer: PeerId, player: &Player) -> Option<Offer> {
        let near = self.occasions.lost.near.get(&peer)?;
        if let Some(wallet) = &near.wallet {
            match &wallet.lies {
                Some(lies) if is_in_reach(player, lies.place, WALLET_REACH_M) => {
                    return Some(Offer::TakeWallet);
                }
                None if self
                    .town
                    .whereabouts(wallet.owner)
                    .is_some_and(|at| is_in_reach(player, at, OWNER_REACH_M)) =>
                {
                    return Some(Offer::GiveWallet);
                }
                _ => {}
            }
        }
        let lost = near.dog.as_ref().filter(|lost| !lost.follows)?;
        is_in_reach(player, lost.dog.place, DOG_REACH_M).then_some(Offer::TakeDog)
    }

    /// What was lost, or whoever lost it.
    pub(super) fn find_sight(&self, peer: PeerId, offer: &Offer) -> Option<Sight> {
        let near = self.occasions.lost.near.get(&peer)?;
        match offer {
            Offer::TakeWallet => {
                let lies = near.wallet.as_ref()?.lies.as_ref()?;
                Some(Sight::Entity(lies.entity))
            }
            Offer::GiveWallet => self.town.person_sight(near.wallet.as_ref()?.owner),
            _ => Some(Sight::Entity(near.dog.as_ref()?.dog.entity)),
        }
    }

    pub(super) fn wallet_prompt(&self, peer: PeerId) -> Option<String> {
        let near = self.occasions.lost.near.get(&peer)?;
        let owner = near.wallet.as_ref()?.owner;
        Some(format!(
            "Press E to give {} the wallet back",
            given_name(owner)
        ))
    }

    pub(super) fn take_wallet(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> String {
        let near = self.occasions.lost.near.get_mut(&peer);
        let Some(wallet) = near.and_then(|near| near.wallet.as_mut()) else {
            return String::new();
        };
        if let Some(lies) = wallet.lies.take() {
            context.world.despawn(lies.entity);
        }
        wallet.left_s = self.occasions.finds.wallet_for_s;
        let (name, cents) = (identity(wallet.owner).name, money_text(wallet.cents));
        let way = self
            .town
            .whereabouts(wallet.owner)
            .zip(self.players.get(&peer))
            .map(|(at, player)| way_to(player.place, at));
        match way {
            Some((away_m, way_rad)) => format!(
                "The wallet of {name}, with {cents} in it. They are {away_m:.0} m to the {}.",
                compass_words(way_rad)
            ),
            None => format!("The wallet of {name}, with {cents} in it."),
        }
    }

    pub(super) fn give_wallet(&mut self, peer: PeerId) -> String {
        let near = self.occasions.lost.near.get_mut(&peer);
        let Some(wallet) = near.and_then(|near| near.wallet.take()) else {
            return String::new();
        };
        let share = self.occasions.finds.thanks_share.clamp(0.0, 1.0);
        // In whole dollars.
        let thanks = (wallet.cents as f64 / 100.0 * share).round() as i64 * 100;
        if let Some(player) = self.players.get_mut(&peer) {
            player.inventory.money_cents += thanks;
        }
        self.occasions.watch.given_back.0 += 1;
        self.note_deed(peer, wallet.owner, Deed::Helped);
        if thanks > 0 {
            format!(
                "My wallet! Thank you. Here is {} for you.",
                money_text(thanks)
            )
        } else {
            "My wallet! Thank you.".to_owned()
        }
    }

    pub(super) fn take_dog(&mut self, peer: PeerId) -> String {
        let near = self.occasions.lost.near.get_mut(&peer);
        let Some(lost) = near.and_then(|near| near.dog.as_mut()) else {
            return String::new();
        };
        (lost.follows, lost.is_noticed) = (true, true);
        let (away_m, way_rad) = way_to(lost.dog.place, lost.owner.place);
        format!(
            "This is {}. Somebody calls that name {away_m:.0} m to the {}.",
            lost.name,
            compass_words(way_rad)
        )
    }

    pub(super) fn note_finds(&mut self) {
        let near = || self.occasions.lost.near.values();
        let wallets = || near().filter_map(|near| near.wallet.as_ref());
        let losers = wallets().filter(|wallet| wallet.lies.is_none());
        let losers = losers
            .filter_map(|wallet| self.town.whereabouts(wallet.owner))
            .collect();
        let wallets = wallets()
            .filter_map(|wallet| Some((wallet.lies.as_ref()?.place, wallet.owner)))
            .collect();
        let dogs = near().filter_map(|near| near.dog.as_ref());
        let dogs = dogs
            .filter(|lost| !lost.is_back)
            .map(|lost| (lost.dog.place, lost.owner.place))
            .collect();
        let watch = &mut self.occasions.watch;
        (watch.wallets, watch.losers, watch.lost_dogs) = (wallets, losers, dogs);
    }
}
