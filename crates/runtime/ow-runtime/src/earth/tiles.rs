//! Streaming one layer of tiles, whatever the tiles hold.
//!
//! Terrain, buildings and anything else cut into the same quadtree stream
//! the same way: read the index, ask for the tiles the view needs, build a
//! few per frame, show the ones the streamer picks and free the rest when
//! memory runs short. [`TileLayer`] does that once; a [`TileContent`] says
//! how one kind of tile becomes something drawn.

use crate::ClientPorts;
use ow_geo::TileId;
use ow_port_geodata::{GeodataError, IndexResponse, TileAddress, TileRequestId, TileResponse};
use ow_port_render::RenderPort;
use ow_port_telemetry::{Severity, TelemetryPort};
use ow_world::{QualitySettings, TileStreamer, TilesetIndex, View};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// The most problems of one kind written to the log, so a broken tileset
/// cannot flood it.
const MAX_LOGGED_PROBLEMS: u32 = 8;

/// The tile answers that arrived this frame, shared by every layer.
///
/// The geodata port hands each answer out once, so the layers cannot each
/// ask it. The viewer collects once per frame and every layer takes the
/// answers to its own requests.
#[derive(Debug, Default)]
pub struct TileInbox {
    tiles: Vec<TileResponse>,
    indexes: Vec<IndexResponse>,
}

/// How many bytes an index takes in a mesh of so many vertices, as a renderer
/// packs it.
pub(crate) fn index_bytes(vertices: usize) -> u64 {
    if vertices <= usize::from(u16::MAX) {
        2
    } else {
        4
    }
}

impl TileInbox {
    /// An empty inbox.
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops what no layer claimed last frame and collects what has arrived
    /// since.
    pub fn collect(&mut self, ports: &mut ClientPorts) {
        self.tiles = ports.geodata.poll();
        self.indexes = ports.geodata.poll_indexes();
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

/// How one kind of tile is built, shown and freed.
pub(crate) trait TileContent {
    /// What the layer keeps for each built tile.
    type Drawn;

    /// Turns a tile's bytes into hidden render objects.
    fn build(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        bytes: &[u8],
        problems: &mut ProblemLog,
    ) -> Result<Built<Self::Drawn>, String>;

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

/// Streams one layer of tiles.
pub(crate) struct TileLayer<C: TileContent> {
    layer: String,
    state: String,
    fallback_state: Option<String>,
    need: Need,
    settings: QualitySettings,
    content: C,
    index_request: Option<TileRequestId>,
    index_failed: bool,
    streamer: Option<TileStreamer>,
    in_flight: HashMap<TileRequestId, TileId>,
    request_of: HashMap<TileId, TileRequestId>,
    arrived: VecDeque<(TileId, Vec<u8>)>,
    held: BTreeMap<TileId, Held<C::Drawn>>,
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
            content,
            index_request: None,
            index_failed: false,
            streamer: None,
            in_flight: HashMap::new(),
            request_of: HashMap::new(),
            arrived: VecDeque::new(),
            held: BTreeMap::new(),
            stats: LayerStats::default(),
            problems: ProblemLog::new(layer),
        }
    }

    pub(crate) fn set_settings(&mut self, settings: QualitySettings) {
        self.settings = settings;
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

    /// The built tiles, with whether each is shown.
    pub(crate) fn held(&self) -> impl Iterator<Item = (TileId, &C::Drawn, bool)> {
        self.held
            .iter()
            .map(|(id, held)| (*id, &held.drawn, held.shown))
    }

    /// Hands every built tile, with its address and whether it is shown,
    /// to `each` along with the layer's content, so that what a tile
    /// holds can be made again when something outside the tiles changes.
    pub(crate) fn rework(&mut self, mut each: impl FnMut(&mut C, TileId, &mut C::Drawn, bool)) {
        for (id, held) in &mut self.held {
            each(&mut self.content, *id, &mut held.drawn, held.shown);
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

    /// The finest level of any built tile.
    pub(crate) fn finest_level_held(&self) -> Option<u8> {
        self.held.keys().map(|id| id.level).max()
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
            self.index_request = Some(ports.geodata.request_index(&self.layer, &self.state));
            return;
        };
        let Some(response) = inbox.take_index(request) else {
            return;
        };
        let parsed = response
            .result
            .map_err(|error| error.to_string())
            .and_then(|bytes| String::from_utf8(bytes).map_err(|error| error.to_string()))
            .and_then(|text| TilesetIndex::parse(&text).map_err(|error| error.to_string()));
        match parsed {
            Ok(index) => self.streamer = Some(TileStreamer::new(index, self.settings)),
            Err(why) => {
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
            self.request_of.remove(&id);
            match response.result {
                Ok(bytes) => self.arrived.push_back((id, bytes)),
                Err(GeodataError::Cancelled) => {}
                Err(error) => {
                    if let Some(streamer) = &mut self.streamer {
                        streamer.tile_failed(id);
                    }
                    let message =
                        format!("tile {}/{}/{} not loaded: {error}", id.level, id.x, id.y);
                    self.problems
                        .log(ports.telemetry.as_mut(), Severity::Warning, &message);
                }
            }
        }
    }

    /// Builds as many arrived tiles as the settings allow in one frame.
    fn build_arrived(&mut self, ports: &mut ClientPorts) {
        for _ in 0..self.settings.max_tile_builds_per_frame.max(1) {
            let Some((id, bytes)) = self.arrived.pop_front() else {
                break;
            };
            match self.content.build(ports, id, &bytes, &mut self.problems) {
                Ok(built) => {
                    let held = Held {
                        drawn: built.drawn,
                        shown: false,
                    };
                    if let Some(old) = self.held.insert(id, held) {
                        self.content.release(ports.render.as_mut(), &old.drawn);
                    }
                    if let Some(streamer) = &mut self.streamer {
                        streamer.tile_ready(id, built.bytes, built.low_m, built.high_m);
                    }
                }
                Err(why) => {
                    if let Some(streamer) = &mut self.streamer {
                        streamer.tile_failed(id);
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
        self.receive(ports, inbox);
        self.build_arrived(ports);
        let Some(streamer) = &mut self.streamer else {
            return;
        };
        let update = streamer.update(view, error_scale);
        let ready_bytes = streamer.stats().ready_bytes;
        let coarsened_percent = (streamer.memory_pressure() * 100.0).round() as u32;

        for id in &update.cancellations {
            if let Some(request) = self.request_of.remove(id) {
                self.in_flight.remove(&request);
                ports.geodata.cancel(request);
            }
            self.arrived.retain(|(arrived, _)| arrived != id);
        }
        for (id, priority) in &update.requests {
            let request = ports.geodata.request(self.address(*id), *priority);
            self.in_flight.insert(request, *id);
            self.request_of.insert(*id, request);
        }
        for id in &update.evictions {
            if let Some(held) = self.held.remove(id) {
                self.content.release(ports.render.as_mut(), &held.drawn);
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
            waiting: self.in_flight.len() + self.arrived.len(),
            finest_level_shown: self
                .held
                .iter()
                .filter(|(_, held)| held.shown)
                .map(|(id, _)| id.level)
                .max()
                .unwrap_or(0),
            bytes: ready_bytes,
            coarsened_percent,
        };
    }
}
