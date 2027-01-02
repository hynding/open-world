//! Recordings of play.
//!
//! A [`Recording`] is everything needed to run a session again: how it
//! started, and what every player's controls were on every tick. Nothing
//! else goes into the simulation, so a server given the same recording
//! comes to the same world. To prove it, the recording also carries a
//! [`digest`](Digest) of the world every so many ticks, and a server
//! playing it back compares its own.
//!
//! The same recording on another build, or on another physics engine, does
//! not come to the same world bit for bit. There the replay is held to the
//! [`Mark`]s the recording carries, and the outcome says how well.

use super::{Mark, PlayConfig};
use ow_geo::Geodetic;
use ow_inspect::Subject;
use ow_mods::{Files, Mod};
use ow_ocean::Ocean;
use ow_port_net::PeerId;
use ow_rules::RuleSet;
use ow_scenario::Scenario;
use ow_session::{PlayerInput, Wanted};
use ow_sky::WorldTime;
use ow_weather::Climate;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first four bytes of a recording.
pub const REPLAY_MAGIC: [u8; 4] = *b"OWRP";
/// The version of the recording format this build writes and reads.
pub const REPLAY_FORMAT_VERSION: u32 = 10;
/// The oldest version of the format this build still reads: one without
/// marks or a maker.
const OLDEST_FORMAT_VERSION: u32 = 2;
/// The first version that says what players started with.
const CARRIES_SINCE_VERSION: u32 = 4;
/// The first version that says which challenges players began themselves.
const BEGINS_SINCE_VERSION: u32 = 5;
/// The first version that has the mods of the session.
const MODS_SINCE_VERSION: u32 = 6;
/// The first version that has the files of those mods.
const FILES_SINCE_VERSION: u32 = 7;
/// The first version that says how the laws of the world were changed.
const LAWS_SINCE_VERSION: u32 = 8;
/// The first version that has the places that were put up while the world ran.
const PLACES_SINCE_VERSION: u32 = 9;
/// The first version that has the lines of the console that changed something.
const LINES_SINCE_VERSION: u32 = 10;
/// How often a digest of the world is taken, in ticks.
pub const DIGEST_EVERY_TICKS: u64 = 60;
/// A replay has kept to the course when a player was astray at no more than
/// one in this many marks.
const ASTRAY_ONE_IN: u64 = 20;
/// The most players one tick of a recording may name.
const MAX_PLAYERS: u64 = 4_096;

/// A running digest of numbers: the 64-bit FNV-1a hash of their bytes.
/// Equal sequences give equal digests on every machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Digest(u64);

impl Default for Digest {
    fn default() -> Self {
        Self::new()
    }
}

impl Digest {
    /// An empty digest.
    pub const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    /// Takes in a whole number.
    pub fn u64(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    /// Takes in a number with a fraction, bit for bit.
    pub fn f64(&mut self, value: f64) {
        self.u64(value.to_bits());
    }

    /// Takes in a place: latitude, longitude and height.
    pub fn place(&mut self, place: Geodetic) {
        self.f64(place.latitude_rad);
        self.f64(place.longitude_rad);
        self.f64(place.height_m);
    }

    /// Takes in text: its length and its bytes.
    pub fn text(&mut self, text: &str) {
        self.u64(text.len() as u64);
        for byte in text.bytes() {
            self.u64(u64::from(byte));
        }
    }

    /// The digest of everything taken in so far.
    pub fn value(&self) -> u64 {
        self.0
    }
}

/// An angle in degrees that gives this one, in radians, bit for bit when it is turned back.
/// Plain conversion there and back is off by the last bit for about one angle in twenty, and a
/// session that starts so little aside comes out otherwise.
fn degrees_that_come_back(angle_rad: f64) -> f64 {
    /// How many numbers to either side are tried.
    const NEIGHBOURS: usize = 4;
    let plain_deg = angle_rad.to_degrees();
    let (mut above_deg, mut below_deg) = (plain_deg, plain_deg);
    for _ in 0..NEIGHBOURS {
        for degrees in [above_deg, below_deg] {
            if degrees.to_radians().to_bits() == angle_rad.to_bits() {
                return degrees;
            }
        }
        above_deg = above_deg.next_up();
        below_deg = below_deg.next_down();
    }
    plain_deg
}

/// The controls of the players present on one tick, by player.
pub type TickInputs = Vec<(PeerId, Option<PlayerInput>)>;

/// A challenge that a player began themselves: how many ticks had been run, who it was, and
/// the challenge as a scenario file. No file says that they left the one they were in.
pub type Begin = (u64, PeerId, Option<String>);

/// Other laws of the world that were asked for: how many ticks had been run, and what was
/// wanted in place of what had been asked for before.
pub type Change = (u64, Wanted);

/// A place that was put up or taken down: how many ticks had been run, the number it goes by,
/// and it as a mod, or `None` when it was taken down.
pub type PlaceChange = (u64, u32, Option<String>);

/// A line of the console that changed something: how many ticks had been run, who gave it, what
/// it was about, and the line.
pub type ConsoleLine = (u64, PeerId, Option<Subject>, String);

/// What a recording was made with. Two sessions made with the same come to
/// the same world bit for bit; where any part differs they need not.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Maker {
    /// The build of the application, as [`PlayConfig::build`] says.
    pub build: String,
    /// The name of the physics adapter.
    pub physics: String,
}

