//! The client half: it receives snapshots and presents them.

use crate::devices::{
    Alphabet, Aside, Brawl, Device, Devices, InHand, Moment, Rumbler, Shown, Spelling, Steering,
};
use crate::gait::{GroundAsked, GroundFound};
use crate::health::{self, Health};
use crate::narrator::{Narrator, Told};
use crate::play::lead::{CarLead, CraftLead, CraftNews, Going, OwnLead, Seen, Wheels, run_dry};
use crate::play::treads::Treads;
use crate::seats::{DECK_UP_SHARE, aboard, aircraft_body, sits_on};
use crate::settings::{SettingsKeeper, Tilting};
use crate::{ClientPorts, FilesHere, OriginTracker, Presenter, SaveWish, Settings, StoredGame};
use ow_built::Escalator;
use ow_built::{Changes, Grove, Lets};
use ow_destruction::{DamageBook, DamageChanges, DestructionRules};
use ow_geo::LocalFrame;
use ow_math::{DVec3, Quat, Transform, Vec3, hypot};
use ow_nature::NatureRules;
use ow_port_net::{Delivery, NetEvent};
use ow_port_platform::{DevicePort, FilePort, InputEvent, Key, TakenFile, Viewport};
use ow_port_render::CameraDesc;
use ow_port_telemetry::Severity;
use ow_port_ui::PlacedWidget;
use ow_rules::RuleSet;
use ow_session::{
    Appearance, BridgesDown, ChallengeNews, Chat, ClientView, GroupAsk, GroupNews, Growing, Guise,
    GuiseAsk, Hello, Inspection, LineReport, MessageKind, ModShown, Modded, MoveTo, NetId,
    PLAY_FORMAT_VERSION, PlayerActivity, PlayerInput, PlayerStatus, PutUp, REPORTS_EVERY_S,
    Refusal, ReplicatedEntity, Roster, ShopLets, Snapshot, Speech, StandIn, SupplyNews, Update,
    Wanted, Welcome, WorldLaws, message_kind,
};
use ow_sound::{Noise, Noises};
use ow_speed::{Measured, Recent};
use ow_vehicles::{CarKind, CarRules, HitchRules, Hung};
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// Where the number begins that a player's first look follows from.
const LOOKS_SALT: u64 = 0xcbf2_9ce4_8422_2325;
/// What a player is told whose device does not say how it is tilted.
const TILT_REFUSED: &str = "This device does not say how it is tilted, so tilting is off";
/// How many statuses are kept to be put together with the updates of their ticks.
const STATUSES_KEPT: usize = 8;
/// How many lines of talk a client keeps.
const CHAT_KEPT: usize = 50;
/// How near the eye is to the middle of what the player is in when they look out of it, in metres.
const WITHIN_VEHICLE_M: f64 = 1.3;
/// The most sounds of mods that are begun in one frame.
const MOST_MOD_SOUNDS: usize = 16;

/// The most one frame counts towards how long nothing has been heard, in seconds:
/// a window that was hidden for an hour has not listened for an hour.
const FRAME_COUNTS_S: f64 = 0.25;

/// What stands for the invitation in [`SessionNews::way_in`].
pub const INVITATION_GAP: &str = "{invitation}";

/// What a client knows of the session it is in, beyond the world.
#[derive(Debug, Clone, Default)]
pub struct SessionNews {
    /// The server's welcome, once it has come.
    pub welcome: Option<Welcome>,
    /// The server's refusal, if it refused this client or put it out.
    pub refusal: Option<Refusal>,
    /// Why the connection ended, once it has.
    pub ended: Option<String>,
    /// How the line to the server does, once somebody plays over one.
    pub line: LineNews,
    /// Whether the host brings the player back when the connection is lost, so
    /// that they wait rather than start again.
    pub comes_back: bool,
    /// Who is in the session.
    pub roster: Roster,
    /// Who the player is together with, and the invitation to them.
    pub group: GroupNews,
    /// What a friend needs to come to this server, with [`INVITATION_GAP`] where the
    /// invitation goes, as the host gave it. Empty when it gave none.
    pub way_in: String,
    /// The last things said, oldest first.
    pub chat: Vec<Chat>,
    /// How many things have been said in all: it goes up with each.
    pub chat_count: u64,
    /// The trees that are not as the map has them, and how often that has changed.
    pub grove: Arc<Grove>,
    /// See `grove`.
    pub grove_count: u64,
    /// Another server of the same map that has this player now. The
    /// host connects to it and calls [`Client::move_to_server`].
    pub move_to: Option<MoveTo>,
    /// The last thing the host had to tell the player, such as that the
    /// game was saved.
    pub notice: String,
    /// How many such things there have been: it goes up with each.
    pub notice_count: u64,
    /// The servers there are to choose from, a line each and numbered from
    /// 1, while the player is in none. Empty when there is nothing to
    /// choose.
    pub board: Vec<String>,
    /// How the escalators there go, by the server's rules.
    pub escalators: ow_assembly::EscalatorRules,
    /// The challenges that players share on the server.
    pub challenges: Vec<ow_session::SharedChallenge>,
    /// The mods of the server's world.
    pub mods: ModsHere,
    /// What the server's world itself is like: its gravity, its air and the rest.
    pub nature: NatureRules,
    /// How the water runs by its beaches, and how its tide goes.
    pub sea: SeaLaws,
    /// Which quarters are without power or water.
    pub supply: SupplyNews,
}

/// What a client has to know of a world's sea to show its currents as they are.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SeaLaws {
    /// The rip currents.
    pub rips: ow_ocean::RipRules,
    /// The current of the tide.
    pub stream: ow_ocean::StreamRules,
    /// The tide.
    pub tide: ow_ocean::TideRules,
    /// The way the breakers run.
    pub surf: ow_ocean::SurfRules,
}

/// A sound that a mod's script has played once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModSound {
    /// The number of its file.
    pub file: u32,
    /// The number of the place it comes from, or `None` for one that is heard
    /// as if at the ear.
    pub place: Option<u32>,
    /// How far off it is heard, in metres.
    pub within_m: f32,
}

/// The mods of a server's world, as it told of them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModsHere {
    /// The mods, in the order they are laid over the world.
    pub mods: Vec<ModShown>,
    /// How many times the server has said which there are, or a new server
    /// has been joined: it goes up with each.
    pub count: u64,
    /// How high the feet of their places are that are known, by number
    /// through all of them, in metres above the ellipsoid.
    pub feet: BTreeMap<u32, f64>,
    /// The files they bring, as far as they have come.
    pub files: FilesHere,
    /// The places that players have put up while the world runs, by their
    /// numbers.
    pub up: BTreeMap<u32, PlaceUp>,
    /// How many times anything of `up` has become known: it goes up with
    /// each, and with news of who has the shops.
    pub up_count: u64,
    /// Who has the shops of the town today; `None` where they are as the map has them.
    pub lets: Option<Arc<Lets>>,
    /// The parts of bridges that are down.
    pub bridges_down: Vec<ow_built::BridgePart>,
}

/// A place that a player put up, as the server told of it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceUp {
    /// The place.
    pub put: PutUp,
    /// How high the feet of its things are that are known, by number, in
    /// metres above the ellipsoid.
    pub feet: BTreeMap<u32, f64>,
    /// What [`ModsHere::up_count`] was when the server told of it.
    pub since: u64,
}

/// A character that a mod of the world brings, for players to be.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct CharacterHere {
    /// What it is known by from one world to another: its mod and its name.
    pub(crate) key: String,
    /// What players read.
    pub(crate) shown: String,
    /// The number of its file.
    pub(crate) file: u32,
}

impl ModsHere {
    /// The characters there are, in the order that their numbers in guises count.
    pub(crate) fn characters(&self) -> impl Iterator<Item = CharacterHere> {
        let of_mod = |(number, it): (usize, &'_ ModShown)| {
            let things = &it.things;
            let here = things.characters.iter().map(|character| {
                let mut notes = things.files.iter();
                let file = notes.position(|note| note.name == character.file);
                let file = file.and_then(|file| self.files.number(number, file));
                CharacterHere {
                    key: format!("{}/{}", it.id, character.name),
                    shown: format!("{} ({})", character.shown_name(), it.title),
                    file: file.unwrap_or(u32::MAX),
                }
            });
            here.collect::<Vec<_>>()
        };
        let all: Vec<CharacterHere> = self.mods.iter().enumerate().flat_map(of_mod).collect();
        all.into_iter().take(usize::from(u8::MAX))
    }

    /// What the mods and the places that are up change of the map, in the order the server has
    /// them in.
    pub fn map_changes(&self) -> Changes {
        let up = self.up.values().map(|up| &up.put.shown.things);
        let mut changes = Changes::of_all(
            self.mods
                .iter()
                .map(|it| &it.things)
                .chain(up)
                .map(|it| &it.map),
        );
        changes.lets.clone_from(&self.lets);
        changes.down.clone_from(&self.bridges_down);
        changes
    }

    /// Takes in who has the shops from now on.
    fn let_shops(&mut self, told: ShopLets) {
        self.up_count += 1;
        self.lets = told.lets.map(Arc::new);
    }

    /// Takes in which parts of bridges are down from now on.
    fn let_fall(&mut self, told: BridgesDown) {
        if self.bridges_down != told.down {
            self.up_count += 1;
            self.bridges_down = told.down;
        }
    }

    fn replace(&mut self, mods: Vec<ModShown>) {
        self.files.turn_to(&mods);
        self.mods = mods;
        self.feet.clear();
        self.count += 1;
    }

    /// Takes in what the server says of places that players put up.
    fn put_up(&mut self, put: PutUp) {
        self.up_count += 1;
        let up = PlaceUp {
            feet: BTreeMap::new(),
            since: self.up_count,
            put,
        };
        self.up.insert(up.put.number, up);
    }

    fn take_down(&mut self, number: u32) {
        self.up_count += 1;
        self.up.remove(&number);
    }

    fn know_feet(&mut self, number: u32, feet: Vec<(u32, f64)>) {
        if let Some(up) = self.up.get_mut(&number) {
            self.up_count += 1;
            up.feet.extend(feet);
        }
    }
}

impl SessionNews {
    /// Whether the connection was lost and is being made again.
    pub fn is_coming_back(&self) -> bool {
        self.comes_back
            && self.refusal.is_none()
            && (self.lost().is_some() || self.welcome.is_none())
    }

    /// Why the connection was lost, if it was. A server closes the connection of a
    /// player whom another server has taken over, and that is no loss while the host
    /// has yet to follow: a slow frame can bring the word to move and the close at once.
    pub fn lost(&self) -> Option<&String> {
        self.ended.as_ref().filter(|_| self.move_to.is_none())
    }

    /// What the player is to know of a session that has ended or is being
    /// entered again, or nothing while all is well.
    pub fn standing(&self) -> String {
        match (&self.refusal, self.lost()) {
            (Some(refusal), _) => refusal.words.clone(),
            (None, _) if self.is_coming_back() => {
                "The connection to the server was lost. Trying to join again...".to_owned()
            }
            (None, Some(why)) => format!("The connection to the server ended: {why}."),
            (None, None) if self.line.silent_s > SILENT_TOLD_S => {
                "Nothing arrives from the server. Waiting for the connection...".to_owned()
            }
            (None, None) if self.line.is_told => {
                "The connection is poor. Other people are shown a little late.".to_owned()
            }
            (None, None) => String::new(),
        }
    }

    /// Whether all there is to say about the connection is that it is slow, which can wait
    /// until there is room for it.
    pub(crate) fn is_only_slow(&self) -> bool {
        self.refusal.is_none()
            && self.lost().is_none()
            && !self.is_coming_back()
            && self.line.silent_s <= SILENT_TOLD_S
    }
}

/// How long nothing has to arrive before the player is told, in seconds.
const SILENT_TOLD_S: f64 = 2.0;
/// How much of a frame's time the world drawn may go on by in it, as shares of
/// one, and still seem to move evenly.
const EVEN: (f64, f64) = (0.2, 2.0);
/// The world is shown this late over a poor line, in seconds, and no more than
/// this over one that is good again.
const POOR_S: (f64, f64) = (0.45, 0.3);
/// How long a line has to be poor before the player is told, for how long they
/// are, and how long it has to be good before they are told anew, in seconds.
const POOR_FOR_S: f64 = 3.0;
const POOR_TOLD_FOR_S: f64 = 6.0;
const GOOD_FOR_S: f64 = 30.0;

/// The least time between two messages with the player's controls, in seconds:
/// a little under a tick of the usual server.
pub(crate) const INPUTS_EVERY_S: f64 = 1.0 / 62.0;

/// When controls were last sent over a line.
#[derive(Debug, Clone, Copy, Default)]
struct InputPace {
    /// The time that has passed beyond what was sent for, in seconds.
    due_s: f64,
    /// How far the player looked round in controls not sent, in radians.
    looked_rad: f32,
}

/// How the line to the server does, for the player to be told of it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LineNews {
    /// How long nothing has arrived, in seconds.
    pub silent_s: f64,
    /// Whether the player is being told that the line is poor.
    pub is_told: bool,
    /// How late the world is shown, in seconds.
    pub late_s: f64,
    /// How many frames the world has been drawn in, and in how many of them it
    /// stood still or went far too fast.
    pub frames: (u64, u64),
    /// How long ago the line became poor, and how long it has been good since, in
    /// seconds.
    poor_s: f64,
    good_s: f64,
}

