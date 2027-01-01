//! Streaming one layer of tiles, whatever the tiles hold.
//!
//! Terrain, buildings and anything else cut into the same quadtree stream
//! the same way: read the index, ask for the tiles the view needs, build a
//! few per frame, show the ones the streamer picks and free the rest when
//! memory runs short. [`TileLayer`] does that once; a [`TileContent`] says
//! how one kind of tile becomes something drawn.

use crate::ClientPorts;
use crate::again::Again;
use crate::errands;
use crate::opening::Opening;
use crate::steps::{self, Rest, Step};
use ow_geo::TileId;
use ow_port_geodata::{GeodataError, IndexResponse, TileAddress, TileRequestId, TileResponse};
use ow_port_render::{MeshPacker, MeshSender, RenderPort};
use ow_port_task::{TaskId, TaskOutput};
use ow_port_telemetry::{Severity, TelemetryPort};
use ow_world::{QualitySettings, TileStreamer, TilesetIndex, View};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// The most problems of one kind written to the log, so a broken tileset
/// cannot flood it.
const MAX_LOGGED_PROBLEMS: u32 = 8;
/// The coarsest level of tiles that holes in the ground are cut out of: from where coarser
/// ones are drawn, none is seen.
const OPENED_FROM_LEVEL: u8 = 13;
/// How soon a tile with a new hole comes, against the urgency of others.
const OUTDATED_PRIORITY: f32 = 1.0e6;
/// How often an index that cannot be read is asked for before the layer is
/// given up. The waits between come to half a minute.
const INDEX_TRIES: u32 = 6;

/// How soon a tile that is there and is to be made anew is asked for, larger first: before those
/// that are only wanted for the view.
const RENEW_PRIORITY: f32 = 1.0e6;

/// The tile answers and finished jobs that arrived this frame, shared by
/// every layer.
///
/// The geodata and task ports hand each answer out once, so the layers
/// cannot each ask them. The viewer collects once per frame and every layer
/// takes the answers to its own requests.
#[derive(Debug, Default)]
pub struct TileInbox {
    tiles: Vec<TileResponse>,
    indexes: Vec<IndexResponse>,
    /// Finished jobs, each with whether every layer has had its chance to
    /// take it.
    jobs: Vec<(TaskId, TaskOutput, bool)>,
    /// How long after the last frame this one is, in seconds.
    elapsed_s: f64,
}

impl TileInbox {
    /// An empty inbox.
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops what no layer claimed last frame and collects what has arrived
    /// in the `elapsed_s` seconds since.
    pub fn collect(&mut self, ports: &mut ClientPorts, elapsed_s: f64) {
        self.elapsed_s = elapsed_s;
        self.tiles = ports.geodata.poll();
        self.indexes = ports.geodata.poll_indexes();
        // A job nobody took is one whose tile is no longer wanted. One that
        // finished while the layers were being updated is given a frame
        // more, since its layer may have had its turn already.
        self.jobs.retain(|(_, _, offered)| !offered);
        for (_, _, offered) in &mut self.jobs {
            *offered = true;
        }
        self.collect_jobs(ports);
    }

    /// Collects the jobs that have finished since the last time.
    pub(crate) fn collect_jobs(&mut self, ports: &mut ClientPorts) {
        let finished = ports.task.poll().into_iter();
        self.jobs
            .extend(finished.map(|(id, output)| (id, output, false)));
    }

    /// Takes one finished job for which `wanted` gives something, with what
    /// it gives.
    pub(crate) fn take_job<T>(
        &mut self,
        mut wanted: impl FnMut(TaskId) -> Option<T>,
    ) -> Option<(T, TaskOutput)> {
        let (at, found) = self
            .jobs
            .iter()
            .enumerate()
            .find_map(|(at, (id, _, _))| Some((at, wanted(*id)?)))?;
        let (_, output, _) = self.jobs.remove(at);
        Some((found, output))
    }

    /// Takes the answer to one request, if it has come.
    pub(crate) fn take_tile(&mut self, request: TileRequestId) -> Option<TileResponse> {
        let at = self.tiles.iter().position(|r| r.id == request)?;
        Some(self.tiles.swap_remove(at))
    }

    fn take_index(&mut self, request: TileRequestId) -> Option<IndexResponse> {
        let at = self.indexes.iter().position(|r| r.id == request)?;
        Some(self.indexes.swap_remove(at))
    }
}

/// A limited voice in the log for one layer.
pub(crate) struct ProblemLog {
    topic: String,
    logged: u32,
}

impl ProblemLog {
    pub(crate) fn new(topic: &str) -> Self {
        Self {
            topic: topic.to_owned(),
            logged: 0,
        }
    }

    /// Writes a message unless this layer has already written its share.
    pub(crate) fn log(
        &mut self,
        telemetry: &mut dyn TelemetryPort,
        severity: Severity,
        message: &str,
    ) {
        if self.logged < MAX_LOGGED_PROBLEMS {
            self.logged += 1;
            telemetry.log(severity, &self.topic, message);
        }
    }
}

/// One tile turned into something the renderer holds.
pub(crate) struct Built<D> {
    /// What is held.
    pub drawn: D,
    /// Bytes of memory it takes.
    pub bytes: u64,
    /// The lowest height in the tile above the ellipsoid, in metres.
    pub low_m: f64,
    /// The highest height in the tile above the ellipsoid, in metres.
    pub high_m: f64,
}

