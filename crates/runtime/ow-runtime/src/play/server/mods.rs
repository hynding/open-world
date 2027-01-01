//! The mods of a session.
//!
//! The server lays the rules and the items of each mod over its own, puts
//! up its models once the ground under them is known, and calls its script:
//! `start()` once somebody is in the world, `joined()` for each player who
//! comes in, `tick(seconds)` once a second for each, `used(place)` when one
//! uses a place that has a `use` line, and `used_item(item)` when one uses
//! an item the mod brought.
//!
//! A script does what the mod's `may` line says and no more. It gets so many
//! calls a second and each so many operations. One that keeps failing or
//! runs too long is stopped, and the world goes on without it. All of it is
//! decided by the clock and the players' controls, so a replay runs it the
//! same way again.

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
use ow_mods::{FileDigest, FileKind, HEARD_M, Mod, Permission, allowed_rules, arrange, conflicts};
use ow_port_net::{Delivery, PeerId};
use ow_port_script::{ScriptError, ScriptHandle, ScriptPort, ScriptValue};
use ow_port_telemetry::Severity;
use ow_rules::RuleSet;
use ow_session::{FileShown, ModShown, Modded};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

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
pub(super) const OF_SCENARIOS: [&str; 3] = ["step", "clock", "fail"];

/// The functions of a mod's script that are called, where it has them.
pub const CALLED: [&str; 5] = ["start", "joined", "tick", "used", "used_item"];

/// The functions a mod's script may call besides those of a scenario's,
/// with what each takes and gives.
pub const MOD_FUNCTIONS: [(&str, &str); 11] = [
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
];

/// What a mod has to ask for to call a function, or `None` for one that
/// changes nothing but what the script says and remembers.
pub fn permission_for(function: &str) -> Option<Permission> {
    match function {
        "give_money" | "give" | "take" | "send_to" => Some(Permission::Players),
        "set_hour" | "set_weather" => Some(Permission::Weather),
        "light_fire" | "quake" | "landslide" | "surge" | "tsunami" | "cut_power" | "burst_main"
        | "leak_gas" | "light_gas" => Some(Permission::Disasters),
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

/// What a mod holds, a line for each kind of thing.
fn held_by(it: &Mod) -> String {
    let may: Vec<&str> = it
        .may
        .iter()
        .map(|permission| permission.allows())
        .collect();
    format!(
        "{} rules, {} items, {} models, {} places, {} characters, {} files, {}",
        it.rules.len(),
        it.items.len(),
        it.things.models.len(),
        it.things.places.len(),
        it.things.characters.len(),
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

/// Looks a mod over without playing: whether its rules may be set, and
/// whether `script` can read its script. What needs other mods is not
/// looked at.
pub fn look_over(it: &Mod, script: &mut dyn ScriptPort) -> ModLookedOver {
    let (_, mut problems) = rules_of(std::slice::from_ref(it), false);
    if !it.script.is_empty() {
        match script.load(&it.id, &it.script) {
            Ok(handle) => {
                if !CALLED.iter().any(|name| script.has_function(handle, name)) {
                    problems.push(format!(
                        "the script has none of the functions that are called: {}",
                        CALLED.join(", ")
                    ));
                }
                let _ = script.unload(handle);
            }
            Err(error) => problems.push(format!("the script does not read: {error}")),
        }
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
        let caller = Caller::Mod {
            index,
            who: number_of(peer, member.map_or(0, |member| member.token)),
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
                Ok(handle) => loaded.handle = Some(handle),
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
            if !ticks {
                continue;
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

    /// What the use control would do at a place of a mod.
    pub(super) fn mod_prompt(&self, player: &Player) -> Option<String> {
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
            "keep",
            "kept",
            "name",
            "players",
            "tell_all",
            "metres_to",
            "random",
            "play_sound",
            "play_sound_at",
            "keep_for_all",
            "kept_for_all",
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