impl LineNews {
    /// Takes in how far the time drawn went on in a frame, and how long that frame
    /// was, both in seconds.
    fn drew(&mut self, went_s: f64, frame_s: f64) {
        if frame_s > 0.0 {
            self.frames.0 += 1;
            self.frames.1 += u64::from(!(EVEN.0..=EVEN.1).contains(&(went_s / frame_s)));
        }
    }

    /// Takes in how long nothing has arrived and how late the world is shown, both
    /// in seconds, `seconds` after the last time.
    fn hear(&mut self, silent_s: f64, late_s: f64, seconds: f64) {
        self.silent_s = silent_s;
        self.late_s = late_s;
        if late_s > POOR_S.0 || (self.poor_s > 0.0 && late_s > POOR_S.1) {
            self.poor_s += seconds;
            self.good_s = 0.0;
        } else if self.poor_s > 0.0 {
            self.good_s += seconds;
            // It has been told, or is no longer worth telling.
            if self.good_s > GOOD_FOR_S || self.poor_s < POOR_FOR_S {
                self.poor_s = 0.0;
            } else {
                self.poor_s += seconds;
            }
        }
        self.is_told = (POOR_FOR_S..POOR_FOR_S + POOR_TOLD_FOR_S).contains(&self.poor_s);
    }
}

/// What a client module can reach during a frame.
pub struct ClientContext<'a> {
    /// The client's adapters.
    pub ports: &'a mut ClientPorts,
    /// The most recent snapshot received from the server.
    pub snapshot: &'a Snapshot,
    /// What the server last said about this player, once it has said anything.
    pub status: Option<&'a PlayerStatus>,
    /// Everything the server has said is not as built, and how many times
    /// it has said so: the count goes up with each new record.
    pub damage: (&'a DamageBook, u64),
    /// The session beyond the world: the welcome, who is here and talk.
    pub session: &'a SessionNews,
    /// What was heard said since the previous frame, as it came.
    pub speech: &'a [Speech],
    /// What the scripts of mods had played since the previous frame.
    pub(crate) mod_sounds: &'a [ModSound],
    /// What the server said about challenges since the previous frame.
    pub(crate) challenge_news: &'a [ChallengeNews],
    /// What the server told of what the player looks at and typed since the last frame.
    pub(crate) inspect_news: &'a [Inspection],
    /// What the server said about places since the previous frame.
    pub(crate) place_news: &'a [String],
    /// What the server said was heard since the previous frame.
    pub noises: &'a [Noise],
    /// Input since the previous frame, in the order it happened.
    /// What gamepads and touch screens do is among it as the keys it
    /// stands for.
    pub input: &'a [InputEvent],
    /// What sticks and drags ask for, beside the keys.
    pub steering: Steering,
    /// What to draw over the scene for a touch screen.
    pub on_screen: &'a [PlacedWidget],
    /// What the player last used to play.
    pub device: Device,
    devices: &'a Devices,
    /// What the player has chosen for themselves. What a module changes is
    /// kept.
    pub settings: &'a mut Settings,
    /// How the player looks, chosen or not.
    pub(crate) own_look: Guise,
    /// What the player was told lately, the oldest first: offers, news and what others
    /// wrote.
    pub told: std::sync::Arc<std::collections::VecDeque<String>>,
    /// The line a gamepad is at in the list last given to
    /// [`ClientContext::show_list`], counted from 0.
    pub at_line: Option<usize>,
    /// The size of the drawing area.
    pub viewport: Viewport,
    /// Seconds of play since the previous frame: fewer than real ones where the player
    /// slowed a world of their own down.
    pub elapsed_seconds: f64,
    /// Real seconds since the previous frame.
    pub real_seconds: f64,
    origin: &'a mut OriginTracker,
    input_pace: &'a mut InputPace,
    lead: &'a mut OwnLead,
    car_lead: &'a mut CarLead,
    craft_lead: &'a mut CraftLead,
    breaking: &'a DestructionRules,
    seen_tick: u64,
    view: &'a ow_session::ClientView,
    exit_requested: &'a mut bool,
    save_wish: &'a mut Option<SaveWish>,
    saved_games: &'a [StoredGame],
    server_chosen: &'a mut Option<usize>,
    door: &'a mut Door,
    aside: &'a mut Aside,
    runs_store: &'a mut Option<Box<dyn ow_port_storage::StoragePort>>,
    album_store: &'a mut Option<Box<dyn ow_port_storage::StoragePort>>,
    /// The time the waves of another moment that is drawn were drawn at, in seconds.
    film_sea_s: Option<f64>,
    /// Whether the world waited for the player in this frame.
    waited: bool,
    files: &'a mut Option<Box<dyn FilePort>>,
    /// Whether the server is in this process, and waits when asked to.
    can_wait: bool,
    pub(crate) health: &'a mut Health,
    /// For how many ticks a world that stands still goes on.
    steps: &'a mut u32,
}

/// The way between looking at the world from outside and playing in it, as the host
/// of a client that can do both keeps it.
#[derive(Debug, Default)]
struct Door {
    stands: DoorStands,
    asked: Option<DoorRequest>,
}

/// Which side of it somebody can go through the door of their world from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DoorStands {
    /// There is no door: whoever plays goes on playing, and whoever looks, looking.
    #[default]
    Shut,
    /// The player looks at the world from outside and can step in.
    Outside,
    /// The player plays in it and can step out.
    Inside,
}

/// What a player asked of the door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DoorRequest {
    /// To step into the world.
    Enter(Entry),
    /// To step out of it and look at it from outside again.
    Leave,
}

/// Where and when somebody steps into the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry {
    /// Latitude in radians, north positive.
    pub latitude_rad: f64,
    /// Longitude in radians, east positive.
    pub longitude_rad: f64,
    /// The compass direction faced, in radians clockwise from north.
    pub heading_rad: f64,
    /// The moment, in seconds since 1 January 1970 at 00:00 UTC.
    pub world_seconds: f64,
    /// The weather there is, held, or `None` to let it follow the climate.
    pub weather: Option<ow_weather::WeatherKind>,
    /// Whether a saved game goes on just as it was left, rather than from a place and a time
    /// that were looked at.
    pub as_left: bool,
}

