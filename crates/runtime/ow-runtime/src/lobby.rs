//! Who is let into a session, what they are called, and what is said.
//!
//! The server half runs this before its modules on every tick. A
//! client in the same process is a member from the moment it connects.
//! A client across a network must say hello first: it is welcomed, or
//! refused and cut off. Members' talk is passed on to everyone, whoever
//! runs the server can put someone out or keep them out, and the list
//! of members is sent to all whenever it changes.

use crate::play::{InTalk, SaidInTalk};
use crate::voice_relay::{Speaker, VoiceRelay};
use crate::{Eyes, Groups, HouseInvitation, KnownDevices, Lines, Secrets, VoiceRules};
use ow_entity::World;
use ow_port_net::{Delivery, NetEvent, NetPort, PeerId};
use ow_port_telemetry::{Severity, TelemetryPort};
use ow_rules::rule_struct;
use ow_session::{
    About, Across, Ban, BanList, Chat, GroupAsk, Handover, Hello, MessageKind, ModeratorList,
    PLAY_FORMAT_VERSION, Refusal, RefusalReason, Roster, Snapshot, Speech, SpeechAcross,
    StartPlace, Unheard, ViewRules, Welcome, clean_chat, clean_name, message_kind,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The name of a player who gave none.
pub(crate) const DEFAULT_NAME: &str = "Player";
/// What a line that asks something of the server begins with.
const COMMAND_MARK: char = '/';
/// What a line for the speaker's group alone begins with.
const GROUP_MARK: &str = "/g ";
/// What a player is told who asks for something there is not.
const COMMANDS: &str = "You can say /mute, /unmute, /block or /unblock and a NAME, and \
     /g TEXT to your group.";
/// What a moderator is told besides.
const MODERATOR_COMMANDS: &str =
    " You can also say /kick, /ban or /unban and a NAME, and /say TEXT.";
/// What someone is told who asks for what only a moderator may do.
const MODERATORS_ONLY: &str = "Only a moderator can do that.";
/// The span over which talk is counted, in seconds.
const CHAT_WINDOW_S: f64 = 10.0;

rule_struct! {
    /// Who may join a session and how much they may say.
    pub struct LobbyRules under "session" {
        /// The most players a session holds.
        max_players: 32.0,
        /// A player who comes back within this long is put back where
        /// they were, with what they had, in seconds.
        rejoin_seconds: 120.0,
        /// The most lines one player may say in ten seconds.
        chat_lines: 5.0,
        /// Whether only those who come with an invitation may join: 1 for yes,
        /// 0 for no.
        invited_only: 0.0,
        /// How long a mark for one's group stands, in seconds.
        mark_seconds: 180.0,
        /// How many places that they built each player may have up at a time; with 0 only
        /// moderators put any up.
        places_each: 4.0,
        /// How many things of the map each of those may take away and put down, together; with 0
        /// only moderators change the map.
        places_take: 60.0,
    }
}

/// One member of the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The name they go by.
    pub name: String,
    /// The private number their device gave; 0 for none.
    pub token: u64,
    /// Whether another server of the same map sent them here.
    pub handed: bool,
}

/// Who is in the session, kept as a resource of the server's world.
#[derive(Debug, Clone, Default)]
pub struct Members {
    members: BTreeMap<PeerId, Member>,
    left: Vec<(PeerId, Member)>,
}

impl Members {
    /// One member.
    pub fn of(&self, peer: PeerId) -> Option<&Member> {
        self.members.get(&peer)
    }

    /// Every member.
    pub fn iter(&self) -> impl Iterator<Item = (PeerId, &Member)> {
        self.members.iter().map(|(peer, member)| (*peer, member))
    }

    /// How many members there are.
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// Whether nobody is in the session.
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// These members, for tests.
    #[cfg(test)]
    pub(crate) fn of_these(members: impl IntoIterator<Item = (PeerId, Member)>) -> Self {
        Self {
            members: members.into_iter().collect(),
            left: Vec::new(),
        }
    }

    /// The members who left since the last tick.
    pub fn left(&self) -> &[(PeerId, Member)] {
        &self.left
    }
}

/// Something whoever runs the server asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdminRequest {
    /// Put the member of this name out. They may come back.
    Kick(String),
    /// Put the member of this name out and keep them out. Someone who is
    /// not here is kept out by name alone.
    Ban(String),
    /// Let whoever was banned under this name come back.
    Unban(String),
    /// Say something to everyone as the server.
    Say(String),
    /// Make the member of this name a moderator, who may put others out.
    /// Their device must have a number to be known by.
    Appoint(String),
    /// Have whoever was made a moderator under this name be one no more.
    Dismiss(String),
}

/// What whoever runs the server has asked for, put in the server's
/// world as a resource by the host. It is taken on the next tick.
#[derive(Debug, Clone, Default)]
pub struct AdminRequests(pub Vec<AdminRequest>);

/// The players of neighbouring servers that this server shows its own
/// players over an edge, as a resource of the server's world: each
/// one's name, the server they are on, and the entity they are shown
/// as here. Whichever module shows them keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeenAcross(pub Vec<(String, String, ow_session::NetId)>);

/// What the server calls itself, as a resource of its world.
#[derive(Debug, Clone, Default)]
pub struct ServerName(pub String);

/// What the server tells whoever joins about playing here, as a resource
/// of its world. Whichever module runs the game keeps it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Greeting {
    /// Where players start.
    pub start: Option<StartPlace>,
    /// Every rule in force, as the text of a rule file.
    pub rules: String,
}

/// Who may not come in, as a resource of the server's world. The host puts
/// in what it has kept from before, and keeps what it finds changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bans(pub BanList);

/// Who may put others out, as a resource of the server's world. The host
/// puts in what it has kept from before, and keeps what it finds changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Moderators(pub ModeratorList);