/// A session that can be run again.
#[derive(Debug, Clone, PartialEq)]
pub struct Recording {
    /// How many ticks the session ran each second.
    pub tick_rate_hz: f64,
    /// Where players started: latitude and longitude, in degrees.
    pub start_deg: (f64, f64),
    /// The compass direction players faced at the start, in radians.
    pub heading_rad: f64,
    /// The world state stood on.
    pub state: String,
    /// The scenario, as text.
    pub scenario: String,
    /// The rules laid over the presets, as text.
    pub rules: String,
    /// Whether the session started from the arcade presets.
    pub arcade: bool,
    /// The height players started above the ground, in metres, if they
    /// started aloft.
    pub aloft_m: Option<f64>,
    /// About how high the deck the session started on is, in metres above
    /// the ellipsoid, if it started on one.
    pub deck_m: Option<f64>,
    /// The moment the session started at, as seconds since 1 January
    /// 1970 at 00:00 UTC.
    pub start_unix_seconds: f64,
    /// The seed of the weather.
    pub weather_seed: u64,
    /// What players had with them besides the usual: items and how many.
    /// None in an old recording.
    pub carries: Vec<(String, u32)>,
    /// The mods in use, as their texts, in the order they were laid over the
    /// world. None in an old recording.
    pub mods: Vec<String>,
    /// The files that each of those brings, in the same order. None in an old
    /// recording, whose mods had none.
    pub mod_files: Vec<Files>,
    /// The players present on each tick and their controls.
    pub ticks: Vec<TickInputs>,
    /// The digest of the world after some of the ticks: the number of
    /// ticks run, then the digest.
    pub digests: Vec<(u64, u64)>,
    /// What the session was recorded with; empty in an old recording.
    pub maker: Maker,
    /// The course the session took, in the order of its ticks.
    pub marks: Vec<Mark>,
    /// The challenges that players began themselves, in the order of their ticks.
    pub begins: Vec<Begin>,
    /// How the laws of the world were changed, in the order of their ticks.
    pub changes: Vec<Change>,
    /// The places that players put up, and took down again, and on which tick.
    pub places: Vec<PlaceChange>,
    /// The lines of the console that changed something, in the order they were given.
    pub lines: Vec<ConsoleLine>,
}

impl Recording {
    /// An empty recording of a session that starts as `config` says.
    pub fn of(config: &PlayConfig, tick_rate_hz: f64) -> Self {
        Self {
            tick_rate_hz,
            start_deg: (
                degrees_that_come_back(config.start.latitude_rad),
                degrees_that_come_back(config.start.longitude_rad),
            ),
            heading_rad: config.heading_rad,
            state: config.state.clone(),
            scenario: config.scenario.to_text(),
            rules: config.rules.to_text(),
            arcade: config.arcade,
            aloft_m: config.aloft_m,
            deck_m: config.deck_m,
            start_unix_seconds: config.start_time.unix_seconds,
            weather_seed: config.weather_seed,
            carries: config.carries.clone(),
            mods: config.mods.iter().map(|it| it.text.clone()).collect(),
            mod_files: config.mods.iter().map(|it| it.files.clone()).collect(),
            ticks: Vec::new(),
            digests: Vec::new(),
            maker: Maker {
                build: config.build.clone(),
                physics: String::new(),
            },
            marks: Vec::new(),
            begins: Vec::new(),
            changes: Vec::new(),
            places: Vec::new(),
            lines: Vec::new(),
        }
    }

