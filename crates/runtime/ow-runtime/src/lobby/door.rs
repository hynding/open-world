//! One tick of the door: what arrived is taken by what kind of message it is, what was asked
//! about members is done, and the members are told who is there.

use super::{
    AdminRequest, AdminRequests, Bans, CHAT_WINDOW_S, COMMAND_MARK, DEFAULT_NAME, GROUP_MARK,
    Greeting, Handovers, Lobby, LobbyRules, Member, Members, Moderators, Reports, SafeHere,
    SeenAcross, ServerKey, ServerName, Watchers, send,
};
use crate::groups::BACK_WITHIN_S;
use crate::play::{InTalk, SaidInTalk};
use crate::{Eyes, Groups, HouseInvitation, KeptGroups, KnownDevices, Secrets};
use ow_entity::World;
use ow_port_net::{NetEvent, NetPort, PeerId};
use ow_port_telemetry::{Severity, TelemetryPort};
use ow_session::{
    About, Across, BanList, Chat, GroupAsk, Handover, Hello, MessageKind, ModeratorList,
    PLAY_FORMAT_VERSION, RefusalReason, ReportList, Roster, SafePlaces, SpeechAcross, StartPlace,
    Welcome, clean_chat, clean_name, message_kind,
};

/// What the door holds for one tick: who is in, taken out of the world to be changed, and what
/// it speaks through.
pub(super) struct Door<'a> {
    pub(super) world: &'a mut World,
    net: &'a mut dyn NetPort,
    pub(super) telemetry: &'a mut dyn TelemetryPort,
    /// The time of the session, in seconds.
    pub(super) seconds: f64,
    pub(super) rules: LobbyRules,
    server_name: String,
    pub(super) members: Members,
    pub(super) groups: Groups,
    secrets: Secrets,
    bans: BanList,
    pub(super) moderators: ModeratorList,
    pub(super) reports: ReportList,
    pub(super) watchers: Watchers,
    pub(super) safe: SafePlaces,
    /// What moderators ask for on this tick.
    by_moderators: Vec<AdminRequest>,
}

/// A line that the server itself says.
fn notice(text: String) -> Chat {
    Chat {
        from: String::new(),
        text,
        to_group: false,
    }
}

/// What has come from the other servers of the map and goes to them, which is there from the
/// first such message on.
fn handovers(world: &mut World) -> Option<&mut Handovers> {
    if world.resource::<Handovers>().is_none() {
        world.insert_resource(Handovers::default());
    }
    world.resource_mut::<Handovers>()
}

impl<'a> Door<'a> {
    fn open(
        world: &'a mut World,
        net: &'a mut dyn NetPort,
        telemetry: &'a mut dyn TelemetryPort,
        seconds: f64,
    ) -> Self {
        let mut members = world.resource::<Members>().cloned().unwrap_or_default();
        members.left.clear();
        let mut groups = world.remove_resource::<Groups>().unwrap_or_default();
        if let Some(devices) = world.remove_resource::<KnownDevices>() {
            groups.know(devices);
        }
        if let Some(kept) = world.remove_resource::<KeptGroups>() {
            for (token, group) in kept.0 {
                groups.expect(token, Some(group), seconds + BACK_WITHIN_S);
            }
        }
        Self {
            seconds,
            rules: world.resource::<LobbyRules>().copied().unwrap_or_default(),
            server_name: world
                .resource::<ServerName>()
                .map(|name| name.0.clone())
                .unwrap_or_default(),
            members,
            groups,
            secrets: world.remove_resource::<Secrets>().unwrap_or_default(),
            bans: world
                .remove_resource::<Bans>()
                .map(|bans| bans.0)
                .unwrap_or_default(),
            moderators: world
                .remove_resource::<Moderators>()
                .map(|moderators| moderators.0)
                .unwrap_or_default(),
            reports: world
                .remove_resource::<Reports>()
                .map(|reports| reports.0)
                .unwrap_or_default(),
            safe: world
                .remove_resource::<SafeHere>()
                .map(|safe| safe.0)
                .unwrap_or_default(),
            watchers: world.remove_resource::<Watchers>().unwrap_or_default(),
            by_moderators: Vec::new(),
            world,
            net,
            telemetry,
        }
    }

    /// Puts who is in back into the world.
    fn close(self) {
        self.world.insert_resource(self.groups);
        self.world.insert_resource(self.secrets);
        self.world.insert_resource(self.members);
        self.world.insert_resource(Bans(self.bans));
        self.world.insert_resource(Moderators(self.moderators));
        self.world.insert_resource(Reports(self.reports));
        self.world.insert_resource(self.watchers);
        self.world.insert_resource(SafeHere(self.safe));
    }

