//! When a town mends what was broken in it.

use crate::condition::ObjectKind;
use ow_rules::rule_struct;

/// The seconds of a day.
const DAY_S: f64 = 86_400.0;

rule_struct! {
    /// How long what is broken stays so. Days are those of the world's own clock, counted from
    /// when something was last done to the thing.
    pub struct MendingRules under "mending" {
        /// 1 has the town mend things; 0 leaves them broken for ever.
        enabled: 1.0,
        /// After how many days street lights, signs, benches, fences and poles stand again.
        /// Negative for never.
        street_days: 2.0,
        /// After how many days what was knocked over or taken in shops and halls is there again.
        /// Negative for never. A delivery fills a stand of a shop sooner.
        room_days: 1.0,
        /// After how many days windows and holes in walls are made good. Negative for never.
        /// A building that lies in a heap is built again by the `structure` rules.
        building_days: 4.0,
        /// After how many days another tree stands where one was felled or burnt. Negative
        /// for never.
        tree_days: 30.0,
        /// How far everyone must be from it, in metres: nobody sees it happen.
        beyond_m: 200.0,
    }
}

impl MendingRules {
    /// How long a thing of a kind stays broken, in seconds of the world's clock, or `None`
    /// when it does for ever.
    pub fn lasts_s(&self, kind: ObjectKind) -> Option<f64> {
        let days = match kind {
            ObjectKind::Prop => self.street_days,
            ObjectKind::Building | ObjectKind::Window => self.building_days,
            ObjectKind::Tree => self.tree_days,
        };
        self.seconds(days)
    }

    /// The same for what stands in the rooms of shops and halls.
    pub fn in_rooms_lasts_s(&self) -> Option<f64> {
        self.seconds(self.room_days)
    }

    fn seconds(&self, days: f64) -> Option<f64> {
        (self.enabled >= 0.5 && days >= 0.0).then_some(days * DAY_S)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_street_is_mended_before_a_wood_grows_again() {
        let rules = MendingRules::default();
        let lasts = |kind| rules.lasts_s(kind).unwrap();
        assert_eq!(lasts(ObjectKind::Prop), 2.0 * DAY_S);
        assert_eq!(lasts(ObjectKind::Window), lasts(ObjectKind::Building));
        assert!(lasts(ObjectKind::Tree) > lasts(ObjectKind::Building));
        let never = MendingRules {
            tree_days: -1.0,
            ..rules
        };
        assert_eq!(never.lasts_s(ObjectKind::Tree), None);
        let off = MendingRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.lasts_s(ObjectKind::Prop), None);
        assert_eq!(off.in_rooms_lasts_s(), None);
        assert_eq!(rules.in_rooms_lasts_s(), Some(DAY_S));
    }
}