/// The key the servers of one map share, as a resource of the server's
/// world. A server with none, or with 0, takes no handovers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ServerKey(pub u64);

/// A handover on its way to a neighbour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingHandover {
    /// What the neighbour calls itself.
    pub to: String,
    /// Where the neighbour is reached.
    pub address: String,
    /// The message to give it, as [`Handover::encode`] wrote it.
    pub bytes: Vec<u8>,
}

/// Players passing between this server and its neighbours, as a
/// resource of the server's world.
///
/// The host takes what is in `outgoing` and gives each message to the
/// neighbour it names, by any means: over a connection to the
/// neighbour's own address, where it is taken like any message that
/// arrives, or straight into the neighbour's `incoming` when both run
/// in one process.
#[derive(Debug, Clone, Default)]
pub struct Handovers {
    /// Handovers the host has yet to carry.
    pub outgoing: Vec<OutgoingHandover>,
    /// Players handed to this server who have yet to be given a place.
    pub incoming: Vec<Handover>,
    /// What this server shows each neighbour of what is near the edge
    /// between them, for the host to carry: the newest for each
    /// neighbour, replaced when it is renewed before it was taken.
    pub across: Vec<OutgoingHandover>,
    /// What each neighbour last showed this server, by the neighbour's
    /// name, and the second of play it arrived.
    pub shown: BTreeMap<String, (f64, Snapshot)>,
    /// The names of the players among what each neighbour last showed,
    /// by the neighbour's name and then by the neighbour's own
    /// identifier for each player.
    pub names: BTreeMap<String, Vec<(ow_session::NetId, String)>>,
    /// Which of what each neighbour last showed are townspeople, cars in
    /// traffic and vehicles left standing, by the neighbour's name.
    pub roaming: BTreeMap<String, BTreeSet<ow_session::NetId>>,
    /// Where each neighbour's players who can see over the edge are, in
    /// Earth-centred metres, by the neighbour's name.
    pub viewers: BTreeMap<String, Vec<ow_math::DVec3>>,
    /// The moment in each neighbour's world when it last showed this
    /// server anything, in seconds since the start of 1970, by the
    /// neighbour's name. The play session takes them as it reads them.
    pub clocks: BTreeMap<String, f64>,
    /// Where each neighbour is reached, by the neighbour's name.
    pub addresses: BTreeMap<String, String>,
    /// Which entity each player a neighbour shows is on this server, by the
    /// neighbour's name and its own identifier for them.
    pub known_as: BTreeMap<(String, ow_session::NetId), ow_session::NetId>,
    /// What players near an edge say aloud, for the host to carry to the
    /// neighbour there. Every message is to be sent, unreliably where the
    /// connection can: one that comes late is of no use.
    pub speech: Vec<OutgoingHandover>,
}

/// Whom each player here does not hear, by the private number of their device,
/// as a resource of the server's world: it goes with them to a neighbour.
#[derive(Debug, Clone, Default)]
pub(crate) struct UnheardHere(pub(crate) BTreeMap<u64, Unheard>);

/// How long a member has been silent when another connection from the same device
/// takes their place, in seconds. Whoever plays is heard from many times a second, so
/// this is a connection that has died without the server being told.
const SILENT_AFTER_S: f64 = 1.0;
/// How long after a neighbour was last heard from it still counts as being
/// there, in seconds.
const NEIGHBOUR_THERE_S: f64 = 1.0;
/// How much farther than a voice carries a neighbour's player may be for the
/// neighbour to be given it, in metres: where they are is a moment old, and
/// the neighbour measures again.
const ACROSS_SLACK_M: f64 = 5.0;
/// The most frames of speech kept for a host that does not carry them.
const SPEECH_WAITING_MOST: usize = 600;
/// The most speakers on neighbouring servers kept to be muted by name.
const HEARD_ACROSS_MOST: usize = 256;

/// Who someone is to those who will not hear them: their device where it
/// has a number, so that another name does not help, or else this
/// connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Who {
    Device(u64),
    Connection(PeerId),
    /// Someone on a neighbouring server whose device has no number, by the
    /// entity they are shown as here.
    Shown(ow_session::NetId),
}

impl Who {
    fn of(peer: PeerId, member: &Member) -> Self {
        if member.token == 0 {
            Self::Connection(peer)
        } else {
            Self::Device(member.token)
        }
    }
}

/// One frame of what someone says aloud, and where they stand.
struct Said {
    by: Speaker,
    who: Who,
    /// Where they are, in metres in the Earth's frame.
    at_m: ow_math::DVec3,
    speech: Speech,
}

/// The server's doorkeeper.
#[derive(Default)]
pub(crate) struct Lobby {
    /// Whom each member does not hear, for as long as the server runs.
    muted: BTreeMap<Who, BTreeSet<Who>>,
    /// Whom each member has blocked: neither hears the other, for as long
    /// as the server runs.
    blocked: BTreeMap<Who, BTreeSet<Who>>,
    /// When each member last spoke, in seconds.
    spoke: BTreeMap<PeerId, VecDeque<f64>>,
    /// When each token last left, in seconds.
    went: BTreeMap<u64, f64>,
    /// When anything last came from each member, in seconds.
    heard: BTreeMap<PeerId, f64>,
    roster_sent: Roster,
    voices: VoiceRelay,
    /// Who has been heard speaking from a neighbouring server, by name, so
    /// that they can be muted and blocked by it: who they are, and when they
    /// were last heard, in seconds.
    heard_across: BTreeMap<String, (Who, f64)>,
    /// Whether whom somebody hears has changed since it was last told.
    unheard_changed: bool,
}

fn send(net: &mut dyn NetPort, telemetry: &mut dyn TelemetryPort, to: PeerId, bytes: Vec<u8>) {
    if let Err(error) = net.send(to, Delivery::ReliableOrdered, bytes) {
        telemetry.log(
            Severity::Warning,
            "lobby",
            &format!("message not sent to peer {}: {error}", to.0),
        );
    }
}

