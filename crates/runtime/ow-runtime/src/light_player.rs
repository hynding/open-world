//! A player's end of a session without a screen: it says hello, sends controls and takes in
//! what the server says, and holds no map, no sound and no picture.
//!
//! A whole client holds the ground and everything built on it, so a machine has room for a
//! few. Dozens of these fit beside a server, to see what a large group costs it. They keep
//! the same pace and answer the server in the same way as a [`crate::Client`], so the server
//! does for them what it would do for people.

use ow_built::Grove;
use ow_destruction::{DamageBook, DamageChanges};
use ow_math::DVec3;
use ow_port_net::{Delivery, NetEvent, NetPort};
use ow_session::{
    Agreement, Chat, ClientView, GroupAsk, GroupNews, Growing, Hello, Inspection, LineReport,
    MessageKind, PLAY_FORMAT_VERSION, PlayerInput, PlayerStatus, REPORTS_EVERY_S, Refusal, Update,
    Welcome, message_kind,
};
use std::collections::BTreeMap;

/// How often controls are sent, in seconds: as often as a whole client sends them.
const INPUTS_EVERY_S: f64 = crate::client::INPUTS_EVERY_S;
/// How many of the last lines of talk are kept.
const LINES_KEPT: usize = 50;
/// The farthest a player can go between two updates without having been put elsewhere, in
/// metres. What is farther does not count as way gone.
const STEP_MOST_M: f64 = 20.0;

/// The messages that hold all there is to know of one matter, the same for everybody who is in
/// the session: what is broken, who has the shops, which bridges are down, where there is no
/// power or water, the rules in force, the challenges shared. Of young trees only changes are
/// sent, as of what is broken once the whole has been, and they are added up before they are
/// compared.
const SAME_FOR_ALL: &[MessageKind] = &[
    MessageKind::Damage,
    MessageKind::Lets,
    MessageKind::Bridges,
    MessageKind::Supply,
    MessageKind::Growing,
    MessageKind::Laws,
];

