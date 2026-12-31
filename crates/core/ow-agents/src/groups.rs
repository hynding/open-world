//! People who are out together: couples, families, friends, and visitors whom a guide shows
//! round.
//!
//! Everybody in a group is a person like any other, made from a number of their own. A family
//! is found by trying numbers until they give people of the right name and age, so that
//! whoever meets one of them alone later, on any machine, meets the same person. All of them
//! are grown up: children are not simulated, which the plan settles.

use crate::identity::sketch;
use crate::{DailyRules, Identity, Occupation};
use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// People who are out in groups. How many have anybody with them at all is
    /// `daily.together_share`.
    pub struct GroupRules under "groups" {
        /// The share of those with somebody along who have their family along, from 0 to 1.
        family_share: 0.35,
        /// The share of them who are out with a few friends, from 0 to 1. The rest have one
        /// person with them.
        friends_share: 0.2,
        /// 1 has guides show visitors round; 0 has none.
        tours: 1.0,
        /// The share of the walks good for a guided tour that have one at a time, from 0 to 1.
        tour_share: 0.5,
        /// How far apart two tours are, in metres.
        tours_apart_m: 260.0,
        /// The hour of the day from which guides are out.
        tour_from_hour: 9.5,
        /// The hour of the day at which they are done.
        tour_until_hour: 18.0,
        /// They are out while at least this share of those who would be out are not kept in by
        /// the weather, from 0 to 1.
        tour_weather: 0.6,
        /// The fewest visitors a guide has along.
        visitors_least: 5.0,
        /// The most visitors a guide has along.
        visitors_most: 8.0,
        /// How long a tour walks from one place where the guide tells something to the next,
        /// in seconds.
        tour_walks_s: 35.0,
        /// How long the guide speaks at one, in seconds.
        tour_stands_s: 32.0,
        /// How long a group walks, in the middle, before it stops for a picture of itself, in
        /// seconds; 0 has nobody take any.
        picture_every_s: 150.0,
        /// How long it stands for one, in seconds.
        picture_stands_s: 11.0,
        /// How far apart the rows of a group walk behind each other, in metres.
        rows_apart_m: 1.25,
        /// How near those who lost their group have to be to join it again, in metres.
        joins_within_m: 18.0,
    }
}

/// Mixed into the number of a person for who is with them.
const GROUP_SALT: u64 = 0x6772_6f75_7073;
/// Mixed into the number of a walk for the guide there.
const TOUR_SALT: u64 = 0x746f_7572;
/// How many numbers are tried for somebody of the right name and age. One in some hundred and
/// fifty is right.
const TRIES: usize = 3_000;
/// The ages of grown-up people, in years.
const GROWN_UP: (f64, f64) = (18.0, 88.0);
/// How many years older than their children people are, at least and at most.
const PARENT_YEARS: (f64, f64) = (22.0, 40.0);
/// How far apart in age partners, brothers and sisters, and friends are at most, in years.
const PEER_YEARS: f64 = 8.0;

/// What a group is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupKind {
    /// Two who are out together.
    Pair,
    /// Members of one family.
    Family,
    /// A few friends.
    Friends,
    /// Visitors with a guide.
    Tour,
}

/// What somebody in a group is to whoever leads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kin {
    /// The person they live with.
    Partner,
    /// Their grown-up son or daughter.
    Offspring,
    /// Their father or mother.
    Parent,
    /// Their brother or sister.
    Sibling,
    /// A friend.
    Friend,
    /// A visitor whom they show round.
    Visitor,
}

/// Those who are out with somebody.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// What they are.
    pub kind: GroupKind,
    /// The numbers of the others, and what each is to whoever leads.
    pub others: Vec<(u64, Kin)>,
}

/// The number of somebody of a family name and of an age between two, in years, or of any name.
fn someone(rng: &mut SeededRng, family: Option<usize>, (from, to): (f64, f64)) -> Option<u64> {
    let ages = from.max(GROWN_UP.0)..=to.min(GROWN_UP.1);
    (0..TRIES).map(|_| rng.next_u64()).find(|seed| {
        let who = sketch(*seed);
        family.is_none_or(|family| who.family == family) && ages.contains(&who.age)
    })
}

