//! What people think of someone, by what that someone did to them.
//!
//! Everyone starts as a stranger. Harm makes people wary and a hand up or a
//! favour makes friends, and either fades with time. All of it is in the
//! `regard` rules.

use ow_rules::rule_struct;
use std::collections::BTreeMap;

/// The most people one player is remembered by. Those who care least forget
/// first.
const REMEMBERED_BY_MOST: usize = 256;
/// Regard nearer nothing than this is forgotten.
const FORGOTTEN_BELOW: f64 = 0.03;

rule_struct! {
    /// How people remember what was done to them.
    pub struct RegardRules under "regard" {
        /// 1 has people remember; 0 has everyone a stranger always.
        enabled: 1.0,
        /// What being struck, pushed over or run down takes away. Regard
        /// goes from -1 to 1.
        harmed: 0.6,
        /// What being taken hold of or caught in a net takes away.
        held: 0.3,
        /// What seeing a player do harm to somebody else takes away.
        saw: 0.25,
        /// How much of what one person thinks of somebody who did harm the other one takes
        /// on when they talk, from 0 to 1.
        told_share: 0.9,
        /// What a hand up or first aid adds.
        helped: 0.5,
        /// What bringing their parcel where it was to go adds.
        served: 0.4,
        /// What a friendly word adds.
        talked: 0.05,
        /// The most that words alone add up to.
        talked_most: 0.2,
        /// Below this someone wants nothing to do with a player.
        wary_below: -0.2,
        /// From this on someone is a friend.
        friend_from: 0.35,
        /// What a friend pays for an errand, as a multiple.
        friend_pays_times: 1.25,
        /// The time in which half of it is forgotten, in minutes of play. 0
        /// never forgets.
        forgets_minutes: 60.0,
    }
}

/// Something done to someone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deed {
    /// Struck them, pushed them over or ran them down.
    Harmed,
    /// Took hold of them.
    Held,
    /// Did harm to somebody else before their eyes.
    Saw,
    /// Helped them up.
    Helped,
    /// Did what they asked.
    Served,
    /// Had a friendly word with them.
    Talked,
}

/// How someone takes a player who walks up to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Stance {
    /// As somebody who has done them harm.
    Wary,
    /// As anybody.
    #[default]
    Stranger,
    /// As a friend.
    Friend,
}

/// What people think of one player, by the number each is made from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Regard {
    by: BTreeMap<u64, f64>,
}

impl Regard {
    /// Regard as it was kept: each person's number and what they think, from
    /// -1 to 1. What is no number is left out.
    pub fn kept(from: impl IntoIterator<Item = (u64, f64)>) -> Self {
        let mut regard = Self::default();
        for (id, thinks) in from {
            if thinks.is_finite() {
                regard.set(id, thinks);
            }
        }
        regard
    }

