//! Checks for the storage, geodata, network and codec ports.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must, poll_briefly, poll_until};
use ow_port_codec::{CodecPort, DataFormat, Value};
use ow_port_geodata::{GeodataError, GeodataPort, TileAddress};
use ow_port_net::{Delivery, NetEvent, NetPort, PeerId};
use ow_port_storage::{StorageError, StoragePort, StorageRequestId, StorageResponse};

fn storage_answer(
    port: &mut dyn StoragePort,
    id: StorageRequestId,
) -> Result<StorageResponse, String> {
    poll_until(|| port.poll(), 1)
        .into_iter()
        .find(|response| response.id == id)
        .ok_or_else(|| format!("request {} was never answered", id.0))
}

/// Runs the storage checks against a freshly made adapter. Writable stores
/// are written to under the `conformance/` prefix.
pub fn check_storage(port: &mut dyn StoragePort) -> Report {
    let mut report = Report::new("storage");
    let capabilities = port.capabilities();

    report.check("a missing blob is reported as not found", || {
        let id = port.read("conformance/does-not-exist.bin");
        let response = storage_answer(port, id)?;
        ensure_eq(
            response.path.as_str(),
            "conformance/does-not-exist.bin",
            "path echoed in the response",
        )?;
        ensure(
            matches!(response.result, Err(StorageError::NotFound(_))),
            || format!("got {:?}", response.result),
        )
    });

    report.check("paths that leave the store are refused", || {
        for path in ["../outside", "/absolute", "a/../../b", ""] {
            let id = port.read(path);
            let response = storage_answer(port, id)?;
            ensure(
                matches!(response.result, Err(StorageError::InvalidPath(_))),
                || format!("{path:?} gave {:?}", response.result),
            )?;
        }
        Ok(())
    });

    report.check(
        "the room there is can be, and only where there is any to fill",
        || {
            let Some(space) = port.space() else {
                return Ok(());
            };
            ensure(capabilities.writable, || {
                "a read-only store tells of room".to_owned()
            })?;
            ensure(space.left_bytes <= space.total_bytes, || {
                format!("more is left than there is: {space:?}")
            })
        },
    );

    if capabilities.writable {
        report.check("a written blob reads back whole and in ranges", || {
            let payload: Vec<u8> = (0..=255u8).cycle().take(1000).collect();
            let write = port.write("conformance/blob.bin", payload.clone());
            must(storage_answer(port, write)?.result, "write")?;
            let read = port.read("conformance/blob.bin");
            ensure_eq(
                must(storage_answer(port, read)?.result, "read")?,
                payload.clone(),
                "bytes read back",
            )?;
            let range = port.read_range("conformance/blob.bin", 10, 20);
            ensure_eq(
                must(storage_answer(port, range)?.result, "read_range")?,
                payload[10..30].to_vec(),
                "range",
            )?;
            let past_end = port.read_range("conformance/blob.bin", 990, 500);
            ensure_eq(
                must(storage_answer(port, past_end)?.result, "read_range")?,
                payload[990..].to_vec(),
                "range past end",
            )
        });

        report.check("writing replaces the earlier blob", || {
            for content in [b"first".to_vec(), b"second".to_vec()] {
                let write = port.write("conformance/replace.txt", content);
                must(storage_answer(port, write)?.result, "write")?;
            }
            let read = port.read("conformance/replace.txt");
            ensure_eq(
                must(storage_answer(port, read)?.result, "read")?,
                b"second".to_vec(),
                "bytes read back",
            )
        });
    } else {
        report.check("a read-only store refuses writes", || {
            let id = port.write("conformance/blob.bin", vec![1, 2, 3]);
            ensure_eq(
                storage_answer(port, id)?.result,
                Err(StorageError::ReadOnly),
                "write result",
            )
        });
    }

    report.check(
        "each request gets its own identifier and one answer",
        || {
            let ids = [
                port.read("conformance/a"),
                port.read("conformance/b"),
                port.read("conformance/c"),
            ];
            let answers = poll_until(|| port.poll(), 3);
            let mut seen: Vec<_> = answers.iter().map(|response| response.id).collect();
            seen.sort();
            seen.dedup();
            ensure_eq(seen.len(), 3, "distinct answers")?;
            ensure(ids.iter().all(|id| seen.contains(id)), || {
                "an answer named an unknown request".to_owned()
            })?;
            ensure(port.poll().is_empty(), || {
                "answers were delivered twice".to_owned()
            })
        },
    );

    if !capabilities.remote {
        report.check("after settling, every answer is ready at once", || {
            let ids = [
                port.read("conformance/a"),
                port.read("conformance/b"),
                port.read("conformance/c"),
            ];
            port.settle();
            let answers = port.poll();
            ensure(
                ids.iter()
                    .all(|id| answers.iter().any(|response| response.id == *id)),
                || format!("{} of 3 answers were ready", answers.len()),
            )
        });
    }

    report
}

