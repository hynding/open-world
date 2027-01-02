//! Calls for an ambulance: how often one is needed, and how those on the road
//! make way for it.

use ow_rules::rule_struct;

rule_struct! {
    /// People who are taken ill in the street, and who comes for them.
    pub struct EmergencyRules under "emergency" {
        /// 1 has people taken ill now and then; 0 has everyone well.
        enabled: 1.0,
        /// How often someone near a player is taken ill, in times an hour.
        calls_an_hour: 1.0,
        /// How far from a player that is at most, in metres.
        within_m: 60.0,
        /// How long after that an ambulance sets out, in seconds.
        sets_out_after_s: 6.0,
        /// How far along the roads it has to come at least, in metres.
        comes_from_m: 180.0,
        /// How far along the roads the station may be that ambulances and fire engines
        /// set out from, in metres. From one that is farther they come into view on that
        /// side.
        from_station_m: 900.0,
        /// 1 has a fire engine and an ambulance stand before each fire station that has room
        /// for them; 0 leaves them out.
        stands: 1.0,
        /// 1 has those that belong in a bay of a station drive back into it once they are
        /// done; 0 has them drive off like anyone else.
        returns: 1.0,
        /// How long after one has gone for good another comes back to its bay while a player
        /// watches the station, in seconds.
        back_after_s: 120.0,
        /// From which hour of the day the doors of the bays stand open, 0 to 24. By night they
        /// go up only for who drives through.
        doors_open_from_h: 9.0,
        /// Until which hour of the day they do, 0 to 24.
        doors_open_until_h: 17.0,
        /// How far from every player it is put on the road at least, in
        /// metres.
        out_of_sight_m: 130.0,
        /// How much faster than others its driver goes, as a multiple.
        hurry: 1.35,
        /// How fast it crosses a junction, in metres per second.
        across_m_s: 7.0,
        /// How near a siren drivers pull over, in metres.
        pulls_over_within_m: 70.0,
        /// How long drivers wait at the side for it before they go on, in
        /// seconds.
        waits_s: 12.0,
        /// How long the crew looks after someone, in seconds.
        treats_s: 20.0,
        /// The share of that it takes when somebody gave first aid before
        /// they came, 0 to 1.
        after_first_aid: 0.4,
        /// How long someone lies before they feel better by themselves when
        /// nobody can come, in seconds.
        better_after_s: 150.0,
        /// How many people can wait for an ambulance or be looked after at once.
        most_calls: 3.0,
        /// A vehicle that knocks somebody down at this speed or faster leaves
        /// them lying there until an ambulance has come, in metres per
        /// second.
        hurt_from_m_s: 11.0,
        /// How long the crew looks after a player who has no health left
        /// before they bring them to a hospital, in seconds.
        treats_player_s: 8.0,
        /// How long a player lies there before they are brought to a
        /// hospital whether an ambulance got through or not, in seconds.
        player_waits_s: 75.0,
        /// What becomes of a player whom nobody has helped in time, or who gives up: 0 has them
        /// wake in a hospital, 1 has them go on as somebody else who is near, without what was
        /// theirs, and 2 ends their life for good.
        death: 0.0,
        /// 1 has a player who is badly hurt choose between a hospital, coming round near by and
        /// going on as somebody else, where `death` is 0; 0 leaves them only the hospital.
        choice: 1.0,
        /// How long they lie there before they are asked, in seconds.
        asks_after_s: 1.0,
        /// What somebody they go on as has in their pocket, in dollars.
        somebody_dollars: 80.0,
        /// What a hospital charges, in dollars.
        hospital_dollars: 400.0,
        /// The most it takes of what somebody has, 0 to 1: a player who is hurt
        /// in their first minutes can still buy something afterwards.
        hospital_share: 0.5,
        /// The share of their health a player has whom somebody else had on
        /// their feet again, or who comes round by themselves, 0 to 1.
        revived_health: 0.35,
    }
}

impl EmergencyRules {
    /// The chance that someone is taken ill in `dt` seconds near a player.
    pub fn chance(&self, dt: f64) -> f64 {
        if self.enabled < 0.5 || !dt.is_finite() {
            return 0.0;
        }
        (self.calls_an_hour.max(0.0) * dt.max(0.0) / 3_600.0).min(1.0)
    }

    /// How long the crew looks after someone, in seconds, given whether they
    /// had first aid.
    pub fn treats_for_s(&self, first_aid: bool) -> f64 {
        let share = if first_aid {
            self.after_first_aid.clamp(0.0, 1.0)
        } else {
            1.0
        };
        self.treats_s.max(0.0) * share
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_come_as_often_as_the_rules_say_and_not_at_all_when_off() {
        let rules = EmergencyRules {
            calls_an_hour: 6.0,
            ..EmergencyRules::default()
        };
        assert!((rules.chance(60.0) - 0.1).abs() < 1e-12);
        assert_eq!(rules.chance(f64::NAN), 0.0);
        let off = EmergencyRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.chance(60.0), 0.0);
        assert!(rules.treats_for_s(true) < rules.treats_for_s(false));
    }
}
