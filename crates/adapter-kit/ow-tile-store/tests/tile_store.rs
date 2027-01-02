#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The tile store against an in-memory blob store.

use ow_conformance::{TileSamples, check_tiles};
use ow_null::MemoryStorage;
use ow_port_geodata::{GeodataError, GeodataPort, TileAddress};
use ow_tile_store::{TileStore, index_path, tile_path};

fn address(level: u8, x: u32, y: u32) -> TileAddress {
    TileAddress {
        layer: "terrain".to_owned(),
        state: "base".to_owned(),
        level,
        x,
        y,
    }
}

fn store() -> TileStore {
    let blobs = [
        (index_path("terrain", "base"), b"owtiles 1\n".to_vec()),
        (tile_path(&address(0, 0, 0)), vec![1, 2, 3]),
        (tile_path(&address(3, 5, 2)), vec![4, 5]),
    ];
    TileStore::new(Box::new(MemoryStorage::with_blobs(blobs))).with_max_reads(2)
}

/// Polls until `count` tile answers have arrived.
fn collect(store: &mut TileStore, count: usize) -> Vec<ow_port_geodata::TileResponse> {
    let mut answers = Vec::new();
    for _ in 0..50 {
        answers.extend(store.poll());
        if answers.len() >= count {
            return answers;
        }
    }
    panic!("only {} of {count} answers arrived", answers.len());
}

#[test]
fn it_conforms_to_the_geodata_port() {
    let samples = TileSamples {
        address: address(3, 5, 2),
        tile: vec![4, 5],
        index: b"owtiles 1\n".to_vec(),
    };
    check_tiles(&mut store(), &samples).into_result().unwrap();
}

#[test]
fn tiles_are_laid_out_by_layer_state_level_column_and_row() {
    assert_eq!(
        tile_path(&address(12, 1399, 2822)),
        "terrain/base/12/1399/2822.owt"
    );
    assert_eq!(index_path("terrain", "base"), "terrain/base/index.txt");
}

#[test]
fn tiles_and_the_index_are_read_from_storage() {
    let mut store = store();
    let index = store.request_index("terrain", "base");
    let tile = store.request(address(3, 5, 2), 1.0);
    let missing = store.request(address(3, 5, 3), 1.0);
    let mut indexes = Vec::new();
    for _ in 0..10 {
        indexes.extend(store.poll_indexes());
    }
    assert_eq!(indexes.len(), 1);
    assert_eq!(indexes[0].id, index);
    assert_eq!(indexes[0].result.as_deref(), Ok(&b"owtiles 1\n"[..]));
    let answers = collect(&mut store, 2);
    let found = answers.iter().find(|answer| answer.id == tile).unwrap();
    assert_eq!(found.result.as_deref(), Ok(&[4, 5][..]));
    let absent = answers.iter().find(|answer| answer.id == missing).unwrap();
    assert_eq!(absent.result, Err(GeodataError::NoSuchTile));
    assert_eq!(store.pending(), 0);
}

#[test]
fn the_most_urgent_request_is_read_first() {
    let mut store = store().with_max_reads(1);
    let low = store.request(address(9, 1, 1), 1.0);
    let high = store.request(address(9, 1, 2), 5.0);
    let raised = store.request(address(9, 1, 3), 0.5);
    store.reprioritize(raised, 9.0);
    let order: Vec<_> = collect(&mut store, 3)
        .iter()
        .map(|answer| answer.id)
        .collect();
    assert_eq!(order, vec![raised, high, low]);
}

#[test]
fn a_cancelled_request_is_never_answered() {
    let mut store = store().with_max_reads(1);
    let kept = store.request(address(0, 0, 0), 2.0);
    let dropped = store.request(address(3, 5, 2), 1.0);
    store.cancel(dropped);
    let answers = collect(&mut store, 1);
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].id, kept);
    assert!(store.poll().is_empty());
    assert_eq!(store.pending(), 0);
}

#[test]
fn names_that_would_leave_the_store_are_refused() {
    let mut store = store();
    let mut escaping = address(0, 0, 0);
    escaping.layer = "../secrets".to_owned();
    let id = store.request(escaping, 1.0);
    let answers = collect(&mut store, 1);
    assert_eq!(answers[0].id, id);
    assert_eq!(answers[0].result, Err(GeodataError::NoSuchTile));
}