impl Lobby {
    fn refuse(
        net: &mut dyn NetPort,
        telemetry: &mut dyn TelemetryPort,
        peer: PeerId,
        reason: RefusalReason,
        words: String,
    ) {
        telemetry.log(
            Severity::Info,
            "lobby",
            &format!("peer {} was refused: {words}", peer.0),
        );
        send(net, telemetry, peer, Refusal { reason, words }.encode());
        net.disconnect(peer);
    }

    /// What arrived, with the end of each dead connection put before the hello of
    /// whoever comes back from the same device.
    ///
    /// A connection that is lost is often noticed at the player's end long before it is
    /// here, and they would find their own shadow in their place.
    fn let_go_of_the_dead(
        &mut self,
        events: &[NetEvent],
        members: &Members,
        net: &mut dyn NetPort,
        seconds: f64,
    ) -> Vec<NetEvent> {
        for event in events {
            if let NetEvent::Connected(peer) | NetEvent::Message { from: peer, .. } = event {
                self.heard.insert(*peer, seconds);
            }
        }
        self.heard
            .retain(|peer, _| members.members.contains_key(peer));
        let mut sorted = Vec::with_capacity(events.len());
        for event in events {
            if let NetEvent::Message { from, bytes, .. } = event
                && !members.members.contains_key(from)
                && message_kind(bytes) == Some(MessageKind::Hello)
                && let Ok(hello) = Hello::decode(bytes)
                && hello.token != 0
                && hello.play_version == PLAY_FORMAT_VERSION
            {
                let dead = members.members.iter().find(|(peer, member)| {
                    let heard = self.heard.get(peer).copied().unwrap_or(seconds);
                    member.token == hello.token && seconds - heard >= SILENT_AFTER_S
                });
                if let Some((dead, _)) = dead {
                    net.disconnect(*dead);
                    sorted.push(NetEvent::Disconnected(
                        *dead,
                        "came back over another connection".to_owned(),
                    ));
                }
            }
            sorted.push(event.clone());
        }
        sorted
    }

    fn free_name(members: &Members, wanted: &str) -> String {
        let taken = |name: &str| members.members.values().any(|member| member.name == name);
        if !taken(wanted) {
            return wanted.to_owned();
        }
        (2..)
            .map(|number| format!("{wanted} {number}"))
            .find(|name| !taken(name))
            .unwrap_or_else(|| wanted.to_owned())
    }

    fn say_to_all(
        members: &Members,
        net: &mut dyn NetPort,
        telemetry: &mut dyn TelemetryPort,
        chat: &Chat,
    ) {
        let bytes = chat.encode();
        for peer in members.members.keys() {
            send(net, telemetry, *peer, bytes.clone());
        }
    }

    /// Whether one member hears another, going by whom they have muted and
    /// blocked.
    fn hears(&self, to: Who, from: Who) -> bool {
        let listed = |lists: &BTreeMap<Who, BTreeSet<Who>>, by: Who, whom: Who| {
            lists.get(&by).is_some_and(|list| list.contains(&whom))
        };
        !(listed(&self.muted, to, from)
            || listed(&self.blocked, to, from)
            || listed(&self.blocked, from, to))
    }

    /// Takes over whom somebody handed to this server does not hear. What was
    /// known here from an earlier stay is older.
    fn take_unheard(&mut self, token: u64, unheard: &Unheard) {
        let by = Who::Device(token);
        for (lists, tokens) in [
            (&mut self.muted, &unheard.muted),
            (&mut self.blocked, &unheard.blocked),
        ] {
            let list = lists.entry(by).or_default();
            list.retain(|whom| !matches!(whom, Who::Device(_)));
            list.extend(tokens.iter().copied().map(Who::Device));
        }
        self.unheard_changed = true;
    }

    /// Tells the rest of the server whom everyone does not hear.
    fn tell_unheard(&mut self, world: &mut World) {
        if !std::mem::take(&mut self.unheard_changed) {
            return;
        }
        let mut here = UnheardHere::default();
        for (lists, is_block) in [(&self.muted, false), (&self.blocked, true)] {
            for (by, list) in lists {
                let Who::Device(by) = by else { continue };
                let unheard = here.0.entry(*by).or_default();
                let into = if is_block {
                    &mut unheard.blocked
                } else {
                    &mut unheard.muted
                };
                into.extend(list.iter().filter_map(|whom| match whom {
                    Who::Device(token) => Some(*token),
                    _ => None,
                }));
            }
        }
        world.insert_resource(here);
    }

    /// Whether either of two members has blocked the other.
    fn are_apart(&self, members: &Members, one: PeerId, other: PeerId) -> bool {
        let who = |peer: PeerId| members.of(peer).map(|member| Who::of(peer, member));
        let (Some(one), Some(other)) = (who(one), who(other)) else {
            return false;
        };
        let blocks = |by: Who, whom: Who| {
            self.blocked
                .get(&by)
                .is_some_and(|list| list.contains(&whom))
        };
        blocks(one, other) || blocks(other, one)
    }

    /// Passes on what a member says aloud to those near enough to hear it.
    fn carry_voice(
        &mut self,
        members: &Members,
        world: &mut World,
        net: &mut dyn NetPort,
        speaker: PeerId,
        bytes: &[u8],
        seconds: f64,
    ) {
        let rules = world.resource::<VoiceRules>().copied().unwrap_or_default();
        let Some(member) = members.members.get(&speaker) else {
            return;
        };
        if rules.range_m <= 0.0 || !self.voices.take(speaker, seconds) {
            return;
        }
        // Whoever is not standing in the world has nowhere to speak from.
        let Some(eyes) = world.resource::<Eyes>() else {
            return;
        };
        let (Some(from_m), Some(figure)) = (eyes.of(speaker), eyes.figure_of(speaker)) else {
            return;
        };
        let Ok(speech) = Speech::decode(bytes) else {
            return;
        };
        let said = Said {
            by: Speaker::Here(speaker),
            who: Who::of(speaker, member),
            at_m: from_m,
            speech: Speech {
                speaker: figure,
                ..speech
            },
        };
        self.let_hear(members, world, rules, net, &said, seconds);
        self.tell_neighbours(world, rules, said, seconds);
    }

