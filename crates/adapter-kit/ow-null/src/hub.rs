//! An in-process network with one server and many clients, which can
//! be made as slow and as lossy as a real one.
//!
//! The hub keeps its own time, moved on only by [`NetHub::advance`], so
//! a check that uses it is the same on every run. A message is handed
//! over once the hub's time has passed the moment it was sent by the
//! link's delay. Unreliable messages may be lost, by a seeded draw.

use ow_math::SeededRng;
use ow_port_net::{Delivery, NetCapabilities, NetError, NetEvent, NetPort, PeerId};
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The largest message the hub carries, in bytes.
const MAX_MESSAGE_BYTES: usize = 16 * 1024 * 1024;

/// How the hub's links behave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinkQuality {
    /// How long a message takes one way, in seconds.
    pub delay_seconds: f64,
    /// The share of unreliable messages that are lost, 0 to 1.
    pub loss: f64,
}

impl LinkQuality {
    /// A link that hands everything over at once and loses nothing.
    pub const PERFECT: Self = Self {
        delay_seconds: 0.0,
        loss: 0.0,
    };
}

struct Waiting {
    due_seconds: f64,
    event: NetEvent,
}

#[derive(Default)]
struct End {
    connected: bool,
    /// Whether the wire to it has gone dead, which neither end is told.
    silent: bool,
    inbox: VecDeque<Waiting>,
}

struct Hub {
    now_seconds: f64,
    quality: LinkQuality,
    rng: SeededRng,
    /// Every end there has been, by its identifier. The server is 0.
    ends: BTreeMap<PeerId, End>,
    next_client: u64,
    /// Bytes carried to each end so far.
    carried: BTreeMap<PeerId, u64>,
}

impl Hub {
    fn deliver(&mut self, to: PeerId, event: NetEvent, delay_seconds: f64) {
        let due_seconds = self.now_seconds + delay_seconds;
        if let Some(end) = self.ends.get_mut(&to).filter(|end| !end.silent) {
            end.inbox.push_back(Waiting { due_seconds, event });
        }
    }

    fn connected(&self, peer: PeerId) -> bool {
        self.ends.get(&peer).is_some_and(|end| end.connected)
    }

    fn close(&mut self, client: PeerId, why_server: &str, why_client: &str) {
        if client == NetHub::SERVER || !self.connected(client) {
            return;
        }
        if let Some(end) = self.ends.get_mut(&client) {
            end.connected = false;
        }
        self.deliver(
            NetHub::SERVER,
            NetEvent::Disconnected(client, why_server.to_owned()),
            0.0,
        );
        self.deliver(
            client,
            NetEvent::Disconnected(NetHub::SERVER, why_client.to_owned()),
            0.0,
        );
    }
}

fn lock(hub: &Arc<Mutex<Hub>>) -> MutexGuard<'_, Hub> {
    // A poisoned lock only means another thread panicked while holding
    // it; the queues inside are still well formed.
    hub.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The hub itself: makes the ends and moves its time on.
#[derive(Clone)]
pub struct NetHub {
    hub: Arc<Mutex<Hub>>,
}

impl NetHub {
    /// The identifier every client uses for the server.
    pub const SERVER: PeerId = PeerId(0);

    /// A hub with perfect links and nobody on it. `seed` decides which
    /// unreliable messages are lost once the links are made lossy.
    pub fn new(seed: u64) -> Self {
        let mut ends = BTreeMap::new();
        ends.insert(
            Self::SERVER,
            End {
                connected: true,
                silent: false,
                inbox: VecDeque::new(),
            },
        );
        Self {
            hub: Arc::new(Mutex::new(Hub {
                now_seconds: 0.0,
                quality: LinkQuality::PERFECT,
                rng: SeededRng::new(seed),
                ends,
                next_client: 1,
                carried: BTreeMap::new(),
            })),
        }
    }

    /// The server's end. Ask for it once.
    pub fn server(&self) -> HubNet {
        HubNet {
            hub: Arc::clone(&self.hub),
            id: Self::SERVER,
        }
    }

    /// Connects a new client and returns its end. The server learns of
    /// it on its next poll.
    pub fn join(&self) -> HubNet {
        let mut hub = lock(&self.hub);
        let id = PeerId(hub.next_client);
        hub.next_client += 1;
        hub.ends.insert(
            id,
            End {
                connected: true,
                silent: false,
                inbox: VecDeque::new(),
            },
        );
        hub.deliver(Self::SERVER, NetEvent::Connected(id), 0.0);
        hub.deliver(id, NetEvent::Connected(Self::SERVER), 0.0);
        drop(hub);
        HubNet {
            hub: Arc::clone(&self.hub),
            id,
        }
    }

