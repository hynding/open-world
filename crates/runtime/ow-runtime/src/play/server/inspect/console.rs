//! What the console answers without changing anything.

use super::tell::{middle_of, purpose_words};
use super::tile_of;
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::damage::{Damage, foot_of};
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::{COMMANDS, Command, CommandHelp, Kind, Needs, Subject, help};
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_session::{Appearance, Replicated};

/// How far around somebody things are listed unless they say, in metres.
const NEAR_M: f64 = 60.0;
/// The most things in one list.
const MOST_LISTED: usize = 12;
/// The most lines of names.
const MOST_NAMED: usize = 40;

/// The eight winds, clockwise from north.
const WINDS: [&str; 8] = [
    "north",
    "north-east",
    "east",
    "south-east",
    "south",
    "south-west",
    "west",
    "north-west",
];

/// Something found: what it is, where, and what it is called.
struct Found {
    subject: Subject,
    place: Geodetic,
    name: String,
}

fn explained(it: &CommandHelp) -> String {
    let space = if it.takes.is_empty() { "" } else { " " };
    format!("{}{space}{}: {}", it.word, it.takes, it.says)
}

/// The commands by who may give them, a few lines of words each.
fn all_commands() -> Vec<String> {
    let of = |needs: Needs| {
        let words = COMMANDS.iter().filter(|it| it.needs == needs);
        words.map(|it| it.word).collect::<Vec<_>>().join(", ")
    };
    vec![
        format!("To look: {}", of(Needs::Look)),
        format!("To find: {}", of(Needs::Everything)),
        format!("To change: {}", of(Needs::Change)),
        format!("In a world of your own: {}", of(Needs::OwnWorld)),
        "Type help and a command for what it does".to_owned(),
    ]
}

/// Lines of names with commas between, none too long to read.
fn in_lines(names: impl Iterator<Item = String>) -> Vec<String> {
    const LONG: usize = 90;
    let mut lines: Vec<String> = Vec::new();
    for name in names {
        match lines.last_mut() {
            Some(line) if line.len() + name.len() < LONG => {
                line.push_str(", ");
                line.push_str(&name);
            }
            _ => lines.push(name),
        }
    }
    lines
}

impl PlayServer {
    /// Answers a command that changes nothing.
    pub(super) fn asked(
        &mut self,
        peer: PeerId,
        command: &Command,
        context: &ServerContext<'_>,
    ) -> Vec<String> {
        match command {
            Command::Help(None) => all_commands(),
            Command::Help(Some(word)) => match help(word) {
                Some(it) => vec![explained(it)],
                None => vec![format!("There is no command \"{word}\"")],
            },
            Command::Kinds => {
                let kinds = Kind::ALL.iter().map(|(_, word)| (*word).to_owned());
                in_lines(kinds)
            }
            Command::Leave => {
                if let Some(view) = self.inspect.views.get_mut(&peer) {
                    view.held = None;
                }
                vec!["You look at what is before you again".to_owned()]
            }
            Command::Keep => {
                let seen = self.inspect.views.get(&peer).and_then(|view| view.seen);
                self.take(peer, seen, context)
            }
            Command::Me => self.take(peer, Some(Subject::Player(peer.0)), context),
            Command::Mine => {
                let own = self.players.get(&peer).and_then(|player| {
                    let car = player.driving.and_then(|index| self.cars.get(index));
                    let craft = player.riding.and_then(|index| self.crafts.get(index));
                    car.map(|unit| Subject::Car(unit.net_id.0))
                        .or(craft.map(|unit| Subject::Craft(unit.net_id.0)))
                });
                if own.is_none() {
                    return vec!["You drive and ride nothing just now".to_owned()];
                }
                self.take(peer, own, context)
            }
            Command::Pick(number) => {
                let listed = self.inspect.views.get(&peer).map(|view| &view.listed);
                let picked = listed.and_then(|listed| listed.get(number - 1)).copied();
                if picked.is_none() {
                    return vec!["Nothing of that number was listed".to_owned()];
                }
                self.take(peer, picked, context)
            }
            Command::Count => self.counted(context),
            Command::Ports => {
                let ports = &context.ports;
                vec![
                    format!(
                        "server physics: {}",
                        ports.physics.capabilities().adapter_name
                    ),
                    format!("server network: {}", ports.net.capabilities().adapter_name),
                    format!(
                        "server tiles: {}",
                        ports.geodata.capabilities().adapter_name
                    ),
                    format!("server tasks: {}", ports.task.capabilities().adapter_name),
                ]
            }
            Command::Near(kind, within_m) => {
                let within_m = within_m.unwrap_or(NEAR_M);
                let found = self.around(peer, *kind, within_m, context);
                self.list(peer, found, &format!("Nothing within {within_m:.0} m"))
            }
            Command::Find(name) => {
                let mut found = self.around(peer, None, f64::MAX, context);
                found.retain(|it| it.name.to_lowercase().contains(name.as_str()));
                self.list(
                    peer,
                    found,
                    &format!("Nobody and nothing is called \"{name}\""),
                )
            }
            Command::Rule(name, None) => vec![self.told_of_rule(name)],
            Command::Rules(word) => {
                let rules = self.rules_in_force();
                let named = rules
                    .iter()
                    .filter(|(name, _)| name.contains(word.as_str()));
                let lines: Vec<String> = named
                    .take(MOST_NAMED)
                    .map(|(name, value)| format!("{name} = {value}"))
                    .collect();
                if lines.is_empty() {
                    return vec![format!("No rule has \"{word}\" in its name")];
                }
                lines
            }
            Command::Items(word) => {
                let items = self.town.catalogue.items();
                let named = items.filter(|item| {
                    item.id.contains(word.as_str())
                        || item.name.to_lowercase().contains(word.as_str())
                });
                let lines = in_lines(named.map(|item| item.id.clone()));
                if lines.is_empty() {
                    return vec![format!("No item has \"{word}\" in its name")];
                }
                lines.into_iter().take(MOST_NAMED).collect()
            }
            _ => vec!["That is for the device you play on".to_owned()],
        }
    }