impl ClientContext<'_> {
    /// Whether the player can step into the world or out of it.
    pub fn door(&self) -> DoorStands {
        self.door.stands
    }

    /// Asks to step into the world or out of it. Nothing comes of it where
    /// [`ClientContext::door`] says that there is no way.
    pub fn ask_door(&mut self, request: DoorRequest) {
        self.door.asked = Some(request);
    }

    /// Says for this frame that the player is taking pictures. A world this
    /// process keeps by itself waits meanwhile; returns whether it does.
    pub fn take_pictures(&mut self) -> bool {
        self.aside.picturing = true;
        self.can_wait
    }

    /// Says for this frame that the player takes pictures with what they have in the hand:
    /// the world goes on. `unseen` is their own figure, if it would be in the way.
    pub(crate) fn film_in_hand(&mut self, unseen: Option<NetId>) {
        self.aside.picturing = true;
        self.aside.in_hand = true;
        self.aside.unseen = unseen.into_iter().collect();
    }

    /// Leaves one figure out of what is drawn of this frame: the player's own, where the view is
    /// from inside its head.
    pub(crate) fn leave_out(&mut self, unseen: NetId) {
        self.aside.unseen.push(unseen);
    }

    /// Has another moment drawn in the next frame, in place of the world, which waits if it
    /// can. All that is asked of this context then is answered as it was in that moment.
    pub(crate) fn show_moment(&mut self, shown: Shown) {
        self.aside.film = Some(shown);
    }

    /// Whether what is drawn is another moment than the present.
    pub(crate) fn is_another_moment(&self) -> bool {
        self.film_sea_s.is_some()
    }

    /// Whether the world waited for the player in this frame.
    pub(crate) fn has_waited(&self) -> bool {
        self.waited
    }

    /// The store for the player's pictures and films, once.
    pub(crate) fn take_album_store(&mut self) -> Option<Box<dyn ow_port_storage::StoragePort>> {
        self.album_store.take()
    }

    /// Says for this frame that a list of the client's own is open, with its
    /// lines as in [`PlayerStatus::panel`]. A world this process keeps by itself
    /// waits meanwhile.
    pub fn show_list(&mut self, lines: &[String]) {
        lines.clone_into(&mut self.aside.list);
    }

    /// Says for this frame that the world goes on while the list of the client's own is open.
    pub(crate) fn go_on(&mut self) {
        self.aside.goes_on = true;
    }

    /// Says for this frame that a world of the player's own stands still, or how many times as
    /// fast as it should it goes. One that others are in goes on as it does.
    pub(crate) fn have_world_go(&mut self, stands: bool, times: Option<f64>) {
        self.aside.stands = stands;
        self.aside.times = times;
    }

    /// Has a world that stands still go on for so many ticks more.
    pub(crate) fn have_it_step(&mut self, ticks: u32) {
        *self.steps = self.steps.saturating_add(ticks);
    }

    /// Says for this frame that the player is choosing how they look: they go on breathing and
    /// moving about while the world waits.
    pub(crate) fn dress(&mut self) {
        self.aside.dressing = true;
    }

    /// Says for this frame that the player watches a run of theirs again, and who is not to
    /// be drawn meanwhile. The world goes on.
    pub(crate) fn watch_run(&mut self, unseen: Vec<NetId>) {
        self.aside.watching = true;
        self.aside.unseen = unseen;
    }

    /// Where the player's runs of challenges are kept, if anywhere.
    pub(crate) fn runs_store(
        &mut self,
    ) -> Option<&mut (dyn ow_port_storage::StoragePort + 'static)> {
        self.runs_store.as_deref_mut()
    }

    /// The same store, for as long as it takes to keep something in it. It is given back with
    /// [`ClientContext::give_back_runs_store`].
    pub(crate) fn take_runs_store(&mut self) -> Option<Box<dyn ow_port_storage::StoragePort>> {
        self.runs_store.take()
    }

    /// Takes the store back that was lent.
    pub(crate) fn give_back_runs_store(
        &mut self,
        store: Option<Box<dyn ow_port_storage::StoragePort>>,
    ) {
        *self.runs_store = store;
    }

    /// Whether files can be passed on to others and taken in from them.
    pub(crate) fn has_files(&self) -> bool {
        self.files.is_some()
    }

    /// Gives the player a file to pass on. Returns where they find it, or what is wrong, in
    /// words for them.
    pub(crate) fn give_file(&mut self, name: &str, bytes: &[u8]) -> Result<String, String> {
        let files = self
            .files
            .as_mut()
            .ok_or("There is nowhere to put a file")?;
        files.give(name, bytes).map_err(|error| error.to_string())
    }

    /// Asks the player for files whose names end so. Returns what they have to do, or what is
    /// wrong, in words for them.
    pub(crate) fn ask_for_files(&mut self, ending: &str) -> Result<String, String> {
        let files = self
            .files
            .as_mut()
            .ok_or("There is nowhere to take a file from")?;
        files.ask(ending).map_err(|error| error.to_string())
    }

    /// The files the player gave the game since this was last asked.
    pub(crate) fn taken_files(&mut self) -> Vec<TakenFile> {
        let files = self.files.as_mut();
        files.map(|files| files.poll()).unwrap_or_default()
    }

    /// Presses a key for the player in the next frame, by what it usually means: what they
    /// chose from a list is done as if they had used the control for it.
    pub(crate) fn press_for_them(&mut self, key: Key) {
        self.aside.presses.push(key);
    }

    /// Says for this frame what the player is asked to do, where that is not the server's:
    /// it is read aloud like a scenario's.
    pub(crate) fn show_task(&mut self, status: &PlayerStatus) {
        self.aside.task = Some((status.scenario_title.clone(), status.scenario_text.clone()));
    }

    /// Gives the player the report of the last stop as a file, or throws it away. It stays
    /// where it is if the file cannot be written.
    pub(crate) fn end_report(&mut self, is_kept: bool) {
        let Some(report) = self.health.report().map(str::to_owned) else {
            return;
        };
        let words = if is_kept {
            let name = health::report_name(&report);
            match self.give_file(&name, report.as_bytes()) {
                Ok(place) => format!("{name} is in {place}"),
                Err(problem) => {
                    self.tell(problem);
                    return;
                }
            }
        } else {
            "The report is gone".to_owned()
        };
        self.health.take_report();
        self.tell(words);
    }

    /// Tells the player something in the next frame, as [`Client::tell`] does.
    pub(crate) fn tell(&mut self, words: String) {
        self.aside.tells.push(words);
    }

    /// What is known of what the player holds.
    pub(crate) fn in_hand(&self) -> InHand {
        self.devices
            .in_hand(self.ports.platform.capabilities().tilt)
    }

    /// What the player calls the control that does what a key usually does, going about as
    /// they do. `None` when their device has none for it.
    pub(crate) fn name_of(&self, key: Key) -> Option<String> {
        let activity = self
            .status
            .map_or(PlayerActivity::OnFoot, |status| status.activity);
        self.devices
            .name_of(key, activity, self.viewport, self.settings)
    }

    /// What the player calls the controls that do what some keys usually do. `None` where those
    /// are the keys themselves.
    pub(crate) fn names_that_differ<const N: usize>(
        &self,
        keys: [Key; N],
    ) -> Option<[Option<String>; N]> {
        let names = keys.map(|key| self.name_of(key));
        let as_usual = (names.iter().zip(keys))
            .all(|(name, key)| name.as_ref().is_some_and(|name| name == key.words()));
        (!as_usual).then_some(names)
    }

    /// Says for this frame how far up the screen words reach that no button may lie over, in
    /// logical pixels.
    pub(crate) fn leave_room_below(&mut self, below_px: f32) {
        self.aside.below_px = below_px;
    }

    /// Says for this frame that the player is laying out a challenge.
    pub(crate) fn show_making(&mut self) {
        self.aside.making = true;
    }

    /// Says for this frame that the player is told of what they look at, and may hold on to it.
    pub(crate) fn show_inspecting(&mut self) {
        self.aside.inspecting = true;
    }

    /// Says for this frame that the player builds a place at a camera of its own. The world
    /// goes on.
    pub(crate) fn show_building(&mut self) {
        self.aside.building = true;
    }

    /// Asks for the keys of the next frame as they are, and not as what they
    /// mean to this player.
    pub fn take_keys_as_they_are(&mut self) {
        self.aside.raw_keys = true;
    }

    /// Asks for the buttons of a gamepad in the next frame as they are, and not as the keys
    /// they stand for.
    pub fn take_buttons_as_they_are(&mut self) {
        self.aside.raw_buttons = true;
    }

    /// Says for this frame that the player is spelling something out, which asks
    /// for the keys as they are too. Whoever has no keyboard gets letters to choose
    /// from on the screen, those of `alphabet`.
    pub fn spell(&mut self, spelling: Spelling, alphabet: Alphabet) {
        self.aside.raw_keys = true;
        self.aside.spelling = Some(spelling);
        self.aside.alphabet = alphabet;
    }

    /// Has people and vehicles be drawn of their colours alone from now on, as on slow machines.
    pub(crate) fn draw_plainly(&mut self) {
        self.aside.plainly = true;
    }

    /// Says for this frame which escalators are drawn, and how each carries whoever
    /// stands on it, in metres per second. People who are carried do not walk by it.
    pub(crate) fn carry_on(&mut self, escalators: Vec<(Escalator, DVec3)>) {
        self.aside.carrying = escalators;
    }

    /// Says how much higher than it is to draw each thing that stands on a street, in metres.
    pub(crate) fn raise(&mut self, raised_m: BTreeMap<NetId, f32>) {
        self.aside.raised_m = raised_m;
    }

    /// Takes the places where the ground has to be known for the feet of whoever is drawn.
    pub(crate) fn take_ground_asked(&mut self) -> Vec<GroundAsked> {
        std::mem::take(&mut self.aside.ground_asked)
    }

    /// Says what the ground is like there.
    pub(crate) fn find_ground(&mut self, found: Vec<GroundFound>) {
        self.aside.ground_found = found;
    }

    /// Says which figures of the client's own are drawn with the next frame, in
    /// order of their numbers, which are past all that a server gives out.
    pub(crate) fn also_show(&mut self, figures: Vec<ReplicatedEntity>) {
        self.aside.figures = figures;
    }

    /// The characters of mods that somebody near looks like and that are to be made ready.
    pub(crate) fn take_wanted_characters(&mut self) -> std::collections::BTreeSet<u8> {
        std::mem::take(&mut self.aside.characters_wanted)
    }

    /// Has characters that are ready drawn from the next frame on.
    pub(crate) fn give_characters(
        &mut self,
        made: impl IntoIterator<Item = (u8, Option<crate::body::Figure>)>,
    ) {
        self.aside.characters_made.extend(made);
    }

    /// Whether the world would wait for someone taking pictures.
    pub fn world_can_wait(&self) -> bool {
        self.can_wait
    }

    /// How many seconds after what the server last said of this player
    /// the moment being drawn is, negative if it is before it: the moment
    /// this player is drawn at with `own`, and everyone else's without.
    pub fn seconds_since_status(&self, own: bool) -> f64 {
        self.status
            .map_or(0.0, |status| self.view.seconds_after(status.tick, own))
    }

    /// The server's time at the moment this player is drawn at, in seconds
    /// of play. `None` before the server has said anything of them.
    pub fn play_seconds(&self) -> Option<f64> {
        let now_s = self.status.map(|_| self.view.seconds(true));
        self.film_sea_s.or(now_s)
    }

    /// Sends this player's controls to the server. A message that is lost
    /// is replaced by the next frame's. The server is told with them what
    /// moment of its world this player is being shown.
    pub fn send_input(&mut self, input: &PlayerInput) {
        let input = &PlayerInput {
            seen_tick: self.seen_tick,
            ..*input
        };
        self.lead
            .slowed_by(self.status.map_or(0.0, |status| f64::from(status.slowed)));
        if let Some(going) = self.status.and_then(|status| Going::of(status.activity)) {
            let stamina = self.status.map_or(1.0, |status| f64::from(status.stamina));
            let seen = self
                .status
                .and_then(|status| status.follow)
                .map(|own| seen_around(self.snapshot, own))
                .unwrap_or_default();
            self.lead
                .sent(input, self.elapsed_seconds, stamina, going, &seen);
        }
        if let Some(status) = self
            .status
            .filter(|status| status.activity == PlayerActivity::Driving)
        {
            let health = 1.0 - f64::from(status.vehicle_damage);
            // With an empty tank it does not go. One that burns nothing
            // says so with less than none.
            let power = if status.fuel == 0.0 {
                0.0
            } else {
                ow_destruction::power_left(health, self.breaking) as f32
            };
            self.car_lead.stands_on(status.ground, &status.weather);
            let own = status.follow.and_then(|own| {
                self.snapshot
                    .entities
                    .iter()
                    .find(|entity| entity.id == own)
            });
            if let Some(Appearance::Figure { dents, size, .. }) = own.map(|own| &own.appearance) {
                self.car_lead
                    .fitted_with(status.stages, CarKind::of_size(*size));
                self.car_lead.worn(dents.parts());
            }
            self.car_lead.sent(input, self.elapsed_seconds, power);
        }
        let dry = self.status.filter(|status| status.fuel == 0.0);
        let ridden = match dry.map(|status| status.activity) {
            Some(activity) if CraftLead::has_tank(activity) => {
                self.craft_lead.cut_engine();
                run_dry(input, activity)
            }
            _ => *input,
        };
        self.craft_lead.sent(&ridden, self.elapsed_seconds);
        // The screen may be faster than the server can make use of.
        self.input_pace.due_s += self.real_seconds.max(0.0);
        self.input_pace.looked_rad += input.looked_rad;
        if self.input_pace.due_s < INPUTS_EVERY_S && self.ports.net.capabilities().remote {
            return;
        }
        self.input_pace.due_s = (self.input_pace.due_s - INPUTS_EVERY_S).min(INPUTS_EVERY_S);
        let input = PlayerInput {
            looked_rad: std::mem::take(&mut self.input_pace.looked_rad),
            ..*input
        };
        let _ = self
            .ports
            .net
            .broadcast(Delivery::Unreliable, input.encode());
    }

    /// Says something to everyone in the session.
    pub fn say(&mut self, text: &str) {
        let chat = Chat {
            from: String::new(),
            text: text.to_owned(),
            to_group: false,
        };
        let _ = self
            .ports
            .net
            .broadcast(Delivery::ReliableOrdered, chat.encode());
    }

    /// Asks the server for something about the player's group.
    pub fn ask_group(&mut self, ask: &GroupAsk) {
        let _ = self
            .ports
            .net
            .broadcast(Delivery::ReliableOrdered, ask.encode());
    }

    /// Sets the camera, moving the renderer's origin to stay near it.
    pub fn set_camera(&mut self, camera: CameraDesc) {
        if let Some(origin) = self.origin.update(camera.transform.translation) {
            self.ports.render.set_origin(origin);
        }
        let own = self.status.as_ref().and_then(|status| status.follow);
        let of_own = own.and_then(|own| {
            let entities = &self.snapshot.entities;
            let number = entities.binary_search_by_key(&own, |entity| entity.id);
            entities.get(number.ok()?)
        });
        let eye = camera.transform.translation;
        self.aside.within =
            of_own.is_some_and(|own| own.transform.translation.distance(eye) < WITHIN_VEHICLE_M);
        self.ports.render.set_camera(camera);
    }

    /// Asks for the game to be saved. What came of it is told in
    /// [`SessionNews::notice`] in a later frame.
    pub fn request_save(&mut self) {
        self.wish_save(SaveWish::Now);
    }

    /// Asks for something to be done with the saved games. What came of it is told in
    /// [`SessionNews::notice`] in a later frame.
    pub fn wish_save(&mut self, wish: SaveWish) {
        *self.save_wish = Some(wish);
    }

    /// The saved games there are to go back to.
    pub fn saved_games(&self) -> &[StoredGame] {
        self.saved_games
    }

    /// Asks to join the server with a number on [`SessionNews::board`],
    /// counted from 1.
    pub fn choose_server(&mut self, number: usize) {
        *self.server_chosen = Some(number);
    }

    /// Asks the application to close after this frame.
    pub fn request_exit(&mut self) {
        *self.exit_requested = true;
        self.ports.platform.request_exit();
    }
}