/// A number for some bytes, the same for the same ones (FNV-1a).
fn number_of(bytes: &[u8]) -> u64 {
    let start = 0xcbf2_9ce4_8422_2325;
    bytes.iter().fold(start, |sum, byte| {
        (sum ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// What a light player has measured since it was made, or since [`LightPlayer::count_anew`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightMeasures {
    /// How long it has counted for, in seconds.
    pub seconds: f64,
    /// Bytes that came, all messages together and without what the transport adds.
    pub bytes: u64,
    /// Bytes that came by the kind of message.
    pub bytes_by_kind: BTreeMap<String, u64>,
    /// Updates of the world that came.
    pub updates: u64,
    /// The longest time in which no update came, in seconds.
    pub longest_silence_s: f64,
    /// How many ticks the server made, going by what it said.
    pub ticks: u64,
    /// How many ticks it means to make in a second.
    pub tick_hz: f64,
    /// How often this player held what the server said they should, and how often not.
    pub agreement: Agreement,
    /// The way the player's own figure or vehicle went, in metres.
    pub went_m: f64,
    /// The most entities it held at once.
    pub most_held: usize,
}

/// A player without a screen.
pub struct LightPlayer {
    net: Box<dyn NetPort>,
    name: String,
    token: u64,
    view: ClientView,
    status: Option<PlayerStatus>,
    welcome: Option<Welcome>,
    ended: Option<String>,
    said: Vec<Chat>,
    answers: Vec<String>,
    group: GroupNews,
    grove: Grove,
    damage: DamageBook,
    told: BTreeMap<MessageKind, u64>,
    input: PlayerInput,
    input_due_s: f64,
    report_due_s: f64,
    /// Seconds since it was made, and when it was first in the world.
    now_s: f64,
    in_world_s: Option<f64>,
    silent_s: f64,
    first_tick: u64,
    was_at: Option<DVec3>,
    measures: LightMeasures,
}

impl LightPlayer {
    /// A player who will say hello as `name` once `net` has connected. `token` is the number
    /// its device would have.
    pub fn new(net: Box<dyn NetPort>, name: &str, token: u64) -> Self {
        Self {
            net,
            name: name.to_owned(),
            token,
            view: ClientView::new(),
            status: None,
            welcome: None,
            ended: None,
            said: Vec::new(),
            answers: Vec::new(),
            group: GroupNews::default(),
            grove: Grove::default(),
            damage: DamageBook::new(),
            told: BTreeMap::new(),
            input: PlayerInput::default(),
            input_due_s: 0.0,
            report_due_s: 0.0,
            now_s: 0.0,
            in_world_s: None,
            silent_s: 0.0,
            first_tick: 0,
            was_at: None,
            measures: LightMeasures::default(),
        }
    }

    /// The name it goes by.
    pub fn name(&self) -> &str {
        self.welcome
            .as_ref()
            .map_or(&self.name, |welcome| &welcome.name)
    }

    /// The controls it sends from now on. Its count of messages is kept by itself.
    pub fn input_mut(&mut self) -> &mut PlayerInput {
        &mut self.input
    }

    /// What the server last said of this player.
    pub fn status(&self) -> Option<&PlayerStatus> {
        self.status.as_ref()
    }

    /// What it has been told of the world.
    pub fn view(&self) -> &ClientView {
        &self.view
    }

    /// How long after it was made it was first in the world, in seconds.
    pub fn in_world_s(&self) -> Option<f64> {
        self.in_world_s
    }

    /// Why it is no longer in the session, if it is not.
    pub fn ended(&self) -> Option<&str> {
        self.ended.as_deref()
    }

    /// The last things it was told in words.
    pub fn said(&self) -> &[Chat] {
        &self.said
    }

    /// What the server answered to lines for the console and has not been taken yet.
    pub fn take_answers(&mut self) -> Vec<String> {
        std::mem::take(&mut self.answers)
    }

    /// The group it is in, as it was last told.
    pub fn group(&self) -> &GroupNews {
        &self.group
    }

    /// For each matter that is the same for everybody, a number for what this player was told
    /// of it. Two players who have been in the session for a while have the same numbers.
    pub fn told(&self) -> BTreeMap<MessageKind, u64> {
        let mut told = self.told.clone();
        if let Some(number) = told.get_mut(&MessageKind::Damage) {
            *number = number_of(&self.damage.encode());
        }
        told
    }

    /// What it has measured.
    pub fn measures(&self) -> &LightMeasures {
        &self.measures
    }

    /// Begins to measure again from nothing.
    pub fn count_anew(&mut self) {
        self.measures = LightMeasures::default();
        self.first_tick = self.view.newest_tick();
        self.silent_s = 0.0;
    }

    /// Says something to everyone, or asks something of the server with a line that begins
    /// with a stroke.
    pub fn say(&mut self, text: &str) {
        let chat = Chat {
            from: String::new(),
            text: text.to_owned(),
            to_group: false,
        };
        let _ = (self.net).broadcast(Delivery::ReliableOrdered, chat.encode());
    }

    /// Gives the server a line for the console, as somebody does who types one. Only a
    /// moderator's are taken.
    pub fn order(&mut self, line: &str) {
        let line = Inspection::Line(line.to_owned());
        let _ = (self.net).broadcast(Delivery::ReliableOrdered, line.encode());
    }

    /// Asks something about its group.
    pub fn ask_group(&mut self, ask: &GroupAsk) {
        let _ = (self.net).broadcast(Delivery::ReliableOrdered, ask.encode());
    }

    /// Leaves the session.
    pub fn leave(&mut self) {
        for peer in self.net.peers() {
            self.net.disconnect(peer);
        }
    }

    /// Takes in what has come and sends what is due, `elapsed_s` seconds after the last time.
    pub fn frame(&mut self, elapsed_s: f64) {
        self.now_s += elapsed_s;
        self.measures.seconds += elapsed_s;
        self.silent_s += elapsed_s;
        for event in self.net.poll() {
            match event {
                NetEvent::Connected(_) => self.say_hello(),
                NetEvent::Disconnected(_, why) => self.ended = Some(why),
                NetEvent::Message { bytes, .. } => self.take(&bytes),
            }
        }
        if self.view.updates() > 0 {
            let longest = &mut self.measures.longest_silence_s;
            *longest = longest.max(self.silent_s);
        }
        self.view.advance(elapsed_s);
        if self.welcome.is_none() || self.ended.is_some() {
            return;
        }
        self.input_due_s += elapsed_s;
        if self.input_due_s >= INPUTS_EVERY_S {
            self.input_due_s = (self.input_due_s - INPUTS_EVERY_S).min(INPUTS_EVERY_S);
            self.input.sequence = self.input.sequence.wrapping_add(1);
            let _ = (self.net).broadcast(Delivery::Unreliable, self.input.encode());
        }
        self.report_due_s += elapsed_s;
        if self.report_due_s >= REPORTS_EVERY_S && self.view.updates() > 0 {
            self.report_due_s = 0.0;
            let report = LineReport {
                newest_tick: self.view.newest_tick(),
                since_ms: (self.view.since_newest_s() * 1_000.0).min(1e9) as u32,
                updates: self.view.updates(),
                checks: self.view.checks(),
            };
            let _ = (self.net).broadcast(Delivery::Unreliable, report.encode());
        }
    }

    fn say_hello(&mut self) {
        let hello = Hello {
            play_version: PLAY_FORMAT_VERSION,
            name: self.name.clone(),
            token: self.token,
            handed: false,
            invitation: String::new(),
            watches: false,
        };
        let _ = (self.net).broadcast(Delivery::ReliableOrdered, hello.encode());
    }

    fn take(&mut self, bytes: &[u8]) {
        let kind = message_kind(bytes);
        let count = bytes.len() as u64;
        self.measures.bytes += count;
        let name = kind.map_or_else(|| "unknown".to_owned(), |kind| format!("{kind:?}"));
        *self.measures.bytes_by_kind.entry(name).or_default() += count;
        if let Some(kind) = kind.filter(|kind| SAME_FOR_ALL.contains(kind)) {
            self.told.insert(kind, number_of(bytes));
        }
        match kind {
            Some(MessageKind::Damage) => {
                if let Ok(book) = DamageBook::decode(bytes) {
                    self.damage = book;
                }
            }
            Some(MessageKind::DamageChanges) => {
                if let Ok(changes) = DamageChanges::decode(bytes) {
                    self.damage.take_in(&changes);
                }
            }
            Some(MessageKind::Growing) => {
                if let Ok(news) = Growing::decode(bytes) {
                    self.grove.take_over(news.0);
                    let mut all = ow_wire::ByteWriter::new();
                    self.grove.write(&mut all);
                    let number = number_of(&all.into_bytes());
                    self.told.insert(MessageKind::Growing, number);
                }
            }
            Some(MessageKind::Group) => {
                if let Ok(group) = GroupNews::decode(bytes) {
                    self.group = group;
                }
            }
            Some(MessageKind::Inspect) => {
                if let Ok(Inspection::Said(lines)) = Inspection::decode(bytes) {
                    self.answers.extend(lines);
                }
            }
            Some(MessageKind::Update) => {
                if let Ok(update) = Update::decode(bytes) {
                    self.take_update(&update);
                }
            }
            Some(MessageKind::Status) => {
                if let Ok(status) = PlayerStatus::decode(bytes) {
                    if status.activity != ow_session::PlayerActivity::Waiting {
                        self.in_world_s.get_or_insert(self.now_s);
                    }
                    self.status = Some(status);
                }
            }
            Some(MessageKind::Welcome) => self.welcome = Welcome::decode(bytes).ok(),
            Some(MessageKind::Refusal) => {
                if let Ok(refusal) = Refusal::decode(bytes) {
                    self.ended = Some(refusal.words);
                }
            }
            Some(MessageKind::Chat) => {
                if let Ok(chat) = Chat::decode(bytes) {
                    self.said.push(chat);
                    if self.said.len() > LINES_KEPT {
                        self.said.remove(0);
                    }
                }
            }
            _ => {}
        }
    }

    fn take_update(&mut self, update: &Update) {
        self.view.apply(update);
        if self.first_tick == 0 {
            self.first_tick = update.tick;
        }
        let measures = &mut self.measures;
        measures.updates += 1;
        measures.longest_silence_s = measures.longest_silence_s.max(self.silent_s);
        self.silent_s = 0.0;
        measures.ticks = self.view.newest_tick().saturating_sub(self.first_tick);
        measures.tick_hz = self.view.tick_hz();
        measures.agreement = self.view.agreement();
        measures.most_held = measures.most_held.max(self.view.len());
        let own = self.status.as_ref().and_then(|status| status.follow);
        let at = own.and_then(|own| self.view.newest_place(own));
        if let (Some(before), Some(at)) = (self.was_at, at) {
            let step_m = (at - before).length();
            if step_m < STEP_MOST_M {
                measures.went_m += step_m;
            }
        }
        self.was_at = at.or(self.was_at);
    }
}