/// Turns the bytes of one tile into what is needed to draw it. It is run
/// wherever the task port runs jobs, so it holds its own copy of everything
/// it goes by.
pub(crate) type Maker<M> = Box<dyn FnOnce(&[u8]) -> Step<Result<M, String>> + Send>;

/// How one kind of tile is built, shown and freed.
///
/// A tile is built in two steps. Making it, which is nearly all of the work,
/// touches nothing but the tile's own bytes and can be done beside the frame.
/// Placing it hands what was made to the renderer, within the frame.
pub(crate) trait TileContent {
    /// What a tile's bytes are made into.
    type Made: Send + 'static;
    /// What the layer keeps for each built tile.
    type Drawn;

    /// How many bytes of tiles may be made in one frame when that cannot be
    /// done beside it. A tile that passes it is still finished.
    const BYTES_IN_FRAME: usize;

    /// How to make the tile with an address, as the world stands now. What
    /// [`TileContent::errand`] brings is left out when that has been sent off.
    /// `held` is what there is of the tile already, when it is made anew.
    fn maker(
        &self,
        ports: &ClientPorts,
        id: TileId,
        errand_sent: bool,
        held: Option<&Self::Drawn>,
    ) -> Maker<Self::Made>;

    /// The part of making a tile that is worth sending off as an errand: its
    /// name and what it goes by. `readies` has it make the meshes ready for the renderer too,
    /// if it can.
    fn errand(&self, id: TileId, bytes: &[u8], readies: bool) -> (&'static str, Vec<u8>);

    /// Adds what an errand brought to what was made here. `sender` reads the meshes that are
    /// ready.
    fn join(
        made: &mut Self::Made,
        brought: &[u8],
        sender: Option<MeshSender>,
    ) -> Result<(), String>;

    /// Makes the meshes of a whole tile ready for the renderer, with openings in the ground
    /// cut out of them.
    fn pack(
        id: TileId,
        made: Self::Made,
        openings: Vec<Opening>,
        packer: MeshPacker,
    ) -> Step<Self::Made>;

    /// Whether made tiles can be placed without waiting for something all of
    /// them need.
    fn is_ready(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) -> bool;

    /// Turns what was made of a tile into hidden render objects, as the
    /// world stands now.
    fn place(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        made: Self::Made,
        problems: &mut ProblemLog,
    ) -> Result<Built<Self::Drawn>, String>;

    /// Has a tile that has just been made anew keep what still holds of what there was of it.
    fn take_over(&mut self, _old: &mut Self::Drawn, _new: &mut Self::Drawn) {}

    /// Shows or hides a built tile.
    fn set_visible(&mut self, render: &mut dyn RenderPort, drawn: &Self::Drawn, visible: bool);

    /// Frees everything a built tile holds.
    fn release(&mut self, render: &mut dyn RenderPort, drawn: &Self::Drawn);
}

/// Counts describing what a tile layer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LayerStats {
    /// Tiles drawn this frame.
    pub shown: usize,
    /// Tiles held by the renderer, shown or not.
    pub loaded: usize,
    /// Tiles asked for and not yet built.
    pub waiting: usize,
    /// The finest quadtree level drawn this frame.
    pub finest_level_shown: u8,
    /// Bytes of meshes, pictures and tile data held.
    pub bytes: u64,
    /// The part of them that this frame needs; the rest is kept for later.
    pub in_use_bytes: u64,
    /// How much coarser than the tier asks the layer is drawn so that it
    /// fits its memory, in percent: 100 when it fits as it is.
    pub coarsened_percent: u32,
}

/// Whether a layer must be there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Need {
    /// Without it nothing useful is drawn, so its absence is an error.
    Required,
    /// The world is drawn without it, so its absence is only noted.
    Optional,
}

struct Held<D> {
    drawn: D,
    shown: bool,
}

/// What is there of a tile that is made partly here and partly by an errand.
struct Halves<M> {
    priority: f32,
    made: Option<Result<M, String>>,
    brought: Option<Vec<u8>>,
}

/// Goes on to make a tile's meshes ready, unless it could not be made.
fn packed<C: TileContent>(
    id: TileId,
    made: Result<C::Made, String>,
    (openings, packer): (Vec<Opening>, MeshPacker),
) -> Step<Result<C::Made, String>> {
    match made {
        Ok(made) => C::pack(id, made, openings, packer).then(|made| Step::Done(Ok(made))),
        Err(why) => Step::Done(Err(why)),
    }
}

/// The openings of which some is in a tile fine enough to be seen from near by.
fn openings_in(openings: &[Opening], id: TileId) -> Vec<Opening> {
    let near = openings
        .iter()
        .filter(|opening| id.level >= OPENED_FROM_LEVEL && opening.is_in(id));
    near.cloned().collect()
}

