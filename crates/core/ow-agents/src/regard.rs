//! What people think of someone, by what that someone did to them.
//!
//! Everyone starts as a stranger. Harm makes people wary and a hand up or a
//! favour makes friends, and either fades with time. All of it is in the
//! `regard` rules.

use ow_rules::rule_struct;
use std::collections::BTreeMap;

/// The most people who remember that they have met a player, and how many times at most. Those
/// who met them longest ago forget first.
const MET_MOST: usize = 256;
const TIMES_MOST: u32 = 9_999;
/// How long after they last spoke two people meet anew, on the same day, in seconds of play.
const MEETS_ANEW_S: f64 = 600.0;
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

impl Deed {
    /// Every kind there is, in the order of the numbers they are kept by.
    const ALL: [Self; 6] = [
        Self::Harmed,
        Self::Held,
        Self::Saw,
        Self::Helped,
        Self::Served,
        Self::Talked,
    ];

    /// The number it is kept by, from 1.
    fn number(self) -> u8 {
        self as u8 + 1
    }

    /// Whether it is more than words, so that somebody thinks of it when they meet again.
    fn is_memorable(self) -> bool {
        self != Self::Talked
    }
}

/// What somebody remembers of a player whatever they think of them by now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Acquaintance {
    /// The day they last met, counted from any day.
    pub last_day: i64,
    /// How many times they have met.
    pub times: u32,
    /// What the player did to them last that was more than words.
    pub deed: Option<Deed>,
    /// When they last spoke, in seconds of this session.
    last_s: f64,
}

/// The same as it is kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptAcquaintance {
    /// The number of the person.
    pub id: u64,
    /// The day they last met.
    pub last_day: i64,
    /// How many times they have met.
    pub times: u32,
    /// The number of what the player did to them last, or 0.
    pub deed: u8,
}

/// What somebody remembers as a player walks up to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recall {
    /// How many days ago they last met: 0 for today.
    pub days_ago: i64,
    /// How many times they have met before.
    pub times: u32,
    /// What the player did to them last that was more than words.
    pub deed: Option<Deed>,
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
    /// Those who have met the player, by the number each is made from.
    met: BTreeMap<u64, Acquaintance>,
    /// The day it is, and how long this session has gone on, in seconds.
    day: i64,
    now_s: f64,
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

    /// The same with those who remember having met the player. What cannot be is left out.
    pub fn with_met(mut self, met: impl IntoIterator<Item = KeptAcquaintance>) -> Self {
        for kept in met.into_iter().take(MET_MOST) {
            let deed = Deed::ALL
                .into_iter()
                .find(|deed| deed.number() == kept.deed);
            self.met.insert(
                kept.id,
                Acquaintance {
                    last_day: kept.last_day,
                    times: kept.times.clamp(1, TIMES_MOST),
                    deed,
                    last_s: f64::NEG_INFINITY,
                },
            );
        }
        self
    }

    /// Everyone who has met the player, as it is kept.
    pub fn all_met(&self) -> impl Iterator<Item = KeptAcquaintance> + '_ {
        self.met.iter().map(|(id, met)| KeptAcquaintance {
            id: *id,
            last_day: met.last_day,
            times: met.times,
            deed: met.deed.map_or(0, Deed::number),
        })
    }

    /// Says which day it is, counted from any day.
    pub fn turn_to(&mut self, day: i64) {
        self.day = day;
    }

    /// What somebody remembers of the player, if they have met.
    pub fn recall(&self, id: u64) -> Option<Recall> {
        self.met.get(&id).map(|met| Recall {
            days_ago: (self.day - met.last_day).max(0),
            times: met.times,
            deed: met.deed,
        })
    }

    /// Notes that somebody and the player meet or go on talking, and what the player does to
    /// them.
    fn meets(&mut self, id: u64, deed: Deed) {
        let (day, now_s) = (self.day, self.now_s);
        let met = self.met.entry(id).or_insert(Acquaintance {
            last_day: day,
            times: 0,
            deed: None,
            last_s: f64::NEG_INFINITY,
        });
        if met.times == 0 || met.last_day != day || now_s - met.last_s > MEETS_ANEW_S {
            met.times = (met.times + 1).min(TIMES_MOST);
        }
        (met.last_day, met.last_s) = (day, now_s);
        if deed.is_memorable() {
            met.deed = Some(deed);
        }
        if self.met.len() > MET_MOST {
            let longest_ago = |met: &Acquaintance| (met.last_day, met.last_s);
            let oldest = self.met.iter().min_by(|a, b| {
                let (a, b) = (longest_ago(a.1), longest_ago(b.1));
                a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
            });
            if let Some(oldest) = oldest.map(|(id, _)| *id) {
                self.met.remove(&oldest);
            }
        }
    }

    /// Has somebody remember that they have met the player, whatever they think of them.
    pub fn greet(&mut self, id: u64, rules: &RegardRules) {
        if rules.enabled >= 0.5 {
            self.meets(id, Deed::Talked);
        }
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
        self.meets(id, deed);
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
        self.now_s += dt.max(0.0);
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
        let kept = Regard::kept(regard.all()).with_met(regard.all_met());
        assert!(kept.all().eq(regard.all()) && kept.all_met().eq(regard.all_met()));
    }

    #[test]
    fn everything_is_forgotten_in_time_unless_the_rules_say_not() {
        let mut rules = RegardRules::default();
        let mut regard = Regard::default();
        regard.note(1, Deed::Harmed, &rules);
        regard.pass(3_600.0, &rules);
        assert!((regard.of(1) + 0.3).abs() < 1e-9);
        regard.pass(6.0 * 3_600.0, &rules);
        assert_eq!(regard.all().count(), 0);
        // But not that it was done.
        assert_eq!(regard.recall(1).unwrap().deed, Some(Deed::Harmed));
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

    #[test]
    fn whoever_has_met_a_player_knows_when_and_how_often() {
        let rules = RegardRules::default();
        let mut regard = Regard::default();
        regard.turn_to(100);
        assert_eq!(regard.recall(5), None);
        regard.note(5, Deed::Talked, &rules);
        regard.pass(3.0, &rules);
        regard.note(5, Deed::Talked, &rules);
        // One talk is one meeting, however much is said.
        assert_eq!(regard.recall(5).unwrap().times, 1);
        regard.pass(1_000.0, &rules);
        regard.note(5, Deed::Served, &rules);
        let recall = regard.recall(5).unwrap();
        assert_eq!((recall.times, recall.days_ago), (2, 0));
        let mut kept = Regard::kept(regard.all()).with_met(regard.all_met());
        kept.turn_to(103);
        let recall = kept.recall(5).unwrap();
        assert_eq!((recall.times, recall.days_ago), (2, 3));
        assert_eq!(recall.deed, Some(Deed::Served));
        kept.note(5, Deed::Talked, &rules);
        let recall = kept.recall(5).unwrap();
        assert_eq!((recall.times, recall.days_ago), (3, 0));
        assert_eq!(recall.deed, Some(Deed::Served));
        for id in 1_000..1_400 {
            kept.pass(1.0, &rules);
            kept.note(id, Deed::Talked, &rules);
        }
        assert_eq!(kept.all_met().count(), 256);
        assert!(kept.recall(5).is_none() && kept.recall(1_399).is_some());
    }
}
