//! Network adapters that never leave the process.

use ow_port_net::{Delivery, NetCapabilities, NetError, NetEvent, NetPort, PeerId};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The largest loopback message, in bytes.
const MAX_MESSAGE_BYTES: usize = 16 * 1024 * 1024;

/// A network adapter connected to nobody, for a server with no clients yet.
#[derive(Debug, Default)]
pub struct NullNet;

impl NetPort for NullNet {
    fn capabilities(&self) -> NetCapabilities {
        NetCapabilities {
            adapter_name: "null".to_owned(),
            max_message_bytes: MAX_MESSAGE_BYTES,
            whole_bytes: MAX_MESSAGE_BYTES,
            remote: false,
        }
    }

    fn send(&mut self, to: PeerId, _delivery: Delivery, _bytes: Vec<u8>) -> Result<(), NetError> {
        Err(NetError::UnknownPeer(to))
    }

    fn broadcast(&mut self, _delivery: Delivery, _bytes: Vec<u8>) -> Result<(), NetError> {
        Ok(())
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        Vec::new()
    }

    fn peers(&self) -> Vec<PeerId> {
        Vec::new()
    }

    fn disconnect(&mut self, _peer: PeerId) {}
}

#[derive(Default)]
struct Link {
    /// Events waiting for each end: index 0 for the server, 1 for the client.
    inbox: [VecDeque<NetEvent>; 2],
    connected: bool,
}

/// One end of an in-process connection between the server half and the client
/// half of the simulation. Messages are delivered in order and never lost.
pub struct LoopbackNet {
    link: Arc<Mutex<Link>>,
    side: usize,
}

impl LoopbackNet {
    /// The identifier the client uses for the server.
    pub const SERVER: PeerId = PeerId(0);
    /// The identifier the server uses for the client.
    pub const CLIENT: PeerId = PeerId(1);

    /// Creates a connected pair: the server's end, then the client's end.
    pub fn pair() -> (Self, Self) {
        let mut link = Link {
            connected: true,
            ..Link::default()
        };
        link.inbox[0].push_back(NetEvent::Connected(Self::CLIENT));
        link.inbox[1].push_back(NetEvent::Connected(Self::SERVER));
        let link = Arc::new(Mutex::new(link));
        (
            Self {
                link: Arc::clone(&link),
                side: 0,
            },
            Self { link, side: 1 },
        )
    }

    fn lock(&self) -> MutexGuard<'_, Link> {
        // A poisoned lock only means another thread panicked while holding it;
        // the queues inside are still well formed.
        self.link.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn own_id(&self) -> PeerId {
        if self.side == 0 {
            Self::SERVER
        } else {
            Self::CLIENT
        }
    }

    fn other_id(&self) -> PeerId {
        if self.side == 0 {
            Self::CLIENT
        } else {
            Self::SERVER
        }
    }
}

impl NetPort for LoopbackNet {
    fn capabilities(&self) -> NetCapabilities {
        NetCapabilities {
            adapter_name: "loopback".to_owned(),
            max_message_bytes: MAX_MESSAGE_BYTES,
            whole_bytes: MAX_MESSAGE_BYTES,
            remote: false,
        }
    }

    fn send(&mut self, to: PeerId, delivery: Delivery, bytes: Vec<u8>) -> Result<(), NetError> {
        if bytes.len() > MAX_MESSAGE_BYTES {
            return Err(NetError::MessageTooLarge {
                bytes: bytes.len(),
                limit: MAX_MESSAGE_BYTES,
            });
        }
        let (from, other, target) = (self.own_id(), self.other_id(), 1 - self.side);
        let mut link = self.lock();
        if to != other || !link.connected {
            return Err(NetError::UnknownPeer(to));
        }
        link.inbox[target].push_back(NetEvent::Message {
            from,
            delivery,
            bytes,
        });
        Ok(())
    }

    fn broadcast(&mut self, delivery: Delivery, bytes: Vec<u8>) -> Result<(), NetError> {
        if !self.lock().connected {
            return Ok(());
        }
        let other = self.other_id();
        self.send(other, delivery, bytes)
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        let side = self.side;
        self.lock().inbox[side].drain(..).collect()
    }

    fn peers(&self) -> Vec<PeerId> {
        if self.lock().connected {
            vec![self.other_id()]
        } else {
            Vec::new()
        }
    }

    fn disconnect(&mut self, peer: PeerId) {
        let (own, other, target) = (self.own_id(), self.other_id(), 1 - self.side);
        let side = self.side;
        let mut link = self.lock();
        if peer != other || !link.connected {
            return;
        }
        link.connected = false;
        link.inbox[target].push_back(NetEvent::Disconnected(own, "closed by peer".to_owned()));
        link.inbox[side].push_back(NetEvent::Disconnected(other, "closed locally".to_owned()));
    }
}