    /// How the recorded session started. The sea is the calm one.
    /// The climate, the lore and the places, such as bus lines, hospitals and
    /// big wheels, belong to the world and not to the recording: whoever plays
    /// it back adds those the world has.
    pub fn config(&self) -> Result<PlayConfig, String> {
        let scenario = Scenario::parse(&self.scenario)
            .map_err(|error| format!("the recording's scenario does not read: {error}"))?;
        let rules = RuleSet::parse(&self.rules)
            .map_err(|error| format!("the recording's rules do not read: {error}"))?;
        Ok(PlayConfig {
            start: Geodetic::from_degrees(self.start_deg.0, self.start_deg.1, 0.0),
            heading_rad: self.heading_rad,
            state: self.state.clone(),
            build: self.maker.build.clone(),
            scenario,
            rules,
            arcade: self.arcade,
            ocean: Ocean::calm(0.0),
            aloft_m: self.aloft_m,
            deck_m: self.deck_m,
            start_time: WorldTime::from_unix_seconds(self.start_unix_seconds),
            climate: Climate::sample(),
            lore: ow_agents::Lore::sample(),
            weather_seed: self.weather_seed,
            carries: self.carries.clone(),
            lockstep: true,
            record: false,
            load: None,
            arrives: false,
            lasting: super::server::Lasting::Briefly,
            area: None,
            neighbours: Vec::new(),
            wheels: Vec::new(),
            landmarks: Vec::new(),
            courts: Vec::new(),
            missions: Vec::new(),
            practice: None,
            cab_stops: Vec::new(),
            hospitals: Vec::new(),
            police_stations: Vec::new(),
            halls: Vec::new(),
            lifeguard_posts: Vec::new(),
            bus_lines: Vec::new(),
            street_courses: Vec::new(),
            tram_stations: Vec::new(),
            train_stations: Vec::new(),
            stations: super::server::RescueStations::default(),
            stables: Vec::new(),
            yards: Vec::new(),
            sea_routes: Vec::new(),
            telescopes: Vec::new(),
            chess_tables: Vec::new(),
            rings: Vec::new(),
            mods: self
                .mods
                .iter()
                .enumerate()
                .map(|(index, text)| {
                    let files = self.mod_files.get(index).cloned().unwrap_or_default();
                    Mod::parse(text)
                        .and_then(|mut it| it.bring(files).map(|()| it))
                        .map_err(|error| format!("a mod of the recording does not read: {error}"))
                })
                .collect::<Result<_, _>>()?,
        })
    }

    /// The length of the recording, in seconds of play.
    pub fn seconds(&self) -> f64 {
        self.ticks.len() as f64 / self.tick_rate_hz.max(1.0)
    }