/// One system of the client, such as the camera or the interface. Modules run
/// in the order they were added.
pub trait ClientModule: Send {
    /// A short name for logs and profiling spans.
    fn name(&self) -> &str;
    /// Called once, before the first frame.
    fn start(&mut self, _context: &mut ClientContext<'_>) {}
    /// Called once per drawn frame.
    fn frame(&mut self, context: &mut ClientContext<'_>);
}

/// The client half of the simulation.
pub struct Client {
    ports: ClientPorts,
    modules: Vec<Box<dyn ClientModule>>,
    presenter: Presenter,
    origin: OriginTracker,
    snapshot: Snapshot,
    view: ClientView,
    /// The lead of this client's own player over a slow link.
    input_pace: InputPace,
    lead: OwnLead,
    /// How the steps they go up and down are smoothed out.
    treads: Treads,
    /// The lead of the car this client's own player drives over one.
    car_lead: CarLead,
    /// The lead of whatever else they move in over one.
    craft_lead: CraftLead,
    /// The server's rules of breaking, for how a damaged car goes.
    breaking: DestructionRules,
    session: SessionNews,
    /// What turns gamepads and touch screens into keys.
    devices: Devices,
    /// Whether the platform was asked to say how the device is tilted.
    tilt_watched: bool,
    rumbler: Rumbler,
    /// What was heard said since the last frame.
    speech: Vec<Speech>,
    noises: Vec<Noise>,
    /// What the server said about challenges since the last frame.
    challenge_news: Vec<ChallengeNews>,
    /// What the server told of what the player looks at since the last frame.
    inspect_news: Vec<Inspection>,
    /// What the server said about places since the last frame.
    place_news: Vec<String>,
    mod_sounds: Vec<ModSound>,
    /// How long this client has run, in real seconds.
    running_s: f64,
    /// The name and private number this client says hello with.
    identity: Option<(String, u64)>,
    /// The invitation it comes with, or empty.
    invitation: String,
    /// Whether the player only wants to watch others.
    only_watches: bool,
    /// Whether the server this client is connected to was moved to.
    handed: bool,
    /// Whether a new connection to the same server has yet to come about.
    rejoining: bool,
    /// How long nothing has come from the server, in seconds.
    unheard_s: f64,
    status: Option<PlayerStatus>,
    /// The last statuses, the newest last, until the update of the same tick has
    /// come too.
    statuses: VecDeque<Arc<PlayerStatus>>,
    /// How long ago the server was told what has been heard, in seconds.
    reported_s: f64,
    damage: DamageBook,
    damage_news: u64,
    snapshots_received: u64,
    started: bool,
    exit_requested: bool,
    save_wish: Option<SaveWish>,
    saved_games: Vec<StoredGame>,
    server_chosen: Option<usize>,
    door: Door,
    aside: Aside,
    /// Whether the player is in a fight.
    brawl: Brawl,
    can_wait: bool,
    /// For how many ticks a world that stands still goes on.
    steps: u32,
    /// The laws of the world this server was last asked for; nothing until it is known
    /// whether they are to be asked for at all.
    laws_asked: Option<Wanted>,
    /// How the player last asked to look.
    look_asked: Option<Guise>,
    /// The mods whose characters are drawn, by [`ModsHere::count`].
    characters_of: u64,
    settings: Settings,
    settings_keeper: Option<SettingsKeeper>,
    /// Where the player's runs of challenges are kept.
    runs_store: Option<Box<dyn ow_port_storage::StoragePort>>,
    album_store: Option<Box<dyn ow_port_storage::StoragePort>>,
    /// Whether another moment was drawn in the last frame.
    showed_film: bool,
    /// How files are passed on and taken in.
    files: Option<Box<dyn FilePort>>,
    narrator: Narrator,
    /// Puts what the player is told in their language.
    interpreter: crate::settings::Interpreter,
    health: Health,
}

impl Client {
    /// A client that has received nothing yet.
    pub fn new(ports: ClientPorts) -> Self {
        let devices = Devices::new(ports.platform.capabilities().touch);
        Self {
            ports,
            devices,
            tilt_watched: false,
            rumbler: Rumbler::default(),
            modules: Vec::new(),
            presenter: Presenter::new(),
            characters_of: 0,
            origin: OriginTracker::default(),
            snapshot: Snapshot::default(),
            view: ClientView::new(),
            input_pace: InputPace::default(),
            lead: OwnLead::new(),
            treads: Treads::default(),
            car_lead: CarLead::new(CarRules::realistic()),
            craft_lead: CraftLead::new(),
            breaking: DestructionRules::default(),
            session: SessionNews::default(),
            speech: Vec::new(),
            noises: Vec::new(),
            challenge_news: Vec::new(),
            inspect_news: Vec::new(),
            place_news: Vec::new(),
            mod_sounds: Vec::new(),
            running_s: 0.0,
            identity: None,
            invitation: String::new(),
            only_watches: false,
            handed: false,
            rejoining: false,
            unheard_s: 0.0,
            status: None,
            statuses: VecDeque::new(),
            reported_s: 0.0,
            damage: DamageBook::new(),
            damage_news: 0,
            snapshots_received: 0,
            started: false,
            exit_requested: false,
            save_wish: None,
            saved_games: Vec::new(),
            server_chosen: None,
            door: Door::default(),
            aside: Aside::default(),
            brawl: Brawl::default(),
            can_wait: false,
            steps: 0,
            laws_asked: None,
            look_asked: None,
            settings: Settings::default(),
            settings_keeper: None,
            runs_store: None,
            album_store: None,
            showed_film: false,
            files: None,
            narrator: Narrator::default(),
            interpreter: crate::settings::Interpreter::default(),
            health: Health::default(),
        }
    }

    /// The name this client joins under and the number of its device, once it has them.
    pub(crate) fn identity(&self) -> Option<(&str, u64)> {
        let (name, token) = self.identity.as_ref()?;
        Some((name, *token))
    }

    /// Sets the name this client goes by and the private number that
    /// lets a server know it again. It says hello with them when it
    /// connects; a server across a network lets nobody in without.
    pub fn set_identity(&mut self, name: &str, token: u64) {
        self.identity = Some((name.to_owned(), token));
    }

    /// Sets the invitation this client comes with to the server it is to join, or an
    /// empty one for none.
    pub fn set_invitation(&mut self, invitation: &str) {
        invitation.clone_into(&mut self.invitation);
    }

    /// Has the player come to the server only to watch others play, or to play.
    pub fn set_only_watches(&mut self, only_watches: bool) {
        self.only_watches = only_watches;
    }

    /// Sets what a friend needs to come to this server: an address, or a page's, with
    /// [`INVITATION_GAP`] where the invitation goes.
    pub fn set_way_in(&mut self, way_in: &str) {
        way_in.clone_into(&mut self.session.way_in);
    }

    /// What this client knows of its session beyond the world.
    pub fn session(&self) -> &SessionNews {
        &self.session
    }

    /// What the player wanted done with their saved games since the last time this was
    /// called.
    pub fn take_save_wish(&mut self) -> Option<SaveWish> {
        self.save_wish.take()
    }

    /// Says which saved games there are to go back to.
    pub fn set_saved_games(&mut self, games: Vec<StoredGame>) {
        self.saved_games = games;
    }

    /// Shows the player the servers there are to choose from, as
    /// [`crate::ServerBoard::lines`] gives them, or takes them away.
    pub fn show_board(&mut self, lines: Vec<String>) {
        self.session.board = lines;
    }

    /// The number of the server the player chose since the last time this
    /// was called, counted from 1.
    pub fn take_server_choice(&mut self) -> Option<usize> {
        self.server_chosen.take()
    }

    /// Says which side of the door of their world the player is on.
    pub fn set_door(&mut self, stands: DoorStands) {
        self.door.stands = stands;
    }

    /// What the player asked of the door since the last time this was called.
    pub fn take_door_request(&mut self) -> Option<DoorRequest> {
        self.door.asked.take()
    }

    /// Whether this client is in a session, or still waiting to hear
    /// whether it may come in.
    pub fn is_joining_or_in(&self) -> bool {
        self.session.refusal.is_none() && self.session.lost().is_none()
    }

    /// Joins a server the player chose, over a connection the host has made
    /// to it. What the last server sent is forgotten.
    pub fn join_server(&mut self, net: Box<dyn ow_port_net::NetPort>) {
        self.move_to_server(net);
        self.handed = false;
        self.session.chat.clear();
        self.session.board.clear();
    }

    /// Adds the phrases of the world to the books the player reads by, a line
    /// `ENGLISH = SAID` for each.
    pub fn add_phrases(&mut self, language: crate::Language, phrases: &str) {
        let books = std::mem::take(&mut self.settings.books);
        self.settings.books = books.with(language, phrases);
    }

    /// Tells the player something that comes from the host and not from
    /// the server.
    pub fn tell(&mut self, words: &str) {
        self.session.notice = words.to_owned();
        self.session.notice_count += 1;
    }

    /// Moves this client to another server of the same map, over a
    /// connection the host has made to it. What the first server sent
    /// is forgotten, and the hello says the client was sent.
    pub fn move_to_server(&mut self, net: Box<dyn ow_port_net::NetPort>) {
        self.ports.net = net;
        self.forget_server();
        self.handed = true;
    }

    /// Stays with the server this client is on, as the host could not reach the one it
    /// was told to move to. If the connection has ended meanwhile, it now counts as lost.
    pub fn stay(&mut self) {
        self.session.move_to = None;
    }

    /// Goes back to the server this client was on, over a new connection to it.
    /// What was there stays on the screen until the server answers. What was
    /// said is kept.
    pub(crate) fn rejoin(&mut self, net: Box<dyn ow_port_net::NetPort>) {
        self.ports.net = net;
        self.rejoining = true;
        self.unheard_s = 0.0;
    }

    /// Whether a connection made by [`Client::rejoin`] has yet to come about.
    pub(crate) fn is_rejoining(&self) -> bool {
        self.rejoining
    }

    /// Counts the connection as lost, though nothing has said that it is.
    pub(crate) fn lose(&mut self, why: &str) {
        self.ports.net = ClientPorts::null().net;
        self.rejoining = false;
        self.session.ended = Some(why.to_owned());
    }

    /// Says whether the host brings the player back when the connection is lost.
    pub(crate) fn set_comes_back(&mut self, comes_back: bool) {
        self.session.comes_back = comes_back;
    }

    /// How long nothing at all has come from the server, in seconds.
    pub(crate) fn unheard_s(&self) -> f64 {
        self.unheard_s
    }

    /// Forgets everything the server this client was on has said.
    fn forget_server(&mut self) {
        self.rejoining = false;
        self.unheard_s = 0.0;
        self.snapshot = Snapshot::default();
        self.view = ClientView::new();
        self.lead = OwnLead::new();
        self.car_lead = CarLead::new(CarRules::realistic());
        self.craft_lead = CraftLead::new();
        self.breaking = DestructionRules::default();
        self.status = None;
        self.statuses.clear();
        self.session.welcome = None;
        self.session.refusal = None;
        self.session.ended = None;
        self.session.comes_back = false;
        self.session.move_to = None;
        self.session.roster = Roster::default();
        self.session.group = GroupNews::default();
        self.session.challenges.clear();
        self.session.mods.replace(Vec::new());
        self.session.mods.up.clear();
        self.session.mods.up_count += 1;
        self.session.mods.lets = None;
        self.session.nature = NatureRules::default();
        self.session.sea = SeaLaws::default();
        self.session.supply = SupplyNews::default();
        self.laws_asked = None;
        self.look_asked = None;
    }

    fn say_hello(&mut self) {
        let Some((name, token)) = &self.identity else {
            return;
        };
        let hello = Hello {
            play_version: PLAY_FORMAT_VERSION,
            name: name.clone(),
            token: *token,
            handed: self.handed,
            invitation: self.invitation.clone(),
            watches: self.only_watches,
        };
        let _ = self
            .ports
            .net
            .broadcast(Delivery::ReliableOrdered, hello.encode());
    }

    /// Adds a module. It runs after those added before it.
    pub fn add_module(&mut self, module: Box<dyn ClientModule>) {
        self.modules.push(module);
    }

    /// The client's adapters.
    pub fn ports(&self) -> &ClientPorts {
        &self.ports
    }

    /// The client's adapters, for changing.
    pub fn ports_mut(&mut self) -> &mut ClientPorts {
        &mut self.ports
    }

    /// The most recent snapshot received.
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    /// The number of valid snapshots received so far.
    pub fn snapshots_received(&self) -> u64 {
        self.snapshots_received
    }

    /// True once a module has asked the application to close.
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    /// Takes in what the server says of its mods, and tells the player which
    /// there are.
    fn take_mods(&mut self, modded: Modded) {
        match modded {
            Modded::World(mods) => {
                if !mods.is_empty() {
                    let titles: Vec<&str> = mods.iter().map(|it| it.title.as_str()).collect();
                    let line = format!("Mods in this world: {}", titles.join(", "));
                    self.ports.telemetry.log(Severity::Info, "session", &line);
                    self.tell(&line);
                }
                self.session.mods.replace(mods);
                let characters: Vec<String> =
                    (self.session.mods.characters().map(|it| it.shown)).collect();
                if !characters.is_empty() {
                    let line = format!("You can look like: {}", characters.join(", "));
                    self.tell(&line);
                }
            }
            Modded::Feet(feet) => {
                // A number past all there can be is of no place, and nothing
                // is to grow by what a server makes up.
                let most = ow_mods::MOST_MODS * ow_mods::MOST_PLACES;
                let known = feet.into_iter().filter(|(it, _)| (*it as usize) < most);
                self.session.mods.feet.extend(known);
            }
            Modded::Part { file, part, bytes } => {
                let files = &mut self.session.mods.files;
                let before = files.here();
                if let Err(error) = files.take(file, part, &bytes) {
                    (self.ports.telemetry).log(Severity::Warning, "session", &error);
                } else if files.here() > before {
                    let line = format!(
                        "{} of {} files of the mods are here",
                        files.here(),
                        files.many()
                    );
                    (self.ports.telemetry).log(Severity::Info, "session", &line);
                }
            }
            Modded::Sound {
                file,
                place,
                within_m,
            } => {
                // No more than one could tell apart.
                if self.mod_sounds.len() < MOST_MOD_SOUNDS {
                    self.mod_sounds.push(ModSound {
                        file,
                        place,
                        within_m,
                    });
                }
            }
            Modded::Put(put) => self.session.mods.put_up(*put),
            Modded::Down(number) => self.session.mods.take_down(number),
            Modded::PutFeet { number, feet } => self.session.mods.know_feet(number, feet),
            Modded::Said(words) => self.place_news.push(words),
        }
    }

    fn receive(&mut self) {
        for event in self.ports.net.poll() {
            self.unheard_s = 0.0;
            let bytes = match event {
                NetEvent::Message { bytes, .. } => bytes,
                NetEvent::Connected(_) => {
                    if self.rejoining {
                        let comes_back = self.session.comes_back;
                        self.forget_server();
                        self.session.comes_back = comes_back;
                    }
                    self.session.ended = None;
                    self.say_hello();
                    continue;
                }
                NetEvent::Disconnected(_, why) => {
                    self.rejoining = false;
                    self.session.ended = Some(why);
                    continue;
                }
            };
            let outcome: Result<(), String> = match message_kind(&bytes) {
                Some(MessageKind::Snapshot) => Snapshot::decode(&bytes)
                    .map(|snapshot| {
                        // Unreliable delivery can reorder; an older snapshot is dropped.
                        if snapshot.tick >= self.snapshot.tick {
                            self.snapshot = snapshot;
                            self.snapshots_received += 1;
                        }
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Update) => Update::decode(&bytes)
                    .map(|update| {
                        self.view.apply(&update);
                        self.snapshots_received += 1;
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Status) => PlayerStatus::decode(&bytes)
                    .map(|status| {
                        self.statuses.push_back(Arc::new(status.clone()));
                        if self.statuses.len() > STATUSES_KEPT {
                            self.statuses.pop_front();
                        }
                        if self
                            .status
                            .as_ref()
                            .is_none_or(|held| status.tick >= held.tick)
                        {
                            self.status = Some(status);
                        }
                    })
                    .map_err(|error| error.to_string()),
                // The record comes whole at first and then what changes of it, in order.
                Some(MessageKind::Damage) => DamageBook::decode(&bytes)
                    .map(|book| {
                        self.damage = book;
                        self.damage_news += 1;
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::DamageChanges) => DamageChanges::decode(&bytes)
                    .map(|changes| {
                        self.damage.take_in(&changes);
                        self.damage_news += 1;
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Welcome) => Welcome::decode(&bytes)
                    .map(|welcome| {
                        self.play_by(&welcome.rules);
                        self.session.refusal = None;
                        self.session.welcome = Some(welcome);
                        // Whoever comes back here is not sent by another server.
                        self.handed = false;
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Refusal) => Refusal::decode(&bytes)
                    .map(|refusal| self.session.refusal = Some(refusal))
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Roster) => Roster::decode(&bytes)
                    .map(|roster| self.session.roster = roster)
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Group) => GroupNews::decode(&bytes)
                    .map(|group| self.session.group = group)
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Chat) => Chat::decode(&bytes)
                    .map(|chat| {
                        self.session.chat.push(chat);
                        if self.session.chat.len() > CHAT_KEPT {
                            self.session.chat.remove(0);
                        }
                        self.session.chat_count += 1;
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::ChallengeNews) => ChallengeNews::decode(&bytes)
                    .map(|news| match news {
                        ChallengeNews::Board(shared) => self.session.challenges = shared,
                        news => self.challenge_news.push(news),
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::MoveTo) => MoveTo::decode(&bytes)
                    .map(|to| self.session.move_to = Some(to))
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Speech) => Speech::decode(&bytes)
                    .map(|speech| self.speech.push(speech))
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Noises) => Noises::decode(&bytes)
                    .map(|heard| self.noises.extend(heard.noises))
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Modded) => Modded::decode(&bytes)
                    .map(|modded| self.take_mods(modded))
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Growing) => Growing::decode(&bytes)
                    .map(|told| {
                        Arc::make_mut(&mut self.session.grove).take_over(told.0);
                        self.session.grove_count += 1;
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Lets) => ShopLets::decode(&bytes)
                    .map(|told| self.session.mods.let_shops(told))
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Bridges) => BridgesDown::decode(&bytes)
                    .map(|told| self.session.mods.let_fall(told))
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Supply) => SupplyNews::decode(&bytes)
                    .map(|told| self.session.supply = told)
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Laws) => WorldLaws::decode(&bytes)
                    .map(|laws| match laws {
                        WorldLaws::InForce(rules) => {
                            self.play_by(&rules);
                            if let Some(welcome) = &mut self.session.welcome {
                                welcome.rules = rules;
                            }
                        }
                        WorldLaws::Refused(why) => self.tell(&why),
                        WorldLaws::Ask(_) => {}
                    })
                    .map_err(|error| error.to_string()),
                Some(MessageKind::Inspect) => Inspection::decode(&bytes)
                    .map(|news| self.inspect_news.push(news))
                    .map_err(|error| error.to_string()),
                // Not for a client, or not ours at all.
                Some(
                    MessageKind::Input
                    | MessageKind::Hello
                    | MessageKind::Handover
                    | MessageKind::Across
                    | MessageKind::SpeechAcross
                    | MessageKind::Ask
                    | MessageKind::GroupAsk
                    | MessageKind::About
                    | MessageKind::ChallengeAsk
                    | MessageKind::ModAsk
                    | MessageKind::PlaceAsk
                    | MessageKind::GuiseAsk
                    | MessageKind::LineReport,
                )
                | None => Ok(()),
            };
            if let Err(error) = outcome {
                self.ports.telemetry.log(
                    Severity::Warning,
                    "client",
                    &format!("message dropped: {error}"),
                );
            }
        }
    }