    /// Everyone who remembers the player, and what they think, from -1 to 1.
    pub fn all(&self) -> impl Iterator<Item = (u64, f64)> + '_ {
        self.by.iter().map(|(id, thinks)| (*id, *thinks))
    }

    /// What someone thinks of the player, from -1 to 1: 0 for a stranger.
    pub fn of(&self, id: u64) -> f64 {
        self.by.get(&id).copied().unwrap_or(0.0)
    }

    /// How someone takes the player.
    pub fn stance(&self, id: u64, rules: &RegardRules) -> Stance {
        let thinks = self.of(id);
        if rules.enabled < 0.5 {
            Stance::Stranger
        } else if thinks < rules.wary_below {
            Stance::Wary
        } else if thinks >= rules.friend_from.max(FORGOTTEN_BELOW) {
            Stance::Friend
        } else {
            Stance::Stranger
        }
    }

    /// Has someone remember something the player did to them.
    pub fn note(&mut self, id: u64, deed: Deed, rules: &RegardRules) {
        if rules.enabled < 0.5 {
            return;
        }
        let thinks = self.of(id);
        self.set(
            id,
            match deed {
                Deed::Harmed => thinks - rules.harmed.max(0.0),
                Deed::Held => thinks - rules.held.max(0.0),
                Deed::Saw => thinks - rules.saw.max(0.0),
                Deed::Helped => thinks + rules.helped.max(0.0),
                Deed::Served => thinks + rules.served.max(0.0),
                // Words win nobody over, and mend nothing broken.
                Deed::Talked if thinks < 0.0 => thinks,
                Deed::Talked => {
                    thinks.max((thinks + rules.talked.max(0.0)).min(rules.talked_most.max(0.0)))
                }
            },
        );
    }

    /// Has one person tell another what they think of the player, if it is worse than the
    /// other one knows. Returns whether that was news.
    pub fn tell(&mut self, from: u64, to: u64, rules: &RegardRules) -> bool {
        let told = self.of(from) * rules.told_share.clamp(0.0, 1.0);
        let is_news = rules.enabled >= 0.5 && told < -FORGOTTEN_BELOW && told < self.of(to);
        if is_news {
            self.set(to, told);
        }
        is_news
    }

    /// Lets `dt` seconds pass, in which people forget a little.
    pub fn pass(&mut self, dt: f64, rules: &RegardRules) {
        if rules.forgets_minutes <= 0.0 {
            return;
        }
        let left = 0.5_f64.powf(dt.max(0.0) / (60.0 * rules.forgets_minutes));
        for thinks in self.by.values_mut() {
            *thinks *= left;
        }
        self.by.retain(|_, thinks| thinks.abs() >= FORGOTTEN_BELOW);
    }

    fn set(&mut self, id: u64, thinks: f64) {
        self.by.insert(id, thinks.clamp(-1.0, 1.0));
        if self.by.len() > REMEMBERED_BY_MOST {
            let least = self
                .by
                .iter()
                .min_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
                .map(|(id, _)| *id);
            if let Some(least) = least {
                self.by.remove(&least);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_of_harm_gets_round_and_good_words_do_not() {
        let rules = RegardRules::default();
        let mut regard = Regard::default();
        regard.note(1, Deed::Saw, &rules);
        assert_eq!(regard.stance(1, &rules), Stance::Wary);
        assert!(regard.tell(1, 2, &rules));
        assert_eq!(regard.stance(2, &rules), Stance::Wary);
        // Nobody is told twice, and it is worth less each time it is told.
        assert!(!regard.tell(1, 2, &rules) && !regard.tell(2, 1, &rules));
        assert!(regard.of(2) > regard.of(1));
        regard.note(3, Deed::Helped, &rules);
        assert!(!regard.tell(3, 4, &rules));
        assert_eq!(regard.stance(4, &rules), Stance::Stranger);
    }

    #[test]
    fn harm_makes_people_wary_and_help_makes_friends() {
        let rules = RegardRules::default();
        let mut regard = Regard::default();
        assert_eq!(regard.stance(1, &rules), Stance::Stranger);
        regard.note(1, Deed::Harmed, &rules);
        regard.note(2, Deed::Helped, &rules);
        assert_eq!(regard.stance(1, &rules), Stance::Wary);
        assert_eq!(regard.stance(2, &rules), Stance::Friend);
        assert_eq!(regard.stance(3, &rules), Stance::Stranger);
        // Words mend nothing, but a hand up makes good most of it.
        regard.note(1, Deed::Talked, &rules);
        assert_eq!(regard.stance(1, &rules), Stance::Wary);
        regard.note(1, Deed::Helped, &rules);
        assert_eq!(regard.stance(1, &rules), Stance::Stranger);
        // Nor do they make a friend by themselves, or lose one.
        for _ in 0..50 {
            regard.note(3, Deed::Talked, &rules);
            regard.note(2, Deed::Talked, &rules);
        }
        assert_eq!(regard.stance(3, &rules), Stance::Stranger);
        assert_eq!(regard.of(2), 0.5);
        assert_eq!(Regard::kept(regard.all()), regard);
    }

    #[test]
    fn everything_is_forgotten_in_time_unless_the_rules_say_not() {
        let mut rules = RegardRules::default();
        let mut regard = Regard::default();
        regard.note(1, Deed::Harmed, &rules);
        regard.pass(3_600.0, &rules);
        assert!((regard.of(1) + 0.3).abs() < 1e-9);
        regard.pass(6.0 * 3_600.0, &rules);
        assert_eq!(regard, Regard::default());
        rules.forgets_minutes = 0.0;
        regard.note(1, Deed::Harmed, &rules);
        regard.pass(1e9, &rules);
        assert_eq!(regard.of(1), -0.6);
        rules.enabled = 0.0;
        assert_eq!(regard.stance(1, &rules), Stance::Stranger);
    }

    #[test]
    fn those_who_care_least_forget_first() {
        let rules = RegardRules::default();
        let mut regard = Regard::default();
        regard.note(7, Deed::Talked, &rules);
        for id in 1_000..1_256 {
            regard.note(id, Deed::Harmed, &rules);
        }
        assert_eq!(regard.of(7), 0.0);
        assert_eq!(regard.all().count(), 256);
    }
}