    /// How many of the members play.
    pub(super) fn playing(&self) -> usize {
        self.members.len().saturating_sub(self.watchers.len())
    }

    pub(super) fn log(&mut self, severity: Severity, words: &str) {
        self.telemetry.log(severity, "lobby", words);
    }

    fn is_by_invitation(&self) -> bool {
        self.rules.invited_only >= 0.5
    }

    /// Whether what came with `given` came from a server of the same map.
    fn is_key(&self, given: u64) -> bool {
        let key = self.world.resource::<ServerKey>().map_or(0, |key| key.0);
        key != 0 && given == key
    }

    /// Cuts off whoever speaks as a server and is none, unless they are a member.
    fn cut_off(&mut self, from: PeerId) {
        if !self.members.members.contains_key(&from) {
            self.net.disconnect(from);
        }
    }

    fn refuse(&mut self, peer: PeerId, reason: RefusalReason, words: String) {
        Lobby::refuse(self.net, self.telemetry, peer, reason, words);
    }

    pub(super) fn say(&mut self, to: PeerId, text: String) {
        send(self.net, self.telemetry, to, notice(text).encode());
    }

    fn say_to_all(&mut self, text: String) {
        Lobby::say_to_all(&self.members, self.net, self.telemetry, &notice(text));
    }

    /// Why somebody with this hello may not come in, as what they are told. Nothing when they
    /// may.
    fn against(
        &self,
        hello: &Hello,
        name: &str,
        is_invited: bool,
    ) -> Option<(RefusalReason, String)> {
        if hello.play_version != PLAY_FORMAT_VERSION {
            return Some((
                RefusalReason::WrongVersion,
                format!(
                    "This server speaks version {PLAY_FORMAT_VERSION} and you \
                     speak version {}. Update to join.",
                    hello.play_version
                ),
            ));
        }
        if self.bans.holds(name, hello.token) {
            return Some((
                RefusalReason::Banned,
                "You are banned from this server.".to_owned(),
            ));
        }
        if self.is_by_invitation() && !is_invited && !self.groups.knows(hello.token) {
            let words = if hello.invitation.is_empty() {
                "Only invited players can join this server. Ask a friend \
                 who plays on it for an invitation."
            } else {
                "This invitation is not good any more. Ask for a new one."
            };
            return Some((RefusalReason::Uninvited, words.to_owned()));
        }
        if hello.watches {
            let (watching, most) = (self.watchers.len(), self.rules.watchers);
            let is_open = self.rules.has_watchers() || self.moderators.holds(hello.token);
            return if !is_open {
                let words = "Nobody watches others on this server.".to_owned();
                Some((RefusalReason::Full, words))
            } else if watching as f64 >= most.max(1.0) {
                let words = format!("As many watch already as can ({watching}).");
                Some((RefusalReason::Full, words))
            } else {
                None
            };
        }
        (self.playing() as f64 >= self.rules.max_players).then(|| {
            (
                RefusalReason::Full,
                format!("The session is full ({} players).", self.playing()),
            )
        })
    }

    /// Gives a member another name, if it can be used.
    fn rename(&mut self, from: PeerId, member: &Member, hello: &Hello) {
        let Some(name) = clean_name(&hello.name).filter(|name| *name != member.name) else {
            return;
        };
        let mut others = self.members.clone();
        others.members.remove(&from);
        let name = Lobby::free_name(&others, &name);
        self.members.members.insert(
            from,
            Member {
                name,
                token: hello.token,
                handed: member.handed,
            },
        );
    }

    /// Takes a player whom another server of the map sends over.
    fn expect(&mut self, lobby: &mut Lobby, mut handover: Handover) {
        let until_s = self.seconds + self.rules.rejoin_seconds;
        lobby.take_unheard(handover.token, &handover.unheard);
        self.groups
            .expect(handover.token, handover.group.take(), until_s);
        self.log(
            Severity::Info,
            &format!("{} is handed over to this server", handover.name),
        );
        if let Some(handovers) = handovers(self.world) {
            handovers.incoming.push(handover);
        }
    }

    /// Takes what another server of the map shows of its side.
    fn see_across(&mut self, across: Across) {
        let seconds = self.seconds;
        let Some(handovers) = handovers(self.world) else {
            return;
        };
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
        handovers
            .roaming
            .insert(across.from.clone(), across.roaming.into_iter().collect());
        handovers
            .viewers
            .insert(across.from.clone(), across.viewers);
        handovers.shown.insert(across.from, (seconds, across.shown));
    }