/// A tile and an index that a tile source under test holds.
#[derive(Debug, Clone)]
pub struct TileSamples {
    /// The address of the tile. Its neighbour in the next column must be missing.
    pub address: TileAddress,
    /// The bytes of the tile.
    pub tile: Vec<u8>,
    /// The bytes of the index of the tile's layer and state.
    pub index: Vec<u8>,
}

/// Runs the checks of [`check_geodata`], and then reads back what the source is known to
/// hold, against a freshly made adapter.
pub fn check_tiles(port: &mut dyn GeodataPort, samples: &TileSamples) -> Report {
    let mut report = check_geodata(port);
    let held = &samples.address;

    report.check("a tile and its index arrive as they were put in", || {
        let index = port.request_index(&held.layer, &held.state);
        let tile = port.request(held.clone(), 1.0);
        port.settle();
        let indexes = poll_until(|| port.poll_indexes(), 1);
        ensure_eq(indexes.len(), 1, "answers about the index")?;
        ensure_eq(indexes[0].id, index, "the index answered")?;
        ensure_eq(
            indexes[0].result.as_ref(),
            Ok(&samples.index),
            "bytes of the index",
        )?;
        let tiles = poll_until(|| port.poll(), 1);
        ensure_eq(tiles.len(), 1, "answers about the tile")?;
        ensure_eq(tiles[0].id, tile, "the tile answered")?;
        ensure_eq(&tiles[0].address, held, "address echoed in the response")?;
        ensure_eq(
            tiles[0].result.as_ref(),
            Ok(&samples.tile),
            "bytes of the tile",
        )?;
        ensure_eq(port.pending(), 0, "pending after both answers")
    });

    report.check("asked twice, a tile is given twice", || {
        let ids = [
            port.request(held.clone(), 1.0),
            port.request(held.clone(), 2.0),
        ];
        port.settle();
        let answers = poll_until(|| port.poll(), 2);
        ensure_eq(answers.len(), 2, "answers")?;
        for id in ids {
            let answer = answers.iter().find(|answer| answer.id == id);
            let answer = answer.ok_or("one of the two was never answered")?;
            ensure_eq(
                answer.result.as_ref(),
                Ok(&samples.tile),
                "bytes of the tile",
            )?;
        }
        Ok(())
    });

    report.check("one cancelled request does not take others with it", || {
        let mut beside = held.clone();
        beside.x += 1;
        let missing = port.request(beside, 1.0);
        let dropped = port.request(held.clone(), 3.0);
        let kept = port.request(held.clone(), 2.0);
        port.cancel(dropped);
        port.settle();
        let answers = poll_until(|| port.poll(), 2);
        let of = |id| answers.iter().find(|answer| answer.id == id);
        let kept = of(kept).ok_or("the one kept was never answered")?;
        ensure_eq(
            kept.result.as_ref(),
            Ok(&samples.tile),
            "bytes of the one kept",
        )?;
        let missing = of(missing).ok_or("the missing one was never answered")?;
        ensure_eq(
            missing.result.as_ref(),
            Err(&GeodataError::NoSuchTile),
            "a tile that is not there, beside one that is",
        )?;
        ensure(of(dropped).is_none_or(|it| it.result.is_err()), || {
            "the cancelled one was delivered".to_owned()
        })
    });

    report
}

