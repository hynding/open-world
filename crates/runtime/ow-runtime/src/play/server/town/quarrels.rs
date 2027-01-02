//! Two people who meet and fall out: they stand before each other and shout by turns, others
//! stop and look on, and now and then it ends with one of them on the ground.
//!
//! A player can step in between them. Whoever is known to them, or asks again, is heard sooner.

use super::buskers::{Music, Stage, StageKind};
use super::onlook::FROM_QUARREL_M;
use super::{Player, REACH_HEIGHT_M, Town, apart, given};
use crate::ServerContext;
use crate::play::server::offered::{PERSON_M, Sight};
use crate::play::server::{Panel, PlayServer};
use ow_agents::{Deed, Quarrel, QuarrelRules, Stance};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, lerp};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;

/// How near somebody has to stand to be startled by a push, in metres.
const GASPS_WITHIN_M: f64 = 14.0;
/// How near the two a player steps in between them, in metres.
const STEPS_IN_M: f64 = 2.6;
/// What a player there is told. While somebody shouts it stands behind what they say, if it is what
/// the use control would do there.
pub(in crate::play::server) const PROMPT: &str = "Press E to step in between them";
/// How far off a player is told what they shout, in metres, and for how long, in seconds.
const HEARD_M: f64 = 16.0;
pub(super) const SHOWN_S: f64 = 3.6;
/// How long they take to come to stand before each other before the first word, in seconds.
const MEETS_S: f64 = 2.0;
/// How long it is before a player who was not listened to can try again, in seconds.
const AGAIN_AFTER_S: f64 = 5.0;
/// How near another quarrel there is none, in metres.
const ONE_WITHIN_M: f64 = 120.0;
/// They talk on for as long as the quarrel says: longer than any takes, in seconds.
const UNTIL_OVER_S: f64 = 600.0;
/// Mixed into the count of looks for who falls out, and into the numbers of what is looked at.
const QUARREL_SALT: u64 = 0x7175_6172 << 32;

/// What there is of it, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QuarrelWatch {
    /// Where the two stand of each quarrel that goes on now.
    pub now: Vec<(Geodetic, Geodetic)>,
    /// How many there have been.
    pub begun: u32,
    /// How many ended with a push.
    pub pushed: u32,
    /// How many a player has calmed.
    pub calmed: u32,
    /// How many times somebody did not listen to a player.
    pub unheard: u32,
}

/// A quarrel that goes on.
struct Row {
    /// The two, the one who began it first.
    who: [u64; 2],
    quarrel: Quarrel,
    /// The middle between them.
    at: Geodetic,
    /// How long it has gone on, in seconds, and how many lines were said.
    for_s: f64,
    lines: usize,
    /// How often somebody has stepped in, and when they may again.
    asked: u32,
    hears_from_s: f64,
}

/// The quarrels near the players.
#[derive(Default)]
pub(in crate::play::server) struct Quarrels {
    pub(in crate::play::server) rules: QuarrelRules,
    now: Vec<Row>,
    looks: u64,
    pub(super) watch: QuarrelWatch,
}

fn middle_of(one: Geodetic, other: Geodetic) -> Geodetic {
    Geodetic::new(
        lerp(one.latitude_rad, other.latitude_rad, 0.5),
        lerp(one.longitude_rad, other.longitude_rad, 0.5),
        lerp(one.height_m, other.height_m, 0.5),
    )
}

impl Town {
    pub(in crate::play::server) fn place_of(&self, id: u64) -> Option<Geodetic> {
        let person = self.people.iter().find(|person| person.id == id)?;
        Some(person.place)
    }