/// Streams one layer of tiles.
pub(crate) struct TileLayer<C: TileContent> {
    layer: String,
    state: String,
    fallback_state: Option<String>,
    need: Need,
    settings: QualitySettings,
    /// How many times as many tiles as the settings say are asked for and taken in with a
    /// frame.
    pace: usize,
    content: C,
    index_request: Option<TileRequestId>,
    /// How asking for the index has gone, when it did not come.
    index_again: Again,
    index_failed: bool,
    /// The tiles that did not come or could not be made, each to be asked for
    /// again.
    failed: BTreeMap<TileId, Again>,
    /// The source could not be reached when it was last asked for a tile.
    source_fails: bool,
    streamer: Option<TileStreamer>,
    in_flight: HashMap<TileRequestId, TileId>,
    request_of: HashMap<TileId, (TileRequestId, f32)>,
    /// Tiles whose bytes have come and are not being made yet, each with
    /// its priority.
    arrived: VecDeque<(TileId, f32, Vec<u8>)>,
    /// The jobs that are making tiles.
    making: HashMap<TaskId, TileId>,
    /// The errands that bring the rest of tiles, and what is there of each
    /// such tile: what was made here, and what was brought.
    fetching: HashMap<TaskId, TileId>,
    halves: HashMap<TileId, Halves<C::Made>>,
    /// Tiles that have been made, or could not be, in the order they were
    /// finished.
    made: VecDeque<(TileId, Result<C::Made, String>)>,
    held: BTreeMap<TileId, Held<C::Drawn>>,
    /// The holes in the ground, and the tiles that are not made as they are now.
    openings: Vec<Opening>,
    outdated: BTreeSet<TileId>,
    /// The tiles that are held and are to be read and made anew, the next one first. One is
    /// made at a time, and what there is of it is drawn until then.
    stale: VecDeque<TileId>,
    renewing: Option<TileId>,
    /// How reading them again has gone, when one did not come.
    renew_again: Again,
    /// The tiles that were made since that was asked, each with whether it was held before.
    placed: Vec<(TileId, bool)>,
    stats: LayerStats,
    problems: ProblemLog,
}

impl<C: TileContent> TileLayer<C> {
    /// A layer that has asked for nothing yet. When the tileset has no
    /// `state` version of the layer, `fallback_state` is used instead.
    pub(crate) fn new(
        layer: &str,
        state: &str,
        fallback_state: Option<&str>,
        need: Need,
        settings: QualitySettings,
        content: C,
    ) -> Self {
        Self {
            layer: layer.to_owned(),
            state: state.to_owned(),
            fallback_state: fallback_state
                .filter(|fallback| *fallback != state)
                .map(str::to_owned),
            need,
            settings,
            pace: 1,
            content,
            index_request: None,
            index_again: Again::default(),
            index_failed: false,
            failed: BTreeMap::new(),
            source_fails: false,
            streamer: None,
            in_flight: HashMap::new(),
            request_of: HashMap::new(),
            arrived: VecDeque::new(),
            making: HashMap::new(),
            fetching: HashMap::new(),
            halves: HashMap::new(),
            made: VecDeque::new(),
            held: BTreeMap::new(),
            openings: Vec::new(),
            outdated: BTreeSet::new(),
            stale: VecDeque::new(),
            renewing: None,
            renew_again: Again::default(),
            placed: Vec::new(),
            stats: LayerStats::default(),
            problems: ProblemLog::new(layer),
        }
    }

    pub(crate) fn set_settings(&mut self, settings: QualitySettings) {
        self.settings = settings;
        self.settings_to_streamer();
    }

    /// Has `pace` times as many tiles as the settings say asked for and taken in with a frame,
    /// for one that draws few frames in a second.
    pub(crate) fn set_pace(&mut self, pace: usize) {
        if pace != self.pace {
            self.pace = pace.max(1);
            self.settings_to_streamer();
        }
    }

    fn settings_to_streamer(&mut self) {
        let settings = QualitySettings {
            max_requests_in_flight: self.settings.max_requests_in_flight * self.pace,
            ..self.settings
        };
        if let Some(streamer) = &mut self.streamer {
            streamer.set_settings(settings);
        }
    }

    pub(crate) fn stats(&self) -> LayerStats {
        self.stats
    }

    /// The state actually being drawn, which is the fallback when the
    /// tileset has no version of the layer for the state asked for.
    pub(crate) fn state(&self) -> &str {
        &self.state
    }

    pub(crate) fn index(&self) -> Option<&TilesetIndex> {
        self.streamer.as_ref().map(TileStreamer::index)
    }

    /// True once nothing more will change for the current view: either the
    /// index has arrived and nothing is being fetched or built, or the
    /// layer is not there at all.
    pub(crate) fn is_settled(&self) -> bool {
        self.index_failed
            || self
                .streamer
                .as_ref()
                .is_some_and(|streamer| self.stats.waiting == 0 && !streamer.is_squeezing())
    }

    pub(crate) fn has_failed(&self) -> bool {
        self.index_failed
    }

    /// Whether the source of the tiles could not be reached when it was last
    /// asked for something, so that parts of the layer are missing for now.
    pub(crate) fn is_cut_off(&self) -> bool {
        self.source_fails
    }

    /// The built tiles, with whether each is shown.
    pub(crate) fn held(&self) -> impl Iterator<Item = (TileId, &C::Drawn, bool)> {
        self.held
            .iter()
            .map(|(id, held)| (*id, &held.drawn, held.shown))
    }

    /// Has these tiles, of those that are held, be made anew one after another, and no others
    /// but the one that is being made.
    pub(crate) fn renew(&mut self, stale: impl IntoIterator<Item = TileId>) {
        self.stale = stale.into_iter().collect();
        self.stale.retain(|id| self.renewing != Some(*id));
    }

