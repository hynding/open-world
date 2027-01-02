//! What friends in one group do for each other in play: they are told of each other's trouble,
//! and hand each other money and things.
//!
//! Who is whose friend is kept by the lobby (see [`crate::Groups`]). Those who keep each other
//! away are no friends here either.

use super::offered::Sight;
use super::town::{NEXT_PAGE, Panel, apart, on_foot};
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_inventory::money_text;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use std::collections::BTreeMap;

/// How near a friend somebody is to hand them something, and how far apart they may be before
/// that ends, in metres.
const HANDS_WITHIN_M: f64 = 1.8;
const ENDS_BEYOND_M: f64 = 3.0;
/// How far above or below them a friend may be for that, in metres.
const UP_OR_DOWN_M: f64 = 1.2;
/// How long a player is told something about a friend, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// What can be handed over in money, in cents.
const SUMS_CENTS: [i64; 2] = [2_000, 10_000];
/// The bags of a round are the business of whoever takes it.
const NOT_GIVEN: &str = "order";
/// How many things a page lists beside the sums of money.
const THINGS: usize = 5;

/// The friends of each player who are here, by the name they go by.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Friends(BTreeMap<PeerId, Vec<(PeerId, String)>>);

impl Friends {
    /// The friends of a player.
    pub(super) fn of(&self, peer: PeerId) -> &[(PeerId, String)] {
        self.0.get(&peer).map_or(&[], Vec::as_slice)
    }

    /// Whether two players are friends.
    pub(super) fn are(&self, one: PeerId, other: PeerId) -> bool {
        self.of(one).iter().any(|(friend, _)| *friend == other)
    }

    /// What a friend is called.
    pub(super) fn name(&self, peer: PeerId, friend: PeerId) -> &str {
        let mut friends = self.of(peer).iter();
        friends
            .find(|(other, _)| *other == friend)
            .map_or("Someone", |(_, name)| name)
    }
}

impl PlayServer {
    /// Takes in who is whose friend, as the lobby has it.
    pub(super) fn note_friends(&mut self, context: &ServerContext<'_>) {
        let Some(groups) = context.world.resource::<crate::Groups>() else {
            return;
        };
        if groups.friends() != &self.friends.0 {
            self.friends.0.clone_from(groups.friends());
        }
    }

    /// A player and those of their friends who are so near them, in metres, and alive.
    pub(super) fn with_friends_within(&self, peer: PeerId, within_m: f64) -> Vec<PeerId> {
        let here = self.players.get(&peer).map(|player| player.place);
        let friends = self.friends.of(peer).iter().map(|(friend, _)| *friend);
        let near = friends.filter(|friend| {
            let it = self.players.get(friend);
            it.zip(here).is_some_and(|(it, here)| {
                it.character.is_alive() && apart(it.place, here).0 <= within_m
            })
        });
        std::iter::once(peer).chain(near).collect()
    }

    /// Tells the friends of a player something about them: `words` follow their name.
    pub(super) fn tell_friends(&mut self, peer: PeerId, words: &str, seconds: f64) {
        for (friend, _) in self.friends.of(peer) {
            let name = self.friends.name(*friend, peer);
            if let Some(player) = self.players.get_mut(friend) {
                player.said = Some((format!("{name} {words}"), seconds + TOLD_FOR_S));
            }
        }
    }