    /// The recording as bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in REPLAY_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(REPLAY_FORMAT_VERSION));
        w.f64(self.tick_rate_hz);
        w.f64(self.start_deg.0);
        w.f64(self.start_deg.1);
        w.f64(self.heading_rad);
        w.string(&self.state);
        w.string(&self.scenario);
        w.string(&self.rules);
        w.bool(self.arcade);
        w.bool(self.aloft_m.is_some());
        w.f64(self.aloft_m.unwrap_or(0.0));
        w.bool(self.deck_m.is_some());
        w.f64(self.deck_m.unwrap_or(0.0));
        w.f64(self.start_unix_seconds);
        w.u64(self.weather_seed);
        w.varint(self.ticks.len() as u64);
        for tick in &self.ticks {
            w.varint(tick.len() as u64);
            for (peer, input) in tick {
                w.varint(peer.0);
                match input {
                    Some(input) => w.bytes(&input.encode()),
                    None => w.bytes(&[]),
                }
            }
        }
        w.varint(self.digests.len() as u64);
        for (tick, digest) in &self.digests {
            w.varint(*tick);
            w.u64(*digest);
        }
        w.string(&self.maker.build);
        w.string(&self.maker.physics);
        w.varint(self.marks.len() as u64);
        for mark in &self.marks {
            mark.write(&mut w);
        }
        w.varint(self.carries.len() as u64);
        for (item, count) in &self.carries {
            w.string(item);
            w.varint(u64::from(*count));
        }
        w.varint(self.begins.len() as u64);
        for (tick, peer, text) in &self.begins {
            w.varint(*tick);
            w.varint(peer.0);
            w.bool(text.is_some());
            w.string(text.as_deref().unwrap_or_default());
        }
        w.varint(self.mods.len() as u64);
        for text in &self.mods {
            w.string(text);
        }
        w.varint(self.mod_files.len() as u64);
        for files in &self.mod_files {
            w.varint(files.len() as u64);
            for (name, bytes) in files {
                w.string(name);
                w.bytes(bytes);
            }
        }
        w.varint(self.changes.len() as u64);
        for (tick, wanted) in &self.changes {
            w.varint(*tick);
            wanted.write(&mut w);
        }
        w.varint(self.places.len() as u64);
        for (tick, number, text) in &self.places {
            w.varint(*tick);
            w.varint(u64::from(*number));
            w.bool(text.is_some());
            if let Some(text) = text {
                w.string(text);
            }
        }
        w.varint(self.lines.len() as u64);
        for (tick, peer, subject, line) in &self.lines {
            w.varint(*tick);
            w.varint(peer.0);
            w.bool(subject.is_some());
            if let Some(subject) = subject {
                subject.write(&mut w);
            }
            w.string(line);
        }
        w.into_bytes()
    }

    /// Reads a recording, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in REPLAY_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        let read = u64::from(OLDEST_FORMAT_VERSION)..=u64::from(REPLAY_FORMAT_VERSION);
        if !read.contains(&version) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let tick_rate_hz = r.f64()?;
        let start_deg = (r.f64()?, r.f64()?);
        let heading_rad = r.f64()?;
        let state = r.string()?.to_owned();
        let scenario = r.string()?.to_owned();
        let rules = r.string()?.to_owned();
        let arcade = r.bool()?;
        let aloft = r.bool()?;
        let height_m = r.f64()?;
        let aloft_m = aloft.then_some(height_m);
        let decked = r.bool()?;
        let height_m = r.f64()?;
        let deck_m = decked.then_some(height_m);
        let start_unix_seconds = r.f64()?;
        let weather_seed = r.u64()?;
        let tick_count = r.count(1)?;
        let mut ticks = Vec::with_capacity(tick_count);
        for _ in 0..tick_count {
            let players = r.varint()?;
            if players > MAX_PLAYERS {
                return Err(WireError::BlockTooLarge(players));
            }
            let mut tick = Vec::with_capacity(players as usize);
            for _ in 0..players {
                let peer = PeerId(r.varint()?);
                let bytes = r.bytes()?;
                let input = if bytes.is_empty() {
                    None
                } else {
                    Some(PlayerInput::decode(bytes)?)
                };
                tick.push((peer, input));
            }
            ticks.push(tick);
        }
        let digest_count = r.count(9)?;
        let mut digests = Vec::with_capacity(digest_count);
        for _ in 0..digest_count {
            digests.push((r.varint()?, r.u64()?));
        }
        let mut maker = Maker::default();
        let mut marks = Vec::new();
        if version > u64::from(OLDEST_FORMAT_VERSION) {
            maker.build = r.string()?.to_owned();
            maker.physics = r.string()?.to_owned();
            for _ in 0..r.count(4)? {
                marks.push(Mark::read(&mut r)?);
            }
        }
        let mut carries = Vec::new();
        if version >= u64::from(CARRIES_SINCE_VERSION) {
            for _ in 0..r.count(2)? {
                let item = r.string()?.to_owned();
                let count = r.varint()?;
                carries.push((item, count.min(u64::from(u32::MAX)) as u32));
            }
        }
        let mut begins = Vec::new();
        if version >= u64::from(BEGINS_SINCE_VERSION) {
            for _ in 0..r.count(4)? {
                let (tick, peer) = (r.varint()?, PeerId(r.varint()?));
                let began = r.bool()?;
                let text = r.string()?.to_owned();
                begins.push((tick, peer, began.then_some(text)));
            }
        }
        let mut mods = Vec::new();
        if version >= u64::from(MODS_SINCE_VERSION) {
            for _ in 0..r.count(1)? {
                mods.push(r.string()?.to_owned());
            }
        }
        let mut mod_files = Vec::new();
        if version >= u64::from(FILES_SINCE_VERSION) {
            for _ in 0..r.count(1)? {
                let mut files = Files::new();
                for _ in 0..r.count(2)? {
                    let name = r.string()?.to_owned();
                    files.insert(name, r.bytes()?.into());
                }
                mod_files.push(files);
            }
        }
        let mut places = Vec::new();
        let mut changes = Vec::new();
        if version >= u64::from(LAWS_SINCE_VERSION) {
            for _ in 0..r.count(3)? {
                changes.push((r.varint()?, Wanted::read(&mut r)?));
            }
        }
        if version >= u64::from(PLACES_SINCE_VERSION) {
            for _ in 0..r.count(3)? {
                let tick = r.varint()?;
                let number = r.varint()?.min(u64::from(u32::MAX)) as u32;
                let stands = r.bool()?;
                places.push((
                    tick,
                    number,
                    if stands {
                        Some(r.string()?.to_owned())
                    } else {
                        None
                    },
                ));
            }
        }
        let mut lines = Vec::new();
        if version >= u64::from(LINES_SINCE_VERSION) {
            for _ in 0..r.count(4)? {
                let (tick, peer) = (r.varint()?, PeerId(r.varint()?));
                let subject = if r.bool()? {
                    Some(Subject::read(&mut r)?)
                } else {
                    None
                };
                lines.push((tick, peer, subject, r.string()?.to_owned()));
            }
        }
        Ok(Self {
            tick_rate_hz,
            start_deg,
            heading_rad,
            state,
            scenario,
            rules,
            arcade,
            aloft_m,
            deck_m,
            start_unix_seconds,
            weather_seed,
            carries,
            mods,
            mod_files,
            ticks,
            digests,
            maker,
            marks,
            begins,
            changes,
            places,
            lines,
        })
    }
}

