//! What players ask of the server about challenges of their own, and what is
//! shared on it.

use ow_port_net::{NetEvent, PeerId};
use ow_session::{ChallengeAsk, ChallengeList, MessageKind, message_kind};

/// The challenges that players share here, as a resource of the server's world. The host
/// puts in what it has kept from before, and keeps what it finds changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SharedChallenges(pub ChallengeList);

/// What players have asked about challenges since the last tick, in the order it came, as a
/// resource of the server's world. The server fills it from the network before the modules
/// run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChallengeAsks(pub Vec<(PeerId, ChallengeAsk)>);

impl ChallengeAsks {
    /// Takes what the members of the session asked among some events.
    pub(crate) fn of(events: &[NetEvent], members: Option<&crate::Members>) -> Self {
        let asks = events.iter().filter_map(|event| match event {
            NetEvent::Message { from, bytes, .. }
                if message_kind(bytes) == Some(MessageKind::ChallengeAsk)
                    && members.is_none_or(|members| members.of(*from).is_some()) =>
            {
                Some((*from, ChallengeAsk::decode(bytes).ok()?))
            }
            _ => None,
        });
        Self(asks.collect())
    }
}