    /// What there is for others to look at.
    pub(super) fn quarrels_to_see(&self) -> impl Iterator<Item = Stage> + '_ {
        let now = self.quarrels.now.iter().filter(|row| row.lines > 0);
        now.map(|row| Stage {
            id: QUARREL_SALT ^ row.who[0],
            at: row.at,
            faces_rad: 0.0,
            kind: StageKind::Sight(FROM_QUARREL_M),
        })
    }

    /// Has two who stand near each other and near a player fall out, now and then. It was last
    /// seen to `dt` seconds ago. Nobody does who is in `busy`.
    pub(super) fn look_for_quarrels(
        &mut self,
        dt: f64,
        busy: &[u64],
        players: &[DVec3],
        ground: &crate::play::GroundTiles,
    ) -> Option<Geodetic> {
        let rules = self.quarrels.rules;
        self.quarrels.looks += 1;
        let mut rng = SeededRng::new(QUARREL_SALT).fork(self.quarrels.looks);
        if rng.next_f64() >= rules.begins(dt) {
            return None;
        }
        let free: Vec<(usize, DVec3)> = (self.people.iter().enumerate())
            .filter(|(_, person)| person.is_free() && !busy.contains(&person.id))
            .map(|(index, person)| (index, person.place.to_ecef()))
            .filter(|(_, at)| {
                let near = |eye: &DVec3| eye.distance(*at) < rules.near_player_m;
                players.iter().any(near)
                    && (self.quarrels.now.iter())
                        .all(|row| row.at.to_ecef().distance(*at) > ONE_WITHIN_M)
            })
            .collect();
        for (number, (one, at)) in free.iter().enumerate() {
            let near = (free[number + 1..].iter())
                .filter(|(_, there)| there.distance(*at) < rules.within_m);
            for (other, _) in near {
                let ids = [*one, *other].map(|index| self.people.get(index).map(|it| it.id));
                let [Some(a), Some(b)] = ids else {
                    continue;
                };
                if self.meet((*one, *other), UNTIL_OVER_S, ground).is_none() {
                    continue;
                }
                let (from, to) = (self.place_of(a)?, self.place_of(b)?);
                let at = middle_of(from, to);
                self.quarrels.now.push(Row {
                    who: [a, b],
                    quarrel: rules.between(a, b, self.today.max(0) as u64),
                    at,
                    for_s: -MEETS_S,
                    lines: 0,
                    asked: 0,
                    hears_from_s: 0.0,
                });
                self.quarrels.watch.begun += 1;
                return Some(at);
            }
        }
        None
    }

    /// Has the two of a quarrel go their own ways.
    fn part(&mut self, who: [u64; 2]) {
        for person in &mut self.people {
            if who.contains(&person.id) && person.chats_with().is_some() {
                person.music = Some(Music::Leaves);
            }
        }
    }
}

impl PlayServer {
    /// Goes on with the quarrels for `dt` seconds.
    pub(super) fn step_quarrels(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let rules = self.town.quarrels.rules;
        let mut going = Vec::new();
        for mut row in std::mem::take(&mut self.town.quarrels.now) {
            let [one, other] = row.who;
            let still = |id: u64, with: u64| {
                let mut people = self.town.people.iter();
                people.any(|person| person.id == id && person.chats_with() == Some(with))
            };
            // Something worse has come between them.
            if !still(one, other) || !still(other, one) {
                self.town.part(row.who);
                continue;
            }
            let (Some(from), Some(to)) = (self.town.place_of(one), self.town.place_of(other))
            else {
                continue;
            };
            row.at = middle_of(from, to);
            row.for_s += dt;
            if row.for_s >= row.quarrel.for_s {
                let is_push = row.quarrel.ends_in_push && self.pushes(one, other);
                self.shout(one, Quarrel::last_line(is_push), NoiseKind::Shout, seconds);
                self.town.part(row.who);
                self.town.quarrels.watch.pushed += u32::from(is_push);
                let how = if is_push { "with a push" } else { "in words" };
                let line = format!("a quarrel ends {how}");
                context.ports.telemetry.log(Severity::Info, "play", &line);
                continue;
            }
            let due = (row.for_s / rules.line_s.max(1.0) + 1.0).floor().max(0.0) as usize;
            if row.for_s >= 0.0 && row.lines < due {
                let (line, is_first) = row.quarrel.line(row.lines);
                row.lines += 1;
                let who = if is_first { one } else { other };
                self.shout(who, line, NoiseKind::Argues, seconds);
            }
            going.push(row);
        }
        self.town.quarrels.now = going;
        let now = &self.town.quarrels.now;
        let places = now.iter().filter_map(|row| {
            let [one, other] = row.who.map(|id| self.town.place_of(id));
            Some((one?, other?))
        });
        self.town.quarrels.watch.now = places.collect();
        context
            .world
            .insert_resource(self.town.quarrels.watch.clone());
    }

    /// Has the one push the other over. Returns whether they went down.
    fn pushes(&mut self, one: u64, other: u64) -> bool {
        let (Some(from), Some(to)) = (self.town.place_of(one), self.town.place_of(other)) else {
            return false;
        };
        let way = LocalFrame::at(from).to_local(to.to_ecef());
        let rules = self.town.conflict;
        let mut people = self.town.people.iter_mut();
        let goes_over = people
            .find(|person| person.id == other)
            .is_some_and(|person| person.is_pushed_over(way.x.atan2(-way.z), &rules));
        if goes_over {
            self.noise.make(NoiseKind::Oof, to.to_ecef(), 0.0);
            self.gasps_at(to, [one, other]);
        }
        goes_over
    }

