//! An in-process network with one server and many clients, which can
//! be made as slow and as lossy as a real one.
//!
//! The hub keeps its own time, moved on only by [`NetHub::advance`], so
//! a check that uses it is the same on every run. A message is handed
//! over once the hub's time has passed the moment it was sent by the
//! link's delay. Unreliable messages may be lost, by a seeded draw, and
//! overtake each other where the delay varies. A reliable one that is lost
//! can be made to come later instead, and holds up those behind it.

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
    /// The share of messages that are lost, 0 to 1. A reliable one is never
    /// lost, but see [`Self::sends_again`].
    pub loss: f64,
    /// Whether a reliable message can be lost as well and is sent again, which
    /// takes time, as over a real line. Otherwise all of them come at once.
    pub sends_again: bool,
    /// The most that is added to the delay of a message, in seconds. How
    /// much is drawn for each.
    pub jitter_seconds: f64,
    /// How much the link carries each way, in bytes a second.
    pub bytes_per_second: f64,
    /// How long a message may wait for the ones before it to leave a slow
    /// link, in seconds. An unreliable one that would wait longer is lost.
    pub queue_seconds: f64,
    /// Whether everything goes one behind the other, as over a WebSocket:
    /// nothing is lost, and whatever is late holds up all that follows.
    pub in_one_stream: bool,
}

impl LinkQuality {
    /// A link that hands everything over at once and loses nothing.
    pub const PERFECT: Self = Self {
        delay_seconds: 0.0,
        loss: 0.0,
        sends_again: false,
        jitter_seconds: 0.0,
        bytes_per_second: f64::INFINITY,
        queue_seconds: 1.0,
        in_one_stream: false,
    };

    /// These, with whatever makes no sense put right.
    fn sound(self) -> Self {
        let seconds = |value: f64| if value > 0.0 { value } else { 0.0 };
        Self {
            delay_seconds: seconds(self.delay_seconds),
            loss: seconds(self.loss).min(1.0),
            sends_again: self.sends_again,
            jitter_seconds: seconds(self.jitter_seconds),
            bytes_per_second: self.bytes_per_second.max(1.0),
            queue_seconds: seconds(self.queue_seconds),
            in_one_stream: self.in_one_stream,
        }
    }
}

/// How long it takes at the least to find out that a message was lost, in
/// seconds: as long as the stream of most systems waits.
const FOUND_OUT_S: f64 = 0.2;

struct Waiting {
    due_seconds: f64,
    event: NetEvent,
}

#[derive(Default)]
struct End {
    connected: bool,
    /// Whether the wire to it has gone dead, which neither end is told.
    silent: bool,
    /// Until when its wire carries nothing, in seconds.
    held_until: f64,
    /// What goes to it and what comes from it.
    ways: [Way; 2],
    /// What is on its way to it, soonest first.
    inbox: VecDeque<Waiting>,
}

/// One direction of a client's link.
#[derive(Default, Clone, Copy)]
struct Way {
    /// When the last message sent will have left, in seconds.
    free: f64,
    /// When the last that others must wait behind arrives, in seconds.
    behind: f64,
}

struct Hub {
    now_seconds: f64,
    quality: LinkQuality,
    /// Decides which unreliable messages are lost.
    rng: SeededRng,
    /// Decides how late messages are, and which reliable ones are sent again.
    late: SeededRng,
    /// Every end there has been, by its identifier. The server is 0.
    ends: BTreeMap<PeerId, End>,
    next_client: u64,
    /// Bytes carried to each end so far.
    carried: BTreeMap<PeerId, u64>,
}

impl Hub {
    fn deliver(&mut self, to: PeerId, event: NetEvent, due_seconds: f64) {
        if let Some(end) = self.ends.get_mut(&to).filter(|end| !end.silent) {
            let after = end
                .inbox
                .partition_point(|waiting| waiting.due_seconds <= due_seconds);
            end.inbox.insert(after, Waiting { due_seconds, event });
        }
    }