/// What playing a recording back found. A server playing a recording
/// keeps this as a resource of its world.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ReplayOutcome {
    /// How many ticks have been played back.
    pub ticks: u64,
    /// How many digests have been compared with the recording's.
    pub compared: u64,
    /// The number of ticks run when a digest first differed from the
    /// recording's, with the recorded digest and this run's.
    pub first_difference: Option<(u64, u64, u64)>,
    /// True once every tick of the recording has been played.
    pub finished: bool,
    /// What the recording was made with.
    pub recorded_with: Maker,
    /// What it is played back with.
    pub played_with: Maker,
    /// How many of the recording's marks the replay has passed.
    pub marks: u64,
    /// The furthest a player was from where the recording had them as a
    /// mark was passed, in metres. They were then put back.
    pub strayed_m: f64,
    /// How many times a player or a vehicle was put back on the course.
    pub put_back: u64,
    /// How many times a player was doing something else than recorded and
    /// could not be put right, such as riding a bus that did not come.
    pub astray: u64,
}

impl ReplayOutcome {
    /// True when the whole recording was played and every digest matched.
    pub fn matched(&self) -> bool {
        self.finished && self.compared > 0 && self.first_difference.is_none()
    }

    /// True when the whole recording was played and the players were kept
    /// on the recorded course: at one mark in twenty at most was
    /// one of them doing something else.
    pub fn kept_course(&self) -> bool {
        self.finished && self.marks > 0 && self.astray * ASTRAY_ONE_IN <= self.marks
    }