    /// Whether any tile is still to be made anew.
    pub(crate) fn is_renewing(&self) -> bool {
        self.renewing.is_some() || !self.stale.is_empty()
    }

    /// The tiles that were made since this was last asked, each with whether it was held before.
    pub(crate) fn take_placed(&mut self) -> Vec<(TileId, bool)> {
        std::mem::take(&mut self.placed)
    }

    /// Asks for the next tile that is to be made anew.
    fn renew_next(&mut self, ports: &mut ClientPorts, elapsed_s: f64) {
        if self.renewing.is_some()
            || self.stale.is_empty()
            || self.renew_again.failures() > 0 && !self.renew_again.is_due(elapsed_s)
        {
            return;
        }
        let Some(id) = self
            .stale
            .pop_front()
            .filter(|id| self.held.contains_key(id))
        else {
            return;
        };
        let request = ports.geodata.request(self.address(id), RENEW_PRIORITY);
        self.in_flight.insert(request, id);
        self.request_of.insert(id, (request, RENEW_PRIORITY));
        self.renewing = Some(id);
    }

    /// Stops all that is being done to have a tile.
    fn call_off(&mut self, id: TileId, ports: &mut ClientPorts) {
        if let Some((request, _)) = self.request_of.remove(&id) {
            self.in_flight.remove(&request);
            ports.geodata.cancel(request);
        }
        self.arrived.retain(|(arrived, _, _)| *arrived != id);
        self.making.retain(|_, making| *making != id);
        self.fetching.retain(|_, fetching| *fetching != id);
        self.halves.remove(&id);
        self.made.retain(|(made, _)| *made != id);
    }

    /// Hands every built tile, with its address and whether it is shown,
    /// to `each` along with the layer's content, so that what a tile
    /// holds can be made again when something outside the tiles changes.
    pub(crate) fn rework(&mut self, mut each: impl FnMut(&mut C, TileId, &mut C::Drawn, bool)) {
        for (id, held) in &mut self.held {
            each(&mut self.content, *id, &mut held.drawn, held.shown);
        }
    }

    /// Has every built tile count as the memory `bytes` says it takes, since tiles may have been
    /// drawn in another way.
    pub(crate) fn weigh(&mut self, bytes: impl Fn(&C::Drawn) -> u64) {
        if let Some(streamer) = &mut self.streamer {
            for (id, held) in &self.held {
                streamer.tile_weighs(*id, bytes(&held.drawn));
            }
        }
    }

    /// The layer's content, for changing.
    pub(crate) fn rework_content(&mut self, change: impl FnOnce(&mut C)) {
        change(&mut self.content);
    }

    /// The built tile with an address, shown or not.
    pub(crate) fn get(&self, id: TileId) -> Option<&C::Drawn> {
        self.held.get(&id).map(|held| &held.drawn)
    }

    /// The finest level of a tile being drawn at a place.
    pub(crate) fn finest_shown_at(&self, latitude_rad: f64, longitude_rad: f64) -> Option<u8> {
        let finest = self.finest_level_held()?;
        (0..=finest).rev().find(|level| {
            let id = TileId::containing(*level, latitude_rad, longitude_rad);
            self.held.get(&id).is_some_and(|held| held.shown)
        })
    }

    /// Whether the finest tile the tileset has at a place is built, or it has none there.
    pub(crate) fn has_finest_at(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        if self.index_failed {
            return true;
        }
        let Some(index) = self.index() else {
            return false;
        };
        let finest = (0..=index.max_level().unwrap_or(0))
            .rev()
            .map(|level| TileId::containing(level, latitude_rad, longitude_rad))
            .find(|id| index.contains(*id));
        finest.is_none_or(|id| self.held.contains_key(&id))
    }

    /// The finest level of any built tile.
    pub(crate) fn finest_level_held(&self) -> Option<u8> {
        // Addresses are in order of their level first.
        self.held.last_key_value().map(|(id, _)| id.level)
    }

    fn address(&self, id: TileId) -> TileAddress {
        TileAddress {
            layer: self.layer.clone(),
            state: self.state.clone(),
            level: id.level,
            x: id.x,
            y: id.y,
        }
    }

