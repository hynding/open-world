//! Watching others play without playing.
//!
//! Whoever watches has no body in the world: they are shown what is round another player, and
//! nothing they press does anything. `/watch NAME` takes a player out of the world with their
//! place kept, `/watch` goes on to the next player, and `/play` puts them back. By what
//! `session.watching` says they may watch nobody, those of their own group, or anyone; a
//! moderator may always watch. Nobody is watched who has blocked the one who watches.

use super::door::Door;
use super::{Lobby, LobbyRules, Members};
use ow_port_net::PeerId;
use std::collections::BTreeMap;

/// What a player is told who would watch where nobody may.
const NOT_HERE: &str = "Nobody watches others here.";
/// What somebody is told for whom there is nobody to watch.
const NOBODY: &str = "There is nobody you can watch now. You can watch those of your group. \
                      Say /play to play yourself.";

/// Who watches and does not play, and whom, as a resource of the server's world. Whichever
/// module places the players gives these no place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watchers(pub(crate) BTreeMap<PeerId, Option<PeerId>>);

impl Watchers {
    /// Whether somebody watches instead of playing.
    pub fn has(&self, peer: PeerId) -> bool {
        self.0.contains_key(&peer)
    }

    /// Those who watch one player.
    pub fn of(&self, whom: PeerId) -> impl Iterator<Item = PeerId> + '_ {
        let watching = self.0.iter();
        watching
            .filter(move |(_, watched)| **watched == Some(whom))
            .map(|(peer, _)| *peer)
    }

    /// Everybody who watches, and whom.
    pub fn iter(&self) -> impl Iterator<Item = (PeerId, Option<PeerId>)> + '_ {
        self.0.iter().map(|(peer, whom)| (*peer, *whom))
    }

    /// How many watch.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether nobody does.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl LobbyRules {
    /// Whether anybody may watch at all.
    pub(super) fn has_watchers(&self) -> bool {
        self.watching >= 0.5 && self.watchers >= 1.0
    }
}

/// The next of these after one, going round.
fn after(those: &[PeerId], one: Option<PeerId>) -> Option<PeerId> {
    let next = those.iter().find(|peer| one.is_none_or(|one| **peer > one));
    next.or(those.first()).copied()
}

impl Lobby {
    /// Those whom one member may watch now, in order.
    fn may_be_watched(&self, door: &Door<'_>, by: PeerId) -> Vec<PeerId> {
        let token = door.members.of(by).map_or(0, |member| member.token);
        let moderates = door.moderators.holds(token);
        let is_any = door.rules.watching >= 1.5 || moderates;
        let others = door.members.iter().map(|(peer, _)| peer);
        others
            .filter(|peer| *peer != by && !door.watchers.has(*peer))
            .filter(|peer| is_any || door.groups.are_together(by, *peer))
            .filter(|peer| moderates || !door.groups.hides(*peer))
            .filter(|peer| !self.are_apart(&door.members, by, *peer))
            .collect()
    }

    /// Does what a line about watching asks for, and returns the answer. Nothing when it is not
    /// about that.
    pub(super) fn hear_of_watching(
        &mut self,
        door: &mut Door<'_>,
        from: PeerId,
        line: &str,
    ) -> Option<String> {
        let (word, name) = line.split_once(' ').unwrap_or((line, ""));
        let name = name.trim().to_lowercase();
        match word.to_lowercase().as_str() {
            "watch" => Some(self.watch(door, from, &name)),
            "play" => Some(Self::play_again(door, from)),
            _ => None,
        }
    }

    fn watch(&mut self, door: &mut Door<'_>, from: PeerId, name: &str) -> String {
        let Some(own) = door.members.of(from) else {
            return String::new();
        };
        if !door.rules.has_watchers() && !door.moderators.holds(own.token) {
            return NOT_HERE.to_owned();
        }
        if own.token == 0 {
            // Their place could not be kept.
            return "Your device has no number, so you could not come back to your place."
                .to_owned();
        }
        let before = door.watchers.0.get(&from).copied();
        if before.is_none() && door.watchers.len() as f64 >= door.rules.watchers.max(1.0) {
            return "As many watch already as can.".to_owned();
        }
        let those = self.may_be_watched(door, from);
        let whom = if name.is_empty() {
            after(&those, before.flatten())
        } else {
            let mut found = those.iter().copied();
            let found = found.find(|peer| is_called(&door.members, *peer, name));
            if found.is_none() {
                let there = |(peer, _)| is_called(&door.members, peer, name);
                return if door.members.iter().any(there) {
                    "You cannot watch them. You can watch those of your group.".to_owned()
                } else {
                    format!("Nobody here is called {name}.")
                };
            }
            found
        };
        // Nobody is taken out of play to watch nobody.
        let Some(whom) = whom else {
            return NOBODY.to_owned();
        };
        door.watchers.0.insert(from, Some(whom));
        let name = door.members.of(whom).map_or("", |member| &member.name);
        format!("You watch {name}. Say /watch for the next player and /play to play yourself.")
    }

    fn play_again(door: &mut Door<'_>, from: PeerId) -> String {
        if !door.watchers.has(from) {
            return "You are playing.".to_owned();
        }
        if door.playing() as f64 >= door.rules.max_players {
            return "The session is full. Go on watching until somebody leaves.".to_owned();
        }
        door.watchers.0.remove(&from);
        String::new()
    }

    /// Gives those who watch somebody who has gone, or whom they may not watch any more, the next
    /// one, and tells them.
    pub(super) fn step_watchers(&mut self, door: &mut Door<'_>) {
        let watching: Vec<(PeerId, Option<PeerId>)> = door.watchers.iter().collect();
        for (peer, whom) in watching {
            if door.members.of(peer).is_none() {
                door.watchers.0.remove(&peer);
                continue;
            }
            let those = self.may_be_watched(door, peer);
            if whom.is_some_and(|whom| those.contains(&whom)) {
                continue;
            }
            let next = after(&those, whom);
            if next == whom {
                continue;
            }
            door.watchers.0.insert(peer, next);
            let words = match next.and_then(|next| door.members.of(next)) {
                Some(member) => format!("You watch {} now.", member.name),
                None => NOBODY.to_owned(),
            };
            door.say(peer, words);
        }
    }
}

/// Whether a member goes by a name, which is in small letters.
fn is_called(members: &Members, peer: PeerId, name: &str) -> bool {
    members
        .of(peer)
        .is_some_and(|member| member.name.to_lowercase() == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_one_goes_round() {
        let those = [PeerId(2), PeerId(5), PeerId(9)];
        assert_eq!(after(&those, None), Some(PeerId(2)));
        assert_eq!(after(&those, Some(PeerId(5))), Some(PeerId(9)));
        assert_eq!(after(&those, Some(PeerId(9))), Some(PeerId(2)));
        // One who has gone in between is passed over.
        assert_eq!(after(&those, Some(PeerId(6))), Some(PeerId(9)));
        assert_eq!(after(&[], Some(PeerId(6))), None);
    }
}
