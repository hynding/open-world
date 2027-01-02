//! The mods of a session.
//!
//! The server lays the rules and the items of each mod over its own, puts
//! up its models once the ground under them is known, and calls its script:
//! `start()` once somebody is in the world, `joined()` for each player who
//! comes in, `tick(seconds)` once a second for each, `used(place)` when one
//! uses a place that has a `use` line, and `used_item(item)` when one uses
//! an item the mod brought. What mods make happen is in [`events`], and what they show players
//! to choose from in [`panels`].
//!
//! A script does what the mod's `may` line says and no more. It gets so many
//! calls a second and each so many operations. One that keeps failing or
//! runs too long is stopped, and the world goes on without it. All of it is
//! decided by the clock and the players' controls, so a replay runs it the
//! same way again.

mod events;
mod panels;

use self::events::{Events, RAISES_A_SECOND, Raised, WorldSeen};
use self::panels::PanelWords;
use super::offered::{MOD_PLACE_M, Sight};
use super::script::{Caller, Host};
use super::{PlayConfig, PlayServer, Player};
use crate::mod_files::{FileDesk, ModAsks};
use crate::mods::{Added, added_by};
use crate::{Members, ServerContext};
use ow_character::Mode;
use ow_geo::Geodetic;
use ow_inventory::Catalogue;
use ow_math::SeededRng;
use ow_mods::{
    FileDigest, FileKind, FileNote, HEARD_M, Mod, Permission, allowed_rules, arrange, conflicts,
};
use ow_port_net::{Delivery, PeerId};
use ow_port_script::{ScriptError, ScriptHandle, ScriptPort, ScriptValue};
use ow_port_telemetry::Severity;
use ow_rules::RuleSet;
use ow_scenario::Scenario;
use ow_session::{FileShown, ModShown, Modded};
use ow_weather::WeatherKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub use self::events::HAPPENINGS;

/// The most operations one call into a mod's script may use.
const OPERATION_BUDGET: u64 = 5_000;
/// How many calls into a mod's script there are in a second at most.
const CALLS_A_SECOND: u32 = 64;
/// How many functions of the world one of these calls may call, and how many
/// lines it may write to the server's log in a second.
const ASKS_A_CALL: u32 = 256;
const LINES_A_SECOND: u32 = 16;
/// How many sounds it may have played in a second.
const SOUNDS_A_SECOND: u32 = 8;
/// After this many calls that ran too long a mod's script is stopped, and
/// after this many that failed in any way.
const MOST_OVERRUNS: u32 = 3;
const MOST_FAILURES: u32 = 20;
/// The most players a mod remembers things for.
const MOST_KNOWN: usize = 1_024;
/// How much further up or down than a step somebody at a place may be, in
/// metres.
const LEVEL_WITHIN_M: f64 = 4.0;

/// Functions that only the script of a scenario may call: they are about its
/// steps.
pub const OF_SCENARIOS: [&str; 3] = ["step", "clock", "fail"];

/// The functions of a mod's script that are called, where it has them.
pub const CALLED: [(&str, &str); 10] = [
    ("start()", "once, when somebody is in the world"),
    ("joined()", "for each player who comes in"),
    (
        "tick(seconds)",
        "once a second for each player, with the seconds of play so far",
    ),
    ("used(place)", "when a player uses one of the mod's places"),
    (
        "used_item(item)",
        "when a player uses an item the mod brought",
    ),
    (
        "pressed(panel, button)",
        "when a player chooses a button of one of the mod's panels, which is closed by then",
    ),
    (
        "event_began(event)",
        "when a player becomes part of one of the mod's events, as it begins or as they come near",
    ),
    (
        "event_ended(event)",
        "when it is over, for each player who was part of it",
    ),
    (
        "heard(mod, name, value)",
        "when the script of a mod, this one too, has raised something for the player",
    ),
    (
        "happened(what)",
        "when the world or the player does something, by the words below",
    ),
];

/// The name of a function without what it takes.
fn bare(signature: &str) -> &str {
    signature.split('(').next().unwrap_or_default()
}