    /// Goes by the rules the server says are in force, given as the text of a rule set.
    fn play_by(&mut self, rules: &str) {
        let told = RuleSet::parse(rules).and_then(|rules| {
            self.breaking = DestructionRules::default();
            self.breaking.apply(&rules)?;
            self.session.escalators = ow_assembly::EscalatorRules::default();
            self.session.escalators.apply(&rules)?;
            self.session.nature = NatureRules::default();
            self.session.nature.apply(&rules)?;
            let mut sea = SeaLaws::default();
            sea.rips.apply(&rules)?;
            sea.stream.apply(&rules)?;
            sea.tide.apply(&rules)?;
            sea.surf.apply(&rules)?;
            self.session.sea = sea;
            self.car_lead.play_by(&rules)?;
            self.craft_lead.play_by(&rules)?;
            self.lead.play_by(&rules)
        });
        if let Err(error) = told {
            self.ports.telemetry.log(
                Severity::Warning,
                "session",
                &format!("the server's rules do not read here: {error}"),
            );
        }
    }

    /// Asks for the laws the player's settings say, where they have not been asked for yet.
    /// A world of the player's own has them from the start. One that is shared is only asked
    /// once the player chooses something there; the server grants it to its moderators.
    fn ask_laws(&mut self) {
        let is_in = self.session.welcome.is_some() || self.can_wait && self.status.is_some();
        if !is_in {
            return;
        }
        let wanted = self.settings.world.wanted();
        let held = match &self.laws_asked {
            Some(held) => held == &wanted,
            None => !self.can_wait || wanted == Wanted::default(),
        };
        if !held {
            let ask = WorldLaws::Ask(wanted.clone()).encode();
            let _ = self.ports.net.broadcast(Delivery::ReliableOrdered, ask);
        }
        self.laws_asked = Some(wanted);
    }

    /// How the player looks: as they chose, or else always the same for their name. Whoever
    /// plays by themselves has none, and goes by the one that a player gets who gives none.
    pub(crate) fn own_look(&self) -> Guise {
        // What is being tried on is seen before anything else.
        if let Some((tried, _)) = self.status.as_ref().and_then(|status| status.fitting) {
            return tried;
        }
        // Whoever died goes on as somebody else.
        let somebody = self.status.as_ref().map_or(0, |status| status.somebody);
        if somebody != 0 {
            return crate::play::look_of(somebody);
        }
        self.chosen_look()
    }