impl GroupRules {
    /// Who is out with the person of a number, if anybody is, when so many people have
    /// somebody with them as `daily` says.
    pub fn out_with(&self, daily: &DailyRules, who: u64) -> Option<Group> {
        // Whether anybody is, and who it is if it is one, has always followed from this.
        let one = daily.walks_with(who)?;
        let mut rng = SeededRng::new(who ^ GROUP_SALT);
        let roll = rng.next_f64();
        let group = if roll < self.family_share {
            Group {
                kind: GroupKind::Family,
                others: family_of(who, &mut rng),
            }
        } else if roll < self.family_share + self.friends_share {
            Group {
                kind: GroupKind::Friends,
                others: friends_of(who, &mut rng),
            }
        } else {
            Group {
                kind: GroupKind::Pair,
                others: vec![(one, Kin::Friend)],
            }
        };
        // Whoever leads is no other member, and nobody is there twice.
        let mut group = group;
        group.others.retain(|(other, _)| *other != who);
        group.others.dedup_by_key(|(other, _)| *other);
        (!group.others.is_empty()).then_some(group)
    }

    /// How many others there are in the middle with somebody who has company.
    fn others_in_the_middle(&self) -> f64 {
        let family = self.family_share.clamp(0.0, 1.0);
        let friends = self.friends_share.clamp(0.0, 1.0 - family);
        family * 2.4 + friends * 2.5 + (1.0 - family - friends)
    }

    /// The share of those who would be out alone that are, when some have others with them, so
    /// that as many people are out in all.
    pub fn alone_share(&self, daily: &DailyRules) -> f64 {
        let together = daily.together_share.clamp(0.0, 1.0);
        1.0 / (1.0 + together * self.others_in_the_middle())
    }

    /// Whether guides are out at an hour of the day, when the weather lets a share of people
    /// out, from 0 to 1.
    pub fn has_tours(&self, hour: f64, outdoor_share: f64) -> bool {
        self.tours >= 0.5
            && (self.tour_from_hour..self.tour_until_hour).contains(&hour.rem_euclid(24.0))
            && outdoor_share >= self.tour_weather
    }

    /// The guide of the walk of a number and those they show round, on the day of a number, if
    /// there is a tour that day.
    pub fn tour_on(&self, walk: u64, day: u64) -> Option<(u64, Group)> {
        let mut rng = SeededRng::new(walk ^ TOUR_SALT).fork(day);
        if rng.next_f64() >= self.tour_share {
            return None;
        }
        let of = |rng: &mut SeededRng, wanted: Occupation| {
            (0..TRIES)
                .map(|_| rng.next_u64())
                .find(|seed| sketch(*seed).occupation == wanted)
        };
        let guide = of(&mut rng, Occupation::Outdoor)?;
        let least = self.visitors_least.max(1.0);
        let many = rng
            .range(least, self.visitors_most.max(least) + 1.0)
            .floor();
        let others = (0..many as usize)
            .filter_map(|_| Some((of(&mut rng, Occupation::Visitor)?, Kin::Visitor)))
            .collect();
        Some((
            guide,
            Group {
                kind: GroupKind::Tour,
                others,
            },
        ))
    }

    /// Whether a group that has walked for `walked_s` seconds since it last stood, and has
    /// stood `halts` times, stops again: a tour so that its guide can tell something, and
    /// others for a picture.
    pub fn halts(&self, who: u64, kind: GroupKind, walked_s: f64, halts: u32) -> bool {
        match kind {
            GroupKind::Tour => walked_s >= self.tour_walks_s.max(1.0),
            _ if self.picture_every_s <= 0.0 => false,
            _ => {
                let mut rng = SeededRng::new(who ^ GROUP_SALT).fork(u64::from(halts) + 1);
                walked_s >= self.picture_every_s * rng.range(0.4, 1.6)
            }
        }
    }

    /// How long a group stands then, in seconds.
    pub fn stands_s(&self, kind: GroupKind) -> f64 {
        match kind {
            GroupKind::Tour => self.tour_stands_s.max(1.0),
            _ => self.picture_stands_s.max(1.0),
        }
    }
}