/// The functions a mod's script may call besides those of a scenario's,
/// with what each takes and gives.
pub const MOD_FUNCTIONS: [(&str, &str); 19] = [
    ("name()", "what the player is called"),
    ("players()", "how many players are in the world"),
    (
        "tell_all(text)",
        "shows every player a line for a few seconds",
    ),
    (
        "metres_to(place)",
        "metres over the ground from the player to one of the mod's places",
    ),
    (
        "take(item)",
        "takes one of an item from the player; false if they have none",
    ),
    (
        "send_to(latitude, longitude)",
        "puts the player on the ground at a place given in degrees; false while they ride, drive or are carried",
    ),
    (
        "play_sound(file)",
        "has the player hear one of the mod's sounds; false if there were too many in this second",
    ),
    (
        "play_sound_at(place, file, metres)",
        "the same from one of the mod's places, for everyone within that many metres",
    ),
    ("random()", "a number from 0 up to 1, another each time"),
    (
        "keep_for_all(name, value)",
        "keeps a truth, a number or text for the mod as long as the world runs",
    ),
    (
        "kept_for_all(name)",
        "what was kept for the mod under a name, or nothing",
    ),
    (
        "begin_event(event)",
        "has one of the mod's events begin; false if it goes on already",
    ),
    (
        "end_event(event)",
        "ends one of the mod's events; false if it does not go on",
    ),
    ("going_on(event)", "whether one of the mod's events goes on"),
    (
        "raise(name, value)",
        "has heard(mod, name, value) called for the player in every mod; false if there was too much in this second",
    ),
    (
        "show_panel(panel)",
        "shows the player one of the mod's panels; false while they have something else open or no hand free",
    ),
    (
        "close_panel()",
        "closes the mod's panel if the player has one open",
    ),
    (
        "set_words(panel, part, words)",
        "puts other words on a part of a panel for the player: title, text, text-2 or a button; a part without words is not shown",
    ),
    (
        "show_board(words)",
        "keeps a line before the player while they have no task; \"\" takes it away",
    ),
];

/// What a mod has to ask for to call a function, or `None` for one that
/// changes nothing but what the script says and remembers.
pub fn permission_for(function: &str) -> Option<Permission> {
    match function {
        "give_money" | "give" | "take" | "send_to" => Some(Permission::Players),
        "set_hour" | "set_weather" => Some(Permission::Weather),
        "light_fire" | "quake" | "landslide" | "break_bridge" | "surge" | "tsunami"
        | "waterspout" | "cut_power" | "fail_quarter" | "burst_main" | "leak_gas" | "light_gas"
        | "burn_car" => Some(Permission::Disasters),
        _ => None,
    }
}

/// Values kept under names.
pub(super) type Kept = BTreeMap<String, ScriptValue>;

/// A mod in a session.
pub(super) struct Loaded {
    pub(super) it: Mod,
    /// The number of its first place among those of all mods.
    first_place: usize,
    handle: Option<ScriptHandle>,
    started: bool,
    /// Whether its script has been stopped for good.
    stopped: bool,
    failures: u32,
    overruns: u32,
    calls_left: u32,
    lines_left: u32,
    sounds_left: u32,
    raises_left: u32,
    /// How its events stand.
    events: Events,
    /// Whether its script has a function for what happens in the world.
    wants_to_know: bool,
    /// What it has put on its panels, by the number each player is remembered by.
    words: BTreeMap<u64, PanelWords>,
    /// The number of its first file among those of all mods.
    first_file: usize,
    /// What players are told of its files.
    files: Vec<FileShown>,
    /// What it keeps for each player, by their device or else connection.
    kept: BTreeMap<u64, Kept>,
    pub(super) kept_for_all: Kept,
}

impl Loaded {
    /// Whether it may write one more line to the log this second.
    pub(super) fn may_log(&mut self) -> bool {
        let may = self.lines_left > 0;
        self.lines_left = self.lines_left.saturating_sub(1);
        may
    }

    /// One of its sounds, once, as players are told of it, if there may be one
    /// more this second.
    pub(super) fn sound(
        &mut self,
        file: &str,
        place: Option<usize>,
        within_m: f64,
    ) -> Result<Option<Modded>, String> {
        let mut files = self.it.things.files.iter();
        let number = files
            .position(|note| note.name == file && note.kind == FileKind::Sound)
            .ok_or_else(|| format!("the mod brings no sound called {file:?}"))?;
        if self.sounds_left == 0 {
            return Ok(None);
        }
        self.sounds_left -= 1;
        Ok(Some(Modded::Sound {
            file: (self.first_file + number) as u32,
            place: place.map(|place| (self.first_place + place) as u32),
            within_m: within_m.clamp(HEARD_M.0, HEARD_M.1) as f32,
        }))
    }

    /// What it keeps for a player. `None` when it remembers too many already.
    pub(super) fn kept_for(&mut self, who: u64) -> Option<&mut Kept> {
        if self.kept.len() >= MOST_KNOWN && !self.kept.contains_key(&who) {
            return None;
        }
        Some(self.kept.entry(who).or_default())
    }

    /// What it has put on its panels for a player, with the same limit.
    fn words_for(&mut self, who: u64) -> Option<&mut PanelWords> {
        if self.words.len() >= MOST_KNOWN && !self.words.contains_key(&who) {
            return None;
        }
        Some(self.words.entry(who).or_default())
    }
}