    /// Sends what someone says to every member near enough to hear it.
    fn let_hear(
        &mut self,
        members: &Members,
        world: &World,
        rules: VoiceRules,
        net: &mut dyn NetPort,
        said: &Said,
        seconds: f64,
    ) {
        let Some(eyes) = world.resource::<Eyes>() else {
            return;
        };
        let bytes = said.speech.encode();
        // Only whoever loses things on the way is told them twice.
        let once = Speech {
            again: Vec::new(),
            ..said.speech.clone()
        }
        .encode();
        let lines = world.resource::<Lines>();
        let view_rules = world.resource::<ViewRules>().copied().unwrap_or_default();
        let most = rules.speakers_at_once.max(0.0) as usize;
        for (peer, member) in &members.members {
            let own = Who::of(*peer, member);
            if said.by == Speaker::Here(*peer) || !self.hears(own, said.who) {
                continue;
            }
            let Some(distance_m) = eyes.of(*peer).map(|at| (at - said.at_m).length()) else {
                continue;
            };
            if distance_m <= rules.range_m
                && self.voices.hears(*peer, said.by, distance_m, most, seconds)
            {
                // One lost is one lost: the next is 20 ms behind it.
                let twice = lines
                    .and_then(|lines| lines.of(*peer))
                    .is_some_and(|line| line.is_worth_repeating(seconds, &view_rules));
                let said = if twice { &bytes } else { &once };
                let _ = net.send(*peer, Delivery::Unreliable, said.clone());
            }
        }
    }

    /// Gives what a member says to each neighbour with a player who may be
    /// near enough to hear it.
    fn tell_neighbours(&self, world: &mut World, rules: VoiceRules, said: Said, seconds: f64) {
        let key = world.resource::<ServerKey>().map_or(0, |key| key.0);
        if key == 0 {
            return;
        }
        let name = world
            .resource::<ServerName>()
            .map(|name| name.0.clone())
            .unwrap_or_default();
        let Some(handovers) = world.resource_mut::<Handovers>() else {
            return;
        };
        let reach_m = rules.range_m + ACROSS_SLACK_M;
        let near: Vec<(String, String)> = handovers
            .viewers
            .iter()
            .filter(|(to, viewers)| {
                handovers
                    .shown
                    .get(*to)
                    .is_some_and(|(since, _)| seconds - since <= NEIGHBOUR_THERE_S)
                    && viewers
                        .iter()
                        .any(|at| (*at - said.at_m).length() <= reach_m)
            })
            .filter_map(|(to, _)| Some((to.clone(), handovers.addresses.get(to)?.clone())))
            .collect();
        if near.is_empty() || handovers.speech.len() + near.len() > SPEECH_WAITING_MOST {
            return;
        }
        let blocked = self
            .blocked
            .get(&said.who)
            .into_iter()
            .flatten()
            .filter_map(|who| match who {
                Who::Device(token) => Some(*token),
                _ => None,
            })
            .collect();
        let bytes = SpeechAcross {
            from: name,
            token: match said.who {
                Who::Device(token) => token,
                _ => 0,
            },
            blocked,
            at: said.at_m,
            speech: said.speech,
        }
        .encode(key);
        for (to, address) in near {
            handovers.speech.push(OutgoingHandover {
                to,
                address,
                bytes: bytes.clone(),
            });
        }
    }

    /// Passes on what a player on a neighbouring server says to those here
    /// who are near enough to hear it. The neighbour has already kept it to
    /// the pace of speech.
    fn carry_voice_across(
        &mut self,
        members: &Members,
        world: &World,
        net: &mut dyn NetPort,
        across: SpeechAcross,
        seconds: f64,
    ) {
        let rules = world.resource::<VoiceRules>().copied().unwrap_or_default();
        let Some(handovers) = world.resource::<Handovers>() else {
            return;
        };
        // Whoever is not shown here yet has nobody to be heard from.
        let theirs = across.speech.speaker;
        let Some(figure) = handovers
            .known_as
            .get(&(across.from.clone(), theirs))
            .copied()
        else {
            return;
        };
        let from = if across.token == 0 {
            Who::Shown(figure)
        } else {
            Who::Device(across.token)
        };
        let name = handovers
            .names
            .get(&across.from)
            .and_then(|names| names.iter().find(|(id, _)| *id == theirs));
        if let Some((_, name)) = name {
            self.heard_across
                .insert(name.to_lowercase(), (from, seconds));
            if self.heard_across.len() > HEARD_ACROSS_MOST {
                let oldest = self
                    .heard_across
                    .iter()
                    .min_by(|one, other| one.1.1.total_cmp(&other.1.1))
                    .map(|(name, _)| name.clone());
                if let Some(oldest) = oldest {
                    self.heard_across.remove(&oldest);
                }
            }
        }
        // Not to those the speaker has blocked, nor to the speaker, who may
        // be on their way over.
        let listeners = Members {
            members: members
                .members
                .iter()
                .filter(|(_, member)| {
                    member.token == 0
                        || (member.token != across.token && !across.blocked.contains(&member.token))
                })
                .map(|(peer, member)| (*peer, member.clone()))
                .collect(),
            ..Members::default()
        };
        let said = Said {
            by: Speaker::Across(figure),
            who: from,
            at_m: across.at,
            speech: Speech {
                speaker: figure,
                ..across.speech
            },
        };
        self.let_hear(&listeners, world, rules, net, &said, seconds);
    }