    /// True when the recording was made with what it is played back with,
    /// and so should come to the same world bit for bit.
    pub fn should_match(&self) -> bool {
        self.recorded_with == self.played_with
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recording() -> Recording {
        let config = PlayConfig::free_play(Geodetic::from_degrees(34.01, -118.5, 0.0), 0.5);
        let mut recording = Recording::of(&config, 60.0);
        recording.rules = "time.speed 30\n".to_owned();
        recording.aloft_m = Some(800.0);
        recording.deck_m = Some(7.2);
        recording.carries = vec![("bat".to_owned(), 1)];
        recording.mods =
            vec!["mod a\ntitle A\nversion 1\nfor 1\nfile bell.wav\nfile b.png\n".to_owned()];
        let files = [
            ("bell.wav", &b"RIFF1234WAVE"[..]),
            ("b.png", &b"\x89PNG\r\n\x1a\n"[..]),
        ];
        let files = files.map(|(name, bytes)| (name.to_owned(), bytes.into()));
        recording.mod_files = vec![files.into()];
        let input = PlayerInput {
            sequence: 7,
            forward: 1.0,
            heading_rad: 0.25,
            use_presses: 2,
            ..PlayerInput::default()
        };
        recording.ticks = vec![
            vec![],
            vec![(PeerId(3), None)],
            vec![(PeerId(3), Some(input)), (PeerId(9), None)],
        ];
        recording.digests = vec![(60, 0xdead_beef), (120, u64::MAX)];
        recording.maker = Maker {
            build: "0.1.0 abc on x86_64".to_owned(),
            physics: "null".to_owned(),
        };
        recording.begins = vec![
            (1, PeerId(3), Some("scenario a\n".to_owned())),
            (2, PeerId(3), None),
        ];
        let wanted = Wanted {
            arcade: Some(true),
            rules: "world.gravity_m_s2 1.62\n".to_owned(),
        };
        recording.places = vec![(4, 1, Some("mod a".to_owned())), (91, 1, None)];
        recording.changes = vec![(3, wanted), (90, Wanted::default())];
        let car = Some(Subject::Car(12));
        recording.lines = vec![
            (5, PeerId(3), car, "set fuel 0".to_owned()),
            (6, PeerId(9), None, "hour 12".to_owned()),
        ];
        recording.marks = vec![Mark::default(), crate::play::course::sample_mark()];
        recording
    }

    #[test]
    fn a_recording_survives_the_trip_through_bytes() {
        let recording = recording();
        let again = Recording::decode(&recording.encode()).unwrap();
        assert_eq!(again, recording);
        let config = again.config().unwrap();
        assert_eq!(config.rules.get("time.speed"), Some(30.0));
        assert_eq!(config.aloft_m, Some(800.0));
        assert_eq!(config.deck_m, Some(7.2));
        assert_eq!(config.carries, vec![("bat".to_owned(), 1)]);
        assert_eq!(config.mods[0].id, "a");
        assert_eq!(config.mods[0].files["bell.wav"][..], *b"RIFF1234WAVE");
        assert!(config.lockstep);
    }

    #[test]
    fn a_recording_from_before_there_were_marks_still_reads() {
        let mut old = recording();
        old.maker = Maker::default();
        old.marks = Vec::new();
        old.carries = Vec::new();
        old.begins = Vec::new();
        old.mods = Vec::new();
        old.mod_files = Vec::new();
        old.changes = Vec::new();
        old.places = Vec::new();
        old.lines = Vec::new();
        let mut bytes = old.encode();
        // Each from before the lines of the console, the places put up, the laws changed and
        // the files of mods lacks one more count.
        for (version, less) in [(9, 1), (8, 2), (7, 3), (6, 4)] {
            let mut last = bytes[..bytes.len() - less].to_vec();
            last[4] = version;
            assert_eq!(Recording::decode(&last).unwrap(), old);
        }
        // Two empty strings and a count of none are what version 3 added,
        // and one more count of none is what each version from 4 to 10 did.
        bytes.truncate(bytes.len() - 10);
        bytes[4] = 2;
        assert_eq!(Recording::decode(&bytes).unwrap(), old);
    }

    #[test]
    fn a_replay_keeps_to_the_course_unless_someone_is_often_astray() {
        let mut outcome = ReplayOutcome {
            finished: true,
            marks: 40,
            astray: 2,
            ..ReplayOutcome::default()
        };
        assert!(outcome.kept_course() && !outcome.matched());
        outcome.astray = 3;
        assert!(!outcome.kept_course());
    }

    #[test]
    fn rubbish_is_refused() {
        assert_eq!(Recording::decode(b"JUNK"), Err(WireError::WrongMagic));
        let mut bytes = recording().encode();
        bytes.truncate(bytes.len() - 3);
        assert!(Recording::decode(&bytes).is_err());
        let mut newer = recording().encode();
        newer[4] = 99;
        assert_eq!(
            Recording::decode(&newer),
            Err(WireError::UnsupportedVersion(99))
        );
    }

    #[test]
    fn a_start_comes_back_from_degrees_bit_for_bit() {
        // The first of these did not, by plain conversion.
        for hundred_thousandths in (3_401_070..3_402_070).chain(-11_850_000..-11_849_000) {
            let start_rad = (f64::from(hundred_thousandths) / 100_000.0).to_radians();
            let back_rad = degrees_that_come_back(start_rad).to_radians();
            assert_eq!(
                start_rad.to_bits(),
                back_rad.to_bits(),
                "{hundred_thousandths}"
            );
        }
        assert_eq!(degrees_that_come_back(0.0).to_bits(), 0.0_f64.to_bits());
    }

    #[test]
    fn digests_tell_sequences_apart() {
        let mut a = Digest::new();
        let mut b = Digest::new();
        a.f64(1.0);
        a.u64(2);
        b.u64(2);
        b.f64(1.0);
        assert_ne!(a.value(), b.value());
        let mut c = Digest::new();
        c.f64(1.0);
        c.u64(2);
        assert_eq!(a.value(), c.value());
    }
}
