//! What players ask for of the laws of the world.

use ow_port_net::{NetEvent, PeerId};
use ow_session::{MessageKind, Wanted, WorldLaws, message_kind};

/// The laws of the world that players have asked for since the last tick, in the order it
/// came, as a resource of the server's world. The server fills it from the network before
/// the modules run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LawAsks(pub Vec<(PeerId, Wanted)>);

impl LawAsks {
    /// Takes what the members of the session asked for among some events.
    pub(crate) fn of(events: &[NetEvent], members: Option<&crate::Members>) -> Self {
        let asks = events.iter().filter_map(|event| match event {
            NetEvent::Message { from, bytes, .. }
                if message_kind(bytes) == Some(MessageKind::Laws)
                    && members.is_none_or(|members| members.of(*from).is_some()) =>
            {
                match WorldLaws::decode(bytes).ok()? {
                    WorldLaws::Ask(wanted) => Some((*from, wanted)),
                    _ => None,
                }
            }
            _ => None,
        });
        Self(asks.collect())
    }
}
