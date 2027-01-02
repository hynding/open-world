//! The people a player knows, as their phone lists them: whoever they work with, whoever thinks
//! well of them for something they did, and whoever is wary of them.

use super::super::town::{PER_PAGE, Panel, apart, page_after, page_of, way};
use super::super::{PlayServer, Player};
use super::Page;
use ow_agents::{Stance, identity};
use ow_port_net::PeerId;

/// Regard under this is that of somebody who has only just had a word with the player.
const KNOWS_FROM: f64 = 0.04;
/// How far off somebody is found who is asked where they are, in metres.
const TELLS_WITHIN_M: f64 = 2_000.0;

/// Somebody a player knows.
struct Known {
    id: u64,
    name: String,
    /// Where they stand in the list: who works with the player first, who is wary last.
    rank: u8,
    thinks: f64,
}

/// What the list says of somebody.
fn words(known: &Known) -> String {
    let name = &known.name;
    match known.rank {
        0 => format!("{name}, with you now"),
        1 => format!("{name}, a friend"),
        2 => format!("{name}, knows you"),
        _ => format!("{name}, wary of you"),
    }
}

impl PlayServer {
    /// Everybody a player knows, in the order they are listed.
    fn known_to(&self, peer: PeerId, player: &Player) -> Vec<Known> {
        let with = self.company_of(peer, 0.0).into_iter();
        let with: Vec<u64> = with.map(|companion| companion.id).collect();
        let rules = &self.town.regard;
        let thought = player.regard.all();
        let mut all: Vec<Known> = (with.iter().map(|id| (*id, player.regard.of(*id))))
            .chain(thought.filter(|(id, thinks)| !with.contains(id) && thinks.abs() >= KNOWS_FROM))
            .map(|(id, thinks)| Known {
                id,
                name: (self.missions.name_of(id)).map_or_else(|| identity(id).name, str::to_owned),
                rank: match player.regard.stance(id, rules) {
                    _ if with.contains(&id) => 0,
                    Stance::Friend => 1,
                    Stance::Stranger => 2,
                    Stance::Wary => 3,
                },
                thinks,
            })
            .collect();
        all.sort_by(|a, b| {
            let by_rank = a.rank.cmp(&b.rank);
            let by_regard = b.thinks.abs().total_cmp(&a.thinks.abs());
            by_rank.then(by_regard).then(a.id.cmp(&b.id))
        });
        all
    }

    /// The lines of a page of the list.
    pub(super) fn people_lines(&self, peer: PeerId, player: &Player, page: usize) -> Vec<String> {
        let names: Vec<String> = self.known_to(peer, player).iter().map(words).collect();
        if names.is_empty() {
            return vec![
                "Nobody yet.".to_owned(),
                "Help people, or take on work, and they remember you.".to_owned(),
            ];
        }
        page_of(&names, page)
    }

    /// Acts on a line of it: turns the page, or asks somebody where they are.
    pub(super) fn choose_person(&mut self, peer: PeerId, page: usize, line: usize) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let all = self.known_to(peer, player);
        // Somebody who has something for the player says so at once.
        let rung = all.get(page * PER_PAGE + line).filter(|_| line < PER_PAGE);
        if let Some(index) = rung.and_then(|known| self.would_ring(peer, player, known.id)) {
            self.ring_back(peer, index);
            return;
        }
        let (page, said) = if line == PER_PAGE {
            (page_after(page, all.len()), String::new())
        } else {
            let known = all.get(page * PER_PAGE + line);
            (
                page,
                known.map_or(String::new(), |it| self.says_where(player, it)),
            )
        };
        if let Some(player) = self.players.get_mut(&peer) {
            let page = Page::People(page);
            player.panel = Panel::Phone { page, said };
        }
    }

    /// What somebody says who is rung.
    fn says_where(&self, player: &Player, known: &Known) -> String {
        let name = &known.name;
        if !self.has_signal(player) {
            return super::NO_SIGNAL.to_owned();
        }
        if known.rank > 2 {
            return format!("{name} does not want to talk to you.");
        }
        match self
            .town
            .place_of(self.missions.about_as(known.id))
            .filter(|at| apart(player.place, *at).0 <= TELLS_WITHIN_M)
        {
            Some(at) => {
                let (away_m, to) = way(player.place, at);
                // To the nearest ten metres.
                let away_m = (away_m / 10.0).round().max(1.0) * 10.0;
                format!("{name}: I am about {away_m:.0} m {to} of you.")
            }
            None => format!("{name}: I am not near you now. See you around!"),
        }
    }
}