    /// Asks for the index, then waits for it.
    fn load_index(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) {
        if self.index_failed {
            return;
        }
        let Some(request) = self.index_request else {
            if self.index_again.failures() > 0 && !self.index_again.is_due(inbox.elapsed_s) {
                return;
            }
            self.index_request = Some(ports.geodata.request_index(&self.layer, &self.state));
            return;
        };
        let Some(response) = inbox.take_index(request) else {
            return;
        };
        // That there is none is an answer. Anything else may be a connection
        // that dropped, or half of a file, and is tried again.
        let is_answer = matches!(response.result, Err(GeodataError::NoSuchTile));
        self.source_fails = matches!(response.result, Err(GeodataError::SourceFailed(_)));
        let parsed = response
            .result
            .map_err(|error| error.to_string())
            .and_then(|bytes| String::from_utf8(bytes).map_err(|error| error.to_string()))
            .and_then(|text| TilesetIndex::parse(&text).map_err(|error| error.to_string()));
        match parsed {
            Ok(index) => {
                self.streamer = Some(TileStreamer::new(index, self.settings));
                self.settings_to_streamer();
            }
            Err(why) if !is_answer && self.index_again.failures() + 1 < INDEX_TRIES => {
                self.index_again.failed();
                self.index_request = None;
                let message = format!(
                    "the index of {}/{} did not come and is asked for again: {why}",
                    self.layer, self.state
                );
                self.problems
                    .log(ports.telemetry.as_mut(), Severity::Warning, &message);
            }
            Err(why) => {
                self.index_again = Again::default();
                if let Some(fallback) = self.fallback_state.take() {
                    let message = format!(
                        "no {} for state {}; using state {fallback}",
                        self.layer, self.state
                    );
                    self.problems
                        .log(ports.telemetry.as_mut(), Severity::Info, &message);
                    self.state = fallback;
                    self.index_request = None;
                    return;
                }
                self.index_failed = true;
                let (severity, message) = match self.need {
                    Need::Required => (
                        Severity::Error,
                        format!(
                            "no {} will be drawn: the index of {}/{} could not be read: {why}",
                            self.layer, self.layer, self.state
                        ),
                    ),
                    Need::Optional => (
                        Severity::Info,
                        format!(
                            "the tileset has no {}/{}; going without it",
                            self.layer, self.state
                        ),
                    ),
                };
                self.problems
                    .log(ports.telemetry.as_mut(), severity, &message);
            }
        }
    }

    /// Notes that a tile did not come or could not be made. Its parent stands
    /// in for it until it is asked for again.
    fn miss(&mut self, id: TileId) {
        if let Some(streamer) = &mut self.streamer {
            streamer.tile_failed(id);
        }
        self.failed.entry(id).or_default().failed();
    }

    /// Lets the tiles that failed long enough ago be asked for again.
    fn try_again(&mut self, elapsed_s: f64) {
        let Some(streamer) = &mut self.streamer else {
            return;
        };
        for (id, again) in &mut self.failed {
            if again.is_due(elapsed_s) {
                streamer.retry(*id);
            }
        }
    }

    /// Has the ground be open where these say, and nowhere else: what is drawn of it comes
    /// again.
    pub(crate) fn set_openings(&mut self, openings: &[Opening]) {
        if self.openings == openings {
            return;
        }
        let is_other = |id: &TileId| openings_in(&self.openings, *id) != openings_in(openings, *id);
        let known = (self.held.keys())
            .chain(self.making.values())
            .chain(self.fetching.values())
            .chain(self.made.iter().map(|(id, _)| id));
        self.outdated.extend(known.copied().filter(is_other));
        self.openings = openings.to_vec();
    }

    /// Asks once more for the tiles that are drawn as the ground was before.
    fn ask_for_outdated(&mut self, ports: &mut ClientPorts) {
        if self.outdated.is_empty() {
            return;
        }
        for id in std::mem::take(&mut self.outdated) {
            let is_made = self.making.values().any(|making| *making == id)
                || self.halves.contains_key(&id)
                || self.made.iter().any(|(made, _)| *made == id);
            if is_made {
                // It comes as it was first.
                self.outdated.insert(id);
            } else if self.held.contains_key(&id) && !self.request_of.contains_key(&id) {
                let request = ports.geodata.request(self.address(id), OUTDATED_PRIORITY);
                self.in_flight.insert(request, id);
                self.request_of.insert(id, (request, OUTDATED_PRIORITY));
            }
        }
    }

    /// Takes the finished requests that are this layer's.
    fn receive(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) {
        let mut index = 0;
        while index < inbox.tiles.len() {
            let Some(id) = inbox
                .tiles
                .get(index)
                .and_then(|response| self.in_flight.remove(&response.id))
            else {
                index += 1;
                continue;
            };
            let response = inbox.tiles.swap_remove(index);
            let priority = self
                .request_of
                .remove(&id)
                .map_or(0.0, |(_, priority)| priority);
            match response.result {
                Ok(bytes) => {
                    self.source_fails = false;
                    self.arrived.push_back((id, priority, bytes));
                }
                Err(GeodataError::Cancelled) => {}
                Err(error) => {
                    self.source_fails = matches!(error, GeodataError::SourceFailed(_));
                    if self.renewing == Some(id) {
                        self.renewing = None;
                        self.stale.push_back(id);
                        self.renew_again.failed();
                    } else {
                        self.miss(id);
                    }
                    let message =
                        format!("tile {}/{}/{} not loaded: {error}", id.level, id.x, id.y);
                    self.problems
                        .log(ports.telemetry.as_mut(), Severity::Warning, &message);
                }
            }
        }
    }

