//! A tile source held in memory.

use ow_port_geodata::{
    GeodataCapabilities, GeodataError, GeodataPort, TileAddress, TileRequestId, TileResponse,
};
use std::collections::BTreeMap;

/// A geodata adapter that serves only the tiles it was given. With no tiles
/// it is an empty world. Requests finish at the next `poll`, highest priority
/// first.
#[derive(Debug, Default)]
pub struct NullGeodata {
    next_id: u64,
    tiles: BTreeMap<TileAddress, Vec<u8>>,
    waiting: Vec<(TileRequestId, TileAddress, f32)>,
}

impl NullGeodata {
    /// A source with no tiles.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a tile to the source.
    pub fn insert_tile(&mut self, address: TileAddress, bytes: Vec<u8>) {
        self.tiles.insert(address, bytes);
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
                let result = self
                    .tiles
                    .get(&address)
                    .cloned()
                    .ok_or(GeodataError::NoSuchTile);
                TileResponse {
                    id,
                    address,
                    result,
                }
            })
            .collect()
    }

    fn pending(&self) -> usize {
        self.waiting.len()
    }
}