    /// Does what one who runs the server or a moderator asked for.
    fn obey(&mut self, lobby: &mut Lobby, request: AdminRequest) {
        match request {
            AdminRequest::Kick(name) => self.put_out(lobby, &name, false),
            AdminRequest::Ban(name) => self.put_out(lobby, &name, true),
            AdminRequest::Unban(name) => {
                let words = if self.bans.lift(&name) > 0 {
                    format!("{name} may come back")
                } else {
                    format!("nobody is banned under the name {name}")
                };
                self.log(Severity::Info, &words);
            }
            AdminRequest::Appoint(name) => {
                let (net, telemetry) = (&mut *self.net, &mut *self.telemetry);
                Lobby::appoint(&self.members, &mut self.moderators, net, telemetry, &name);
            }
            AdminRequest::Dismiss(name) => {
                let words = if self.moderators.dismiss(&name) > 0 {
                    format!("{name} is no longer a moderator")
                } else {
                    format!("no moderator was appointed under the name {name}")
                };
                self.log(Severity::Info, &words);
            }
            AdminRequest::Reports => {
                for line in self.open_reports() {
                    self.log(Severity::Info, &line);
                }
            }
            AdminRequest::Settle(number) => {
                let words = self.settle(&number);
                self.log(Severity::Info, &words);
            }
            AdminRequest::MakeSafe(line) => {
                let words = self.make_safe(&line);
                self.log(Severity::Info, &words);
            }
            AdminRequest::MakeUnsafe(name) => {
                let words = self.make_unsafe(&name);
                self.log(Severity::Info, &words);
            }
            AdminRequest::Say(text) => {
                if let Some(text) = clean_chat(&text) {
                    self.say_to_all(text);
                }
            }
        }
    }

    fn put_out(&mut self, lobby: &mut Lobby, name: &str, is_banned: bool) {
        lobby.put_out(
            &mut self.members,
            &mut self.groups,
            self.net,
            self.telemetry,
            name,
            is_banned.then_some(&mut self.bans),
        );
    }
}