/// The family of somebody: whom somebody of their age is out with.
fn family_of(who: u64, rng: &mut SeededRng) -> Vec<(u64, Kin)> {
    let own = sketch(who);
    let name = Some(own.family);
    let peers = (own.age - PEER_YEARS, own.age + PEER_YEARS);
    let older = (own.age + PARENT_YEARS.0, own.age + PARENT_YEARS.1);
    let younger = (own.age - PARENT_YEARS.1, own.age - PARENT_YEARS.0);
    let has_children = younger.1 >= GROWN_UP.0 + 1.0;
    let has_parents = older.0 <= GROWN_UP.1 - 1.0;
    let mut kin = Vec::new();
    if has_children && (!has_parents || rng.next_f64() < 0.6) {
        if rng.next_f64() < 0.7 {
            kin.push((Kin::Partner, peers));
        }
        kin.push((Kin::Offspring, younger));
        if rng.next_f64() < 0.5 {
            kin.push((Kin::Offspring, younger));
        }
    } else {
        kin.push((Kin::Parent, older));
        if rng.next_f64() < 0.6 {
            kin.push((Kin::Parent, older));
        }
        if rng.next_f64() < 0.5 {
            kin.push((Kin::Sibling, peers));
        }
    }
    kin.into_iter()
        .filter_map(|(kin, ages)| Some((someone(rng, name, ages)?, kin)))
        .collect()
}

/// Two or three friends of about the same age.
fn friends_of(who: u64, rng: &mut SeededRng) -> Vec<(u64, Kin)> {
    let age = sketch(who).age;
    let many = 2 + usize::from(rng.next_f64() < 0.5);
    (0..many)
        .filter_map(|_| {
            let friend = someone(rng, None, (age - PEER_YEARS, age + PEER_YEARS))?;
            Some((friend, Kin::Friend))
        })
        .collect()
}

/// What somebody says of those they are out with: the given names of the others in `names`,
/// and what the one asked is to whoever leads.
pub fn company_line(kind: GroupKind, leads: bool, names: &[&str]) -> Option<String> {
    if kind == GroupKind::Tour {
        let line = if leads {
            "I'm showing these people round. Come and listen, it costs nothing."
        } else {
            "I'm on a guided tour. I have learned so much today!"
        };
        return Some(line.to_owned());
    }
    let who = match names {
        [] => return None,
        [one] => return Some(format!("I'm out with {one} today.")),
        [one, other] => format!("{one} and {other}"),
        [first, second, third, ..] => format!("{first}, {second} and {third}"),
    };
    Some(match kind {
        GroupKind::Family => format!("I'm out with my family: {who}."),
        _ => format!("I'm out with my friends: {who}."),
    })
}

/// How many things guides have to tell.
const TOLD: usize = 12;

/// What a guide tells those they show round, by the number of the guide and how many times
/// they have stood, in the order of the sentences. What it says is true of the coast.
pub fn guide_line(guide: &Identity, halts: u32) -> &'static str {
    // Five steps at a time: every one of them comes once before any comes again.
    let begins = (guide.seed >> 9) as usize;
    let number = (begins + halts as usize * 5) % TOLD;
    guide_lines().get(number).copied().unwrap_or_default()
}