    /// Passes on what a member says to everyone who hears them.
    fn pass_on(
        &self,
        members: &Members,
        net: &mut dyn NetPort,
        telemetry: &mut dyn TelemetryPort,
        speaker: PeerId,
        said: &Chat,
        groups: &Groups,
    ) {
        let Some(from) = members.members.get(&speaker) else {
            return;
        };
        let from = Who::of(speaker, from);
        let bytes = said.encode();
        for (peer, member) in &members.members {
            let is_for_them =
                !said.to_group || *peer == speaker || groups.are_together(speaker, *peer);
            if is_for_them && self.hears(Who::of(*peer, member), from) {
                send(net, telemetry, *peer, bytes.clone());
            }
        }
    }

    /// Does what a member asked of the server in a line beginning with
    /// [`COMMAND_MARK`], and returns the answer, which is theirs alone. What
    /// a moderator asks is added to `asked`, to be done as if whoever runs
    /// the server had asked for it.
    fn command(
        &mut self,
        members: &Members,
        moderators: &ModeratorList,
        asker: PeerId,
        line: &str,
        asked: &mut Vec<AdminRequest>,
    ) -> String {
        let Some(own) = members.members.get(&asker) else {
            return String::new();
        };
        let moderates = moderators.holds(own.token);
        let help = || {
            let more = if moderates { MODERATOR_COMMANDS } else { "" };
            format!("{COMMANDS}{more}")
        };
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let (word, rest) = (word.to_lowercase(), rest.trim());
        let known = [
            "mute", "unmute", "block", "unblock", "kick", "ban", "unban", "say",
        ];
        if rest.is_empty() || !known.contains(&word.as_str()) {
            return help();
        }
        if ["kick", "ban", "unban", "say"].contains(&word.as_str()) && !moderates {
            return MODERATORS_ONLY.to_owned();
        }
        if word == "say" {
            asked.push(AdminRequest::Say(rest.to_owned()));
            return String::new();
        }
        if word == "unban" {
            asked.push(AdminRequest::Unban(rest.to_owned()));
            return format!("Whoever was banned as {rest} may come back.");
        }
        // Names are typed without capitals.
        let found = members
            .members
            .iter()
            .find(|(_, member)| member.name.to_lowercase() == rest.to_lowercase());
        let Some((peer, member)) = found else {
            if word == "ban" {
                asked.push(AdminRequest::Ban(rest.to_owned()));
                return format!("Nobody here is called {rest}. The name is banned.");
            }
            // Someone heard over the edge, on a neighbouring server.
            let across = self
                .heard_across
                .get(&rest.to_lowercase())
                .filter(|_| word != "kick")
                .map(|(who, _)| *who);
            return match across {
                Some(whom) => self.listen_or_not(&word, Who::of(asker, own), whom, rest),
                None => format!("Nobody here is called {rest}."),
            };
        };
        if *peer == asker {
            return "That is you.".to_owned();
        }
        let (by, whom) = (Who::of(asker, own), Who::of(*peer, member));
        let name = &member.name;
        match word.as_str() {
            "mute" | "unmute" | "block" | "unblock" => self.listen_or_not(&word, by, whom, name),
            _ if moderators.holds(member.token) => {
                format!("{name} is a moderator too. Ask whoever runs the server.")
            }
            "kick" => {
                asked.push(AdminRequest::Kick(name.clone()));
                format!("{name} is put out.")
            }
            _ => {
                asked.push(AdminRequest::Ban(name.clone()));
                format!("{name} is banned.")
            }
        }
    }

    /// Mutes, unmutes, blocks or unblocks one player for another, and says
    /// so in words for them.
    fn listen_or_not(&mut self, word: &str, by: Who, whom: Who, name: &str) -> String {
        self.unheard_changed = true;
        match word {
            "mute" => {
                self.muted.entry(by).or_default().insert(whom);
                format!("You no longer hear {name}.")
            }
            "unmute" => {
                self.muted.entry(by).or_default().remove(&whom);
                format!("You hear {name} again.")
            }
            "block" => {
                self.blocked.entry(by).or_default().insert(whom);
                format!("You and {name} no longer hear each other.")
            }
            _ => {
                self.blocked.entry(by).or_default().remove(&whom);
                format!("You no longer block {name}.")
            }
        }
    }

    /// Makes a member a moderator and tells them so.
    fn appoint(
        members: &Members,
        moderators: &mut ModeratorList,
        net: &mut dyn NetPort,
        telemetry: &mut dyn TelemetryPort,
        name: &str,
    ) {
        let found = members
            .members
            .iter()
            .find(|(_, member)| member.name == name);
        let words = match found {
            None => format!("nobody here is called {name}"),
            Some((peer, member)) if moderators.appoint(member.token, &member.name) => {
                let told = Chat {
                    from: String::new(),
                    text: format!("You are a moderator now.{MODERATOR_COMMANDS}"),
                    to_group: false,
                };
                send(net, telemetry, *peer, told.encode());
                format!("{name} is a moderator")
            }
            Some(_) => format!("{name}'s device has no number to know it by again"),
        };
        telemetry.log(Severity::Info, "lobby", &words);
    }