    /// Has arrived tiles made: all of them when that happens beside the
    /// frame, and otherwise as many as the settings and the size of the tiles
    /// allow in one.
    fn make_arrived(&mut self, ports: &mut ClientPorts) {
        let (most, most_bytes) = if ports.task.capabilities().runs_inline {
            let most = self.settings.max_tile_builds_per_frame.max(1);
            (most, C::BYTES_IN_FRAME)
        } else {
            (usize::MAX, usize::MAX)
        };
        let mut begun_bytes = 0;
        for _ in 0..most {
            if begun_bytes >= most_bytes {
                break;
            }
            let Some((id, priority, bytes)) = self.arrived.pop_front() else {
                break;
            };
            begun_bytes = begun_bytes.saturating_add(bytes.len());
            let errand_sent = ports.task.runs_errands_apart();
            if errand_sent {
                // Openings are cut out of a mesh that is not ready yet. One that opens while the
                // errand is out has the tile made again.
                let readies = ports.render.mesh_sender().is_some()
                    && openings_in(&self.openings, id).is_empty();
                let (name, input) = self.content.errand(id, &bytes, readies);
                let task = ports.task.as_mut();
                let errand = errands::send(task, &ports.codec, priority, name, input);
                self.fetching.insert(errand, id);
                let nothing = Halves {
                    priority,
                    made: None,
                    brought: None,
                };
                self.halves.insert(id, nothing);
            }
            let held = self.held.get(&id).map(|held| &held.drawn);
            let make = self.content.maker(ports, id, errand_sent, held);
            let packer = (openings_in(&self.openings, id), ports.render.mesh_packer());
            let rest: Rest<Result<C::Made, String>> = Box::new(move || {
                let made = make(&bytes);
                if errand_sent {
                    made
                } else {
                    made.then(move |made| packed::<C>(id, made, packer))
                }
            });
            let job = steps::spawn(ports.task.as_mut(), priority, rest);
            self.making.insert(job, id);
        }
    }

    /// Takes the finished jobs that are this layer's.
    fn take_made(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) {
        inbox.collect_jobs(ports);
        while let Some((id, output)) = inbox.take_job(|job| self.making.remove(&job)) {
            let made = steps::outcome(output)
                .unwrap_or_else(|| Err("the job that was making it failed".to_owned()));
            match self.halves.get_mut(&id) {
                Some(halves) => halves.made = Some(made),
                None => self.made.push_back((id, made)),
            }
        }
        while let Some((id, output)) = inbox.take_job(|job| self.fetching.remove(&job)) {
            if let Some(halves) = self.halves.get_mut(&id) {
                halves.brought = Some(errands::answer(output));
            }
        }
        let whole = |_: &TileId, halves: &mut Halves<C::Made>| {
            halves.made.is_some() && halves.brought.is_some()
        };
        for (id, halves) in self.halves.extract_if(whole) {
            let (Some(made), Some(brought)) = (halves.made, halves.brought) else {
                continue;
            };
            let packer = (openings_in(&self.openings, id), ports.render.mesh_packer());
            let sender = ports.render.mesh_sender();
            let rest: Rest<Result<C::Made, String>> = Box::new(move || {
                let made = made.and_then(|mut made| {
                    C::join(&mut made, &brought, sender)?;
                    Ok(made)
                });
                Step::more(move || packed::<C>(id, made, packer))
            });
            let job = steps::spawn(ports.task.as_mut(), halves.priority, rest);
            self.making.insert(job, id);
        }
    }

    /// Hands as many made tiles to the renderer as the settings allow in one
    /// frame.
    fn place_made(&mut self, ports: &mut ClientPorts) {
        for _ in 0..self.settings.max_tile_builds_per_frame.max(1) * self.pace {
            let Some((id, made)) = self.made.pop_front() else {
                break;
            };
            let placed =
                made.and_then(|made| self.content.place(ports, id, made, &mut self.problems));
            let is_renewed = self.renewing == Some(id);
            if is_renewed {
                self.renewing = None;
            }
            match placed {
                Ok(mut built) => {
                    self.failed.remove(&id);
                    let mut old = self.held.remove(&id);
                    let render = ports.render.as_mut();
                    let shown = old.as_ref().is_some_and(|old| old.shown);
                    if let Some(old) = &mut old {
                        self.renew_again = Again::default();
                        self.content.take_over(&mut old.drawn, &mut built.drawn);
                        if shown {
                            self.content.set_visible(render, &built.drawn, true);
                        }
                        self.content.release(render, &old.drawn);
                    }
                    self.placed.push((id, old.is_some()));
                    let held = Held {
                        drawn: built.drawn,
                        shown,
                    };
                    self.held.insert(id, held);
                    if let Some(streamer) = &mut self.streamer {
                        streamer.tile_ready(id, built.bytes, built.low_m, built.high_m);
                    }
                }
                Err(why) => {
                    // One that was to be made anew stays as it is.
                    if !is_renewed {
                        self.miss(id);
                    }
                    let message = format!("tile {}/{}/{} not drawn: {why}", id.level, id.x, id.y);
                    self.problems
                        .log(ports.telemetry.as_mut(), Severity::Warning, &message);
                }
            }
        }
    }