    /// Has a player hold on to a thing.
    fn take(
        &mut self,
        peer: PeerId,
        subject: Option<Subject>,
        context: &ServerContext<'_>,
    ) -> Vec<String> {
        let there = subject.filter(|it| self.place_of_subject(*it, context).is_some());
        let Some(subject) = there else {
            return vec!["There is nothing to hold on to".to_owned()];
        };
        self.inspect.views.entry(peer).or_default().held = Some(subject);
        vec!["You hold on to it. Type leave to let go".to_owned()]
    }

    /// Lists what was found, nearest first, and keeps it to pick from.
    fn list(&mut self, peer: PeerId, mut found: Vec<Found>, nothing: &str) -> Vec<String> {
        let Some(player) = self.players.get(&peer) else {
            return Vec::new();
        };
        let frame = LocalFrame::at(player.place);
        let away = |it: &Found| frame.to_local(it.place.to_ecef());
        found.sort_by(|one, other| {
            let (one, other) = (away(one).length_squared(), away(other).length_squared());
            one.total_cmp(&other)
        });
        let more = found.len().saturating_sub(MOST_LISTED);
        found.truncate(MOST_LISTED);
        let mut lines: Vec<String> = found
            .iter()
            .enumerate()
            .map(|(index, it)| {
                let at = away(it);
                let (away_m, wind) = (at.length(), wind_to(at));
                format!("{}: {}, {away_m:.0} m {wind}", index + 1, it.name)
            })
            .collect();
        if lines.is_empty() {
            return vec![nothing.to_owned()];
        }
        if more > 0 {
            lines.push(format!("and {more} more"));
        }
        lines.push("Type pick and a number to take one".to_owned());
        let view = self.inspect.views.entry(peer).or_default();
        view.listed = found.iter().map(|it| it.subject).collect();
        lines
    }