    fn put_out(
        &mut self,
        members: &mut Members,
        groups: &mut Groups,
        net: &mut dyn NetPort,
        telemetry: &mut dyn TelemetryPort,
        name: &str,
        bans: Option<&mut BanList>,
    ) {
        let Some((peer, member)) = members
            .members
            .iter()
            .find(|(_, member)| member.name == name)
            .map(|(peer, member)| (*peer, member.clone()))
        else {
            let mut words = format!("nobody here is called {name}");
            if let (Some(bans), Some(name)) = (bans, clean_name(name)) {
                words.push_str("; the name is banned");
                bans.add(Ban { name, token: 0 });
            }
            telemetry.log(Severity::Info, "lobby", &words);
            return;
        };
        let ban = bans.is_some();
        let (reason, words) = if let Some(bans) = bans {
            bans.add(Ban {
                name: member.name.clone(),
                token: member.token,
            });
            (
                RefusalReason::Banned,
                "You have been banned from this server.",
            )
        } else {
            (
                RefusalReason::Kicked,
                "You have been put out of the session.",
            )
        };
        Self::refuse(net, telemetry, peer, reason, words.to_owned());
        members.members.remove(&peer);
        self.voices.forget(peer);
        // Someone put out is not put back where they were.
        self.went.remove(&member.token);
        groups.exit(peer, member.token, None);
        groups.turn_away(member.token);
        // With no number, so that no place is kept for them.
        members.left.push((
            peer,
            Member {
                name: member.name.clone(),
                token: 0,
                handed: false,
            },
        ));
        let said = Chat {
            from: String::new(),
            text: format!(
                "{} was {}.",
                member.name,
                if ban { "banned" } else { "put out" }
            ),
            to_group: false,
        };
        Self::say_to_all(members, net, telemetry, &said);
    }

