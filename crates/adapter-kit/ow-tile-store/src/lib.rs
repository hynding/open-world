//! Tiles from a blob store.
//!
//! The data pipeline writes tiles as files laid out by layer, state, level,
//! column and row, with an index beside them. [`TileStore`] is a geodata
//! adapter that reads that layout through any storage adapter, so the same
//! code serves tiles from a folder on disk, from a web server, or from
//! memory in tests.
//!
//! ```text
//! <layer>/<state>/index.txt
//! <layer>/<state>/<level>/<column>/<row>.owt
//! ```

use ow_port_geodata::{
    GeodataCapabilities, GeodataError, GeodataPort, IndexResponse, TileAddress, TileRequestId,
    TileResponse,
};
use ow_port_storage::{StorageError, StoragePort, StorageRequestId, is_safe_path};
use std::collections::BTreeMap;

/// The name of the index file within a layer and state.
pub const INDEX_FILE: &str = "index.txt";
/// The extension of a tile file.
pub const TILE_EXTENSION: &str = "owt";
/// How many reads are in flight at once unless set otherwise.
const DEFAULT_MAX_READS: usize = 8;

/// The path of a tile within the store.
pub fn tile_path(address: &TileAddress) -> String {
    format!(
        "{}/{}/{}/{}/{}.{TILE_EXTENSION}",
        address.layer, address.state, address.level, address.x, address.y
    )
}

/// The path of an index within the store.
pub fn index_path(layer: &str, state: &str) -> String {
    format!("{layer}/{state}/{INDEX_FILE}")
}

/// What a request is for.
#[derive(Debug, Clone)]
enum Wanted {
    Tile(TileAddress),
    Index { layer: String, state: String },
}

impl Wanted {
    fn path(&self) -> String {
        match self {
            Self::Tile(address) => tile_path(address),
            Self::Index { layer, state } => index_path(layer, state),
        }
    }
}

/// A request that has not been handed to the storage adapter yet.
#[derive(Debug)]
struct Waiting {
    id: TileRequestId,
    wanted: Wanted,
    priority: f32,
}

/// A geodata adapter over a storage adapter.
pub struct TileStore {
    storage: Box<dyn StoragePort>,
    max_reads: usize,
    next_id: u64,
    waiting: Vec<Waiting>,
    reading: BTreeMap<StorageRequestId, (TileRequestId, Wanted)>,
    tiles: Vec<TileResponse>,
    indexes: Vec<IndexResponse>,
}

fn failure(error: StorageError) -> GeodataError {
    match error {
        StorageError::NotFound(_) => GeodataError::NoSuchTile,
        other => GeodataError::SourceFailed(other.to_string()),
    }
}

impl TileStore {
    /// A tile source reading from `storage`.
    pub fn new(storage: Box<dyn StoragePort>) -> Self {
        Self {
            storage,
            max_reads: DEFAULT_MAX_READS,
            next_id: 0,
            waiting: Vec::new(),
            reading: BTreeMap::new(),
            tiles: Vec::new(),
            indexes: Vec::new(),
        }
    }

    /// Sets how many reads may be in flight at once; at least one.
    #[must_use]
    pub fn with_max_reads(mut self, max_reads: usize) -> Self {
        self.max_reads = max_reads.max(1);
        self
    }

    fn enqueue(&mut self, wanted: Wanted, priority: f32) -> TileRequestId {
        self.next_id += 1;
        let id = TileRequestId(self.next_id);
        self.waiting.push(Waiting {
            id,
            wanted,
            priority,
        });
        id
    }

    fn finish(&mut self, id: TileRequestId, wanted: Wanted, result: Result<Vec<u8>, GeodataError>) {
        match wanted {
            Wanted::Tile(address) => self.tiles.push(TileResponse {
                id,
                address,
                result,
            }),
            Wanted::Index { layer, state } => self.indexes.push(IndexResponse {
                id,
                layer,
                state,
                result,
            }),
        }
    }

    /// Collects finished reads and starts waiting ones, most urgent first.
    fn pump(&mut self) {
        for response in self.storage.poll() {
            // A read that was cancelled is no longer in the table.
            if let Some((id, wanted)) = self.reading.remove(&response.id) {
                self.finish(id, wanted, response.result.map_err(failure));
            }
        }
        while self.reading.len() < self.max_reads {
            let most_urgent = self
                .waiting
                .iter()
                .enumerate()
                .max_by(|a, b| {
                    a.1.priority
                        .total_cmp(&b.1.priority)
                        .then(b.1.id.cmp(&a.1.id))
                })
                .map(|(position, _)| position);
            let Some(position) = most_urgent else { break };
            let request = self.waiting.swap_remove(position);
            let path = request.wanted.path();
            if !is_safe_path(&path) {
                // A layer or state name that would leave the store.
                self.finish(request.id, request.wanted, Err(GeodataError::NoSuchTile));
                continue;
            }
            let read = self.storage.read(&path);
            self.reading.insert(read, (request.id, request.wanted));
        }
    }
}

impl GeodataPort for TileStore {
    fn capabilities(&self) -> GeodataCapabilities {
        GeodataCapabilities {
            adapter_name: format!(
                "tile store over {}",
                self.storage.capabilities().adapter_name
            ),
            // The credit for a tileset is carried in its index.
            attribution: String::new(),
            layers: Vec::new(),
            states: Vec::new(),
            max_level: 0,
        }
    }

    fn request_index(&mut self, layer: &str, state: &str) -> TileRequestId {
        // Nothing can be drawn before the index, so it goes first.
        self.enqueue(
            Wanted::Index {
                layer: layer.to_owned(),
                state: state.to_owned(),
            },
            f32::INFINITY,
        )
    }

    fn poll_indexes(&mut self) -> Vec<IndexResponse> {
        self.pump();
        std::mem::take(&mut self.indexes)
    }

    fn request(&mut self, address: TileAddress, priority: f32) -> TileRequestId {
        self.enqueue(Wanted::Tile(address), priority)
    }

    fn reprioritize(&mut self, id: TileRequestId, priority: f32) {
        if let Some(request) = self.waiting.iter_mut().find(|request| request.id == id) {
            request.priority = priority;
        }
    }

    fn cancel(&mut self, id: TileRequestId) {
        self.waiting.retain(|request| request.id != id);
        let read = self
            .reading
            .iter()
            .find(|(_, (request, _))| *request == id)
            .map(|(read, _)| *read);
        if let Some(read) = read {
            self.storage.cancel(read);
            self.reading.remove(&read);
        }
        self.tiles.retain(|response| response.id != id);
        self.indexes.retain(|response| response.id != id);
    }

    fn poll(&mut self) -> Vec<TileResponse> {
        self.pump();
        std::mem::take(&mut self.tiles)
    }

    fn settle(&mut self) {
        // Each round starts the reads there is room for and waits for
        // them; it ends when nothing is waiting or being read.
        loop {
            self.pump();
            if self.waiting.is_empty() && self.reading.is_empty() {
                break;
            }
            let before = (self.waiting.len(), self.reading.len());
            self.storage.settle();
            self.pump();
            if (self.waiting.len(), self.reading.len()) == before {
                // The store cannot wait: leave the rest to later polls.
                break;
            }
        }
        // Reads finish in any order; the answers go out in the order asked.
        self.tiles.sort_by_key(|response| response.id);
        self.indexes.sort_by_key(|response| response.id);
    }

    fn pending(&self) -> usize {
        self.waiting.len() + self.reading.len() + self.tiles.len() + self.indexes.len()
    }
}
