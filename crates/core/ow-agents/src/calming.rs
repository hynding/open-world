//! Talking somebody down who is angry with a player, or an officer who is after one, and putting
//! handcuffs on somebody.

use ow_rules::rule_struct;

rule_struct! {
    /// How people are talked down, and how long cuffs hold.
    pub struct CalmRules under "calm" {
        /// 1 lets players talk people down and put handcuffs on them; 0 does not.
        enabled: 1.0,
        /// The share of people of middling boldness who listen the first time, from 0 to 1.
        hears_share: 0.5,
        /// How much more that is each time they are asked again.
        again_more: 0.2,
        /// How much more it is for somebody who thinks well of the player.
        liked_more: 0.25,
        /// How much less it is for the boldest, and more for the meekest.
        bold_less: 0.25,
        /// How much less it is while the player holds something to strike or fire with.
        armed_less: 0.35,
        /// How long somebody who did not listen has to be left alone, in seconds.
        again_after_s: 2.5,
        /// How near to an angry person one has to be to talk to them, in metres.
        reach_m: 6.0,
        /// The same for an officer on foot who sees the player.
        officer_reach_m: 20.0,
        /// The share of officers who let a player off who did nothing grave, from 0 to 1.
        officer_share: 0.5,
        /// How long after that none does again, in seconds.
        officer_again_s: 600.0,
        /// The share of the penalty that is asked of whoever comes to an officer by themselves.
        gives_up_share: 0.5,
        /// How long handcuffs hold somebody, in seconds.
        cuffs_s: 90.0,
        /// 1 has the police come for a thief or an attacker in handcuffs and take them away; 0
        /// leaves them there until the handcuffs give.
        police_come: 1.0,
        /// How long after somebody is in handcuffs the police set out, in seconds.
        police_after_s: 4.0,
        /// How long the handcuffs hold at most while the police are on their way, in seconds.
        police_wait_s: 240.0,
        /// What the police give a player for somebody they take away, in dollars.
        thanks_dollars: 20.0,
        /// How long after they came at a player somebody may be held back without offence, in
        /// seconds.
        attacked_s: 30.0,
    }
}

/// How somebody stands to a player who talks to them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Angry {
    /// How bold they are, 0 to 1.
    pub boldness: f64,
    /// Whether they think well of the player.
    pub likes: bool,
    /// Whether the player holds something to strike or fire with.
    pub is_armed: bool,
    /// How often the player has asked already.
    pub asked: u32,
}

impl CalmRules {
    /// The share of people who stand so to a player who listen now, 0 to 1.
    pub fn listens(&self, angry: &Angry) -> f64 {
        let bolder = (angry.boldness.clamp(0.0, 1.0) - 0.5) * 2.0;
        let mut share = self.hears_share + self.again_more * f64::from(angry.asked);
        share -= self.bold_less * bolder;
        if angry.likes {
            share += self.liked_more;
        }
        if angry.is_armed {
            share -= self.armed_less;
        }
        share.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_listen_in_the_end_and_fewer_to_whoever_holds_a_bat() {
        let rules = CalmRules::default();
        let bold = Angry {
            boldness: 0.9,
            ..Angry::default()
        };
        let share = |asked, is_armed| {
            rules.listens(&Angry {
                asked,
                is_armed,
                ..bold
            })
        };
        assert!(share(0, false) < 0.5 && share(3, false) > 0.8);
        assert!(share(0, true) < 0.05);
        let liked = Angry {
            likes: true,
            ..bold
        };
        assert!(rules.listens(&liked) > share(0, false));
    }
}
