//! What follows harm done to people: a warning, then an officer.
//!
//! Every push and every knock-down adds to the attention a player has
//! drawn. A little earns a warning and fades with time. More sends an
//! officer, who comes on foot from a real distance and so takes real
//! time to arrive, or by car when the player drives. Reaching the player,
//! they hand out a penalty and it is over. A player who stays far away for long enough is lost.
//! Nobody is arrested, held or hurt. All of it is in the `law` rules.

use ow_rules::rule_struct;

rule_struct! {
    /// How the law answers harm done to people.
    pub struct LawRules under "law" {
        /// 1 has the law take notice; 0 has nobody ever come.
        enabled: 1.0,
        /// The attention a push draws.
        push_heat: 1.0,
        /// The attention knocking someone down with a car draws.
        knock_heat: 2.0,
        /// The attention striking someone draws.
        strike_heat: 1.0,
        /// The attention that giving someone first aid takes off again.
        first_aid_amends: 1.0,
        /// The attention running into a car in traffic draws.
        collision_heat: 1.0,
        /// The attention driving off in someone's parked car draws.
        take_car_heat: 2.0,
        /// Attention at or above this earns a warning.
        warn_at: 1.0,
        /// Attention at or above this sends an officer.
        sought_at: 3.0,
        /// How long one unit of attention takes to fade while nobody
        /// is looking for the player, in seconds.
        cool_seconds: 45.0,
        /// How far away the officer sets out from, in metres.
        officer_from_m: 120.0,
        /// How fast the officer comes, in metres per second: a run.
        officer_m_s: 5.0,
        /// 1 has police cars come after players who drive; 0 has every
        /// officer come on foot.
        cars: 1.0,
        /// How near a police car must be to have a player who drives stop, in
        /// metres.
        pulls_over_within_m: 14.0,
        /// How long a player must stand near it to have been stopped, in
        /// seconds.
        pulls_over_s: 1.5,
        /// How near the officer must come to stop the player, in metres.
        reach_m: 2.5,
        /// What being stopped costs, in dollars.
        penalty_dollars: 250.0,
        /// A player farther than this from the officer is out of
        /// sight, in metres.
        lose_beyond_m: 300.0,
        /// How long a player must stay out of sight to be lost, in seconds.
        search_seconds: 60.0,
    }
}

/// How the law stands towards a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Standing {
    /// Nobody is interested.
    #[default]
    Unnoticed,
    /// Warned: more of the same sends an officer.
    Warned,
    /// An officer is on the way.
    Sought,
}

/// How a search for a player ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchEnd {
    /// The officer reached the player, who owes this many cents.
    Stopped {
        /// The penalty, in cents.
        penalty_cents: i64,
    },
    /// The player stayed out of sight until the search was given up.
    Lost,
}

/// The attention one player has drawn.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Attention {
    /// How much, in the units of the `law` rules.
    heat: f64,
    /// Whether an officer is looking for the player.
    sought: bool,
    /// How long the player has been out of the officer's sight, in seconds.
    away_s: f64,
}

impl Attention {
    /// How much attention the player has drawn, in the units of the rules.
    pub fn heat(&self) -> f64 {
        self.heat
    }

    /// How the law stands towards the player.
    pub fn standing(&self, rules: &LawRules) -> Standing {
        if self.sought {
            Standing::Sought
        } else if rules.enabled >= 0.5 && self.heat > 0.0 && self.heat >= rules.warn_at {
            Standing::Warned
        } else {
            Standing::Unnoticed
        }
    }

    /// Adds the attention an offence draws. Returns the new standing
    /// when the offence raised it.
    pub fn offend(&mut self, heat: f64, rules: &LawRules) -> Option<Standing> {
        if rules.enabled < 0.5 || !heat.is_finite() || heat <= 0.0 {
            return None;
        }
        let before = self.standing(rules);
        self.heat += heat;
        if self.heat >= rules.sought_at {
            self.sought = true;
            self.away_s = 0.0;
        }
        let after = self.standing(rules);
        (after != before).then_some(after)
    }