    /// Everything of a kind, or of all kinds, within so many metres of a player.
    fn around(
        &self,
        peer: PeerId,
        kind: Option<Kind>,
        within_m: f64,
        context: &ServerContext<'_>,
    ) -> Vec<Found> {
        let Some(player) = self.players.get(&peer) else {
            return Vec::new();
        };
        let here = player.place.to_ecef();
        let wants = |it: Kind| kind.is_none_or(|kind| kind == it);
        let mut found: Vec<Found> = Vec::new();
        let mut add = |subject, place: Geodetic, name: String| {
            if place.to_ecef().distance(here) <= within_m {
                found.push(Found {
                    subject,
                    place,
                    name,
                });
            }
        };
        if wants(Kind::Person) {
            for (id, _, place, name) in self.townspeople() {
                add(Subject::Person(id), place, name.to_owned());
            }
        }
        if wants(Kind::Player) {
            let peers: Vec<PeerId> = self.players.keys().copied().collect();
            let mut names = Self::names(context, &peers);
            for (other, it) in self.players.iter().filter(|(other, _)| **other != peer) {
                let name = names.remove(other).unwrap_or_default();
                add(Subject::Player(other.0), it.place, name);
            }
        }
        if wants(Kind::Vehicle) {
            for unit in self.cars.iter().filter(|unit| !unit.gone) {
                let name = super::tell::car_words(unit.kind);
                add(Subject::Car(unit.net_id.0), unit.place, name);
            }
            for car in self.kerb.parked() {
                if let Some(it) = context.world.get::<Replicated>(car.entity()) {
                    add(Subject::Loose(it.id.0), car.place(), car.name());
                }
            }
            for unit in &self.crafts {
                let name = unit.craft.noun().to_owned();
                add(Subject::Craft(unit.net_id.0), unit.place, name);
            }
            for (id, _, place, name) in self.vehicles_in_traffic() {
                add(Subject::Traffic(id), place, format!("{name} in traffic"));
            }
        }
        if wants(Kind::Animal) {
            for (entity, place, name) in self.wildlife.beasts() {
                if let Some(it) = context.world.get::<Replicated>(entity) {
                    add(Subject::Animal(it.id.0), place, format!("a wild {name}"));
                }
            }
            for (id, _, place, name) in self.pets.about() {
                add(Subject::Pet(id), place, format!("{name}, a pet"));
            }
        }
        for tile in self.ground.built_tiles() {
            let at = tile_of(tile.id);
            if wants(Kind::Building) {
                for (index, building) in tile.buildings.iter().enumerate() {
                    if let Some((place, _)) = middle_of(building) {
                        let name = purpose_words(building.purpose).to_owned();
                        add(Subject::Building(at, index as u32), place, name);
                    }
                }
            }
            if wants(Kind::Tree) {
                for (index, tree) in tile.trees.iter().enumerate() {
                    let index = index as u32;
                    let key = Damage::tree_key(index);
                    let is_down = self.damage.book.condition(tile.id, key).is_destroyed();
                    if !tree.is_gone() && !is_down {
                        let place = Geodetic::from_degrees(
                            tree.point.latitude_deg,
                            tree.point.longitude_deg,
                            tree.base_m.into(),
                        );
                        add(
                            Subject::Tree(at, index),
                            place,
                            super::tell::tree_words(tree),
                        );
                    }
                }
            }
        }
        if wants(Kind::Thing) {
            for (tile, worked) in self.ground.built_worked() {
                for post in &worked.posts {
                    let name = post.3.words().to_owned();
                    add(
                        Subject::Fixed(tile_of(tile.id), post.0.index),
                        foot_of(post),
                        name,
                    );
                }
            }
            for prop in &self.props {
                let id = context.world.get::<Replicated>(prop.entity).map(|it| it.id);
                let at = context.world.get::<ow_math::Transform>(prop.entity);
                let look = context.world.get::<Appearance>(prop.entity);
                if let (Some(id), Some(at), Some(look)) = (id, at, look) {
                    let place = Geodetic::from_ecef(at.translation);
                    add(Subject::Loose(id.0), place, super::tell::looks_like(look));
                }
            }
        }
        found
    }

    /// How many of everything there are.
    fn counted(&self, context: &ServerContext<'_>) -> Vec<String> {
        let driven = self.cars.iter().filter(|unit| !unit.gone).count();
        let (mut buildings, mut trees) = (0, 0);
        for tile in self.ground.built_tiles() {
            buildings += tile.buildings.len();
            trees += tile.trees.len();
        }
        vec![
            format!(
                "{} players, {} people of the town, {} officers",
                self.players.len(),
                self.townspeople().count(),
                self.officer_count(),
            ),
            format!(
                "{} vehicles in traffic, {driven} cars, {} parked ones, {} other vehicles",
                self.vehicles_in_traffic().count(),
                self.kerb.parked().count(),
                self.crafts.len()
            ),
            format!(
                "{} wild animals, {} pets, {} loose things",
                self.wildlife.beasts().count(),
                self.pets.about().count(),
                self.props.len() + self.damage.piece_count()
            ),
            format!(
                "{} tiles of town with {buildings} buildings and {trees} trees",
                self.ground.built_tiles().count()
            ),
            format!(
                "{} things shown to players, {} solid bodies",
                context.world.count::<Replicated>(),
                context.ports.physics.body_count()
            ),
        ]
    }
}

/// Which way something is, as the metres east and south to it.
fn wind_to(at: DVec3) -> &'static str {
    let turns = at.x.atan2(-at.z) / std::f64::consts::TAU;
    let index = (turns * WINDS.len() as f64).round() as i64;
    let index = index.rem_euclid(WINDS.len() as i64) as usize;
    WINDS.get(index).copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_winds_are_told_by_where_something_is() {
        assert_eq!(wind_to(DVec3::new(0.0, 0.0, -5.0)), "north");
        assert_eq!(wind_to(DVec3::new(5.0, 0.0, 0.0)), "east");
        assert_eq!(wind_to(DVec3::new(-5.0, 2.0, 5.0)), "south-west");
    }

    #[test]
    fn every_command_is_named_in_the_help() {
        let all = all_commands().join(" ");
        assert!(COMMANDS.iter().all(|it| all.contains(it.word)));
        assert!(all_commands().iter().all(|line| !line.ends_with(": ")));
    }

    #[test]
    fn names_are_put_on_lines_of_a_length_to_read() {
        let lines = in_lines((0..60).map(|number| format!("item-{number}")));
        assert!(lines.len() > 1 && lines.iter().all(|line| line.len() < 100));
    }
}
