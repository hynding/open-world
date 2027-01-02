//! What a server lets go of when a player leaves.
//!
//! A part that remembers something of each player for a while, such as until when they have to
//! wait, or what they were told, keeps it by the number of their connection. Nobody gets that
//! number again, so what is kept under it is good for nothing once they have left, and on a
//! server that people come to all day it only grows. A part that looks over what it keeps in
//! every tick lets go by itself; what is kept by the others is let go of here.

use super::PlayServer;
use ow_port_net::PeerId;

impl PlayServer {
    /// Lets go of what was kept of a player's connection that is over.
    pub(super) fn forget(&mut self, peer: PeerId) {
        self.whirls.forget(peer);
        self.waterspouts.forget(peer);
        self.detectors.forget(peer);
        self.occasions.forget(peer);
        self.calming.forget(peer);
    }
}