    /// Takes some attention off for having put something right. An officer
    /// who is on the way still comes.
    pub fn make_amends(&mut self, heat: f64) {
        if heat.is_finite() && heat > 0.0 {
            self.heat = (self.heat - heat).max(0.0);
        }
    }

    /// Lets `dt` seconds pass. While nobody is looking, attention
    /// fades. While an officer is looking and is `officer_apart_m`
    /// metres from the player, the search may end: say `None` for an
    /// officer who has not set out yet.
    pub fn pass(
        &mut self,
        dt: f64,
        officer_apart_m: Option<f64>,
        rules: &LawRules,
    ) -> Option<SearchEnd> {
        let dt = dt.max(0.0);
        if !self.sought {
            if rules.cool_seconds > 0.0 {
                self.heat = (self.heat - dt / rules.cool_seconds).max(0.0);
            }
            return None;
        }
        let apart_m = officer_apart_m?;
        if apart_m <= rules.reach_m {
            *self = Self::default();
            return Some(SearchEnd::Stopped {
                penalty_cents: (rules.penalty_dollars.max(0.0) * 100.0).round() as i64,
            });
        }
        if apart_m <= rules.lose_beyond_m {
            self.away_s = 0.0;
            return None;
        }
        self.away_s += dt;
        if self.away_s < rules.search_seconds {
            return None;
        }
        // Lost, but not forgotten: the next offence brings a warning's
        // worth of attention with it.
        *self = Self {
            heat: rules.warn_at.clamp(0.0, rules.sought_at.max(0.0)) * 0.5,
            sought: false,
            away_s: 0.0,
        };
        Some(SearchEnd::Lost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_push_earns_a_warning_that_fades() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        assert_eq!(
            attention.offend(rules.push_heat, &rules),
            Some(Standing::Warned)
        );
        assert_eq!(attention.pass(10.0, None, &rules), None);
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        for _ in 0..10 {
            attention.pass(10.0, None, &rules);
        }
        assert_eq!(attention.heat(), 0.0);
    }

    #[test]
    fn enough_harm_sends_an_officer_who_stops_the_player() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        assert_eq!(
            attention.offend(rules.knock_heat, &rules),
            Some(Standing::Warned)
        );
        assert_eq!(
            attention.offend(rules.push_heat, &rules),
            Some(Standing::Sought)
        );
        assert_eq!(attention.offend(rules.push_heat, &rules), None);
        // Attention does not fade while the officer is coming.
        assert_eq!(attention.pass(100.0, Some(80.0), &rules), None);
        assert_eq!(attention.standing(&rules), Standing::Sought);
        assert_eq!(
            attention.pass(0.1, Some(2.0), &rules),
            Some(SearchEnd::Stopped {
                penalty_cents: 25_000
            })
        );
        assert_eq!(attention, Attention::default());
    }

    #[test]
    fn a_player_who_stays_out_of_sight_is_lost() {
        let rules = LawRules::default();
        let mut attention = Attention::default();
        attention.offend(rules.sought_at, &rules);
        assert_eq!(attention.pass(50.0, Some(400.0), &rules), None);
        // Coming back into sight starts the count again.
        assert_eq!(attention.pass(1.0, Some(100.0), &rules), None);
        assert_eq!(attention.pass(50.0, Some(400.0), &rules), None);
        assert_eq!(
            attention.pass(10.0, Some(400.0), &rules),
            Some(SearchEnd::Lost)
        );
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        // The next push is a warning at once.
        assert_eq!(
            attention.offend(rules.push_heat, &rules),
            Some(Standing::Warned)
        );
    }

    #[test]
    fn with_the_law_off_nothing_is_noticed() {
        let rules = LawRules {
            enabled: 0.0,
            ..LawRules::default()
        };
        let mut attention = Attention::default();
        assert_eq!(attention.offend(10.0, &rules), None);
        assert_eq!(attention.standing(&rules), Standing::Unnoticed);
        assert_eq!(attention.heat(), 0.0);
    }
}