    /// When a message of this size sent now over a client's link arrives, in
    /// seconds, or `None` if it is lost.
    fn arrives(
        &mut self,
        client: PeerId,
        to_client: bool,
        delivery: Delivery,
        bytes: usize,
    ) -> Option<f64> {
        let quality = self.quality;
        let must_come = delivery == Delivery::ReliableOrdered || quality.in_one_stream;
        if !must_come && quality.loss > 0.0 && self.rng.chance(quality.loss) {
            return None;
        }
        let now = self.now_seconds;
        let end = self.ends.get_mut(&client)?;
        let held = end.held_until > now;
        let way = &mut end.ways[usize::from(to_client)];
        let leaves = way.free.max(now);
        if !must_come && (held || leaves - now > quality.queue_seconds) {
            return None;
        }
        way.free = leaves + bytes as f64 / quality.bytes_per_second;
        let mut arrives = way.free + quality.delay_seconds;
        if quality.jitter_seconds > 0.0 {
            arrives += self.late.next_f64() * quality.jitter_seconds;
        }
        if must_come {
            let again_s = quality.delay_seconds * 2.0 + FOUND_OUT_S;
            if held {
                arrives = arrives.max(end.held_until + quality.delay_seconds + FOUND_OUT_S);
            }
            // Not for ever, whatever the link is like.
            for _ in 0..8 {
                if !quality.sends_again || !self.late.chance(quality.loss) {
                    break;
                }
                arrives += again_s;
            }
            way.behind = way.behind.max(arrives);
            arrives = way.behind;
        }
        Some(arrives)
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
        for (at, from, why) in [
            (NetHub::SERVER, client, why_server),
            (client, NetHub::SERVER, why_client),
        ] {
            // What was on its way comes first: it is often why.
            let last_s = self.last_from(at, from).unwrap_or(self.now_seconds);
            self.deliver(
                at,
                NetEvent::Disconnected(from, why.to_owned()),
                last_s.max(self.now_seconds),
            );
        }
    }