/// The mods of a session.
pub(super) struct Mods {
    pub(super) loaded: Vec<Loaded>,
    /// What was wrong with them, until it has been said.
    problems: Vec<String>,
    tried: bool,
    /// The last whole second of play the scripts were called for.
    second: u64,
    /// The players whose scripts have been told that they joined.
    joined: BTreeSet<PeerId>,
    /// The players who have been sent what there is to draw.
    told: BTreeSet<PeerId>,
    /// How high the feet of the places are that are known, by number.
    feet: BTreeMap<u32, f64>,
    /// Hands out the files they bring.
    desk: FileDesk,
    /// The sounds that scripts have had played since they were last sent, and
    /// to whom each goes.
    pub(super) sounds: Vec<(PeerId, Modded)>,
    pub(super) random: SeededRng,
    /// What scripts have raised since the last step.
    raised: Vec<Raised>,
    /// What was last seen of the world.
    seen: WorldSeen,
    /// The line that the script of a mod keeps before a player.
    boards: BTreeMap<PeerId, (usize, String)>,
    /// The number each player is remembered by.
    known_as: BTreeMap<PeerId, u64>,
}

/// What is known of a session's mods, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModWatch {
    /// The identifiers of those in use, in order.
    pub mods: Vec<String>,
    /// Those whose scripts were stopped.
    pub stopped: Vec<String>,
    /// How many of their places stand.
    pub standing: usize,
    /// How many files they bring.
    pub files: usize,
    /// The events that go on, each as `MOD/EVENT`.
    pub events: Vec<String>,
}

/// The rules of mods, those they may set, one laid over the other, and what
/// was wrong with the rest.
fn rules_of(mods: &[Mod], arcade: bool) -> (RuleSet, Vec<String>) {
    let mut rules = RuleSet::new();
    let mut problems = Vec::new();
    if mods.iter().all(|it| it.rules.is_empty()) {
        return (rules, problems);
    }
    // Every rule there is, as it is without mods.
    let mut plain = PlayConfig::free_play(Geodetic::new(0.0, 0.0, 0.0), 0.0);
    plain.arcade = arcade;
    let usual = PlayServer::new(plain).rules_in_force();
    for it in mods {
        let (allowed, refused) = allowed_rules(&it.rules, &usual);
        rules.overlay(&allowed);
        problems.extend(refused.into_iter().map(|why| format!("{}: {why}", it.id)));
    }
    (rules, problems)
}

/// The items of the framework with those of mods laid over them in order.
pub(super) fn catalogue_with(mods: &[Mod]) -> Catalogue {
    let mut catalogue = Catalogue::built_in();
    for it in mods {
        catalogue.extend(it.items.clone());
    }
    catalogue
}

/// Mods made ready for a session: those that can be used, in order, the
/// rules they set, and what there is to say about the rest.
pub(super) fn ready(mods: Vec<Mod>, arcade: bool) -> (Vec<Mod>, RuleSet, Vec<String>) {
    let (mods, mut problems) = arrange(mods);
    let (rules, refused) = rules_of(&mods, arcade);
    problems.extend(refused);
    problems.extend(conflicts(&mods));
    (mods, rules, problems)
}

/// Puts the missions of mods among those of a world, in order: one with the name of one that is
/// there stands in its place. The one that a session is `given` stays as it is.
pub(super) fn lay_missions(mods: &[Mod], missions: &mut Vec<Scenario>, given: Option<&str>) {
    let all = mods.iter().flat_map(|it| &it.missions);
    for mission in all.filter(|it| given != Some(it.id.as_str())) {
        match missions.iter_mut().find(|had| had.id == mission.id) {
            Some(had) => had.clone_from(mission),
            None => missions.push(mission.clone()),
        }
    }
}

/// What is wrong with the missions of a mod as one follows from another. Where one follows from
/// a mission of somewhere else, nothing can be said of that.
fn story_slips(it: &Mod) -> Vec<String> {
    let is_own = |id: &str| it.missions.iter().any(|mission| mission.id == id);
    let asked = |mission: &Scenario| {
        (mission.asked_of_before().iter())
            .all(|fact| is_own(fact.split('/').next().unwrap_or_default()))
    };
    if it.missions.iter().all(asked) {
        ow_scenario::story_problems(&it.missions)
    } else {
        Vec::new()
    }
}

/// What a mod holds, a line for each kind of thing.
fn held_by(it: &Mod) -> String {
    let may: Vec<&str> = it
        .may
        .iter()
        .map(|permission| permission.allows())
        .collect();
    format!(
        "{} rules, {} items, {} models, {} places, {} characters, {} events, {} panels, {} missions, {} files, {}",
        it.rules.len(),
        it.items.len(),
        it.things.models.len(),
        it.things.places.len(),
        it.things.characters.len(),
        it.events.len(),
        it.panels.len(),
        it.missions.len(),
        it.things.files.len(),
        match (it.script.is_empty(), may.is_empty()) {
            (true, _) => "no script".to_owned(),
            (false, true) => "a script that may change nothing".to_owned(),
            (false, false) => format!("a script that may {}", may.join(", ")),
        }
    )
}

