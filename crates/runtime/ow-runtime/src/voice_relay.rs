//! Who hears whom speak: how much of what is said aloud the server passes
//! on, and to whom.

use ow_port_net::PeerId;
use ow_rules::rule_struct;
use ow_session::NetId;
use std::collections::BTreeMap;

/// The most frames of speech a second taken from one player. Speech is
/// fifty a second; the rest is room for clocks that run fast.
const FRAMES_PER_SECOND_MOST: f64 = 60.0;
/// The most frames taken at once, from a player whose frames were held up
/// on the way.
const FRAMES_AT_ONCE_MOST: f64 = 40.0;
/// How long after their last frame someone still counts as speaking, in
/// seconds.
const STILL_SPEAKING_S: f64 = 0.6;

rule_struct! {
    /// How players hear each other speak.
    pub struct VoiceRules under "voice" {
        /// How far a player's voice carries, in metres. At 0 no voices are
        /// passed on.
        range_m: 40.0,
        /// The most people one player hears speak at once: the nearest.
        speakers_at_once: 6.0,
    }
}

/// How much speech one player has left to send, and when that was so.
#[derive(Debug, Clone, Copy)]
struct Budget {
    frames: f64,
    at_s: f64,
}

/// Someone who speaks, as a listener's server knows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Speaker {
    /// A member of this session.
    Here(PeerId),
    /// A player on a neighbouring server, by the entity they are shown as
    /// on this one.
    Across(NetId),
}

/// Keeps speech within bounds.
#[derive(Debug, Default)]
pub(crate) struct VoiceRelay {
    budgets: BTreeMap<PeerId, Budget>,
    /// Whom each listener is hearing: when they last spoke, in seconds, and
    /// how far off they were, in metres.
    hearing: BTreeMap<PeerId, BTreeMap<Speaker, (f64, f64)>>,
}

impl VoiceRelay {
    /// Whether one more frame may be taken from a speaker.
    pub(crate) fn take(&mut self, speaker: PeerId, seconds: f64) -> bool {
        let budget = self.budgets.entry(speaker).or_insert(Budget {
            frames: FRAMES_AT_ONCE_MOST,
            at_s: seconds,
        });
        let more = (seconds - budget.at_s).max(0.0) * FRAMES_PER_SECOND_MOST;
        budget.frames = (budget.frames + more).min(FRAMES_AT_ONCE_MOST);
        budget.at_s = seconds;
        if budget.frames < 1.0 {
            return false;
        }
        budget.frames -= 1.0;
        true
    }

    /// Whether a listener has room to hear a speaker `distance_m` away,
    /// among at most `most` at once. Someone nearer takes the place of the
    /// farthest.
    pub(crate) fn hears(
        &mut self,
        listener: PeerId,
        speaker: Speaker,
        distance_m: f64,
        most: usize,
        seconds: f64,
    ) -> bool {
        let hearing = self.hearing.entry(listener).or_default();
        hearing.retain(|_, (spoke_s, _)| seconds - *spoke_s <= STILL_SPEAKING_S);
        if !hearing.contains_key(&speaker) && hearing.len() >= most {
            let farthest = hearing
                .iter()
                .max_by(|one, other| one.1.1.total_cmp(&other.1.1))
                .map(|(peer, (_, far_m))| (*peer, *far_m));
            match farthest {
                Some((peer, far_m)) if distance_m < far_m => hearing.remove(&peer),
                _ => return false,
            };
        }
        hearing.insert(speaker, (seconds, distance_m));
        true
    }

    /// Forgets a player who has gone.
    pub(crate) fn forget(&mut self, peer: PeerId) {
        self.budgets.remove(&peer);
        self.hearing.remove(&peer);
        for hearing in self.hearing.values_mut() {
            hearing.remove(&Speaker::Here(peer));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_goes_through_at_its_own_pace_and_no_faster() {
        let mut relay = VoiceRelay::default();
        let ann = PeerId(1);
        // A minute at fifty frames a second all goes through.
        assert!((0..3_000).all(|frame| relay.take(ann, f64::from(frame) * 0.02)));
        // A flood does not: what was saved up, and then sixty a second.
        let through = (0..10_000)
            .filter(|frame| relay.take(ann, 61.0 + f64::from(*frame) * 0.001))
            .count();
        assert!((600..=641).contains(&through), "{through} of 10,000");
        assert!(relay.take(PeerId(2), 71.0), "nobody else is held back");
    }

    #[test]
    fn the_nearest_are_heard_when_too_many_speak() {
        let mut relay = VoiceRelay::default();
        let me = PeerId(0);
        let mut hears = |who: u64, far_m: f64, at_s: f64| {
            relay.hears(me, Speaker::Here(PeerId(who)), far_m, 2, at_s)
        };
        assert!(hears(1, 10.0, 0.0) && hears(2, 20.0, 0.0));
        assert!(!hears(3, 30.0, 0.1), "farther than both");
        assert!(hears(3, 5.0, 0.2), "nearer, so the farthest gives way");
        assert!(!hears(2, 20.0, 0.2) && hears(1, 10.0, 0.2));
        // Those who stop speaking leave room.
        assert!(hears(2, 20.0, 2.0) && hears(4, 39.0, 2.0));
    }
}