/// Runs the geodata checks against a freshly made adapter. Every adapter should be given to
/// [`check_tiles`] instead, which also reads something back.
pub fn check_geodata(port: &mut dyn GeodataPort) -> Report {
    let mut report = Report::new("geodata");
    let missing = TileAddress {
        layer: "conformance-no-such-layer".to_owned(),
        state: "base".to_owned(),
        level: 3,
        x: 1,
        y: 2,
    };

    report.check("capabilities name the adapter", || {
        ensure(!port.capabilities().adapter_name.is_empty(), || {
            "adapter_name is empty".to_owned()
        })
    });

    report.check("a tile the source lacks is reported, not invented", || {
        let id = port.request(missing.clone(), 1.0);
        let answers = poll_until(|| port.poll(), 1);
        let answer = answers
            .into_iter()
            .find(|response| response.id == id)
            .ok_or("the request was never answered")?;
        ensure_eq(&answer.address, &missing, "address echoed in the response")?;
        ensure(
            matches!(
                answer.result,
                Err(GeodataError::NoSuchTile | GeodataError::SourceFailed(_))
            ),
            || format!("got {:?}", answer.result.map(|bytes| bytes.len())),
        )?;
        ensure_eq(port.pending(), 0, "pending after the answer")
    });

    report.check("a cancelled request is never answered with data", || {
        let id = port.request(missing.clone(), 0.5);
        port.reprioritize(id, 9.0);
        port.cancel(id);
        let answers = poll_briefly(|| port.poll());
        ensure(
            answers
                .iter()
                .all(|response| response.id != id || response.result.is_err()),
            || "a cancelled request delivered a tile".to_owned(),
        )?;
        ensure_eq(port.pending(), 0, "pending after cancelling")
    });

    report.check(
        "an index the source lacks is reported, not invented",
        || {
            let id = port.request_index(&missing.layer, &missing.state);
            let answers = poll_until(|| port.poll_indexes(), 1);
            let answer = answers
                .into_iter()
                .find(|response| response.id == id)
                .ok_or("the index request was never answered")?;
            ensure_eq(
                &answer.layer,
                &missing.layer,
                "layer echoed in the response",
            )?;
            ensure_eq(
                &answer.state,
                &missing.state,
                "state echoed in the response",
            )?;
            ensure(answer.result.is_err(), || {
                "an index was delivered for a layer that does not exist".to_owned()
            })?;
            ensure_eq(port.pending(), 0, "pending after the index answer")
        },
    );

    report.check("after settling, every answer is ready at once", || {
        let mut second = missing.clone();
        second.x += 1;
        let ids = [
            port.request(missing.clone(), 1.0),
            port.request(second, 5.0),
        ];
        port.settle();
        let mut answered: Vec<_> = port
            .poll()
            .into_iter()
            .map(|response| response.id)
            .collect();
        answered.sort();
        ensure_eq(answered, ids.to_vec(), "answers after settling")?;
        ensure_eq(port.pending(), 0, "pending after settling")
    });

    report
}

fn messages(events: &[NetEvent]) -> Vec<(PeerId, Vec<u8>)> {
    events
        .iter()
        .filter_map(|event| match event {
            NetEvent::Message { from, bytes, .. } => Some((*from, bytes.clone())),
            _ => None,
        })
        .collect()
}

/// Runs the network checks against a server endpoint and a client endpoint
/// that are connected to each other, or about to be.
pub fn check_net_pair(server: &mut dyn NetPort, client: &mut dyn NetPort) -> Report {
    let mut report = Report::new("net");
    let mut server_peer = None;
    let mut client_peer = None;

    report.check("both ends learn of the connection", || {
        let server_events = poll_until(|| server.poll(), 1);
        let client_events = poll_until(|| client.poll(), 1);
        server_peer = server_events.iter().find_map(|e| {
            if let NetEvent::Connected(p) = e {
                Some(*p)
            } else {
                None
            }
        });
        client_peer = client_events.iter().find_map(|e| {
            if let NetEvent::Connected(p) = e {
                Some(*p)
            } else {
                None
            }
        });
        ensure(server_peer.is_some(), || {
            "the server saw no connection".to_owned()
        })?;
        ensure(client_peer.is_some(), || {
            "the client saw no connection".to_owned()
        })?;
        ensure_eq(
            server.peers(),
            server_peer.into_iter().collect::<Vec<_>>(),
            "server peers",
        )?;
        ensure_eq(
            client.peers(),
            client_peer.into_iter().collect::<Vec<_>>(),
            "client peers",
        )
    });
    let (Some(to_client), Some(to_server)) = (server_peer, client_peer) else {
        return report;
    };

    report.check("reliable messages arrive once, intact and in order", || {
        for i in 0..50u8 {
            must(
                server.send(
                    to_client,
                    Delivery::ReliableOrdered,
                    vec![i; usize::from(i) + 1],
                ),
                "server send",
            )?;
        }
        let received = messages(&poll_until(|| client.poll(), 50));
        ensure_eq(received.len(), 50, "messages received by the client")?;
        for (i, (from, bytes)) in received.iter().enumerate() {
            ensure_eq(*from, to_server, "sender")?;
            ensure_eq(bytes, &vec![i as u8; i + 1], "payload")?;
        }
        must(
            client.send(to_server, Delivery::ReliableOrdered, b"hello".to_vec()),
            "client send",
        )?;
        let back = messages(&poll_until(|| server.poll(), 1));
        ensure_eq(
            back,
            vec![(to_client, b"hello".to_vec())],
            "message received by the server",
        )
    });

    report.check("broadcast reaches the connected peer", || {
        must(
            server.broadcast(Delivery::ReliableOrdered, vec![9, 9]),
            "broadcast",
        )?;
        ensure_eq(
            messages(&poll_until(|| client.poll(), 1)),
            vec![(to_server, vec![9, 9])],
            "broadcast received",
        )
    });

    report.check("empty and large messages are carried", || {
        let large = vec![0xAB; server.capabilities().max_message_bytes.min(64 * 1024)];
        must(
            server.send(to_client, Delivery::ReliableOrdered, Vec::new()),
            "send empty",
        )?;
        must(
            server.send(to_client, Delivery::ReliableOrdered, large.clone()),
            "send large",
        )?;
        let received = messages(&poll_until(|| client.poll(), 2));
        ensure_eq(received.len(), 2, "messages received")?;
        ensure(received[0].1.is_empty() && received[1].1 == large, || {
            "payloads were altered".to_owned()
        })
    });

    report.check("oversized messages and unknown peers are refused", || {
        let limit = server.capabilities().max_message_bytes;
        if limit < 64 * 1024 * 1024 {
            ensure_err(
                server.send(to_client, Delivery::ReliableOrdered, vec![0; limit + 1]),
                "an oversized message",
            )?;
        }
        ensure_err(
            server.send(PeerId(0xDEAD_BEEF), Delivery::ReliableOrdered, vec![1]),
            "a message to an unknown peer",
        )
    });

    report.check("disconnecting is seen by the other end", || {
        server.disconnect(to_client);
        let events = poll_until(|| client.poll(), 1);
        ensure(
            events.iter().any(
                |event| matches!(event, NetEvent::Disconnected(peer, _) if *peer == to_server),
            ),
            || format!("the client saw {events:?}"),
        )?;
        ensure(server.peers().is_empty(), || {
            "the server still lists the peer".to_owned()
        })?;
        // Whoever keeps a list of who is here hears of it from the port,
        // whichever end closed.
        let own = server.poll();
        ensure(
            own.iter().any(
                |event| matches!(event, NetEvent::Disconnected(peer, _) if *peer == to_client),
            ),
            || format!("the end that disconnected was not told of it: it saw {own:?}"),
        )?;
        ensure_err(
            server.send(to_client, Delivery::ReliableOrdered, vec![1]),
            "sending after disconnect",
        )
    });

    report
}