/// What whoever writes a mod or thinks of using one wants to know of it
/// before it is in a world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModLookedOver {
    /// What it holds and what its script may change.
    pub holds: String,
    /// What is wrong with it. A world would go on without these parts.
    pub problems: Vec<String>,
}

/// The script without its comments, and with what it has in quotes taken out of it: the words
/// before each bracket, and the text right after it.
fn calls_in(script: &str) -> Vec<(String, Option<String>)> {
    let mut calls: Vec<(String, Option<String>)> = Vec::new();
    let mut word = String::new();
    let mut letters = script.chars().peekable();
    // Whether nothing but space has come since the last bracket opened.
    let mut is_first = false;
    while let Some(letter) = letters.next() {
        match letter {
            '/' if letters.peek() == Some(&'/') => {
                letters.by_ref().find(|letter| *letter == '\n');
            }
            '/' if letters.peek() == Some(&'*') => {
                let mut before = ' ';
                letters.by_ref().find(|letter| {
                    let ends = before == '*' && *letter == '/';
                    before = *letter;
                    ends
                });
            }
            '"' => {
                let mut text = String::new();
                while let Some(letter) = letters.next().filter(|letter| *letter != '"') {
                    text.push(if letter == '\\' {
                        letters.next().unwrap_or_default()
                    } else {
                        letter
                    });
                }
                let goes_on = letters.clone().find(|letter| !letter.is_whitespace());
                if is_first
                    && matches!(goes_on, Some(',' | ')'))
                    && let Some(call) = calls.last_mut()
                {
                    call.1 = Some(text);
                }
                is_first = false;
                word.clear();
            }
            '(' => {
                if !word.is_empty() {
                    calls.push((std::mem::take(&mut word), None));
                    is_first = true;
                }
            }
            letter if letter.is_alphanumeric() || letter == '_' => {
                word.push(letter);
                is_first = false;
            }
            letter => {
                is_first &= letter.is_whitespace();
                word.clear();
            }
        }
    }
    calls
}

/// What a script would fail over when it came to it: functions it may not call, and names of
/// things that its mod has not.
fn script_slips(it: &Mod) -> Vec<String> {
    let mut slips = BTreeSet::new();
    for (function, named) in calls_in(&it.script) {
        if let Some(permission) =
            permission_for(&function).filter(|it_may| !it.may.contains(it_may))
        {
            slips.insert(format!(
                "the script calls {function}, for which the mod has to say \"may {}\"",
                permission.word()
            ));
        }
        let Some(named) = named else {
            continue;
        };
        let (kind, is_there) = match function.as_str() {
            "begin_event" | "end_event" | "going_on" => {
                ("event", it.events.iter().any(|event| event.name == named))
            }
            "show_panel" | "set_words" => {
                ("panel", it.panels.iter().any(|panel| panel.name == named))
            }
            "metres_to" | "play_sound_at" => {
                let mut places = it.things.places.iter();
                ("place", places.any(|place| place.name == named))
            }
            "play_sound" => {
                let mut files = it.things.files.iter();
                let is_sound = |note: &FileNote| note.kind == FileKind::Sound;
                (
                    "sound",
                    files.any(|note| note.name == named && is_sound(note)),
                )
            }
            _ => continue,
        };
        if !is_there {
            slips.insert(format!(
                "the script calls {function}({named:?}), and the mod has no {kind} called that"
            ));
        }
    }
    slips.into_iter().collect()
}

/// Looks a mod over without playing: whether its rules may be set, and
/// whether `script` can read its script. What needs other mods is not
/// looked at.
pub fn look_over(it: &Mod, script: &mut dyn ScriptPort) -> ModLookedOver {
    let (_, mut problems) = rules_of(std::slice::from_ref(it), false);
    if !it.script.is_empty() {
        match script.load(&it.id, &it.script) {
            Ok(handle) => {
                let called = CALLED.map(|(signature, _)| bare(signature));
                if !called.iter().any(|name| script.has_function(handle, name)) {
                    problems.push(format!(
                        "the script has none of the functions that are called: {}",
                        called.join(", ")
                    ));
                }
                let _ = script.unload(handle);
            }
            Err(error) => problems.push(format!("the script does not read: {error}")),
        }
    }
    problems.extend(script_slips(it));
    problems.extend(story_slips(it));
    let words = catalogue_with(std::slice::from_ref(it));
    for mission in &it.missions {
        for item in mission
            .items_named()
            .iter()
            .filter(|word| words.get(word).is_none())
        {
            problems.push(format!(
                "the mission {} is about the item {item:?}, and there is none called that",
                mission.id
            ));
        }
    }
    let weathers = it.events.iter().filter(|event| !event.weather.is_empty());
    for event in weathers.filter(|event| WeatherKind::from_words(&event.weather).is_none()) {
        problems.push(format!(
            "the event {} waits for the weather {:?}, and there is none called that",
            event.name, event.weather
        ));
    }
    ModLookedOver {
        holds: held_by(it),
        problems,
    }
}

