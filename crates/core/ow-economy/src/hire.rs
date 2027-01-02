//! Hiring someone to come along and carry things.

use ow_rules::rule_struct;

rule_struct! {
    /// How people are hired to come along.
    pub struct HireRules under "hire" {
        /// 1 has people on the street come along for pay; 0 has nobody.
        enabled: 1.0,
        /// What coming along costs, in dollars, paid at the start.
        wage_dollars: 30.0,
        /// What a friend asks, as a share of that.
        friend_share: 0.5,
        /// How long they come along for, in minutes of play.
        minutes: 10.0,
        /// What they carry for whoever hired them, in kilograms.
        carries_kg: 15.0,
        /// How many one player may have along at once.
        most: 2.0,
        /// How fast they run to keep up, in metres per second.
        runs_m_s: 6.0,
        /// How far behind they may be left before they give up, in metres.
        loses_beyond_m: 150.0,
    }
}

impl HireRules {
    /// What someone asks for coming along, in cents.
    pub fn wage_cents(&self, friend: bool) -> i64 {
        let share = if friend {
            self.friend_share.max(0.0)
        } else {
            1.0
        };
        (self.wage_dollars.max(0.0) * share * 100.0).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_friend_asks_for_less() {
        let rules = HireRules::default();
        assert_eq!(rules.wage_cents(false), 3_000);
        assert_eq!(rules.wage_cents(true), 1_500);
    }
}