/// Everything that guides have to tell.
pub fn guide_lines() -> &'static [&'static str] {
    const LINES: [&str; TOLD] = [
        "The pier has stood here since 1909. The first one was built to carry a sewer pipe!",
        "The bluffs are made of sand and stones that streams brought down from the hills.",
        "Route 66 ends in this town, more than two thousand miles from Chicago.",
        "The carousel on the pier dates from 1922, and every horse on it was carved by hand.",
        "Gray whales swim past here every winter on their way to Mexico.",
        "The big wheel on the pier runs on the power of the sun.",
        "Those tall palms are not from here. Their kind grows wild in the deserts of Mexico.",
        "Beach volleyball for two was first played on this sand, around 1930.",
        "The mountains over there go on under the sea and come up again as islands.",
        "Most afternoons the wind comes off the sea, because the land warms up faster.",
        "The path along the beach goes on for more than twenty miles.",
        "In early summer the morning is often grey here. We call it June gloom.",
    ];
    &LINES
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;
    use std::collections::BTreeSet;

    fn all_out() -> DailyRules {
        DailyRules {
            together_share: 1.0,
            ..DailyRules::default()
        }
    }

    #[test]
    fn families_share_a_name_and_are_of_ages_that_fit() {
        let (rules, daily) = (GroupRules::default(), all_out());
        let mut families = 0;
        for who in 0..1_500_u64 {
            let group = rules.out_with(&daily, who).unwrap();
            assert_eq!(Some(&group), rules.out_with(&daily, who).as_ref());
            let own = identity(who);
            let family = |person: &Identity| person.name.split(' ').nth(1).unwrap().to_owned();
            let ids: BTreeSet<u64> = group.others.iter().map(|(other, _)| *other).collect();
            assert_eq!(ids.len(), group.others.len());
            for (other, kin) in &group.others {
                let other = identity(*other);
                assert!(other.age >= 18, "{other:?}");
                let older = i32::from(other.age) - i32::from(own.age);
                match kin {
                    Kin::Parent => assert!((21..=41).contains(&older), "{own:?} {other:?}"),
                    Kin::Offspring => assert!((21..=41).contains(&-older), "{own:?} {other:?}"),
                    Kin::Partner | Kin::Sibling => assert!(older.abs() <= 9),
                    Kin::Friend | Kin::Visitor => {}
                }
                if group.kind == GroupKind::Family {
                    assert_eq!(family(&own), family(&other));
                }
            }
            families += u32::from(group.kind == GroupKind::Family);
        }
        let share = f64::from(families) / 1_500.0;
        assert!((share - rules.family_share).abs() < 0.05, "{share}");
    }

    #[test]
    fn as_many_are_out_with_groups_as_without() {
        let rules = GroupRules::default();
        let daily = DailyRules::default();
        let others: usize = (0..9_000)
            .filter_map(|who| rules.out_with(&daily, who))
            .map(|group| group.others.len())
            .sum();
        let out = rules.alone_share(&daily) * (1.0 + others as f64 / 9_000.0);
        assert!((out - 1.0).abs() < 0.03, "{out}");
        let nobody = DailyRules {
            together_share: 0.0,
            ..daily
        };
        assert!((0..500).all(|who| rules.out_with(&nobody, who).is_none()));
        assert_eq!(rules.alone_share(&nobody), 1.0);
    }

    #[test]
    fn guides_show_visitors_round_by_day_and_tell_them_something_new_each_time() {
        let rules = GroupRules::default();
        let tours: Vec<_> = (0..200).filter_map(|walk| rules.tour_on(walk, 9)).collect();
        assert!((70..130).contains(&tours.len()), "{}", tours.len());
        for (guide, group) in &tours {
            assert_eq!(group.kind, GroupKind::Tour);
            assert!((5..=8).contains(&group.others.len()));
            let guide = identity(*guide);
            let told: BTreeSet<&str> = (0..12).map(|halt| guide_line(&guide, halt)).collect();
            assert_eq!(told.len(), 12);
        }
        assert!(rules.has_tours(12.0, 1.0));
        assert!(!rules.has_tours(3.0, 1.0) && !rules.has_tours(12.0, 0.2));
        assert!(!rules.halts(4, GroupKind::Tour, 10.0, 0));
        assert!(rules.halts(4, GroupKind::Tour, 40.0, 0));
        assert!(rules.halts(4, GroupKind::Family, 300.0, 2));
    }

    #[test]
    fn people_say_whom_they_are_out_with() {
        let line = |kind, names: &[&str]| company_line(kind, true, names);
        assert_eq!(line(GroupKind::Pair, &[]), None);
        assert_eq!(
            line(GroupKind::Family, &["Ana", "Ben", "Uma"]).unwrap(),
            "I'm out with my family: Ana, Ben and Uma."
        );
        assert_eq!(
            line(GroupKind::Friends, &["Ana", "Ben"]).unwrap(),
            "I'm out with my friends: Ana and Ben."
        );
        assert_ne!(
            company_line(GroupKind::Tour, true, &[]),
            company_line(GroupKind::Tour, false, &[])
        );
    }
}