impl Mods {
    /// How many characters there are for players to be.
    pub(super) fn characters(&self) -> usize {
        let all = self.loaded.iter();
        all.map(|loaded| loaded.it.things.characters.len()).sum()
    }

    pub(super) fn new(mods: &[Mod], problems: Vec<String>, seed: u64) -> Self {
        let (mut first_place, mut first_file) = (0, 0);
        let contents = |it: &Mod| -> Vec<Arc<[u8]>> {
            let notes = it.things.files.iter();
            // One without its files is left out before it comes here.
            notes
                .map(|note| it.files.get(&note.name).map(Arc::clone).unwrap_or_default())
                .collect()
        };
        let desk = FileDesk::new(mods.iter().flat_map(contents).collect());
        let loaded = mods
            .iter()
            .map(|it| {
                let first = first_place;
                first_place += it.things.places.len();
                let before = first_file;
                first_file += it.things.files.len();
                Loaded {
                    it: it.clone(),
                    first_place: first,
                    handle: None,
                    started: false,
                    stopped: false,
                    failures: 0,
                    overruns: 0,
                    calls_left: CALLS_A_SECOND,
                    lines_left: LINES_A_SECOND,
                    sounds_left: SOUNDS_A_SECOND,
                    raises_left: RAISES_A_SECOND,
                    events: Events::of(it),
                    wants_to_know: false,
                    words: BTreeMap::new(),
                    first_file: before,
                    files: (contents(it).iter())
                        .map(|bytes| FileShown {
                            bytes: bytes.len() as u32,
                            digest: FileDigest::of(bytes),
                        })
                        .collect(),
                    kept: BTreeMap::new(),
                    kept_for_all: Kept::new(),
                }
            })
            .collect();
        Self {
            loaded,
            problems,
            tried: false,
            second: 0,
            joined: BTreeSet::new(),
            told: BTreeSet::new(),
            feet: BTreeMap::new(),
            desk,
            sounds: Vec::new(),
            random: SeededRng::new(seed).fork(0x006d_6f64),
            raised: Vec::new(),
            seen: WorldSeen::default(),
            boards: BTreeMap::new(),
            known_as: BTreeMap::new(),
        }
    }

    /// What all of them put in the world, in the order of its numbers.
    pub(super) fn added(mods: &[Mod]) -> Vec<Added> {
        mods.iter()
            .flat_map(|it| added_by(&it.title, &it.things))
            .collect()
    }

    /// The mod that has the last word on an item, if one has.
    fn brought(&self, item: &str) -> Option<usize> {
        self.loaded
            .iter()
            .rposition(|loaded| loaded.it.items.get(item).is_some())
    }

    /// Whether a script is there to say what using an item does.
    pub(super) fn answers_for(&self, item: &str) -> bool {
        self.brought(item)
            .and_then(|index| self.loaded.get(index))
            .is_some_and(|loaded| loaded.handle.is_some() && !loaded.stopped)
    }

    /// What a player who comes in is told.
    fn world(&self) -> Vec<u8> {
        let shown = self.loaded.iter().map(|loaded| ModShown {
            id: loaded.it.id.clone(),
            title: loaded.it.title.clone(),
            version: loaded.it.version,
            things_text: loaded.it.things_text.clone(),
            things: loaded.it.things.clone(),
            files: loaded.files.clone(),
        });
        Modded::World(shown.collect()).encode()
    }
}

/// The number a player is remembered by: that of their device, or of their
/// connection where they gave none.
fn number_of(peer: PeerId, token: u64) -> u64 {
    if token == 0 { peer.0 } else { token }
}