/// Runs the codec checks against an adapter.
pub fn check_codec(port: &dyn CodecPort) -> Report {
    let mut report = Report::new("codec");
    let formats = port.data_formats();
    let sample = Value::map([
        ("name", "Sample village".into()),
        ("count", Value::Int(-42)),
        ("ratio", Value::Float(0.375)),
        ("flag", Value::Bool(true)),
        ("nothing", Value::Null),
        (
            "list",
            Value::Array(vec![
                Value::Int(1),
                Value::String("two \"quoted\"\n".to_owned()),
                Value::Array(Vec::new()),
            ]),
        ),
        (
            "nested",
            Value::map([("deep", Value::map([("deeper", Value::Float(1e-9))]))]),
        ),
    ]);

    for format in [DataFormat::Json, DataFormat::Ron] {
        if formats.contains(&format) {
            report.check("structured data survives a round trip", || {
                let bytes = must(port.encode_data(format, &sample), "encode_data")?;
                ensure_eq(
                    must(port.decode_data(format, &bytes), "decode_data")?,
                    sample.clone(),
                    "decoded value",
                )
            });
            report.check("malformed and truncated input is an error", || {
                let bytes = must(port.encode_data(format, &sample), "encode_data")?;
                ensure_err(
                    port.decode_data(format, &bytes[..bytes.len() / 2]),
                    "half a document",
                )?;
                ensure_err(
                    port.decode_data(format, b"\xff\xfe{{{{"),
                    "bytes that are not text",
                )?;
                ensure_err(port.decode_data(format, b""), "empty input")
            });
            report.check("deeply nested input is refused without crashing", || {
                let deep = "[".repeat(200_000);
                ensure_err(
                    port.decode_data(format, deep.as_bytes()),
                    "200,000 nested lists",
                )
            });
        } else {
            report.check("an unsupported format is an error", || {
                ensure_err(
                    port.decode_data(format, b"{}"),
                    "decoding an unsupported format",
                )?;
                ensure_err(
                    port.encode_data(format, &sample),
                    "encoding an unsupported format",
                )
            });
        }
    }

    report.check("bytes that are not an image are refused", || {
        ensure_err(
            port.decode_image(b"this is not an image", 4096),
            "decode_image on text",
        )?;
        ensure_err(port.decode_image(&[], 4096), "decode_image on nothing")
    });

    report
}