    /// One tick of the door: takes what arrived, lets people in and
    /// out, passes talk on and sends the list of members if it changed.
    pub(crate) fn take(
        &mut self,
        events: &[NetEvent],
        world: &mut World,
        net: &mut dyn NetPort,
        telemetry: &mut dyn TelemetryPort,
        seconds: f64,
    ) {
        let rules = world.resource::<LobbyRules>().copied().unwrap_or_default();
        let server_name = world
            .resource::<ServerName>()
            .map(|name| name.0.clone())
            .unwrap_or_default();
        let mut bans = world
            .remove_resource::<Bans>()
            .map(|bans| bans.0)
            .unwrap_or_default();
        let mut moderators = world
            .remove_resource::<Moderators>()
            .map(|moderators| moderators.0)
            .unwrap_or_default();
        // What moderators ask for on this tick.
        let mut by_moderators = Vec::new();
        let greeting = world.resource::<Greeting>().cloned().unwrap_or_default();
        let remote = net.capabilities().remote;
        let mut members = world.resource::<Members>().cloned().unwrap_or_default();
        members.left.clear();
        let mut groups = world.remove_resource::<Groups>().unwrap_or_default();
        if let Some(devices) = world.remove_resource::<KnownDevices>() {
            groups.know(devices);
        }
        let mut secrets = world.remove_resource::<Secrets>().unwrap_or_default();
        let house = world
            .resource::<HouseInvitation>()
            .map(|house| house.0.clone())
            .unwrap_or_default();
        let invited_only = rules.invited_only >= 0.5;

        let events = self.let_go_of_the_dead(events, &members, net, seconds);
        for event in &events {
            match event {
                NetEvent::Connected(peer) if !remote => {
                    let name = Self::free_name(&members, DEFAULT_NAME);
                    members.members.insert(
                        *peer,
                        Member {
                            name,
                            token: 0,
                            handed: false,
                        },
                    );
                }
                NetEvent::Connected(_) => {}
                NetEvent::Disconnected(peer, _) => {
                    self.spoke.remove(peer);
                    self.voices.forget(*peer);
                    if let Some(member) = members.members.remove(peer) {
                        if member.token != 0 {
                            self.went.insert(member.token, seconds);
                        }
                        let until_s = seconds + rules.rejoin_seconds;
                        groups.exit(*peer, member.token, Some(until_s));
                        telemetry.log(
                            Severity::Info,
                            "lobby",
                            &format!("{} left; {} in the session", member.name, members.len()),
                        );
                        members.left.push((*peer, member));
                    }
                }
                NetEvent::Message { from, bytes, .. } => match message_kind(bytes) {
                    Some(MessageKind::Hello) => {
                        let Ok(hello) = Hello::decode(bytes) else {
                            continue;
                        };
                        if let Some(member) = members.members.get(from).cloned() {
                            // Already in: a hello only renames, as from a
                            // client in the same process.
                            if let Some(name) = clean_name(&hello.name)
                                && name != member.name
                            {
                                let mut others = members.clone();
                                others.members.remove(from);
                                let name = Self::free_name(&others, &name);
                                members.members.insert(
                                    *from,
                                    Member {
                                        name,
                                        token: hello.token,
                                        handed: member.handed,
                                    },
                                );
                            }
                            continue;
                        }
                        let Some(wanted) = clean_name(&hello.name) else {
                            Self::refuse(
                                net,
                                telemetry,
                                *from,
                                RefusalReason::BadName,
                                "That name cannot be used.".to_owned(),
                            );
                            continue;
                        };
                        if hello.play_version != PLAY_FORMAT_VERSION {
                            Self::refuse(
                                net,
                                telemetry,
                                *from,
                                RefusalReason::WrongVersion,
                                format!(
                                    "This server speaks version {PLAY_FORMAT_VERSION} and you \
                                     speak version {}. Update to join.",
                                    hello.play_version
                                ),
                            );
                            continue;
                        }
                        if bans.holds(&wanted, hello.token) {
                            Self::refuse(
                                net,
                                telemetry,
                                *from,
                                RefusalReason::Banned,
                                "You are banned from this server.".to_owned(),
                            );
                            continue;
                        }
                        let invited = groups.invited(&hello.invitation, &house);
                        if invited_only && invited.is_none() && !groups.knows(hello.token) {
                            Self::refuse(
                                net,
                                telemetry,
                                *from,
                                RefusalReason::Uninvited,
                                if hello.invitation.is_empty() {
                                    "Only invited players can join this server. Ask a friend \
                                     who plays on it for an invitation."
                                } else {
                                    "This invitation is not good any more. Ask for a new one."
                                }
                                .to_owned(),
                            );
                            continue;
                        }
                        if members.len() as f64 >= rules.max_players {
                            Self::refuse(
                                net,
                                telemetry,
                                *from,
                                RefusalReason::Full,
                                format!("The session is full ({} players).", members.len()),
                            );
                            continue;
                        }
                        let name = Self::free_name(&members, &wanted);
                        let back = hello.token != 0
                            && self
                                .went
                                .remove(&hello.token)
                                .is_some_and(|went| seconds - went <= rules.rejoin_seconds);
                        members.members.insert(
                            *from,
                            Member {
                                name: name.clone(),
                                token: hello.token,
                                handed: hello.handed,
                            },
                        );
                        groups.enter(*from, hello.token, invited, &mut secrets, seconds);
                        // Whoever is to start beside a friend waits over them from the
                        // first, and not over where others start.
                        let beside = groups
                            .beside(*from)
                            .filter(|_| !back)
                            .and_then(|friend| world.resource::<Eyes>()?.of(friend))
                            .map(ow_geo::Geodetic::from_ecef)
                            .map(|place| StartPlace {
                                latitude_rad: place.latitude_rad,
                                longitude_rad: place.longitude_rad,
                                heading_rad: greeting.start.map_or(0.0, |start| start.heading_rad),
                            });
                        telemetry.log(
                            Severity::Info,
                            "lobby",
                            &format!(
                                "{name} {}; {} in the session",
                                if back { "came back" } else { "joined" },
                                members.len()
                            ),
                        );
                        send(
                            net,
                            telemetry,
                            *from,
                            Welcome {
                                name: name.clone(),
                                server_name: server_name.clone(),
                                max_players: rules.max_players.max(0.0) as u32,
                                back,
                                start: beside.or(greeting.start),
                                rules: greeting.rules.clone(),
                            }
                            .encode(),
                        );
                        let said = Chat {
                            from: String::new(),
                            text: format!("{name} {}.", if back { "is back" } else { "joined" }),
                            to_group: false,
                        };
                        Self::say_to_all(&members, net, telemetry, &said);
                    }
                    Some(MessageKind::Ask) => {
                        let about = About {
                            play_version: PLAY_FORMAT_VERSION,
                            name: server_name.clone(),
                            players: members.len() as u32,
                            max_players: rules.max_players.max(0.0) as u32,
                            by_invitation: invited_only,
                        };
                        send(net, telemetry, *from, about.encode());
                    }
                    Some(MessageKind::Handover) => {
                        // From another server, which is nobody's member.
                        let key = world.resource::<ServerKey>().map_or(0, |key| key.0);
                        match Handover::decode(bytes) {
                            Ok((given, mut handover)) if key != 0 && given == key => {
                                let until_s = seconds + rules.rejoin_seconds;
                                self.take_unheard(handover.token, &handover.unheard);
                                groups.expect(handover.token, handover.group.take(), until_s);
                                telemetry.log(
                                    Severity::Info,
                                    "lobby",
                                    &format!("{} is handed over to this server", handover.name),
                                );
                                if world.resource::<Handovers>().is_none() {
                                    world.insert_resource(Handovers::default());
                                }
                                if let Some(handovers) = world.resource_mut::<Handovers>() {
                                    handovers.incoming.push(handover);
                                }
                            }
                            Ok(_) => {
                                telemetry.log(
                                    Severity::Warning,
                                    "lobby",
                                    "a handover without this server's key was not taken",
                                );
                                if !members.members.contains_key(from) {
                                    net.disconnect(*from);
                                }
                            }
                            Err(error) => {
                                telemetry.log(
                                    Severity::Warning,
                                    "lobby",
                                    &format!("a handover was not taken: {error}"),
                                );
                                if !members.members.contains_key(from) {
                                    net.disconnect(*from);
                                }
                            }
                        }
                    }
                    Some(MessageKind::Across) => {
                        let key = world.resource::<ServerKey>().map_or(0, |key| key.0);
                        match Across::decode(bytes) {
                            Ok((given, across)) if key != 0 && given == key => {
                                if world.resource::<Handovers>().is_none() {
                                    world.insert_resource(Handovers::default());
                                }
                                if let Some(handovers) = world.resource_mut::<Handovers>() {
                                    if across.world_seconds.is_finite() {
                                        handovers
                                            .clocks
                                            .insert(across.from.clone(), across.world_seconds);
                                    }
                                    let names = across
                                        .names
                                        .into_iter()
                                        .filter_map(|(id, name)| Some((id, clean_name(&name)?)))
                                        .collect();
                                    handovers.names.insert(across.from.clone(), names);
                                    handovers.roaming.insert(
                                        across.from.clone(),
                                        across.roaming.into_iter().collect(),
                                    );
                                    handovers
                                        .viewers
                                        .insert(across.from.clone(), across.viewers);
                                    handovers.shown.insert(across.from, (seconds, across.shown));
                                }
                            }
                            // Without the key, or unreadable: whoever
                            // sent it is no server of this map.
                            _ => {
                                if !members.members.contains_key(from) {
                                    net.disconnect(*from);
                                }
                            }
                        }
                    }
                    Some(MessageKind::Speech) => {
                        self.carry_voice(&members, world, net, *from, bytes, seconds);
                    }
                    Some(MessageKind::SpeechAcross) => {
                        let key = world.resource::<ServerKey>().map_or(0, |key| key.0);
                        match SpeechAcross::decode(bytes) {
                            Ok((given, across)) if key != 0 && given == key => {
                                self.carry_voice_across(&members, world, net, across, seconds);
                            }
                            _ => {
                                if !members.members.contains_key(from) {
                                    net.disconnect(*from);
                                }
                            }
                        }
                    }
                    Some(MessageKind::GroupAsk) => {
                        let Ok(Some(ask)) = GroupAsk::decode(bytes) else {
                            continue;
                        };
                        if members.of(*from).is_none() {
                            continue;
                        }
                        let answer = groups.ask(
                            *from,
                            ask,
                            &members,
                            &mut secrets,
                            (seconds, rules.mark_seconds.max(0.0)),
                            &|one, other| self.are_apart(&members, one, other),
                        );
                        if let Some(text) = answer {
                            let answer = Chat {
                                from: String::new(),
                                text,
                                to_group: false,
                            };
                            send(net, telemetry, *from, answer.encode());
                        }
                    }
                    Some(MessageKind::Chat) => {
                        let Some(member) = members.members.get(from) else {
                            continue;
                        };
                        let Some(text) = Chat::decode(bytes)
                            .ok()
                            .and_then(|chat| clean_chat(&chat.text))
                        else {
                            continue;
                        };
                        let spoke = self.spoke.entry(*from).or_default();
                        while spoke.front().is_some_and(|at| seconds - at > CHAT_WINDOW_S) {
                            spoke.pop_front();
                        }
                        if spoke.len() as f64 >= rules.chat_lines {
                            // Too much at once: the rest is not passed on.
                            continue;
                        }
                        spoke.push_back(seconds);
                        if let Some(text) = text
                            .strip_prefix(GROUP_MARK)
                            .map(str::trim)
                            .filter(|text| !text.is_empty())
                        {
                            let said = Chat {
                                from: member.name.clone(),
                                text: text.to_owned(),
                                to_group: true,
                            };
                            self.pass_on(&members, net, telemetry, *from, &said, &groups);
                            continue;
                        }
                        if let Some(line) = text.strip_prefix(COMMAND_MARK) {
                            let before = by_moderators.len();
                            let text = self.command(
                                &members,
                                &moderators,
                                *from,
                                line,
                                &mut by_moderators,
                            );
                            for request in by_moderators.iter().skip(before) {
                                telemetry.log(
                                    Severity::Info,
                                    "lobby",
                                    &format!("the moderator {} asked for {request:?}", member.name),
                                );
                            }
                            if !text.is_empty() {
                                let answer = Chat {
                                    from: String::new(),
                                    text,
                                    to_group: false,
                                };
                                send(net, telemetry, *from, answer.encode());
                            }
                            continue;
                        }
                        let is_in_talk = world
                            .resource::<InTalk>()
                            .is_some_and(|talk| talk.0.contains(from));
                        let said = Chat {
                            from: member.name.clone(),
                            text,
                            to_group: false,
                        };
                        if is_in_talk {
                            // It is meant for whoever of the town they talk with: they
                            // alone see what they said.
                            send(net, telemetry, *from, said.encode());
                            if world.resource::<SaidInTalk>().is_none() {
                                world.insert_resource(SaidInTalk::default());
                            }
                            if let Some(typed) = world.resource_mut::<SaidInTalk>() {
                                typed.0.push((*from, said.text));
                            }
                            continue;
                        }
                        self.pass_on(&members, net, telemetry, *from, &said, &groups);
                    }
                    _ => {}
                },
            }
        }

        self.tell_unheard(world);
        let mut asked = world
            .remove_resource::<AdminRequests>()
            .map(|requests| requests.0)
            .unwrap_or_default();
        asked.append(&mut by_moderators);
        for request in asked {
            match request {
                AdminRequest::Kick(name) => {
                    self.put_out(&mut members, &mut groups, net, telemetry, &name, None);
                }
                AdminRequest::Ban(name) => {
                    let bans = Some(&mut bans);
                    self.put_out(&mut members, &mut groups, net, telemetry, &name, bans);
                }
                AdminRequest::Unban(name) => {
                    let words = if bans.lift(&name) > 0 {
                        format!("{name} may come back")
                    } else {
                        format!("nobody is banned under the name {name}")
                    };
                    telemetry.log(Severity::Info, "lobby", &words);
                }
                AdminRequest::Appoint(name) => {
                    Self::appoint(&members, &mut moderators, net, telemetry, &name);
                }
                AdminRequest::Dismiss(name) => {
                    let words = if moderators.dismiss(&name) > 0 {
                        format!("{name} is no longer a moderator")
                    } else {
                        format!("no moderator was appointed under the name {name}")
                    };
                    telemetry.log(Severity::Info, "lobby", &words);
                }
                AdminRequest::Say(text) => {
                    if let Some(text) = clean_chat(&text) {
                        let said = Chat {
                            from: String::new(),
                            text,
                            to_group: false,
                        };
                        Self::say_to_all(&members, net, telemetry, &said);
                    }
                }
            }
        }

        // The list of members, to all of them, when it is not what
        // they were last sent.
        let roster = Roster {
            members: members
                .members
                .iter()
                .map(|(peer, member)| {
                    let figure = world
                        .resource::<Eyes>()
                        .and_then(|eyes| eyes.figure_of(*peer));
                    (member.name.clone(), figure)
                })
                .collect(),
            across: world
                .resource::<SeenAcross>()
                .map(|seen| seen.0.clone())
                .unwrap_or_default(),
        };
        if remote && roster != self.roster_sent {
            let bytes = roster.encode();
            for peer in members.members.keys() {
                send(net, telemetry, *peer, bytes.clone());
            }
            self.roster_sent = roster;
        }
        if remote {
            let blocks = |one, other| self.are_apart(&members, one, other);
            for (peer, news) in groups.news(&members, world.resource::<Eyes>(), seconds, &blocks) {
                send(net, telemetry, peer, news.encode());
            }
        }
        world.insert_resource(groups);
        world.insert_resource(secrets);
        world.insert_resource(members);
        world.insert_resource(Bans(bans));
        world.insert_resource(Moderators(moderators));
    }
}