    /// Sets how every link behaves from now on.
    pub fn set_quality(&self, quality: LinkQuality) {
        lock(&self.hub).quality = LinkQuality {
            delay_seconds: quality.delay_seconds.max(0.0),
            loss: quality.loss.clamp(0.0, 1.0),
        };
    }

    /// Moves the hub's time on by `seconds`.
    pub fn advance(&self, seconds: f64) {
        lock(&self.hub).now_seconds += seconds.max(0.0);
    }

    /// Cuts a client off, as a failed connection would.
    pub fn cut(&self, client: PeerId) {
        lock(&self.hub).close(client, "connection lost", "connection lost");
    }

    /// Has the wire to a client go dead without either end being told, as when a
    /// phone loses its signal: both still believe they are connected, and nothing
    /// more arrives.
    pub fn fall_silent(&self, client: PeerId) {
        if let Some(end) = lock(&self.hub).ends.get_mut(&client) {
            end.silent = true;
        }
    }

    /// How many bytes have been carried to one end so far.
    pub fn carried_bytes(&self, to: PeerId) -> u64 {
        lock(&self.hub).carried.get(&to).copied().unwrap_or(0)
    }
}

/// One end of a [`NetHub`]: the server's or a client's.
pub struct HubNet {
    hub: Arc<Mutex<Hub>>,
    id: PeerId,
}

impl HubNet {
    /// The identifier the server knows this end by; the server's own
    /// end answers [`NetHub::SERVER`].
    pub fn id(&self) -> PeerId {
        self.id
    }
}

impl NetPort for HubNet {
    fn capabilities(&self) -> NetCapabilities {
        NetCapabilities {
            adapter_name: "hub".to_owned(),
            max_message_bytes: MAX_MESSAGE_BYTES,
            // It stands in for a real network, delays, losses and all.
            remote: true,
        }
    }

    fn send(&mut self, to: PeerId, delivery: Delivery, bytes: Vec<u8>) -> Result<(), NetError> {
        if bytes.len() > MAX_MESSAGE_BYTES {
            return Err(NetError::MessageTooLarge {
                bytes: bytes.len(),
                limit: MAX_MESSAGE_BYTES,
            });
        }
        let from = self.id;
        let mut hub = lock(&self.hub);
        // A client speaks only to the server, and the server to clients.
        let allowed = (from == NetHub::SERVER) != (to == NetHub::SERVER);
        if !allowed || !hub.connected(from) || !hub.connected(to) {
            return Err(NetError::UnknownPeer(to));
        }
        if hub.ends.get(&from).is_some_and(|end| end.silent) {
            return Ok(());
        }
        let quality = hub.quality;
        if delivery == Delivery::Unreliable && quality.loss > 0.0 && hub.rng.chance(quality.loss) {
            return Ok(());
        }
        *hub.carried.entry(to).or_insert(0) += bytes.len() as u64;
        hub.deliver(
            to,
            NetEvent::Message {
                from,
                delivery,
                bytes,
            },
            quality.delay_seconds,
        );
        Ok(())
    }

    fn broadcast(&mut self, delivery: Delivery, bytes: Vec<u8>) -> Result<(), NetError> {
        for peer in self.peers() {
            self.send(peer, delivery, bytes.clone())?;
        }
        Ok(())
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        let mut hub = lock(&self.hub);
        let now = hub.now_seconds;
        let Some(end) = hub.ends.get_mut(&self.id) else {
            return Vec::new();
        };
        let mut events = Vec::new();
        // Everything waits its turn, so reliable messages stay in order.
        while end
            .inbox
            .front()
            .is_some_and(|waiting| waiting.due_seconds <= now)
        {
            if let Some(waiting) = end.inbox.pop_front() {
                events.push(waiting.event);
            }
        }
        events
    }

    fn peers(&self) -> Vec<PeerId> {
        let hub = lock(&self.hub);
        if !hub.connected(self.id) {
            return Vec::new();
        }
        if self.id == NetHub::SERVER {
            hub.ends
                .iter()
                .filter(|(id, end)| **id != NetHub::SERVER && end.connected)
                .map(|(id, _)| *id)
                .collect()
        } else {
            vec![NetHub::SERVER]
        }
    }