impl PlayServer {
    /// Calls a function of a mod's script for a player, if the script has it
    /// and may still be called.
    fn call_mod(
        &mut self,
        index: usize,
        function: &str,
        arguments: &[ScriptValue],
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> Option<ScriptValue> {
        let loaded = self.mods.loaded.get_mut(index)?;
        let handle = loaded.handle.filter(|_| !loaded.stopped)?;
        if !context.ports.script.has_function(handle, function) || loaded.calls_left == 0 {
            return None;
        }
        loaded.calls_left -= 1;
        let member = context
            .world
            .resource::<Members>()
            .and_then(|members| members.of(peer));
        let who = number_of(peer, member.map_or(0, |member| member.token));
        self.mods.known_as.insert(peer, who);
        let caller = Caller::Mod {
            index,
            who,
            name: member.map_or_else(String::new, |member| member.name.clone()),
        };
        let ports = &mut *context.ports;
        let mut host = Host {
            server: self,
            peer: Some(peer),
            seconds: context.clock.simulated_seconds(),
            telemetry: &mut *ports.telemetry,
            caller,
            asks_left: ASKS_A_CALL,
        };
        let outcome = ports
            .script
            .call(handle, function, arguments, &mut host, OPERATION_BUDGET);
        let error = match outcome {
            Ok(value) => return Some(value),
            Err(error) => error,
        };
        let loaded = self.mods.loaded.get_mut(index)?;
        loaded.failures += 1;
        loaded.overruns += u32::from(error == ScriptError::BudgetExceeded);
        loaded.stopped = loaded.overruns >= MOST_OVERRUNS || loaded.failures >= MOST_FAILURES;
        if loaded.failures == 1 || loaded.stopped {
            let then = if loaded.stopped {
                ". It is stopped, and the world goes on without it"
            } else {
                ""
            };
            ports.telemetry.log(
                Severity::Warning,
                "mods",
                &format!(
                    "the script of {} failed in {function}: {error}{then}",
                    loaded.it.id
                ),
            );
        }
        None
    }

    /// Says what mods there are and loads their scripts.
    fn load_mods(&mut self, context: &mut ServerContext<'_>) {
        let ports = &mut *context.ports;
        for problem in std::mem::take(&mut self.mods.problems) {
            ports.telemetry.log(Severity::Warning, "mods", &problem);
        }
        for loaded in &mut self.mods.loaded {
            let it = &loaded.it;
            let line = format!("{} {} is in use: {}", it.id, it.version, held_by(it));
            ports.telemetry.log(Severity::Info, "mods", &line);
            if it.script.is_empty() {
                continue;
            }
            if !ports.script.capabilities().executes {
                ports.telemetry.log(
                    Severity::Warning,
                    "mods",
                    &format!("{} has a script and this server cannot run scripts", it.id),
                );
                continue;
            }
            match ports.script.load(&it.id, &it.script) {
                Ok(handle) => {
                    loaded.wants_to_know = ports.script.has_function(handle, "happened");
                    loaded.handle = Some(handle);
                }
                Err(error) => ports.telemetry.log(
                    Severity::Warning,
                    "mods",
                    &format!("the script of {} was not loaded: {error}", it.id),
                ),
            }
        }
    }

    /// One tick of the mods.
    pub(super) fn step_mods(&mut self, context: &mut ServerContext<'_>) {
        if !self.mods.tried {
            self.mods.tried = true;
            self.load_mods(context);
        }
        if self.mods.loaded.is_empty() {
            return;
        }
        self.tell_mods(context);
        self.hand_out_files(context);
        let players = &self.players;
        self.mods.joined.retain(|peer| players.contains_key(peer));
        self.mods
            .boards
            .retain(|peer, _| players.contains_key(peer));
        self.mods
            .known_as
            .retain(|peer, _| players.contains_key(peer));
        let present: Vec<PeerId> = players
            .iter()
            .filter(|(_, player)| player.world_known)
            .map(|(peer, _)| *peer)
            .collect();
        let second = context.clock.simulated_seconds().floor() as u64;
        let ticks = second > self.mods.second;
        self.mods.second = second;
        if ticks {
            for loaded in &mut self.mods.loaded {
                loaded.calls_left = CALLS_A_SECOND;
                loaded.lines_left = LINES_A_SECOND;
                loaded.sounds_left = SOUNDS_A_SECOND;
                loaded.raises_left = RAISES_A_SECOND;
            }
        }
        let new: Vec<PeerId> = present
            .iter()
            .copied()
            .filter(|peer| !self.mods.joined.contains(peer))
            .collect();
        let Some(first) = present.first().copied() else {
            return;
        };
        for index in 0..self.mods.loaded.len() {
            if let Some(loaded) = self.mods.loaded.get_mut(index)
                && !loaded.started
            {
                loaded.started = true;
                self.call_mod(index, "start", &[], first, context);
            }
            for peer in &new {
                self.call_mod(index, "joined", &[], *peer, context);
            }
        }
        // What happens comes before what is done every second, which may use up the calls.
        self.tell_raised(context);
        if ticks {
            self.tell_happenings(&present, context);
        }
        self.step_events(&present, ticks, context);
        for index in 0..self.mods.loaded.len() {
            if !ticks {
                break;
            }
            // Where there are more players than calls, each second begins
            // with another of them.
            let from = second as usize % present.len();
            for peer in present.iter().cycle().skip(from).take(present.len()) {
                let seconds = [ScriptValue::Int(second as i64)];
                self.call_mod(index, "tick", &seconds, *peer, context);
            }
        }
        self.mods.joined.extend(new);
        let loaded = &self.mods.loaded;
        let watch = ModWatch {
            mods: loaded.iter().map(|it| it.it.id.clone()).collect(),
            stopped: (loaded.iter().filter(|it| it.stopped))
                .map(|it| it.it.id.clone())
                .collect(),
            standing: self.mods.feet.len(),
            files: loaded.iter().map(|it| it.files.len()).sum(),
            events: (loaded.iter())
                .flat_map(|loaded| {
                    let events = loaded.events.all_going();
                    let events = events.filter_map(|number| loaded.it.events.get(number));
                    events.map(|event| format!("{}/{}", loaded.it.id, event.name))
                })
                .collect(),
        };
        context.world.insert_resource(watch);
    }

    /// Tells players who have come in what mods there are, and everybody of
    /// ground that has just become known under a place.
    fn tell_mods(&mut self, context: &mut ServerContext<'_>) {
        let net = context.ports.net.as_mut();
        let players = &self.players;
        self.mods.told.retain(|peer| players.contains_key(peer));
        // One that cannot be sent to is on its way out.
        let known = self.landmarks.take_feet();
        if !known.is_empty() {
            let message = Modded::Feet(known.clone()).encode();
            for peer in &self.mods.told {
                let _ = net.send(*peer, Delivery::ReliableOrdered, message.clone());
            }
            self.mods.feet.extend(known);
        }
        let mut world = None;
        for peer in players.keys() {
            if !self.mods.told.insert(*peer) {
                continue;
            }
            let world = world.get_or_insert_with(|| self.mods.world());
            let _ = net.send(*peer, Delivery::ReliableOrdered, world.clone());
            let feet = self.mods.feet.iter().map(|(place, m)| (*place, *m));
            let feet = Modded::Feet(feet.collect()).encode();
            let _ = net.send(*peer, Delivery::ReliableOrdered, feet);
        }
    }

    /// Gives players the parts of files they have asked for, and sends the
    /// sounds that scripts had played.
    fn hand_out_files(&mut self, context: &mut ServerContext<'_>) {
        let asks = context
            .world
            .resource_mut::<ModAsks>()
            .map(|asks| std::mem::take(&mut asks.0))
            .unwrap_or_default();
        self.mods.desk.hear(asks);
        let told = &self.mods.told;
        let given = self.mods.desk.hand_out(|peer| told.contains(&peer));
        let sounds = std::mem::take(&mut self.mods.sounds);
        for (peer, message) in given.into_iter().chain(sounds) {
            // One that cannot be sent to is on its way out.
            let _ = (context.ports.net).send(peer, Delivery::ReliableOrdered, message.encode());
        }
    }

    /// The place of a mod a player could use, by its mod and its number
    /// there: the nearest.
    fn mod_place_near(&self, player: &Player) -> Option<(usize, usize)> {
        if self.mods.loaded.is_empty()
            || !Self::has_hands_free(player)
            || player.character.mode != Mode::OnFoot
        {
            return None;
        }
        let mut nearest: Option<(f64, (usize, usize))> = None;
        for (index, loaded) in self.mods.loaded.iter().enumerate() {
            if loaded.stopped {
                continue;
            }
            for (number, place) in loaded.it.things.places.iter().enumerate() {
                let Some(offer) = &place.offer else {
                    continue;
                };
                let foot = self.mods.feet.get(&((loaded.first_place + number) as u32));
                let Some(height_m) = foot else {
                    continue;
                };
                let foot = Geodetic::from_degrees(place.at_deg.0, place.at_deg.1, *height_m);
                let (away_m, up_m) = super::town::apart(player.place, foot);
                if away_m <= offer.within_m
                    && up_m.abs() <= LEVEL_WITHIN_M
                    && nearest.is_none_or(|(best_m, _)| away_m < best_m)
                {
                    nearest = Some((away_m, (index, number)));
                }
            }
        }
        nearest.map(|(_, it)| it)
    }

    /// The place of a mod a player could use.
    pub(super) fn mod_place_sight(&self, player: &Player) -> Option<Sight> {
        let (index, number) = self.mod_place_near(player)?;
        let loaded = self.mods.loaded.get(index)?;
        let place = loaded.it.things.places.get(number)?;
        let foot_m = self
            .mods
            .feet
            .get(&((loaded.first_place + number) as u32))?;
        let foot = Geodetic::from_degrees(place.at_deg.0, place.at_deg.1, *foot_m);
        Some(Sight::spot(foot, 0.0, MOD_PLACE_M))
    }

    /// What the use control would do at a place of a mod, which goes without saying once what
    /// it opens is open.
    pub(super) fn mod_prompt(&self, player: &Player) -> Option<String> {
        if matches!(player.panel, super::Panel::OfMod { .. }) {
            return None;
        }
        let (index, number) = self.mod_place_near(player)?;
        let place = self.mods.loaded.get(index)?.it.things.places.get(number)?;
        Some(format!("Press E to {}", place.offer.as_ref()?.words))
    }

    /// The use control at a place of a mod. Returns whether the press was
    /// used up.
    pub(super) fn use_mod_place(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let near = self
            .players
            .get(&peer)
            .and_then(|player| self.mod_place_near(player));
        let Some((index, number)) = near else {
            return false;
        };
        let name = (self.mods.loaded.get(index))
            .and_then(|loaded| loaded.it.things.places.get(number))
            .map(|place| place.name.clone())
            .unwrap_or_default();
        self.call_mod(index, "used", &[ScriptValue::Text(name)], peer, context);
        true
    }

    /// Tells the mod that brought an item that a player used one.
    pub(super) fn tell_mod_of_item(
        &mut self,
        peer: PeerId,
        item: &str,
        context: &mut ServerContext<'_>,
    ) {
        if let Some(index) = self.mods.brought(item) {
            let item = [ScriptValue::Text(item.to_owned())];
            self.call_mod(index, "used_item", &item, peer, context);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::HOST_FUNCTIONS;

    #[test]
    fn every_function_that_changes_the_world_has_to_be_asked_for() {
        // What a script may do unasked. Whoever adds a function decides here
        // which it is.
        let free = [
            "log",
            "say",
            "seconds",
            "hour",
            "weather",
            "rain",
            "wind",
            "temperature",
            "activity",
            "speed",
            "height",
            "health",
            "latitude",
            "longitude",
            "distance_to",
            "money",
            "count",
            "has",
            "people",
            "cars",
            "fires",
            "shaking",
            "flood",
            "power",
            "quarter_has",
            "keep",
            "kept",
            "name",
            "players",
            "tell_all",
            "waterspouts",
            "metres_to",
            "random",
            "play_sound",
            "play_sound_at",
            "keep_for_all",
            "kept_for_all",
            "begin_event",
            "end_event",
            "going_on",
            "raise",
            "show_panel",
            "close_panel",
            "set_words",
            "show_board",
        ];
        for (signature, _) in HOST_FUNCTIONS.iter().chain(&MOD_FUNCTIONS) {
            let name = signature.split('(').next().unwrap_or_default();
            let ways = [
                free.contains(&name),
                permission_for(name).is_some(),
                OF_SCENARIOS.contains(&name),
            ];
            assert_eq!(ways.iter().filter(|way| **way).count(), 1, "{name}");
        }
    }

    #[test]
    fn slips_in_a_script_are_found_before_it_runs() {
        let text = "mod a\ntitle A\nversion 1\nfor 1\nmay weather\npanel menu\ntitle M\nend panel\n\
                    script\nfn tick(s) {\n// give(\"x\");\n/* quake(3) */ say(\"take(1)\");\n\
                    set_hour(3); show_panel(\"menu\"); show_panel( \"list\" );\n\
                    give(\"bread\"); show_panel(\"me\" + \"nu\"); going_on(\"fair\");\n}\nend script\n";
        let slips = script_slips(&Mod::parse(text).unwrap());
        assert_eq!(slips.len(), 3, "{slips:?}");
        assert!(slips[0].contains("calls give,") && slips[0].contains("may players"));
        assert!(slips[1].contains("no event") && slips[2].contains("\"list\""));
    }

    #[test]
    fn a_rule_that_is_not_there_or_goes_too_far_is_left_out() {
        let text = "mod a\ntitle A\nversion 1\nfor 1\nrules\n\
                    traffic.density 0.5\ntrafic.density 1\ntide.enabled 70\nend rules\n";
        let (rules, problems) = rules_of(&[Mod::parse(text).unwrap()], false);
        assert_eq!(rules.get("traffic.density"), Some(0.5));
        assert_eq!((rules.iter().count(), problems.len()), (1, 2));
    }

    #[test]
    fn items_of_a_later_mod_have_their_way() {
        let water = |price: u32| {
            let text = format!(
                "mod w{price}\ntitle W\nversion 1\nfor 1\nitems\nitem water\n\
                 name Water\nmass 1\nprice {price}\nend items\n"
            );
            Mod::parse(&text).unwrap()
        };
        let catalogue = catalogue_with(&[water(3), water(4)]);
        assert_eq!(catalogue.get("water").unwrap().price_cents, 400);
        assert_eq!(catalogue.len(), Catalogue::built_in().len());
    }

    #[test]
    fn a_player_without_a_device_number_is_known_by_their_connection() {
        assert_eq!(number_of(PeerId(7), 0), 7);
        assert_eq!(number_of(PeerId(7), 99), 99);
    }
}
