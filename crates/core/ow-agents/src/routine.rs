//! What the hour has a person doing, and what they need.

use crate::{Identity, Occupation};

/// What a person is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Activity {
    /// Asleep at home.
    Sleep,
    /// At home, awake.
    Home,
    /// On the way to or from work or school.
    Commute,
    /// At work or school.
    Work,
    /// Out getting something: food, shopping.
    Errand,
    /// Out for its own sake: a walk, the beach, friends.
    Leisure,
}

impl Activity {
    /// True when the activity has the person out on the street.
    pub fn is_outdoors(self) -> bool {
        matches!(self, Self::Commute | Self::Errand | Self::Leisure)
    }
}

/// What a person should be doing at an hour of the local day, 0 to 24, on
/// a working day or not. Each person keeps slightly different hours, so a
/// street does not empty all at once.
pub fn activity_at(person: &Identity, hour: f64, working_day: bool) -> Activity {
    let hour = hour.rem_euclid(24.0);
    // Up to an hour early or late, the same every day for this person.
    let shift = ((person.seed % 121) as f64 / 60.0) - 1.0;
    let h = hour - shift;
    let late_riser = matches!(person.occupation, Occupation::Student | Occupation::Visitor);
    let (wake, sleep) = if late_riser { (8.0, 24.5) } else { (6.5, 22.5) };
    if h < wake || h >= sleep {
        return Activity::Sleep;
    }
    let works = working_day
        && matches!(
            person.occupation,
            Occupation::Office | Occupation::ShopStaff | Occupation::Student | Occupation::Outdoor
        );
    if works {
        let (start, end) = match person.occupation {
            Occupation::ShopStaff => (9.5, 18.0),
            Occupation::Outdoor => (7.0, 15.5),
            _ => (9.0, 17.0),
        };
        if (start - 0.75..start).contains(&h) || (end..end + 0.75).contains(&h) {
            return Activity::Commute;
        }
        if (12.0..12.75).contains(&h) {
            return Activity::Errand;
        }
        if (start..end).contains(&h) {
            return Activity::Work;
        }
        if (end + 0.75..end + 2.5).contains(&h) {
            return if person.traits.boldness > 0.4 {
                Activity::Leisure
            } else {
                Activity::Errand
            };
        }
        return Activity::Home;
    }
    // A free day: out in the late morning and the afternoon, more so for
    // visitors.
    let visitor = person.occupation == Occupation::Visitor;
    if (10.0..12.0).contains(&h) {
        Activity::Errand
    } else if (12.0..13.0).contains(&h) && !visitor {
        Activity::Home
    } else if (13.0..18.0).contains(&h) || (visitor && (18.0..21.5).contains(&h)) {
        Activity::Leisure
    } else {
        Activity::Home
    }
}

/// The share of people who are out on the streets at an hour of the local
/// day, 0 to 1: nearly nobody before dawn, most around midday and in the
/// early evening. It is the share that [`activity_at`] puts outdoors,
/// smoothed, for places where people are counted and not followed.
pub fn share_outdoors(hour: f64) -> f64 {
    let hour = hour.rem_euclid(24.0);
    let bump = |centre: f64, width: f64, height: f64| {
        let x = (hour - centre) / width;
        height * (-x * x).exp()
    };
    (0.03 + bump(8.5, 1.2, 0.3) + bump(12.5, 1.6, 0.45) + bump(17.5, 2.2, 0.55)).clamp(0.0, 1.0)
}

/// What a person needs, each from 0, satisfied, to 1, urgent.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Needs {
    /// Hunger and thirst.
    pub hunger: f64,
    /// Tiredness.
    pub rest: f64,
    /// Wanting company.
    pub company: f64,
}

impl Needs {
    /// The hours each need takes to go from satisfied to urgent.
    const HOURS_TO_URGENT: [f64; 3] = [5.0, 16.0, 30.0];

    /// Lets `seconds` pass: every need grows.
    pub fn pass(&mut self, seconds: f64) {
        let hours = seconds.max(0.0) / 3_600.0;
        self.hunger = (self.hunger + hours / Self::HOURS_TO_URGENT[0]).min(1.0);
        self.rest = (self.rest + hours / Self::HOURS_TO_URGENT[1]).min(1.0);
        self.company = (self.company + hours / Self::HOURS_TO_URGENT[2]).min(1.0);
    }

    /// What the most pressing need calls for, when one is past `threshold`:
    /// an errand for food, home for rest, leisure for company.
    pub fn calls_for(&self, threshold: f64) -> Option<Activity> {
        let (most, activity) = [
            (self.hunger, Activity::Errand),
            (self.rest, Activity::Home),
            (self.company, Activity::Leisure),
        ]
        .into_iter()
        .fold((f64::MIN, Activity::Home), |best, next| {
            if next.0 > best.0 { next } else { best }
        });
        (most > threshold).then_some(activity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;

    #[test]
    fn nights_are_for_sleep_and_working_days_for_work() {
        let people: Vec<_> = (0..300).map(identity).collect();
        let out_at = |hour: f64, working: bool| {
            people
                .iter()
                .filter(|p| activity_at(p, hour, working).is_outdoors())
                .count() as f64
                / people.len() as f64
        };
        assert!(out_at(3.0, true) < 0.01);
        assert!(out_at(3.0, false) < 0.01);
        // Mid-morning on a working day most are at work or at home.
        assert!(out_at(10.5, true) < 0.35, "{}", out_at(10.5, true));
        // A free afternoon has most people out.
        assert!(out_at(15.0, false) > 0.7, "{}", out_at(15.0, false));
        let office = people
            .iter()
            .find(|p| p.occupation == Occupation::Office)
            .unwrap();
        assert_eq!(activity_at(office, 11.0, true), Activity::Work);
        assert_ne!(activity_at(office, 11.0, false), Activity::Work);
        // The hour wraps round the day.
        assert_eq!(
            activity_at(office, 27.0, true),
            activity_at(office, 3.0, true)
        );
    }

    #[test]
    fn the_streets_are_empty_before_dawn_and_busy_by_day() {
        assert!(share_outdoors(3.5) < 0.05);
        assert!(share_outdoors(12.5) > 0.4);
        assert!(share_outdoors(17.5) > 0.5);
        assert!(share_outdoors(23.5) < share_outdoors(18.0));
        for step in 0..96 {
            let share = share_outdoors(f64::from(step) / 4.0);
            assert!((0.0..=1.0).contains(&share));
        }
    }

    #[test]
    fn needs_grow_with_time_and_the_most_urgent_wins() {
        let mut needs = Needs::default();
        assert_eq!(needs.calls_for(0.6), None);
        needs.pass(4.0 * 3_600.0);
        assert!((needs.hunger - 0.8).abs() < 1e-9);
        assert_eq!(needs.calls_for(0.6), Some(Activity::Errand));
        needs.hunger = 0.0;
        needs.pass(40.0 * 3_600.0);
        assert_eq!(needs.rest, 1.0);
        needs.hunger = 0.2;
        assert_eq!(needs.calls_for(0.6), Some(Activity::Home));
    }
}