    /// When the last message on its way from one end to another arrives.
    fn last_from(&self, at: PeerId, peer: PeerId) -> Option<f64> {
        let mut inbox = self.ends.get(&at)?.inbox.iter().rev();
        inbox
            .find(|waiting| matches!(waiting.event, NetEvent::Message { from, .. } if from == peer))
            .map(|waiting| waiting.due_seconds)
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
                ..End::default()
            },
        );
        Self {
            hub: Arc::new(Mutex::new(Hub {
                now_seconds: 0.0,
                quality: LinkQuality::PERFECT,
                rng: SeededRng::new(seed),
                late: SeededRng::new(seed ^ 0x1A7E),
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
                ..End::default()
            },
        );
        let now = hub.now_seconds;
        hub.deliver(Self::SERVER, NetEvent::Connected(id), now);
        hub.deliver(id, NetEvent::Connected(Self::SERVER), now);
        drop(hub);
        HubNet {
            hub: Arc::clone(&self.hub),
            id,
        }
    }

    /// Sets how every link behaves from now on.
    pub fn set_quality(&self, quality: LinkQuality) {
        lock(&self.hub).quality = quality.sound();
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

    /// Has the wire to a client carry nothing for `seconds`, as in a tunnel, and
    /// then go on. Neither end is told. What must arrive comes afterwards; the
    /// rest is lost.
    pub fn hold(&self, client: PeerId, seconds: f64) {
        let mut hub = lock(&self.hub);
        let until = hub.now_seconds + seconds.max(0.0);
        if let Some(end) = hub.ends.get_mut(&client) {
            end.held_until = until;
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
            whole_bytes: MAX_MESSAGE_BYTES,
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
        let to_client = from == NetHub::SERVER;
        let client = if to_client { to } else { from };
        let Some(due_seconds) = hub.arrives(client, to_client, delivery, bytes.len()) else {
            return Ok(());
        };
        *hub.carried.entry(to).or_insert(0) += bytes.len() as u64;
        hub.deliver(
            to,
            NetEvent::Message {
                from,
                delivery,
                bytes,
            },
            due_seconds,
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
            ..LinkQuality::PERFECT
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
                loss: 0.5,
                sends_again: true,
                ..LinkQuality::PERFECT
            });
            for i in 0..100u8 {
                server
                    .send(client.id(), Delivery::Unreliable, vec![i])
                    .unwrap();
                server
                    .send(client.id(), Delivery::ReliableOrdered, vec![200])
                    .unwrap();
            }
            // Those that must arrive are sent again.
            hub.advance(10.0);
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

    /// Sends numbered messages 20 ms apart over a link of this quality and gives,
    /// for each that arrived, when it was sent and how much later it came.
    fn sent_over(quality: LinkQuality, delivery: Delivery, bytes: usize) -> Vec<(u8, f64)> {
        let hub = NetHub::new(3);
        let (mut server, mut client) = (hub.server(), hub.join());
        let _ = (server.poll(), client.poll());
        hub.set_quality(quality);
        let mut came = Vec::new();
        for step in 0..400_u32 {
            if step % 4 == 0 && step < 200 {
                let message = vec![(step / 4) as u8; bytes];
                server.send(client.id(), delivery, message).unwrap();
            }
            for (_, message) in messages(client.poll()) {
                let sent = f64::from(message[0]) * 0.02;
                came.push((message[0], f64::from(step) * 0.005 - sent));
            }
            hub.advance(0.005);
        }
        came
    }

    #[test]
    fn a_link_that_varies_mixes_up_what_may_be_lost_and_nothing_else() {
        let uneven = LinkQuality {
            delay_seconds: 0.05,
            jitter_seconds: 0.1,
            loss: 0.1,
            sends_again: true,
            ..LinkQuality::PERFECT
        };
        let in_order = |came: &[(u8, f64)]| came.is_sorted_by_key(|(number, _)| *number);
        let loose = sent_over(uneven, Delivery::Unreliable, 10);
        assert!(!in_order(&loose) && loose.len() < 50, "{loose:?}");
        assert!(loose.iter().all(|(_, s)| (0.049..0.16).contains(s)));
        let firm = sent_over(uneven, Delivery::ReliableOrdered, 10);
        assert!(in_order(&firm) && firm.len() == 50, "{firm:?}");
        assert!(firm.iter().any(|(_, s)| *s > 0.3), "one was sent again");
        let stream = LinkQuality {
            in_one_stream: true,
            ..uneven
        };
        let all = sent_over(stream, Delivery::Unreliable, 10);
        assert!(in_order(&all) && all.len() == 50, "{all:?}");
    }

    #[test]
    fn a_slow_link_has_messages_wait_and_then_loses_them() {
        let slow = LinkQuality {
            // Half of what is sent.
            bytes_per_second: 25_000.0,
            queue_seconds: 0.2,
            ..LinkQuality::PERFECT
        };
        let came = sent_over(slow, Delivery::Unreliable, 1_000);
        let longest = came.iter().map(|(_, s)| *s).fold(0.0, f64::max);
        assert!((0.2..0.26).contains(&longest), "{longest} s");
        assert!((25..40).contains(&came.len()), "{} came", came.len());
    }

    #[test]
    fn a_wire_held_for_a_while_goes_on_and_brings_what_must_come() {
        let hub = NetHub::new(1);
        let (mut server, mut client) = (hub.server(), hub.join());
        let _ = (server.poll(), client.poll());
        hub.hold(client.id(), 2.0);
        for delivery in [Delivery::Unreliable, Delivery::ReliableOrdered] {
            server.send(client.id(), delivery, vec![1]).unwrap();
            client.send(NetHub::SERVER, delivery, vec![1]).unwrap();
        }
        hub.advance(1.9);
        assert!(server.poll().is_empty() && client.poll().is_empty());
        hub.advance(0.5);
        assert_eq!((server.poll().len(), client.poll().len()), (1, 1));
        client
            .send(NetHub::SERVER, Delivery::Unreliable, vec![2])
            .unwrap();
        assert_eq!(server.poll().len(), 1);
    }
}
