//! A tile source held in memory.

use ow_port_geodata::{
    GeodataCapabilities, GeodataError, GeodataPort, IndexResponse, TileAddress, TileRequestId,
    TileResponse,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A geodata adapter that serves only the tiles it was given. With no tiles
/// it is an empty world. Requests finish at the next `poll`, highest priority
/// first.
#[derive(Debug, Default)]
pub struct NullGeodata {
    next_id: u64,
    tiles: BTreeMap<TileAddress, Vec<u8>>,
    indexes: BTreeMap<(String, String), Vec<u8>>,
    waiting: Vec<(TileRequestId, TileAddress, f32)>,
    waiting_indexes: Vec<(TileRequestId, String, String)>,
    cut_off: Arc<AtomicBool>,
}

impl NullGeodata {
    /// A source with no tiles.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the index of a layer in a state to the source.
    pub fn insert_index(&mut self, layer: &str, state: &str, bytes: Vec<u8>) {
        self.indexes
            .insert((layer.to_owned(), state.to_owned()), bytes);
    }

    /// Adds a tile to the source.
    pub fn insert_tile(&mut self, address: TileAddress, bytes: Vec<u8>) {
        self.tiles.insert(address, bytes);
    }

    /// A switch that outlives handing the source over: while it is on, every
    /// request fails as if the connection to the source were gone.
    pub fn cut_off_switch(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cut_off)
    }

    /// What is held, unless the source is cut off.
    fn answer(&self, held: Option<&Vec<u8>>) -> Result<Vec<u8>, GeodataError> {
        if self.cut_off.load(Ordering::Relaxed) {
            return Err(GeodataError::SourceFailed("cut off".to_owned()));
        }
        held.cloned().ok_or(GeodataError::NoSuchTile)
    }
}

impl GeodataPort for NullGeodata {
    fn capabilities(&self) -> GeodataCapabilities {
        let mut layers: Vec<String> = self.tiles.keys().map(|a| a.layer.clone()).collect();
        let mut states: Vec<String> = self.tiles.keys().map(|a| a.state.clone()).collect();
        layers.sort();
        layers.dedup();
        states.sort();
        states.dedup();
        GeodataCapabilities {
            adapter_name: "null".to_owned(),
            attribution: String::new(),
            layers,
            states,
            max_level: self.tiles.keys().map(|a| a.level).max().unwrap_or(0),
        }
    }

    fn request_index(&mut self, layer: &str, state: &str) -> TileRequestId {
        self.next_id += 1;
        let id = TileRequestId(self.next_id);
        self.waiting_indexes
            .push((id, layer.to_owned(), state.to_owned()));
        id
    }

    fn poll_indexes(&mut self) -> Vec<IndexResponse> {
        std::mem::take(&mut self.waiting_indexes)
            .into_iter()
            .map(|(id, layer, state)| {
                let held = self.indexes.get(&(layer.clone(), state.clone()));
                let result = self.answer(held);
                IndexResponse {
                    id,
                    layer,
                    state,
                    result,
                }
            })
            .collect()
    }

    fn request(&mut self, address: TileAddress, priority: f32) -> TileRequestId {
        self.next_id += 1;
        let id = TileRequestId(self.next_id);
        self.waiting.push((id, address, priority));
        id
    }

    fn reprioritize(&mut self, id: TileRequestId, priority: f32) {
        if let Some(entry) = self.waiting.iter_mut().find(|(waiting, ..)| *waiting == id) {
            entry.2 = priority;
        }
    }

    fn cancel(&mut self, id: TileRequestId) {
        self.waiting.retain(|(waiting, ..)| *waiting != id);
    }

    fn poll(&mut self) -> Vec<TileResponse> {
        let mut waiting = std::mem::take(&mut self.waiting);
        waiting.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
        waiting
            .into_iter()
            .map(|(id, address, _)| {
                let result = self.answer(self.tiles.get(&address));
                TileResponse {
                    id,
                    address,
                    result,
                }
            })
            .collect()
    }

    fn pending(&self) -> usize {
        self.waiting.len() + self.waiting_indexes.len()
    }
}
