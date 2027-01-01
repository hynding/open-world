//! What players ask of the inspector and the console.

use ow_port_net::{NetEvent, PeerId};
use ow_session::{Inspection, MessageKind, message_kind};

/// What players have asked to look at and typed since the last tick, in the order it came, as
/// a resource of the server's world. The server fills it from the network before the modules
/// run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InspectAsks(pub Vec<(PeerId, Inspection)>);

impl InspectAsks {
    /// Takes what the members of the session asked among some events.
    pub(crate) fn of(events: &[NetEvent], members: Option<&crate::Members>) -> Self {
        let asks = events.iter().filter_map(|event| match event {
            NetEvent::Message { from, bytes, .. }
                if message_kind(bytes) == Some(MessageKind::Inspect)
                    && members.is_none_or(|members| members.of(*from).is_some()) =>
            {
                match Inspection::decode(bytes).ok()? {
                    Inspection::Shown(_) | Inspection::Said(_) => None,
                    ask => Some((*from, ask)),
                }
            }
            _ => None,
        });
        Self(asks.collect())
    }
}