impl Lobby {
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
        let is_remote = net.capabilities().remote;
        let mut door = Door::open(world, net, telemetry, seconds);
        let events = self.let_go_of_the_dead(events, &door.members, door.net, seconds);
        for event in &events {
            match event {
                NetEvent::Connected(peer) if !is_remote => {
                    let name = Self::free_name(&door.members, DEFAULT_NAME);
                    door.members.members.insert(
                        *peer,
                        Member {
                            name,
                            token: 0,
                            handed: false,
                        },
                    );
                }
                NetEvent::Connected(_) => {}
                NetEvent::Disconnected(peer, _) => self.see_off(&mut door, *peer),
                NetEvent::Message { from, bytes, .. } => self.hear(&mut door, *from, bytes),
            }
        }
        self.step_watchers(&mut door);
        self.tell_unheard(door.world);
        let mut asked = door
            .world
            .remove_resource::<AdminRequests>()
            .map(|requests| requests.0)
            .unwrap_or_default();
        asked.append(&mut door.by_moderators);
        for request in asked {
            door.obey(self, request);
        }
        if is_remote {
            self.tell_who_is_in(&mut door);
        }
        door.close();
    }

    /// Notes that a member has gone, and keeps their place for a while.
    fn see_off(&mut self, door: &mut Door<'_>, peer: PeerId) {
        self.spoke.remove(&peer);
        self.voices.forget(peer);
        let Some(member) = door.members.members.remove(&peer) else {
            return;
        };
        if member.token != 0 {
            self.went.insert(member.token, door.seconds);
        }
        door.watchers.0.remove(&peer);
        let eyes = door.world.resource::<Eyes>();
        let at = eyes.and_then(|eyes| eyes.of(peer));
        self.reports
            .left(peer, &member.name, member.token, at, door.seconds);
        let until_s = door.seconds + door.rules.rejoin_seconds;
        door.groups.exit(peer, member.token, Some(until_s));
        let words = format!(
            "{} left; {} in the session",
            member.name,
            door.members.len()
        );
        door.log(Severity::Info, &words);
        door.members.left.push((peer, member));
    }

    /// Takes one message by its kind.
    fn hear(&mut self, door: &mut Door<'_>, from: PeerId, bytes: &[u8]) {
        match message_kind(bytes) {
            Some(MessageKind::Hello) => {
                if let Ok(hello) = Hello::decode(bytes) {
                    self.greet(door, from, &hello);
                }
            }
            Some(MessageKind::Ask) => {
                let about = About {
                    play_version: PLAY_FORMAT_VERSION,
                    name: door.server_name.clone(),
                    players: door.playing() as u32,
                    max_players: door.rules.max_players.max(0.0) as u32,
                    by_invitation: door.is_by_invitation(),
                };
                send(door.net, door.telemetry, from, about.encode());
            }
            // From another server, which is nobody's member.
            Some(MessageKind::Handover) => match Handover::decode(bytes) {
                Ok((given, handover)) if door.is_key(given) => door.expect(self, handover),
                Ok(_) => {
                    door.log(
                        Severity::Warning,
                        "a handover without this server's key was not taken",
                    );
                    door.cut_off(from);
                }
                Err(error) => {
                    let words = format!("a handover was not taken: {error}");
                    door.log(Severity::Warning, &words);
                    door.cut_off(from);
                }
            },
            Some(MessageKind::Across) => match Across::decode(bytes) {
                Ok((given, across)) if door.is_key(given) => door.see_across(across),
                // Without the key, or unreadable: whoever
                // sent it is no server of this map.
                _ => door.cut_off(from),
            },
            Some(MessageKind::Speech) => {
                let seconds = door.seconds;
                self.carry_voice(&door.members, door.world, door.net, from, bytes, seconds);
            }
            Some(MessageKind::SpeechAcross) => match SpeechAcross::decode(bytes) {
                Ok((given, across)) if door.is_key(given) => {
                    let seconds = door.seconds;
                    self.carry_voice_across(&door.members, door.world, door.net, across, seconds);
                }
                _ => door.cut_off(from),
            },
            Some(MessageKind::GroupAsk) => {
                if let Ok(Some(ask)) = GroupAsk::decode(bytes) {
                    self.ask_group(door, from, ask);
                }
            }
            Some(MessageKind::Chat) => {
                let text = Chat::decode(bytes).ok();
                if let Some(text) = text.and_then(|chat| clean_chat(&chat.text)) {
                    self.hear_chat(door, from, text);
                }
            }
            _ => {}
        }
    }

    /// Lets somebody in who says hello, or refuses them.
    fn greet(&mut self, door: &mut Door<'_>, from: PeerId, hello: &Hello) {
        if let Some(member) = door.members.members.get(&from).cloned() {
            // Already in: a hello only renames, as from a
            // client in the same process.
            door.rename(from, &member, hello);
            return;
        }
        let Some(wanted) = clean_name(&hello.name) else {
            let words = "That name cannot be used.".to_owned();
            door.refuse(from, RefusalReason::BadName, words);
            return;
        };
        let house = door
            .world
            .resource::<HouseInvitation>()
            .map(|house| house.0.clone())
            .unwrap_or_default();
        let invited = door.groups.invited(&hello.invitation, &house);
        if let Some((reason, words)) = door.against(hello, &wanted, invited.is_some()) {
            door.refuse(from, reason, words);
            return;
        }
        let (seconds, rules) = (door.seconds, door.rules);
        let name = Self::free_name(&door.members, &wanted);
        let back = hello.token != 0
            && self
                .went
                .remove(&hello.token)
                .is_some_and(|went| seconds - went <= rules.rejoin_seconds);
        door.members.members.insert(
            from,
            Member {
                name: name.clone(),
                token: hello.token,
                handed: hello.handed,
            },
        );
        if hello.watches {
            door.watchers.0.insert(from, None);
        }
        door.groups
            .enter(from, hello.token, invited, &mut door.secrets, seconds);
        let greeting = door
            .world
            .resource::<Greeting>()
            .cloned()
            .unwrap_or_default();
        // Whoever is to start beside a friend waits over them from the
        // first, and not over where others start.
        let beside = door
            .groups
            .beside(from)
            .filter(|_| !back)
            .and_then(|friend| door.world.resource::<Eyes>()?.of(friend))
            .map(ow_geo::Geodetic::from_ecef)
            .map(|place| StartPlace {
                latitude_rad: place.latitude_rad,
                longitude_rad: place.longitude_rad,
                heading_rad: greeting.start.map_or(0.0, |start| start.heading_rad),
            });
        let words = format!(
            "{name} {}; {} in the session",
            if back { "came back" } else { "joined" },
            door.members.len()
        );
        door.log(Severity::Info, &words);
        let welcome = Welcome {
            name: name.clone(),
            server_name: door.server_name.clone(),
            max_players: rules.max_players.max(0.0) as u32,
            back,
            start: beside.or(greeting.start),
            rules: greeting.rules,
        };
        send(door.net, door.telemetry, from, welcome.encode());
        door.say_to_all(format!(
            "{name} {}.",
            match (hello.watches, back) {
                (true, _) => "is here to watch",
                (false, true) => "is back",
                (false, false) => "joined",
            }
        ));
    }

    /// Does what a member asks for with their group.
    fn ask_group(&self, door: &mut Door<'_>, from: PeerId, ask: GroupAsk) {
        if door.members.of(from).is_none() {
            return;
        }
        let members = &door.members;
        let answer = door.groups.ask(
            from,
            ask,
            members,
            &mut door.secrets,
            (door.seconds, door.rules.mark_seconds.max(0.0)),
            &|one, other| self.are_apart(members, one, other),
        );
        if let Some(text) = answer {
            door.say(from, text);
        }
    }

    /// Takes what a member typed: to all, to their group, to somebody of the town, or a
    /// command.
    fn hear_chat(&mut self, door: &mut Door<'_>, from: PeerId, text: String) {
        let Some(member) = door.members.members.get(&from) else {
            return;
        };
        let (name, token) = (member.name.clone(), member.token);
        let seconds = door.seconds;
        let spoke = self.spoke.entry(from).or_default();
        while spoke.front().is_some_and(|at| seconds - at > CHAT_WINDOW_S) {
            spoke.pop_front();
        }
        if spoke.len() as f64 >= door.rules.chat_lines {
            // Too much at once: the rest is not passed on.
            return;
        }
        spoke.push_back(seconds);
        let to_group = text
            .strip_prefix(GROUP_MARK)
            .map(str::trim)
            .filter(|text| !text.is_empty());
        if to_group.is_none()
            && let Some(line) = text.strip_prefix(COMMAND_MARK)
        {
            self.hear_command(door, from, &name, line);
            return;
        }
        let said = Chat {
            from: name,
            text: to_group.unwrap_or(&text).to_owned(),
            to_group: to_group.is_some(),
        };
        let is_in_talk = door
            .world
            .resource::<InTalk>()
            .is_some_and(|talk| talk.0.contains(&from));
        if is_in_talk && !said.to_group {
            // It is meant for whoever of the town they talk with: they
            // alone see what they said.
            send(door.net, door.telemetry, from, said.encode());
            if door.world.resource::<SaidInTalk>().is_none() {
                door.world.insert_resource(SaidInTalk::default());
            }
            if let Some(typed) = door.world.resource_mut::<SaidInTalk>() {
                typed.0.push((from, said.text));
            }
            return;
        }
        self.reports
            .said(&said.from, token, &said.text, said.to_group);
        self.pass_on(
            &door.members,
            door.net,
            door.telemetry,
            from,
            &said,
            &door.groups,
        );
    }

    /// Answers a line that asks something of the server.
    fn hear_command(&mut self, door: &mut Door<'_>, from: PeerId, name: &str, line: &str) {
        let answer = self
            .hear_of_reports(door, from, line)
            .or_else(|| self.hear_of_watching(door, from, line))
            .or_else(|| self.hear_of_safe_places(door, from, line));
        if let Some(text) = answer {
            if !text.is_empty() {
                door.say(from, text);
            }
            return;
        }
        let before = door.by_moderators.len();
        let text = self.command(
            &door.members,
            &door.moderators,
            from,
            line,
            &mut door.by_moderators,
        );
        for request in door.by_moderators.iter().skip(before) {
            door.telemetry.log(
                Severity::Info,
                "lobby",
                &format!("the moderator {name} asked for {request:?}"),
            );
        }
        if !text.is_empty() {
            door.say(from, text);
        }
    }

    /// Sends the list of members to all of them when it is not what they were last sent, and
    /// each group its news.
    fn tell_who_is_in(&mut self, door: &mut Door<'_>) {
        let eyes = door.world.resource::<Eyes>();
        let members = &door.members;
        let roster = Roster {
            members: members
                .members
                .iter()
                .map(|(peer, member)| {
                    let figure = eyes.and_then(|eyes| eyes.figure_of(*peer));
                    (member.name.clone(), figure)
                })
                .collect(),
            across: door
                .world
                .resource::<SeenAcross>()
                .map(|seen| seen.0.clone())
                .unwrap_or_default(),
        };
        if roster != self.roster_sent {
            let bytes = roster.encode();
            for peer in members.members.keys() {
                send(door.net, door.telemetry, *peer, bytes.clone());
            }
            self.roster_sent = roster;
        }
        let blocks = |one, other| self.are_apart(members, one, other);
        for (peer, news) in door.groups.news(members, eyes, door.seconds, &blocks) {
            send(door.net, door.telemetry, peer, news.encode());
        }
    }
}
