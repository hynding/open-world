//! What players ask of the server about how they look.

use ow_port_net::{NetEvent, PeerId};
use ow_session::{GuiseAsk, MessageKind, message_kind};

/// How players have asked to look since the last tick, in the order it came, as a resource of
/// the server's world. The server fills it from the network before the modules run.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct GuiseAsks(pub(crate) Vec<(PeerId, GuiseAsk)>);

impl GuiseAsks {
    /// Takes what the members of the session asked among some events.
    pub(crate) fn of(events: &[NetEvent], members: Option<&crate::Members>) -> Self {
        let asks = events.iter().filter_map(|event| match event {
            NetEvent::Message { from, bytes, .. }
                if message_kind(bytes) == Some(MessageKind::GuiseAsk)
                    && members.is_none_or(|members| members.of(*from).is_some()) =>
            {
                Some((*from, GuiseAsk::decode(bytes).ok()?))
            }
            _ => None,
        });
        Self(asks.collect())
    }
}
