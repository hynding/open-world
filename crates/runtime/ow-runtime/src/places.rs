//! What players ask of the server about places they built, and which stand in its world.

use ow_port_net::{NetEvent, PeerId};
use ow_session::{MessageKind, PlaceAsk, PlaceList, message_kind};

/// The places that players have put up here, as a resource of the server's world. The host
/// puts in what it has kept from before, and keeps what it finds changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PutUpPlaces(pub PlaceList);

/// What players have asked about places since the last tick, in the order it came, as a
/// resource of the server's world. The server fills it from the network before the modules
/// run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaceAsks(pub Vec<(PeerId, PlaceAsk)>);

impl PlaceAsks {
    /// Takes what the members of the session asked among some events.
    pub(crate) fn of(events: &[NetEvent], members: Option<&crate::Members>) -> Self {
        let asks = events.iter().filter_map(|event| match event {
            NetEvent::Message { from, bytes, .. }
                if message_kind(bytes) == Some(MessageKind::PlaceAsk)
                    && members.is_none_or(|members| members.of(*from).is_some()) =>
            {
                Some((*from, PlaceAsk::decode(bytes).ok()?))
            }
            _ => None,
        });
        Self(asks.collect())
    }
}