    /// How the player chose to look, or looks without having chosen.
    fn chosen_look(&self) -> Guise {
        let own = self.settings.look.unwrap_or_else(|| {
            // By their name, which others may know. The number of the device is theirs alone.
            let name = self
                .identity
                .as_ref()
                .map_or(crate::lobby::DEFAULT_NAME, |(name, _)| name);
            let number = name.bytes().fold(LOOKS_SALT, |sum, byte| {
                (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
            Guise::invented(number).of_usual_height()
        });
        // A character that this world has not is not theirs here.
        let character = self.settings.character.as_ref().and_then(|key| {
            let mut here = self.session.mods.characters();
            here.position(|it| it.key == *key)
        });
        own.as_figure(character.and_then(|number| u8::try_from(number).ok()))
    }

    /// Shows the player as they look by now, before the server has had their word for it: it
    /// may be waiting while they choose.
    fn wear_own_look(&mut self) {
        let own = self.status.as_ref().and_then(|status| status.follow);
        let look = self.own_look();
        let entity = self.snapshot.entities.iter_mut();
        let Some(entity) = entity.into_iter().find(|entity| Some(entity.id) == own) else {
            return;
        };
        entity.guise = Some(look);
        if let Appearance::Figure { kind, color, .. } = &mut entity.appearance
            && kind.is_person()
            && crate::play::is_own_color(*color)
        {
            *color = crate::play::own_color(Some(&look));
        }
    }

    /// Gives whoever draws people the characters that are ready, and has it forget those of
    /// other mods.
    fn dress_characters(&mut self) {
        let render = self.ports.render.as_mut();
        let count = self.session.mods.count;
        let mut dressed = Ok(());
        if self.characters_of != count {
            self.characters_of = count;
            self.aside.characters_wanted.clear();
            self.aside.characters_made.clear();
            dressed = self.presenter.forget_characters(render);
        }
        for (number, figure) in self.aside.characters_made.drain(..) {
            dressed = dressed.and(self.presenter.take_character(number, figure, render));
        }
        if let Err(error) = dressed {
            let text = format!("a character is not shown: {error}");
            (self.ports.telemetry).log(Severity::Warning, "client", &text);
        }
    }

    /// Asks to look so, where that has not been asked for yet.
    fn ask_look(&mut self) {
        if let Some((bought, true)) = self.status.as_ref().and_then(|status| status.fitting) {
            self.settings.look = Some(bought.as_figure(None));
        }
        let is_in = self.session.welcome.is_some() || self.status.is_some();
        let wanted = self.chosen_look();
        if is_in && self.look_asked != Some(wanted) {
            let ask = GuiseAsk {
                guise: Some(wanted),
            };
            let ask = ask.encode();
            let _ = self.ports.net.broadcast(Delivery::ReliableOrdered, ask);
            self.look_asked = Some(wanted);
        }
    }

    /// What the server last said about this player.
    pub fn status(&self) -> Option<&PlayerStatus> {
        self.status.as_ref()
    }

    /// Everything the server has said is not as built.
    pub fn damage(&self) -> &DamageBook {
        &self.damage
    }

    /// The newest status whose tick an update has come from too, with where the
    /// server had what the player moves in at that tick and how it was turned.
    ///
    /// What was answered and where the player was then are said in two messages,
    /// and either may be late or lost.
    fn told(&self) -> Option<(Arc<PlayerStatus>, DVec3, Quat)> {
        let status = self
            .statuses
            .iter()
            .filter(|status| self.view.has_heard(status.tick))
            .max_by_key(|status| status.tick)?;
        let (place_m, rotation) = self.view.told_by(status.follow?, status.tick)?;
        Some((Arc::clone(status), place_m, rotation))
    }

    /// Tells the server now and then what has come from it, so that it sends no
    /// more than the line carries.
    fn report_line(&mut self, elapsed_seconds: f64) {
        if self.view.updates() == 0 || !self.ports.net.capabilities().remote {
            self.session.line = LineNews::default();
            return;
        }
        self.session.line.hear(
            self.view.since_newest_s(),
            self.view.delay_seconds(),
            elapsed_seconds,
        );
        self.reported_s += elapsed_seconds;
        if self.reported_s < REPORTS_EVERY_S {
            return;
        }
        self.reported_s = 0.0;
        let report = LineReport {
            newest_tick: self.view.newest_tick(),
            since_ms: (self.view.since_newest_s() * 1_000.0).min(1e9) as u32,
            updates: self.view.updates(),
            checks: self.view.checks(),
        };
        let _ = self
            .ports
            .net
            .broadcast(Delivery::Unreliable, report.encode());
    }

    /// Draws the car this client's own player drives over a slow link
    /// ahead of where the server last had it, by the controls it has not
    /// yet answered.
    fn lead_own_car(&mut self, elapsed_seconds: f64) {
        let led = self
            .status
            .as_ref()
            .filter(|status| status.activity == PlayerActivity::Driving)
            .filter(|_| self.view.delay_seconds() > 0.0)
            // What others do is not led by what is pressed here.
            .filter(|status| status.watches.is_empty())
            .and_then(|status| {
                self.view.newest_place(status.follow?)?;
                status.follow
            });
        let Some(own) = led else {
            self.car_lead.rest();
            return;
        };
        let told = self
            .told()
            .filter(|(status, ..)| status.follow == Some(own))
            .map(|(status, place_m, rotation)| {
                let at_s = status.tick as f64 / self.view.tick_hz().max(1.0);
                (status.input_sequence, at_s, place_m, rotation)
            });
        if let Some((sequence, at_s, place_m, rotation)) = told {
            self.car_lead.heard(sequence, at_s, place_m, rotation);
        }
        let Some((place_m, rotation)) = self.car_lead.place(elapsed_seconds) else {
            return;
        };
        lead_what_goes_with(&mut self.snapshot.entities, own, (place_m, rotation));
        if let Some(entity) = self
            .snapshot
            .entities
            .iter_mut()
            .find(|entity| entity.id == own)
        {
            entity.transform.translation = place_m;
            entity.transform.rotation = rotation;
        }
    }

    /// Draws whatever else this client's player moves in, such as a boat
    /// or a parachute, where the controls just sent will have it.
    fn lead_own_craft(&mut self, elapsed_seconds: f64) {
        let led = self
            .status
            .as_ref()
            .filter(|_| self.view.delay_seconds() > 0.0)
            .filter(|status| CraftLead::leads(status.activity))
            .and_then(|status| {
                let own = status.follow?;
                self.view.newest_place(own)?;
                Some((own, status.activity))
            });
        let Some((own, activity)) = led else {
            self.craft_lead.rest();
            return;
        };
        let told = self
            .told()
            .filter(|(status, ..)| status.follow == Some(own) && status.activity == activity);
        let Some(entity) = self
            .snapshot
            .entities
            .iter_mut()
            .find(|entity| entity.id == own)
        else {
            return;
        };
        if let Some((status, place_m, rotation)) = &told {
            let wheels = match &entity.appearance {
                Appearance::Figure {
                    kind: StandIn::Seaplane,
                    ..
                } => Wheels::Floats,
                Appearance::Figure {
                    kind: StandIn::Jet, ..
                } => Wheels::Folding,
                Appearance::Figure {
                    kind: StandIn::HeavyHelicopter | StandIn::HeavyHelicopterRunning,
                    ..
                } => Wheels::Heavy,
                Appearance::Figure {
                    kind: StandIn::Horse,
                    ..
                } => Wheels::Hooves,
                Appearance::Figure { size, .. } => self.craft_lead.wheels_of(*size),
                _ => self.craft_lead.wheels_of(Vec3::ZERO),
            };
            let worn = match &entity.appearance {
                Appearance::Figure { kind, dents, .. } => {
                    kind.build().map(|build| (build, dents.parts()))
                }
                _ => None,
            };
            self.craft_lead.heard(&CraftNews {
                status,
                at_s: status.tick as f64 / self.view.tick_hz().max(1.0),
                place_m: *place_m,
                rotation: *rotation,
                wheels,
                worn,
                drawn_m: entity.transform.translation,
            });
        }
        let Some((place_m, rotation)) = self.craft_lead.place(elapsed_seconds) else {
            return;
        };
        let drawn = entity.transform;
        entity.transform.translation = place_m;
        entity.transform.rotation = rotation;
        let led = entity.transform;
        // Whoever is on it goes with it.
        if let Appearance::Figure {
            kind,
            size,
            ground_drop,
            ..
        } = entity.appearance
        {
            for entity in &mut self.snapshot.entities {
                if sits(entity) && sits_on(&entity.transform, &drawn, kind, size, ground_drop) {
                    let back = drawn.rotation.inverse();
                    let apart = (entity.transform.translation - drawn.translation).as_vec3();
                    let on = Transform {
                        translation: back.rotate(apart).as_dvec3(),
                        rotation: back * entity.transform.rotation,
                        ..entity.transform
                    };
                    entity.transform = aboard(&led, &on);
                }
            }
        }
    }

    /// Has this client's own player come up and down steps smoothly.
    fn smooth_own_steps(&mut self, elapsed_seconds: f64) {
        let Some(status) = &self.status else {
            return;
        };
        let on_foot = status.activity == ow_session::PlayerActivity::OnFoot;
        let entities = &mut self.snapshot.entities;
        let Some(own) = entities
            .iter_mut()
            .find(|entity| Some(entity.id) == status.follow)
        else {
            return;
        };
        let at_m = own.transform.translation;
        own.transform.translation = self.treads.drawn(at_m, on_foot, elapsed_seconds);
    }

    /// Draws this client's own player, on foot, in the water or on a wave
    /// over a slow link, ahead of where the server last had them by the controls it
    /// has not yet answered.
    fn lead_own_player(&mut self, elapsed_seconds: f64) {
        let led = self
            .status
            .as_ref()
            .filter(|_| self.view.delay_seconds() > 0.0)
            // What others do is not led by what is pressed here.
            .filter(|status| status.watches.is_empty())
            .and_then(|status| {
                let going = Going::of(status.activity)?;
                let own = status.follow?;
                self.view.newest_place(own)?;
                Some((own, going))
            });
        let Some((own, going)) = led else {
            self.lead.rest();
            return;
        };
        self.lead.goes(going);
        // While what was answered is late or lost, the lead carries on from
        // what was told last.
        let told = self.told().filter(|(status, ..)| {
            status.follow == Some(own) && Going::of(status.activity) == Some(going)
        });
        if let Some((status, place_m, _)) = told {
            self.lead.is_over_ground(f64::from(status.above_m));
            self.lead
                .heard(status.input_sequence, place_m, f64::from(status.climb_m_s));
        }
        let Some(entity) = self
            .snapshot
            .entities
            .iter_mut()
            .find(|entity| entity.id == own)
        else {
            return;
        };
        if going == Going::Surfing {
            let drawn_m = entity.transform.translation;
            entity.transform.translation = drawn_m + self.lead.aside_m(drawn_m, elapsed_seconds);
            let turn = Quat::from_rotation_y(-self.lead.turn_rad() as f32);
            entity.transform.rotation = (entity.transform.rotation * turn).normalize();
        } else if let Some(shown) = self.lead.place(elapsed_seconds) {
            entity.transform.translation = shown;
        }
    }

    /// What the player has chosen for themselves.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Starts from other settings than the usual ones.
    pub fn set_settings(&mut self, settings: Settings) {
        self.settings = settings;
    }

    /// Takes the settings kept in `store` over those there are, and keeps them
    /// there from now on. The store must answer at once or be one that can be
    /// waited for.
    pub fn keep_settings(&mut self, store: Box<dyn ow_port_storage::StoragePort>) {
        let (keeper, settings) = SettingsKeeper::open(store, self.settings.clone());
        self.settings_keeper = Some(keeper);
        self.settings = settings;
    }

    /// Has the player pass challenges on as files, and take them in, through `files`. Without
    /// that they are not offered to.
    pub fn share_files(&mut self, files: Box<dyn FilePort>) {
        self.files = Some(files);
    }

    /// Keeps the player's challenges, and their best and last runs of each, in `store` from now
    /// on, and races and shows those that are there. The store must answer at once or be one that can
    /// be waited for. Without one they last as long as this client.
    pub fn keep_runs(&mut self, store: Box<dyn ow_port_storage::StoragePort>) {
        self.runs_store = Some(store);
    }

    /// Keeps the player's pictures and films in a store, and brings back what is there. Without
    /// one they last until the game is left.
    pub fn keep_pictures(&mut self, store: Box<dyn ow_port_storage::StoragePort>) {
        self.album_store = Some(store);
    }

    /// Asks the device how it is doing from now on, to spare its battery and to show what the
    /// game takes, and leaves with it what the game does for the case that it stops by itself.
    /// `version` is what this build of the program is called where speeds are written down.
    pub fn watch_device(&mut self, device: Box<dyn DevicePort>, version: &str) {
        self.health.watch(device, version);
    }

    /// Looks in a store for the report that an adapter left under
    /// [`FAULT_NAME`](ow_port_platform::FAULT_NAME) when the game last stopped by itself, and
    /// lets the player choose whether they keep it. The store must answer at once or be one
    /// that can be waited for.
    pub fn offer_report(&mut self, store: Box<dyn ow_port_storage::StoragePort>) {
        self.health.look_for_report(store);
    }

    /// Whether the speed of the game is to be measured, for the player to see.
    pub(crate) fn shows_speed(&self) -> bool {
        self.settings.shows_speed
    }

    /// Takes in how the half of the game that makes the world is doing, and writes the speed
    /// down if the player asked for that. `measured` gives everything that was measured of it.
    pub(crate) fn know_world_speed(
        &mut self,
        recent: Arc<Recent>,
        measured: impl FnOnce() -> Measured,
    ) {
        self.health.know_world(recent);
        if !self.health.is_asked_to_write() {
            return;
        }
        let (client, world) = (self.ports.telemetry.measured(), measured());
        let platform = self.ports.platform.capabilities();
        let drawn_by = self.ports.render.capabilities().adapter_name;
        let session = health::Session {
            status: self.status.as_ref(),
            // What is written to be passed on does not say where somebody was.
            at_deg: None,
            drawn_by: &drawn_by,
            platform: &platform,
            running_s: self.running_s,
        };
        let told = match self.health.written(&[&client, &world], &session) {
            Ok((name, text)) => self.give(&name, &text),
            Err(why) => why.to_owned(),
        };
        self.tell(&told);
    }

    /// Gives the player a text as a file, and returns the words for where it is.
    fn give(&mut self, name: &str, text: &str) -> String {
        let given = match &mut self.files {
            Some(files) => files.give(name, text.as_bytes()),
            None => return "There is nowhere to put a file".to_owned(),
        };
        match given {
            Ok(place) => format!("{name} is in {place}"),
            Err(error) => error.to_string(),
        }
    }

    /// Asks the device how it is, and says what there is to say of the last stop.
    fn step_health(&mut self, real_seconds: f64) {
        if let Some(news) = self.health.news() {
            self.tell(news);
        }
        if !self.health.step(real_seconds) {
            return;
        }
        let platform = self.ports.platform.capabilities();
        let drawn_by = self.ports.render.capabilities().adapter_name;
        let own = self.status.as_ref().and_then(|status| status.follow);
        let mut entities = self.snapshot.entities.iter();
        let own = own.and_then(|own| entities.find(|entity| entity.id == own));
        let at_deg = own.map(|entity| {
            let at = ow_geo::Geodetic::from_ecef(entity.transform.translation);
            (at.latitude_deg(), at.longitude_deg())
        });
        let session = health::Session {
            status: self.status.as_ref(),
            at_deg,
            drawn_by: &drawn_by,
            platform: &platform,
            running_s: self.running_s,
        };
        self.health.leave_note(real_seconds * 1_000.0, &session);
    }

    /// Says whether the world is kept by this process alone, so that it can
    /// wait while the player takes pictures.
    pub(crate) fn set_can_wait(&mut self, can_wait: bool) {
        self.can_wait = can_wait;
    }

    /// Whether the world is kept by this process for this player alone.
    pub(crate) fn is_alone(&self) -> bool {
        self.can_wait
    }

    /// Whether the world waits, because the player is taking pictures of it or
    /// is in their settings.
    pub(crate) fn is_waiting(&self) -> bool {
        let stands = self.aside.stands && self.steps == 0;
        self.can_wait && (self.aside.has_it_wait() || stands)
    }

    /// How many of `ticks` that are due the world goes on for: fewer where it stands still but
    /// for so many.
    pub(crate) fn let_pass(&mut self, ticks: u32) -> u32 {
        if !self.aside.stands || !self.can_wait {
            self.steps = 0;
            return ticks;
        }
        let pass = ticks.min(self.steps);
        self.steps -= pass;
        pass
    }

    /// How fast the world goes, as a share of the usual: slower where a player with a world
    /// of their own asked for it. One that is shared goes as fast for everybody.
    pub(crate) fn pace(&self) -> f64 {
        if self.can_wait && !self.is_waiting() {
            let usual = f64::from(self.settings.pace_percent.clamp(50, 100)) / 100.0;
            self.aside.times.unwrap_or(1.0) * usual
        } else {
            1.0
        }
    }

    /// Asks the server for the parts of its mods' files that are wanted next.
    fn ask_for_files(&mut self, real_seconds: f64) {
        self.running_s += real_seconds;
        for ask in self.session.mods.files.asks(self.running_s) {
            // One that does not get through is asked for again after a while.
            let _ = (self.ports.net).broadcast(Delivery::ReliableOrdered, ask.encode());
        }
    }

    /// Runs one frame: receive, present, then every module in order.
    pub fn frame(&mut self, real_seconds: f64) {
        let waits = self.is_waiting();
        let mut film = self.aside.film.take();
        let elapsed_seconds = match &film {
            Some(film) => film.elapsed_s,
            None => real_seconds * self.pace(),
        };
        let span = self.ports.telemetry.begin_span("client.receive");
        self.unheard_s += real_seconds.clamp(0.0, FRAME_COUNTS_S);
        self.receive();
        self.report_line(real_seconds);
        self.ask_for_files(real_seconds);
        self.ask_laws();
        self.ask_look();
        self.step_health(real_seconds);
        // A world that waits is drawn as it was, with nothing on its way.
        let world_seconds = if waits && film.is_none() {
            0.0
        } else {
            elapsed_seconds
        };
        let comes_back = film.is_none() && std::mem::take(&mut self.showed_film);
        if let Some(film) = &mut film {
            self.showed_film = true;
            self.snapshot = std::mem::take(&mut film.snapshot);
            if !waits {
                self.view.advance(real_seconds);
            }
        } else if self.view.updates() > 0 && (!waits || comes_back) {
            let elapsed_seconds = world_seconds;
            let drawn_s = self.view.seconds(false);
            self.view.advance(elapsed_seconds);
            self.session
                .line
                .drew(self.view.seconds(false) - drawn_s, elapsed_seconds);
            let own = (self.status.as_ref())
                .filter(|status| !goes_with_a_seat(status.activity))
                .and_then(|status| status.follow);
            self.snapshot = self.view.snapshot(own);
            self.lead_own_player(elapsed_seconds);
            self.smooth_own_steps(elapsed_seconds);
            self.lead_own_car(elapsed_seconds);
            self.lead_own_craft(elapsed_seconds);
            for entity in &mut self.snapshot.entities {
                if let Some(raised_m) = self.aside.raised_m.get(&entity.id) {
                    let at = &mut entity.transform.translation;
                    *at += at.normalize_or(DVec3::Y) * f64::from(*raised_m);
                }
            }
        }
        self.wear_own_look();
        self.ports.telemetry.end_span(span);
        let span = self.ports.telemetry.begin_span("client.present");
        let shown_status = film
            .as_ref()
            .map(|film| &film.status)
            .or(self.status.as_ref());
        if let Some(status) = shown_status {
            self.presenter.blow_from(status.weather.wind_from_rad());
            self.presenter
                .rain_on(status.weather.rain_mm_h, status.follow);
        }
        // The camera is never far from what it follows.
        let eye = shown_status
            .and_then(|status| status.follow)
            .and_then(|own| {
                self.snapshot
                    .entities
                    .iter()
                    .find(|entity| entity.id == own)
            })
            .map(|entity| entity.transform.translation);
        if self.aside.plainly {
            self.presenter.draw_plainly();
        }
        self.presenter.look_from_within(self.aside.within);
        self.presenter
            .carry_on(std::mem::take(&mut self.aside.carrying));
        self.presenter.found_ground(&self.aside.ground_found);
        self.aside.ground_found.clear();
        let moves_s = if self.aside.dressing {
            real_seconds
        } else {
            world_seconds
        };
        self.presenter.look_from(eye, moves_s);
        self.dress_characters();
        // The client's own figures are only drawn: nothing else is told of them.
        let from_server = self.snapshot.entities.len();
        self.snapshot.entities.append(&mut self.aside.figures);
        let unseen = &self.aside.unseen;
        let seen = (!unseen.is_empty()).then(|| Snapshot {
            tick: self.snapshot.tick,
            entities: {
                let entities = self.snapshot.entities.iter();
                let seen = entities.filter(|entity| !unseen.contains(&entity.id));
                seen.cloned().collect()
            },
        });
        let synced = self.presenter.sync(
            seen.as_ref().unwrap_or(&self.snapshot),
            self.ports.render.as_mut(),
        );
        self.snapshot.entities.truncate(from_server);
        self.aside.ground_asked = self.presenter.asks_ground();
        let wanted = self.presenter.take_wanted_characters();
        self.aside.characters_wanted.extend(wanted);
        if let Err(error) = synced {
            self.ports.telemetry.log(
                Severity::Error,
                "client",
                &format!("scene not presented: {error}"),
            );
        }
        self.ports.telemetry.end_span(span);
        let tilts = self.settings.touch.tilting != Tilting::Off;
        if self.tilt_watched != tilts {
            self.tilt_watched = tilts;
            self.ports.platform.watch_tilt(tilts);
        }
        let input = self.ports.platform.poll_input();
        if input.contains(&InputEvent::TiltRefused) && tilts {
            // The platform stopped by itself. Chosen again, it is asked again.
            self.tilt_watched = false;
            self.settings.touch.tilting = Tilting::Off;
            self.tell(TILT_REFUSED);
        }
        let viewport = self.ports.platform.viewport();
        let mut aside = std::mem::take(&mut self.aside);
        aside.door = self.door.stands;
        aside.fights = self.brawl.follow(self.status.as_ref(), real_seconds);
        // Asked for while the scene was presented, for the modules of this frame.
        self.aside.characters_wanted = std::mem::take(&mut aside.characters_wanted);
        self.aside.ground_asked = std::mem::take(&mut aside.ground_asked);
        for words in std::mem::take(&mut aside.tells) {
            self.tell(&words);
        }
        let presses = std::mem::take(&mut aside.presses);
        let moment = Moment::of(self.status.as_ref(), viewport, &aside)
            .scaled(self.settings.text_scale(viewport));
        let (mut input, steering) = self.devices.read(
            &input,
            &moment,
            real_seconds,
            &self.settings,
            (aside.raw_keys, aside.raw_buttons),
        );
        for key in presses {
            for pressed in [true, false] {
                input.push(InputEvent::Key { key, pressed });
            }
        }
        self.brawl.strikes(&input, self.status.as_ref());
        // It is read whatever is used, so that nothing old is felt on the first press
        // of a gamepad.
        let rumbles = self
            .status
            .as_ref()
            .map(|status| self.rumbler.read(status, real_seconds))
            .unwrap_or_default();
        let held = self.settings.pads.of(self.devices.in_hand(false).make);
        if held.rumble && self.devices.using() == Device::Gamepad {
            for rumble in rumbles {
                self.ports.platform.rumble(rumble);
            }
        }
        let mut on_screen = self.devices.widgets(&moment);
        self.interpreter
            .speak(self.settings.language, &self.settings.books);
        self.interpreter.label(&mut on_screen);
        let at_line = self.devices.at_line(&moment);
        let reworded = self
            .status
            .as_ref()
            .and_then(|status| self.devices.reword(status, viewport, &self.settings));
        // The last thing done to it: all that is done before reads English.
        let reworded = reworded
            .as_ref()
            .or(self.status.as_ref())
            .and_then(|status| self.interpreter.status(status))
            .or(reworded);
        let own_look = self.own_look();
        let Self {
            ports,
            modules,
            origin,
            input_pace,
            lead,
            car_lead,
            craft_lead,
            breaking,
            snapshot,
            status,
            session,
            speech,
            noises,
            damage,
            damage_news,
            view,
            started,
            exit_requested,
            save_wish,
            saved_games,
            server_chosen,
            door,
            aside,
            can_wait,
            steps,
            devices,
            settings,
            settings_keeper,
            runs_store,
            album_store,
            files,
            challenge_news,
            inspect_news,
            place_news,
            mod_sounds,
            narrator,
            health,
            ..
        } = self;
        let seen_tick = view.drawn_tick();
        let mut context = ClientContext {
            own_look,
            ports,
            snapshot,
            status: (film.as_ref().map(|film| &film.status))
                .or(reworded.as_ref())
                .or(status.as_ref()),
            film_sea_s: film.as_ref().map(|film| film.sea_s),
            waited: waits,
            damage: (damage, *damage_news),
            session,
            speech,
            noises,
            challenge_news,
            inspect_news,
            place_news,
            mod_sounds,
            input: &input,
            steering,
            on_screen: &on_screen,
            viewport,
            elapsed_seconds,
            real_seconds,
            origin,
            input_pace,
            lead,
            car_lead,
            craft_lead,
            breaking,
            seen_tick,
            view,
            exit_requested,
            save_wish,
            saved_games,
            server_chosen,
            door,
            aside,
            runs_store,
            album_store,
            files,
            can_wait: *can_wait,
            health,
            steps,
            device: devices.using(),
            devices,
            settings,
            told: narrator.told(),
            at_line,
        };
        if !*started {
            *started = true;
            for module in modules.iter_mut() {
                module.start(&mut context);
            }
        }
        for module in modules.iter_mut() {
            let span = context.ports.telemetry.begin_span(module.name());
            module.frame(&mut context);
            context.ports.telemetry.end_span(span);
        }
        let changed = settings_keeper
            .as_mut()
            .and_then(|keeper| keeper.keep(context.settings));
        if let Some(problem) = changed {
            context
                .ports
                .telemetry
                .log(Severity::Warning, "settings", &problem);
        }
        let told = Told {
            list: if !context.aside.list.is_empty() {
                &context.aside.list
            } else if let Some(status) = context.status.filter(|status| !status.panel.is_empty()) {
                &status.panel
            } else {
                &context.session.board
            },
            at_line,
            session: context.session,
            status: context.status,
            task: context.aside.task.as_ref(),
            pressed: input
                .iter()
                .any(|event| matches!(event, InputEvent::Key { pressed: true, .. })),
        };
        let mute = narrator.frame(
            &told,
            context.settings,
            real_seconds,
            context.ports.narrator.as_mut(),
        );
        if let Some(why) = mute {
            context.ports.telemetry.log(
                Severity::Warning,
                "narrator",
                &format!("nothing can be read aloud: {why}"),
            );
        }
        context
            .ports
            .telemetry
            .gauge("client.frame_ms", real_seconds * 1000.0);
        context.ports.telemetry.frame_mark();
        self.speech.clear();
        self.noises.clear();
        self.challenge_news.clear();
        self.inspect_news.clear();
        self.place_news.clear();
        self.mod_sounds.clear();
    }
}

/// How far from a player's own figure the lead looks for things in the
/// way, in metres: further than anyone on foot goes before the server
/// answers.
const SEEN_WITHIN_M: f64 = 12.0;
/// The radius a person shown to the client is taken to have, in metres:
/// the server's own for someone on foot.
const SEEN_PERSON_RADIUS_M: f64 = 0.3;

/// How upright a vehicle must stand to be in the way as a box on its
/// wheels: the least share of its up that is the ground's up, 0 to 1.
const UPRIGHT_LEAST: f64 = 0.8;

/// The boxes, vehicles and people the client is shown near its own player, as the
/// player's lead sees them.
fn seen_around(snapshot: &Snapshot, own: NetId) -> Vec<Seen> {
    let Some(me) = snapshot.entities.iter().find(|entity| entity.id == own) else {
        return Vec::new();
    };
    let frame = LocalFrame::at_ecef(me.transform.translation);
    snapshot
        .entities
        .iter()
        .filter(|entity| entity.id != own)
        .filter_map(|entity| {
            let at = frame.to_local(entity.transform.translation);
            if hypot(at.x, at.z) > SEEN_WITHIN_M {
                return None;
            }
            let scale = entity.transform.scale;
            let side = frame.direction_to_local((entity.transform.rotation * Vec3::X).as_dvec3());
            let flat = hypot(side.x, side.z);
            let axis = if flat > 0.5 {
                (side.x / flat, side.z / flat)
            } else {
                (1.0, 0.0)
            };
            match &entity.appearance {
                Appearance::Primitive { shape, size, .. } if shape.is_like_a_box() => {
                    // The door of a garage lies under its ceiling while it is open.
                    let is_door = matches!(
                        shape,
                        ow_session::PrimitiveShape::Prop(
                            ow_props::Prop::GarageDoor | ow_props::Prop::StationDoor
                        )
                    );
                    let up =
                        frame.direction_to_local((entity.transform.rotation * Vec3::Y).as_dvec3());
                    if is_door && up.y < UPRIGHT_LEAST {
                        return None;
                    }
                    let half = (
                        f64::from(size.x * scale.x) * 0.5,
                        f64::from(size.y * scale.y) * 0.5,
                        f64::from(size.z * scale.z) * 0.5,
                    );
                    Some(Seen::Box {
                        centre_m: (at.x, at.z),
                        axis,
                        half_m: (half.0, half.2),
                        reach_m: (at.y - half.1, at.y + half.1),
                    })
                }
                Appearance::Figure {
                    kind:
                        kind @ (StandIn::Car
                        | StandIn::Boat
                        | StandIn::Bus
                        | StandIn::GarbageTruck
                        | StandIn::GarbageTruckReaching
                        | StandIn::GarbageTruckTipping
                        | StandIn::Sweeper
                        | StandIn::MailTruck
                        | StandIn::IceCreamTruck
                        | StandIn::IceCreamTruckSelling
                        | StandIn::FoodTruck
                        | StandIn::Ambulance
                        | StandIn::AmbulanceHurrying
                        | StandIn::AmbulanceThere
                        | StandIn::FireEngine
                        | StandIn::FireEngineHurrying
                        | StandIn::FireEngineThere
                        | StandIn::PoliceCar
                        | StandIn::PoliceCarHurrying
                        | StandIn::PoliceCarThere
                        | StandIn::Tram
                        | StandIn::Locomotive
                        | StandIn::FreightLocomotive
                        | StandIn::Bike),
                    size,
                    ground_drop,
                    ..
                } => {
                    let up =
                        frame.direction_to_local((entity.transform.rotation * Vec3::Y).as_dvec3());
                    if up.y < UPRIGHT_LEAST {
                        return None;
                    }
                    let bottom = at.y - f64::from(ground_drop * scale.y);
                    // A boat is solid up to its deck.
                    let share = if *kind == StandIn::Boat {
                        DECK_UP_SHARE
                    } else {
                        1.0
                    };
                    let tall = size.y * scale.y * share;
                    Some(Seen::Box {
                        centre_m: (at.x, at.z),
                        axis,
                        half_m: (
                            f64::from(size.x * scale.x) * 0.5,
                            f64::from(size.z * scale.z) * 0.5,
                        ),
                        reach_m: (bottom, bottom + f64::from(tall)),
                    })
                }
                Appearance::Figure {
                    kind:
                        kind @ (StandIn::Plane
                        | StandIn::Seaplane
                        | StandIn::Helicopter
                        | StandIn::Jet
                        | StandIn::HeavyHelicopter),
                    size,
                    ground_drop,
                    ..
                } => {
                    // The body, for the wing and the rotor are over people's heads.
                    let (middle, body) = aircraft_body(*kind, *size, *ground_drop);
                    let back_m = f64::from(middle.z);
                    Some(Seen::Box {
                        centre_m: (at.x - axis.1 * back_m, at.z + axis.0 * back_m),
                        axis,
                        half_m: (f64::from(body.x) * 0.5, f64::from(body.z) * 0.5),
                        reach_m: (
                            at.y + f64::from(middle.y - body.y * 0.5),
                            at.y + f64::from(middle.y + body.y * 0.5),
                        ),
                    })
                }
                Appearance::Figure {
                    kind: StandIn::Person,
                    size,
                    ..
                } => {
                    let tall = f64::from(size.y * scale.y);
                    Some(Seen::Disc {
                        centre_m: (at.x, at.z),
                        radius_m: SEEN_PERSON_RADIUS_M,
                        reach_m: (at.y - tall, at.y + tall),
                    })
                }
                _ => None,
            }
        })
        .collect()
}

/// How far from a car what goes along with it may be, in metres, and how far its hitch may be
/// from what it holds.
const GOES_WITH_WITHIN_M: f64 = 12.0;
const HITCHED_WITHIN_M: f64 = 0.4;

/// A car as a client sees it: its kind, what a hitch goes by, where it is and how large.
type SeenCar = (CarKind, CarRules, Transform, Vec3);

fn car_in(entity: &ReplicatedEntity) -> Option<SeenCar> {
    let Appearance::Figure {
        kind: StandIn::Car,
        size,
        ground_drop,
        ..
    } = &entity.appearance
    else {
        return None;
    };
    // All that a hitch goes by is how long and how high up a car is.
    let rules = CarRules {
        length_m: size.z.into(),
        balance_height_m: (*ground_drop).into(),
        ..CarRules::default()
    };
    Some((CarKind::of_size(*size), rules, entity.transform, *size))
}

/// Where a car holds another behind it, or nothing where it does not.
fn held_at(ahead: &SeenCar, behind: &SeenCar) -> Option<DVec3> {
    let (kind, rules, at, _) = ahead;
    let (its_kind, its_rules, its, _) = behind;
    let point = |of: &Transform, at_m: Vec3| of.translation + of.rotation.rotate(at_m).as_dvec3();
    let hitches = HitchRules::default();
    [false, true].into_iter().find_map(|by_tail| {
        let hung = Hung::between((*kind, rules), (*its_kind, its_rules), by_tail, &hitches)?;
        let ball = point(at, hung.ball_m);
        (ball.distance(point(its, hung.eye_m)) < HITCHED_WITHIN_M).then_some(ball)
    })
}

/// How much farther back a craft larger than most is seen from, in metres.
const LARGE_CRAFT_M: f64 = 9.0;

/// How much farther back the camera has to be to see all that somebody drives, in metres: as
/// far as what a car has behind it on its hitch is long, and more for a large craft.
pub(crate) fn towed_m(entities: &[ReplicatedEntity], own: NetId) -> f64 {
    let own_car = entities.iter().find(|entity| entity.id == own);
    if let Some(Appearance::Figure { kind, .. }) = own_car.map(|entity| &entity.appearance)
        && matches!(
            kind,
            StandIn::Jet | StandIn::HeavyHelicopter | StandIn::HeavyHelicopterRunning
        )
    {
        return LARGE_CRAFT_M;
    }
    let Some(ahead) = own_car.and_then(car_in) else {
        return 0.0;
    };
    // What comes up onto a bed is to be seen before it is there.
    let own_m = if ahead.0 == CarKind::CarCarrier {
        LARGE_CRAFT_M * 0.5
    } else {
        0.0
    };
    let others = entities.iter().filter(|entity| {
        let at = entity.transform.translation;
        entity.id != own && at.distance(ahead.2.translation) <= GOES_WITH_WITHIN_M
    });
    others
        .filter_map(car_in)
        .find(|behind| held_at(&ahead, behind).is_some())
        .map_or(0.0, |(_, rules, ..)| rules.length_m)
        .max(own_m)
}

/// Whether somebody is on a seat that the server moves, and which is drawn a little in the past
/// as everything is. Drawn where they are by now, they would be ahead of it.
fn goes_with_a_seat(activity: PlayerActivity) -> bool {
    matches!(activity, PlayerActivity::OnSwing | PlayerActivity::OnSeesaw)
}

/// Has what a car pulls, and whoever sits on it in the open, keep up with it as it is drawn
/// at `at`.
fn lead_what_goes_with(entities: &mut [ReplicatedEntity], own: NetId, at: (DVec3, Quat)) {
    let own_car = entities.iter().find(|entity| entity.id == own);
    let Some((kind, rules, was, size)) = own_car.and_then(car_in) else {
        return;
    };
    let ground_drop = rules.balance_height_m as f32;
    let turned = at.1 * was.rotation.inverse();
    let moved = |point: DVec3| {
        at.0 + turned
            .rotate((point - was.translation).as_vec3())
            .as_dvec3()
    };
    let own_car = (kind, rules, was, size);
    for entity in entities.iter_mut().filter(|entity| entity.id != own) {
        let place_m = entity.transform.translation;
        if place_m.distance(was.translation) > GOES_WITH_WITHIN_M {
            continue;
        }
        if kind.is_open()
            && sits(entity)
            && sits_on(&entity.transform, &was, StandIn::Car, size, ground_drop)
        {
            entity.transform.translation = moved(place_m);
            entity.transform.rotation = (turned * entity.transform.rotation).normalize();
        } else if let Some(its) = car_in(entity) {
            // It goes where the hitch goes, and turns after it as the server says.
            if let Some(ball) = held_at(&own_car, &its) {
                entity.transform.translation += moved(ball) - ball;
            }
        }
    }
}

/// Whether an entity is somebody who sits.
fn sits(entity: &ReplicatedEntity) -> bool {
    matches!(
        entity.appearance,
        Appearance::Figure {
            kind: StandIn::Sitting
                | StandIn::Riding
                | StandIn::Paddling
                | StandIn::Kayaking
                | StandIn::Windsurfing,
            ..
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;
    use ow_math::{DVec3, Quat, Transform};
    use ow_session::ReplicatedEntity;

    #[test]
    fn a_poor_line_is_told_of_once_and_anew_only_after_it_was_good() {
        let mut line = LineNews::default();
        let mut told = |late_s: f64, for_s: u32| {
            let mut times = 0;
            for _ in 0..for_s * 10 {
                let before = line.is_told;
                line.hear(0.05, late_s, 0.1);
                times += u32::from(line.is_told && !before);
            }
            (times, line.is_told)
        };
        assert_eq!(told(0.1, 60), (0, false));
        assert_eq!(told(0.5, 1), (0, false), "a moment is not worth a word");
        assert_eq!(told(0.1, 5), (0, false));
        assert_eq!(told(0.5, 5), (1, true));
        assert_eq!(told(0.5, 60), (0, false));
        assert_eq!(told(0.2, 10), (0, false));
        assert_eq!(told(0.5, 10), (0, false), "it never was good for long");
        assert_eq!(told(0.2, 40), (0, false));
        assert_eq!(told(0.5, 5), (1, true));
    }

    #[test]
    fn whoever_plays_alone_has_a_look_that_they_see_and_change_a_little_at_a_time() {
        let mut client = Client::new(ClientPorts::null());
        let own = client.own_look();
        client.snapshot.entities.push(ReplicatedEntity {
            id: NetId(3),
            transform: Transform::default(),
            appearance: Appearance::Figure {
                kind: StandIn::Person,
                size: Vec3::new(0.5, 1.8, 0.3),
                color: crate::play::own_color(None),
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
            guise: None,
        });
        client.status = Some(PlayerStatus {
            follow: Some(NetId(3)),
            ..PlayerStatus::default()
        });
        client.wear_own_look();
        assert_eq!(client.snapshot.entities[0].guise, Some(own));
        client.set_identity(crate::lobby::DEFAULT_NAME, 7);
        assert_eq!(client.own_look(), own, "with others they look the same");
    }

    #[test]
    fn characters_that_are_wanted_come_to_who_makes_them() {
        struct Maker(std::sync::mpsc::Sender<std::collections::BTreeSet<u8>>);
        impl ClientModule for Maker {
            fn name(&self) -> &str {
                "maker"
            }
            fn frame(&mut self, context: &mut ClientContext<'_>) {
                let _ = self.0.send(context.take_wanted_characters());
            }
        }
        let (tell, told) = std::sync::mpsc::channel();
        let mut client = Client::new(ClientPorts::null());
        client.add_module(Box::new(Maker(tell)));
        client.frame(0.1);
        client.aside.characters_wanted.insert(4);
        client.frame(0.1);
        client.frame(0.1);
        let told: Vec<Vec<u8>> = told.try_iter().map(|it| it.into_iter().collect()).collect();
        assert_eq!(told, [vec![], vec![4], vec![]]);
    }

    #[test]
    fn the_ground_under_feet_is_asked_of_who_knows_it() {
        struct Land(std::sync::mpsc::Sender<usize>);
        impl ClientModule for Land {
            fn name(&self) -> &str {
                "land"
            }
            fn frame(&mut self, context: &mut ClientContext<'_>) {
                let found = context.take_ground_asked().into_iter();
                let found = found.map(|asked| GroundFound {
                    asked,
                    at: None,
                    toes: None,
                });
                let found: Vec<GroundFound> = found.collect();
                let _ = self.0.send(found.len());
                context.find_ground(found);
            }
        }
        let (tell, told) = std::sync::mpsc::channel();
        let mut client = Client::new(ClientPorts::null());
        client.add_module(Box::new(Land(tell)));
        let size = Vec3::new(0.5, 1.8, 0.3);
        client.snapshot.entities.push(ReplicatedEntity {
            id: NetId(3),
            transform: Transform::from_translation(DVec3::Y * 6.4e6),
            appearance: Appearance::figure(StandIn::Person, size, [1.0; 4]),
            guise: None,
        });
        client.status = Some(PlayerStatus {
            follow: Some(NetId(3)),
            ..PlayerStatus::default()
        });
        for _ in 0..3 {
            client.frame(0.1);
        }
        // Both feet of whoever stands there, once: in the frame after they were drawn first.
        assert_eq!(told.try_iter().collect::<Vec<_>>(), [0, 2, 0]);
    }

    #[test]
    fn a_car_on_its_wheels_is_in_the_way_and_one_on_its_side_is_not_a_box() {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 10.0));
        let figure = |kind, size, ground_drop| Appearance::Figure {
            kind,
            size,
            color: [1.0; 4],
            ground_drop,
            dents: ow_session::Dents::NONE,
        };
        let car = |tilt_rad: f32| {
            let turn = frame.orientation().as_quat() * Quat::from_axis_angle(Vec3::Z, tilt_rad);
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![
                    ReplicatedEntity {
                        id: NetId(1),
                        transform: Transform::from_translation(frame.origin),
                        appearance: figure(StandIn::Person, Vec3::new(0.5, 1.8, 0.3), 0.0),
                        guise: None,
                    },
                    ReplicatedEntity {
                        id: NetId(2),
                        transform: Transform::from_translation(
                            frame.to_world(DVec3::new(3.0, 0.6, -4.0)),
                        )
                        .with_rotation(turn),
                        appearance: figure(StandIn::Car, Vec3::new(1.8, 1.4, 4.4), 0.6),
                        guise: None,
                    },
                ],
            };
            seen_around(&snapshot, NetId(1))
        };
        let upright = car(0.0);
        let [
            Seen::Box {
                centre_m,
                half_m,
                reach_m,
                ..
            },
        ] = upright[..]
        else {
            panic!("the car is not seen as a box: {upright:?}");
        };
        assert!((centre_m.0 - 3.0).abs() < 0.01 && (centre_m.1 + 4.0).abs() < 0.01);
        assert!((half_m.0 - 0.9).abs() < 0.01 && (half_m.1 - 2.2).abs() < 0.01);
        assert!(reach_m.0.abs() < 0.01 && (reach_m.1 - 1.4).abs() < 0.01);
        assert!(car(std::f32::consts::FRAC_PI_2).is_empty());
    }

    #[test]
    fn a_crate_is_in_the_way_whatever_it_looks_like_and_a_ball_is_not() {
        use ow_props::{Broken, Prop};
        use ow_session::PrimitiveShape;
        let frame = LocalFrame::at(Geodetic::from_degrees(34.01, -118.49, 5.0));
        let is_seen = |shape: PrimitiveShape| {
            let own = Appearance::Primitive {
                shape: PrimitiveShape::Sphere,
                size: Vec3::ONE,
                color: [1.0; 4],
            };
            let thing = Appearance::Primitive {
                shape,
                size: Vec3::splat(0.6),
                color: [1.0; 4],
            };
            let at = |number, ahead_m: f64, appearance| ReplicatedEntity {
                id: NetId(number),
                transform: Transform::from_translation(
                    frame.to_world(DVec3::new(0.0, 0.3, -ahead_m)),
                ),
                appearance,
                guise: None,
            };
            let snapshot = Snapshot {
                tick: 1,
                entities: vec![at(1, 0.0, own), at(2, 2.0, thing)],
            };
            !seen_around(&snapshot, NetId(1)).is_empty()
        };
        assert!(is_seen(PrimitiveShape::Cuboid));
        assert!(is_seen(PrimitiveShape::Prop(Prop::Crate)));
        assert!(is_seen(PrimitiveShape::Broken(Broken::Brick)));
        assert!(!is_seen(PrimitiveShape::Prop(Prop::BeachBall)));
        assert!(!is_seen(PrimitiveShape::Broken(Broken::Leaves)));
    }

    #[test]
    fn what_is_on_the_hitch_is_told_from_what_stands_behind() {
        let made = CarRules::default();
        let car = |id: u64, kind: CarKind, south_m: f64| {
            let rules = kind.rules(&made);
            let size = Vec3::new(
                rules.width_m as f32,
                rules.height_m as f32,
                rules.length_m as f32,
            );
            ReplicatedEntity {
                id: NetId(id),
                transform: Transform::from_translation(DVec3::new(0.0, 0.0, south_m)),
                appearance: Appearance::Figure {
                    kind: StandIn::Car,
                    size,
                    ground_drop: rules.balance_height_m as f32,
                    color: [0.5, 0.5, 0.5, 1.0],
                    dents: Default::default(),
                },
                guise: Default::default(),
            }
        };
        let own = car(1, CarKind::Pickup, 0.0);
        let (kind, rules, ..) = car_in(&own).unwrap();
        let (its_kind, its_rules, _, its_size) = car_in(&car(2, CarKind::Trailer, 0.0)).unwrap();
        assert_eq!((kind, its_kind), (CarKind::Pickup, CarKind::Trailer));
        let hitches = HitchRules::default();
        let ends = Hung::between((kind, &rules), (its_kind, &its_rules), false, &hitches);
        let ends = ends.unwrap();
        let on_the_ball_m = f64::from(ends.ball_m.z - ends.eye_m.z);
        let seen = |south_m: f64| {
            let all = [own.clone(), car(2, CarKind::Trailer, south_m)];
            towed_m(&all, NetId(1))
        };
        assert!((seen(on_the_ball_m) - f64::from(its_size.z)).abs() < 1e-6);
        assert_eq!(seen(on_the_ball_m + 1.0), 0.0);
        assert_eq!(towed_m(std::slice::from_ref(&own), NetId(1)), 0.0);
        assert_eq!(towed_m(std::slice::from_ref(&own), NetId(9)), 0.0);
    }

    #[test]
    fn a_connection_closed_after_the_word_to_move_is_not_lost() {
        let mut news = SessionNews {
            welcome: Some(Welcome {
                name: "Ann".to_owned(),
                server_name: "West".to_owned(),
                max_players: 8,
                back: false,
                start: None,
                rules: String::new(),
            }),
            ended: Some("closed".to_owned()),
            comes_back: true,
            ..SessionNews::default()
        };
        assert!(news.is_coming_back() && news.standing().contains("lost"));
        assert!(!news.is_only_slow());
        // The word to move and the close came in one frame.
        news.move_to = Some(MoveTo {
            server_name: "East".to_owned(),
            address: "ws://localhost:1/".to_owned(),
        });
        assert_eq!(news.lost(), None);
        assert!(!news.is_coming_back());
        assert_eq!(news.standing(), "");
        assert!(news.is_only_slow());
        // The other server cannot be reached, so the player stays, and it counts.
        let mut client = Client::new(ClientPorts::null());
        client.session = news;
        assert!(client.is_joining_or_in());
        client.stay();
        assert!(!client.is_joining_or_in() && client.session().is_coming_back());
    }
}