    /// Has whoever of the others stands nearest to where somebody was knocked down catch their
    /// breath, if anybody is near enough to see it.
    fn gasps_at(&mut self, at: Geodetic, but: [u64; 2]) {
        let people = self.town.people.iter();
        let others = people.filter(|person| !but.contains(&person.id));
        let nearest = others
            .map(|person| (apart(person.place, at).0, person.place))
            .filter(|(away_m, _)| *away_m < GASPS_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, from)) = nearest {
            self.noise.make(NoiseKind::Gasp, from.to_ecef(), 0.0);
        }
    }

    /// Has somebody say something for all near them to hear, in the voice of `kind`.
    fn shout(&mut self, who: u64, line: &str, kind: NoiseKind, seconds: f64) {
        let mut people = self.town.people.iter();
        let Some(person) = people.find(|person| person.id == who) else {
            return;
        };
        let said = format!("{}: {line}", given(&person.identity));
        let at = person.place;
        self.noise.make(kind, at.to_ecef(), 0.0);
        for player in self.players.values_mut() {
            let (away_m, _) = apart(player.place, at);
            // What is said to the player themselves comes first.
            let is_quiet = (player.said.as_ref()).is_none_or(|(_, until_s)| *until_s < seconds);
            if away_m < HEARD_M && is_quiet && player.panel == Panel::Closed {
                player.said = Some((said.clone(), seconds + SHOWN_S));
            }
        }
    }

    /// The quarrel a player stands by.
    fn quarrel_by(&self, player: &Player) -> Option<usize> {
        self.town.quarrels.now.iter().position(|row| {
            let (away_m, up_m) = apart(player.place, row.at);
            row.lines > 0 && away_m < STEPS_IN_M && up_m.abs() < REACH_HEIGHT_M
        })
    }

    /// What a player is told who could step in: nothing for as long as the two do not listen.
    pub(super) fn quarrel_prompt(&self, player: &Player, seconds: f64) -> Option<String> {
        let row = self.town.quarrels.now.get(self.quarrel_by(player)?)?;
        let hears = seconds >= row.hears_from_s;
        Some(if hears {
            PROMPT.to_owned()
        } else {
            String::new()
        })
    }

    /// Whether a player stands by people who quarrel, or by boxes they could take in. Both are at
    /// their feet, while an aircraft is got into from metres away.
    pub(in crate::play::server) fn is_by_quarrel_or_goods(&self, player: &Player) -> bool {
        self.quarrel_by(player).is_some() || self.goods_by(player).is_some()
    }

    /// Who those words are about.
    pub(super) fn quarrel_sight(&self, player: &Player) -> Option<Sight> {
        let row = self.town.quarrels.now.get(self.quarrel_by(player)?)?;
        let (wide_m, high_m, deep_m) = PERSON_M;
        Some(Sight::spot(
            row.at,
            0.0,
            (wide_m * 2.0, high_m, deep_m * 2.5),
        ))
    }

    /// Has a player step in between two who quarrel. Returns whether they stood by any.
    pub(super) fn steps_in(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let Some((index, known)) = self.players.get(&peer).and_then(|player| {
            let index = self.quarrel_by(player)?;
            let row = self.town.quarrels.now.get(index)?;
            let stances = row.who.map(|who| self.stance(player, who));
            let known = match stances {
                [Stance::Wary, _] | [_, Stance::Wary] => -1.0,
                [Stance::Friend, _] | [_, Stance::Friend] => 1.0,
                _ => 0.0,
            };
            Some((index, known))
        }) else {
            return false;
        };
        let rules = self.town.quarrels.rules;
        let Some(row) = self.town.quarrels.now.get_mut(index) else {
            return false;
        };
        if seconds < row.hears_from_s {
            return true;
        }
        let who = row.who;
        // Nobody listens to somebody who has done them harm.
        let listens = known >= 0.0 && rules.listens(who[0], row.asked, known);
        row.asked += 1;
        row.hears_from_s = seconds + AGAIN_AFTER_S;
        let speaks = who[usize::from(!listens)];
        let line = Quarrel::answer(speaks, listens);
        let mut people = self.town.people.iter();
        let name = people.find(|person| person.id == speaks);
        let said = name.map_or_else(String::new, |person| {
            format!("{}: {line}", given(&person.identity))
        });
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, seconds + SHOWN_S));
        }
        if !listens {
            self.town.quarrels.watch.unheard += 1;
            return true;
        }
        self.town.quarrels.now.remove(index);
        self.town.part(who);
        for one in who {
            self.note_deed(peer, one, Deed::Helped);
        }
        self.town.quarrels.watch.calmed += 1;
        let telemetry = &mut context.ports.telemetry;
        telemetry.log(Severity::Info, "play", "a player calms two who quarrel");
        true
    }
}