    /// The friend a player stands before and could hand something.
    fn friend_near(&self, peer: PeerId, player: &Player) -> Option<PeerId> {
        self.friends
            .of(peer)
            .iter()
            .filter_map(|(friend, _)| {
                let theirs = self.players.get(friend)?;
                let (flat_m, up_m) = apart(player.place, theirs.place);
                let may = theirs.character.is_alive()
                    && on_foot(theirs)
                    && flat_m <= HANDS_WITHIN_M
                    && up_m.abs() <= UP_OR_DOWN_M;
                may.then_some((*friend, flat_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(friend, _)| friend)
    }

    /// The friend a player could hand something to.
    pub(super) fn friend_sight(&self, peer: PeerId, player: &Player) -> Option<Sight> {
        let friend = self.friend_near(peer, player)?;
        Some(Sight::Net(self.players.get(&friend)?.net_id))
    }

    /// What the use control would do beside a friend.
    pub(super) fn friend_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        if player.panel != Panel::Closed || !player.is_on_own_feet() || !on_foot(player) {
            return None;
        }
        let friend = self.friend_near(peer, player)?;
        let name = self.friends.name(peer, friend);
        Some(format!("Press E to hand {name} something"))
    }

    /// The use control beside a friend: what there is to hand them. Returns whether there was
    /// one.
    pub(super) fn use_friend(&mut self, peer: PeerId) -> bool {
        let near = self.players.get(&peer).and_then(|player| {
            let may = player.is_on_own_feet() && on_foot(player);
            self.friend_near(peer, player).filter(|_| may)
        });
        let (Some(friend), Some(player)) = (near, self.players.get_mut(&peer)) else {
            return false;
        };
        player.panel = Panel::Friend {
            friend,
            said: String::new(),
            page: 0,
        };
        true
    }

    /// Whether the friend a player hands things to is still there.
    pub(super) fn is_by_friend(&self, peer: PeerId, player: &Player) -> bool {
        let Panel::Friend { friend, .. } = player.panel else {
            return false;
        };
        self.friends.are(peer, friend)
            && (self.players.get(&friend))
                .is_some_and(|it| apart(player.place, it.place).0 <= ENDS_BEYOND_M)
    }

    /// What a player carries that can be handed over: each thing, and how it is listed.
    fn handed(&self, player: &Player) -> Vec<(String, String)> {
        let stacks = player.inventory.stacks().iter();
        stacks
            .filter(|stack| stack.item != NOT_GIVEN)
            .map(|stack| {
                let name = self.name_of(&stack.item);
                let line = if stack.count > 1 {
                    format!("{name}, {} of them", stack.count)
                } else {
                    name.to_owned()
                };
                (stack.item.clone(), line)
            })
            .collect()
    }

    /// The lines of what a player can hand a friend.
    pub(super) fn friend_lines(
        &self,
        player: &Player,
        friend: PeerId,
        said: &str,
        page: usize,
    ) -> Vec<String> {
        // Friends know each other, so either has the other's name.
        let name = self.name_of_player(friend);
        let money = money_text(player.inventory.money_cents);
        let mut lines = vec![format!("Hand {name} something. You have {money}.")];
        if !said.is_empty() {
            lines.push(said.to_owned());
        }
        for (line, cents) in (1..).zip(SUMS_CENTS) {
            lines.push(format!("{line} {}", money_text(cents)));
        }
        let things = self.handed(player);
        let listed = things.iter().skip(page * THINGS).take(THINGS);
        let from = SUMS_CENTS.len() + 1;
        lines.extend(
            (from..)
                .zip(listed)
                .map(|(line, (_, it))| format!("{line} {it}")),
        );
        if things.len() > THINGS {
            let pages = things.len().div_ceil(THINGS);
            lines.push(format!("8 More (page {} of {pages})", page + 1));
        }
        lines.push("0 Leave".to_owned());
        lines
    }

    /// The name a player goes by, as their friends have it.
    pub(super) fn name_of_player(&self, peer: PeerId) -> &str {
        let friend = self.friends.of(peer).first();
        friend.map_or("Someone", |(friend, _)| self.friends.name(*friend, peer))
    }

    /// Hands a friend what is on this line of the list.
    pub(super) fn hand_to_friend(
        &mut self,
        peer: PeerId,
        (friend, page): (PeerId, usize),
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let things = self.handed(player);
        let theirs = self.friends.name(peer, friend).to_owned();
        let own = self.friends.name(friend, peer).to_owned();
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let mut next = page;
        let mut given: Option<String> = None;
        let mut said = String::new();
        let mut owed = Vec::new();
        if let Some(cents) = SUMS_CENTS.get(line).copied() {
            let paid = self
                .players
                .get_mut(&peer)
                .is_some_and(|player| player.inventory.pay(cents).is_ok());
            if paid && let Some(other) = self.players.get_mut(&friend) {
                other.inventory.money_cents = other.inventory.money_cents.saturating_add(cents);
                given = Some(money_text(cents));
            } else {
                said = "You do not have that much.".to_owned();
            }
        } else if line == NEXT_PAGE {
            next = if (page + 1) * THINGS < things.len() {
                page + 1
            } else {
                0
            };
        } else {
            let place = page * THINGS + line - SUMS_CENTS.len();
            let Some((item, _)) = things.get(place).filter(|_| line < NEXT_PAGE) else {
                return;
            };
            let name = self.name_of(item).to_owned();
            let is_lent = player.lent(item) >= player.inventory.count(item);
            // What is not theirs stays so in other hands.
            let mut own = player.inventory.clone();
            let took = !is_lent
                && self.players.get_mut(&friend).is_some_and(|other| {
                    let catalogue = &self.town.catalogue;
                    own.hand_over(item, 1, &mut other.inventory, catalogue)
                        .is_ok()
                });
            if took && let Some(player) = self.players.get_mut(&peer) {
                player.inventory = own;
                given = Some(name);
                // What they have paid for goes first, and a shop's is owed for by whoever has it.
                if player.unpaid.count(item) > player.inventory.count(item) {
                    owed = player.unpaid.part_with(item, 1);
                }
            } else if is_lent {
                said = "That is only lent to you.".to_owned();
            } else {
                said = format!("{theirs} cannot carry any more.");
            }
        }
        if let Some(given) = given {
            if let Some(other) = self.players.get_mut(&friend) {
                let words = if owed.is_empty() {
                    format!("{own} hands you this: {given}")
                } else {
                    format!("{own} hands you this, still to be paid for at the counter: {given}")
                };
                other.said = Some((words, until_s));
                for owed in owed {
                    other.unpaid.takes(owed);
                }
            }
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player handed a friend this: {given}"),
            );
            said = format!("{theirs} has it: {given}");
        }
        if let Some(player) = self.players.get_mut(&peer) {
            let left = (things.len()).saturating_sub(1) / THINGS;
            player.panel = Panel::Friend {
                friend,
                said,
                page: next.min(left),
            };
        }
    }
}