    fn disconnect(&mut self, peer: PeerId) {
        let mut hub = lock(&self.hub);
        if self.id == NetHub::SERVER {
            hub.close(peer, "closed locally", "closed by peer");
        } else if peer == NetHub::SERVER {
            hub.close(self.id, "closed by peer", "closed locally");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn messages(events: Vec<NetEvent>) -> Vec<(PeerId, Vec<u8>)> {
        events
            .into_iter()
            .filter_map(|event| match event {
                NetEvent::Message { from, bytes, .. } => Some((from, bytes)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn many_clients_join_and_each_hears_only_what_is_sent_to_it() {
        let hub = NetHub::new(1);
        let mut server = hub.server();
        let mut clients: Vec<HubNet> = (0..8).map(|_| hub.join()).collect();
        assert_eq!(server.poll().len(), 8);
        assert_eq!(server.peers().len(), 8);
        let third = clients[2].id();
        server
            .send(third, Delivery::ReliableOrdered, vec![3])
            .unwrap();
        server.broadcast(Delivery::Unreliable, vec![9]).unwrap();
        for client in &mut clients {
            let got = messages(client.poll());
            let expected: Vec<(PeerId, Vec<u8>)> = if client.id() == third {
                vec![(NetHub::SERVER, vec![3]), (NetHub::SERVER, vec![9])]
            } else {
                vec![(NetHub::SERVER, vec![9])]
            };
            assert_eq!(got, expected);
        }
        // A client cannot reach another client.
        assert!(
            clients[0]
                .send(third, Delivery::ReliableOrdered, vec![1])
                .is_err()
        );
    }

    #[test]
    fn a_slow_link_hands_messages_over_late_and_in_order() {
        let hub = NetHub::new(1);
        let mut server = hub.server();
        let mut client = hub.join();
        let _ = (server.poll(), client.poll());
        hub.set_quality(LinkQuality {
            delay_seconds: 0.15,
            loss: 0.0,
        });
        for i in 0..5u8 {
            client
                .send(NetHub::SERVER, Delivery::ReliableOrdered, vec![i])
                .unwrap();
            hub.advance(0.01);
        }
        assert!(server.poll().is_empty());
        hub.advance(0.11);
        // 0.16 s on: the first two, sent at 0 and 0.01, are due.
        assert_eq!(messages(server.poll()).len(), 2);
        hub.advance(0.1);
        let rest: Vec<u8> = messages(server.poll())
            .into_iter()
            .map(|(_, bytes)| bytes[0])
            .collect();
        assert_eq!(rest, vec![2, 3, 4]);
    }

    #[test]
    fn a_lossy_link_loses_unreliable_messages_only_and_the_same_ones_each_time() {
        let run = || {
            let hub = NetHub::new(7);
            let mut server = hub.server();
            let mut client = hub.join();
            let _ = (server.poll(), client.poll());
            hub.set_quality(LinkQuality {
                delay_seconds: 0.0,
                loss: 0.5,
            });
            for i in 0..100u8 {
                server
                    .send(client.id(), Delivery::Unreliable, vec![i])
                    .unwrap();
                server
                    .send(client.id(), Delivery::ReliableOrdered, vec![200])
                    .unwrap();
            }
            messages(client.poll())
        };
        let first = run();
        let reliable = first.iter().filter(|(_, bytes)| bytes[0] == 200).count();
        assert_eq!(reliable, 100);
        let unreliable = first.len() - reliable;
        assert!((20..80).contains(&unreliable), "{unreliable}");
        assert_eq!(first, run());
    }

    #[test]
    fn leaving_and_being_cut_off_are_told_to_both_ends() {
        let hub = NetHub::new(1);
        let mut server = hub.server();
        let mut one = hub.join();
        let mut two = hub.join();
        let _ = (server.poll(), one.poll(), two.poll());
        one.disconnect(NetHub::SERVER);
        hub.cut(two.id());
        let gone: Vec<PeerId> = server
            .poll()
            .into_iter()
            .filter_map(|event| match event {
                NetEvent::Disconnected(peer, _) => Some(peer),
                _ => None,
            })
            .collect();
        assert_eq!(gone, vec![one.id(), two.id()]);
        assert!(server.peers().is_empty());
        assert!(one.peers().is_empty());
        assert!(matches!(two.poll()[..], [NetEvent::Disconnected(..)]));
        assert!(
            one.send(NetHub::SERVER, Delivery::ReliableOrdered, vec![1])
                .is_err()
        );
    }

    #[test]
    fn a_wire_that_falls_silent_carries_nothing_and_tells_nobody() {
        let hub = NetHub::new(1);
        let (mut server, mut client) = (hub.server(), hub.join());
        let _ = (server.poll(), client.poll());
        hub.fall_silent(client.id());
        assert!(
            client
                .send(NetHub::SERVER, Delivery::ReliableOrdered, vec![1])
                .is_ok()
        );
        assert!(
            server
                .send(client.id(), Delivery::ReliableOrdered, vec![2])
                .is_ok()
        );
        assert!(server.poll().is_empty() && client.poll().is_empty());
        assert_eq!((server.peers().len(), client.peers().len()), (1, 1));
        // The server may still put it down; the client does not hear of it.
        server.disconnect(client.id());
        assert_eq!(server.poll().len(), 1);
        assert!(client.poll().is_empty());
    }
}
