//! The network port.
//!
//! The server and client halves of the simulation only ever talk through this
//! port, even in single player, where the adapter is an in-process loopback.
//! Multiplayer is then a change of adapter, not a rewrite.

mod address;

pub use address::{CertificateHash, DEFAULT_SCHEME, INVITATION_PARAMETER, ServerAddress};

use std::fmt;

/// One remote party: a client as seen by a server, or the server as seen by a client.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PeerId(pub u64);

/// How a message should be delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Delivery {
    /// May be lost or arrive out of order. For state that is resent every tick.
    Unreliable,
    /// Arrives exactly once and in order. For events that must not be missed.
    ReliableOrdered,
}

/// Why a network call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetError {
    /// The peer is not connected.
    UnknownPeer(PeerId),
    /// The message is larger than the transport allows.
    MessageTooLarge {
        /// The size of the message in bytes.
        bytes: usize,
        /// The largest size allowed in bytes.
        limit: usize,
    },
    /// The transport failed; the text says why.
    Transport(String),
}

impl NetError {
    /// Refuses a message of more than `limit` bytes. Every adapter asks this before it sends.
    pub fn check_size(bytes: &[u8], limit: usize) -> Result<(), Self> {
        if bytes.len() > limit {
            return Err(Self::MessageTooLarge {
                bytes: bytes.len(),
                limit,
            });
        }
        Ok(())
    }
}

impl fmt::Display for NetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPeer(p) => write!(f, "peer {} is not connected", p.0),
            Self::MessageTooLarge { bytes, limit } => {
                write!(f, "message of {bytes} bytes exceeds the limit of {limit}")
            }
            Self::Transport(why) => write!(f, "network transport failed: {why}"),
        }
    }
}

impl std::error::Error for NetError {}

/// Something that happened on the network since the last poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NetEvent {
    /// A peer connected.
    Connected(PeerId),
    /// A peer disconnected; the text gives the reason when one is known.
    Disconnected(PeerId, String),
    /// A message arrived.
    Message {
        /// Who sent it.
        from: PeerId,
        /// How it was delivered.
        delivery: Delivery,
        /// Its contents.
        bytes: Vec<u8>,
    },
}

/// What a transport can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// The largest message in bytes.
    pub max_message_bytes: usize,
    /// The largest unreliable message that goes in one piece, in bytes. A larger
    /// one is lost as a whole when any of its pieces is, so whoever can say
    /// something in several messages does better not to go over this.
    pub whole_bytes: usize,
    /// Messages cross a real network, so they can be delayed or lost.
    pub remote: bool,
}

/// What the core needs from a network transport. One value of this trait is
/// one endpoint: either the server's or a client's.
pub trait NetPort: Send {
    /// What this transport can do.
    fn capabilities(&self) -> NetCapabilities;
    /// Sends a message to one peer.
    fn send(&mut self, to: PeerId, delivery: Delivery, bytes: Vec<u8>) -> Result<(), NetError>;
    /// Sends a message to every connected peer.
    fn broadcast(&mut self, delivery: Delivery, bytes: Vec<u8>) -> Result<(), NetError>;
    /// Collects everything that has happened since the last call.
    fn poll(&mut self) -> Vec<NetEvent>;
    /// The peers currently connected.
    fn peers(&self) -> Vec<PeerId>;
    /// Closes the connection to one peer. Both ends are told of it by a
    /// [`NetEvent::Disconnected`] on their next poll.
    fn disconnect(&mut self, peer: PeerId);
}