    /// Runs one frame of streaming for `view`. `error_scale` multiplies the
    /// allowed screen error.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        view: &View,
        error_scale: f64,
    ) {
        if self.streamer.is_none() {
            self.load_index(ports, inbox);
        }
        self.try_again(inbox.elapsed_s);
        self.ask_for_outdated(ports);
        self.renew_next(ports, inbox.elapsed_s);
        self.receive(ports, inbox);
        self.make_arrived(ports);
        self.take_made(ports, inbox);
        if self.content.is_ready(ports, inbox) {
            self.place_made(ports);
        }
        let Some(streamer) = &mut self.streamer else {
            return;
        };
        let update = streamer.update(view, error_scale);
        let ready_bytes = streamer.stats().ready_bytes;
        let in_use_bytes = streamer.in_use_bytes();
        let coarsened_percent = (streamer.memory_pressure() * 100.0).round() as u32;

        for id in &update.cancellations {
            self.call_off(*id, ports);
        }
        for (id, priority) in &update.requests {
            let request = ports.geodata.request(self.address(*id), *priority);
            self.in_flight.insert(request, *id);
            self.request_of.insert(*id, (request, *priority));
        }
        for id in &update.evictions {
            if let Some(held) = self.held.remove(id) {
                self.content.release(ports.render.as_mut(), &held.drawn);
            }
            if self.renewing == Some(*id) {
                self.renewing = None;
                self.call_off(*id, ports);
            }
        }
        let visible: BTreeSet<TileId> = update.visible.iter().copied().collect();
        for (id, held) in &mut self.held {
            let show = visible.contains(id);
            if held.shown != show {
                held.shown = show;
                self.content
                    .set_visible(ports.render.as_mut(), &held.drawn, show);
            }
        }
        self.stats = LayerStats {
            shown: self.held.values().filter(|held| held.shown).count(),
            loaded: self.held.len(),
            waiting: self.in_flight.len()
                + self.arrived.len()
                + self.making.len()
                // Those made here already that wait for what an errand brings.
                + self.halves.values().filter(|it| it.made.is_some()).count()
                + self.made.len()
                + self.stale.len(),
            finest_level_shown: self
                .held
                .iter()
                .filter(|(_, held)| held.shown)
                .map(|(id, _)| id.level)
                .max()
                .unwrap_or(0),
            bytes: ready_bytes,
            in_use_bytes,
            coarsened_percent,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::{Geodetic, LocalFrame};
    use ow_null::NullGeodata;
    use ow_world::QualityTier;
    use std::sync::atomic::Ordering;

    const FRAME_S: f64 = 0.1;
    const AT: (f64, f64) = (34.0086, -118.4986);

    /// Tiles that are made of nothing, unless their bytes say they are damaged.
    struct Plain;

    impl TileContent for Plain {
        type Made = ();
        type Drawn = ();
        const BYTES_IN_FRAME: usize = usize::MAX;

        fn maker(&self, _: &ClientPorts, _: TileId, _: bool, _: Option<&()>) -> Maker<()> {
            Box::new(|bytes| {
                Step::Done(if bytes == b"damaged" {
                    Err("damaged".to_owned())
                } else {
                    Ok(())
                })
            })
        }
        fn errand(&self, _: TileId, _: &[u8], _: bool) -> (&'static str, Vec<u8>) {
            ("none", Vec::new())
        }
        fn join(_: &mut (), _: &[u8], _: Option<MeshSender>) -> Result<(), String> {
            Ok(())
        }
        fn pack(_: TileId, (): (), _: Vec<Opening>, _: MeshPacker) -> Step<()> {
            Step::Done(())
        }
        fn is_ready(&mut self, _: &mut ClientPorts, _: &mut TileInbox) -> bool {
            true
        }
        fn place(
            &mut self,
            _: &mut ClientPorts,
            _: TileId,
            (): (),
            _: &mut ProblemLog,
        ) -> Result<Built<()>, String> {
            Ok(Built {
                drawn: (),
                bytes: 1,
                low_m: 0.0,
                high_m: 100.0,
            })
        }
        fn set_visible(&mut self, _: &mut dyn RenderPort, (): &(), _: bool) {}
        fn release(&mut self, _: &mut dyn RenderPort, (): &()) {}
    }

    /// A tileset of the whole globe down to the eighth level.
    fn source() -> NullGeodata {
        let mut geodata = NullGeodata::new();
        let mut index = TilesetIndex::new("plain", "base", 65, "test");
        for level in 0..=8 {
            let at = TileId::containing(level, AT.0.to_radians(), AT.1.to_radians());
            let (x, y) = (at.x & !1, at.y & !1);
            let last = |from: u32| if level == 0 { from } else { from + 1 };
            index.add_range(level, x, y, x + 1, last(y));
            for (x, y) in [(x, y), (x + 1, y), (x, last(y)), (x + 1, last(y))] {
                geodata.insert_tile(address(TileId { level, x, y }), b"whole".to_vec());
            }
        }
        geodata.insert_index("plain", "base", index.to_text().into_bytes());
        geodata
    }

    fn address(id: TileId) -> TileAddress {
        TileAddress {
            layer: "plain".to_owned(),
            state: "base".to_owned(),
            level: id.level,
            x: id.x,
            y: id.y,
        }
    }

    fn layer() -> TileLayer<Plain> {
        let settings = QualityTier::High.settings(false);
        TileLayer::new("plain", "base", None, Need::Required, settings, Plain)
    }

    /// The layer seen from above for so many seconds.
    fn pass(layer: &mut TileLayer<Plain>, ports: &mut ClientPorts, seconds: f64) {
        let frame = LocalFrame::at(Geodetic::from_degrees(AT.0, AT.1, 20_000.0));
        let view = View {
            position: frame.origin,
            forward: frame.up * -1.0,
            up: frame.north,
            fov_y_rad: 1.0,
            aspect_ratio: 1.8,
            viewport_height_px: 720.0,
        };
        let mut inbox = TileInbox::new();
        for _ in 0..(seconds / FRAME_S).round() as u32 {
            inbox.collect(ports, FRAME_S);
            layer.update(ports, &mut inbox, &view, 1.0);
        }
    }

    #[test]
    fn a_layer_fills_in_once_its_source_is_back() {
        let geodata = source();
        let cut_off = geodata.cut_off_switch();
        let mut ports = ClientPorts::null();
        ports.geodata = Box::new(geodata);
        let mut layer = layer();
        cut_off.store(true, Ordering::Relaxed);
        pass(&mut layer, &mut ports, 2.0);
        assert!(layer.is_cut_off() && !layer.has_failed());
        assert!(!layer.is_settled(), "there is more to come");
        cut_off.store(false, Ordering::Relaxed);
        while layer.index().is_none() {
            pass(&mut layer, &mut ports, FRAME_S);
        }
        cut_off.store(true, Ordering::Relaxed);
        pass(&mut layer, &mut ports, 3.0);
        assert!(layer.is_cut_off() && layer.stats().shown == 0);
        cut_off.store(false, Ordering::Relaxed);
        pass(&mut layer, &mut ports, 30.0);
        assert!(!layer.is_cut_off() && layer.is_settled());
        assert_eq!(layer.stats().finest_level_shown, 8);
        assert!(layer.failed.is_empty());
    }

    #[test]
    fn the_tiles_of_a_new_hole_come_once_more_and_no_others() {
        let mut ports = ClientPorts::null();
        ports.geodata = Box::new(source());
        let mut layer = layer();
        layer.settings.max_requests_in_flight = 64;
        pass(&mut layer, &mut ports, 20.0);
        assert!(layer.is_settled());
        let at = Geodetic::from_degrees(AT.0, AT.1, 10.0);
        let lies = LocalFrame::at(at);
        let hole = Opening::new(
            ow_math::Transform::from_translation(lies.origin)
                .with_rotation(lies.orientation().as_quat()),
            ow_math::Vec3::new(5.0, 2.2, 5.0),
        );
        let near = TileId::containing(OPENED_FROM_LEVEL, at.latitude_rad, at.longitude_rad);
        let far = TileId::containing(OPENED_FROM_LEVEL, 0.5, -2.0);
        assert_eq!(openings_in(std::slice::from_ref(&hole), near).len(), 1);
        assert!(openings_in(std::slice::from_ref(&hole), far).is_empty());
        // As if tiles so fine were held.
        for id in [near, far] {
            let held = Held {
                drawn: (),
                shown: false,
            };
            layer.held.insert(id, held);
        }
        layer.set_openings(std::slice::from_ref(&hole));
        assert_eq!(layer.outdated.iter().collect::<Vec<_>>(), [&near]);
        layer.ask_for_outdated(&mut ports);
        assert!(layer.outdated.is_empty() && layer.request_of.contains_key(&near));
        // Nothing is asked for while nothing changes.
        layer.set_openings(&[hole]);
        assert!(layer.outdated.is_empty());
    }

    #[test]
    fn a_layer_whose_index_never_comes_is_given_up() {
        let geodata = source();
        geodata.cut_off_switch().store(true, Ordering::Relaxed);
        let mut ports = ClientPorts::null();
        ports.geodata = Box::new(geodata);
        let mut layer = layer();
        pass(&mut layer, &mut ports, 60.0);
        assert!(layer.has_failed() && layer.is_settled());
    }

    #[test]
    fn a_damaged_tile_is_left_out_and_asked_for_again_now_and_then() {
        let mut geodata = source();
        let broken = TileId::containing(8, AT.0.to_radians(), AT.1.to_radians());
        geodata.insert_tile(address(broken), b"damaged".to_vec());
        let mut ports = ClientPorts::null();
        ports.geodata = Box::new(geodata);
        let mut layer = layer();
        pass(&mut layer, &mut ports, 60.0);
        assert!(!layer.is_cut_off(), "the source is there");
        assert!(layer.get(broken).is_none());
        assert_eq!(layer.stats().finest_level_shown, 7);
        let failures = layer.failed.get(&broken).map(Again::failures);
        assert!((5..9).contains(&failures.unwrap()), "{failures:?}");
    }

    #[test]
    fn tiles_are_made_anew_one_by_one_and_stay_to_be_seen_until_then() {
        let geodata = source();
        let cut_off = geodata.cut_off_switch();
        let mut ports = ClientPorts::null();
        ports.geodata = Box::new(geodata);
        let mut layer = layer();
        pass(&mut layer, &mut ports, 30.0);
        assert!(layer.is_settled() && !layer.is_renewing());
        assert!(layer.take_placed().iter().all(|(_, was_held)| !was_held));
        let shown = |layer: &TileLayer<Plain>| -> Vec<TileId> {
            let held = layer.held().filter(|(_, (), shown)| *shown);
            held.map(|(id, ..)| id).collect()
        };
        let before = shown(&layer);
        assert!(before.len() > 2);
        layer.renew(before.clone());
        cut_off.store(true, Ordering::Relaxed);
        pass(&mut layer, &mut ports, 2.0);
        assert!(layer.is_renewing(), "nothing comes");
        assert_eq!(shown(&layer), before);
        cut_off.store(false, Ordering::Relaxed);
        for _ in 0..600 {
            pass(&mut layer, &mut ports, FRAME_S);
            assert_eq!(shown(&layer), before);
        }
        assert!(!layer.is_renewing());
        let mut placed = layer.take_placed();
        placed.sort();
        let all: Vec<(TileId, bool)> = before.into_iter().map(|id| (id, true)).collect();
        assert_eq!(placed, all);
    }
}
