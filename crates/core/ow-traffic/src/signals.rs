//! How traffic lights come round.
//!
//! Every junction with lights goes through the same stages in turn: the main street, those who
//! turn left from the street across, that street, and those who turn left from the main one. The
//! stages for turning left are left out where nobody has a lane for it, and when few are out. How
//! long a round takes and how it is divided is a plan, and there is one for quiet hours, one for
//! the day and one for the rush.
//!
//! All junctions of a town have the same plan at a time, so that they stay in step: along a main
//! street the lights turn green so that whoever sets off at one finds the next green, whichever
//! way they go. That follows from where the junction is and from the clock, and from nothing
//! else. Nobody has to know what other junctions there are.

use crate::TrafficRules;

/// What a traffic light shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lamp {
    /// Stop.
    Red,
    /// Stop if there is room to.
    Yellow,
    /// Go.
    Green,
}

/// The share of the cars a road can hold that are on it above which the plan for the day is
/// kept, and above which that for the rush is.
const USUAL_FROM: f64 = 0.25;
const BUSY_FROM: f64 = 0.65;
/// How long it takes at the most until every junction has gone over to another plan, as a
/// multiple of the longest round.
const GOES_OVER_WITHIN: f64 = 4.0;
/// How long a green light is at the least, in seconds.
const GREEN_LEAST_S: f64 = 1.0;

/// How traffic lights are timed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SignalPlan {
    /// When few are out: a round is short, and nobody has a green arrow.
    Quiet,
    /// During the day.
    #[default]
    Usual,
    /// In the rush: a round is long, so that less of it is lost between one stage and the next.
    Busy,
}

impl SignalPlan {
    /// The plan when this share of the cars a road can hold is on it, 0 to 1.
    pub fn when(share: f64) -> Self {
        if share >= BUSY_FROM {
            Self::Busy
        } else if share >= USUAL_FROM {
            Self::Usual
        } else {
            Self::Quiet
        }
    }

    /// How long a round takes, in seconds.
    fn round_s(self, rules: &TrafficRules) -> f64 {
        let times = match self {
            Self::Quiet => 1.0,
            Self::Usual => rules.lights_day_times,
            Self::Busy => rules.lights_rush_times,
        };
        rules.light_cycle_s * times
    }

    /// How long those who turn left have a green arrow, in seconds.
    fn arrow_s(self, rules: &TrafficRules) -> f64 {
        match self {
            Self::Quiet => 0.0,
            Self::Usual => rules.arrow_day_s,
            Self::Busy => rules.arrow_rush_s,
        }
    }
}

/// What a junction is like, as far as its lights go by it. Its streets are numbered: 0 for the
/// main one and 1 for the one across it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SignalSite {
    /// From which of its streets cars turn left from a lane of their own, across others who come
    /// the other way.
    pub lefts: [bool; 2],
    /// From which of them so many wait for it now that they get their arrow. The stage for those
    /// of the other goes to the rest of their street instead.
    pub called: [bool; 2],
    /// Whether the main street is a greater road than the one across it.
    pub is_greater: bool,
    /// How far along its main street it is, from anywhere that is the same for all of them, in
    /// metres.
    pub along_m: f64,
    /// A share of its own, 0 to 1, for lights that are not in step.
    pub own: f64,
}

/// A stage of a junction's lights at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stage {
    /// Whose it is.
    group: u8,
    /// Whether it is for those who turn left.
    is_for_lefts: bool,
    /// How long it goes on, in seconds.
    left_s: f64,
}

impl Stage {
    /// The lamp of those whose stage it is.
    fn lamp(&self, rules: &TrafficRules) -> Lamp {
        let (yellow_s, all_red_s) = clears_s(rules);
        if self.left_s > yellow_s + all_red_s {
            Lamp::Green
        } else if self.left_s > all_red_s {
            Lamp::Yellow
        } else {
            Lamp::Red
        }
    }
}

/// How long the light is yellow at the end of a stage, and how long every one is red then, in
/// seconds.
fn clears_s(rules: &TrafficRules) -> (f64, f64) {
    (rules.yellow_s.max(0.0), rules.all_red_s.max(0.0))
}

/// A junction's round under a plan: how long each stage takes, in seconds, and when the first
/// begins.
#[derive(Debug, Clone, Copy)]
struct Round {
    stages_s: [f64; 4],
    begins_s: f64,
}

impl Round {
    /// Whose each of the stages is, and whether it is for turning left.
    const STAGES: [(u8, bool); 4] = [(0, false), (1, true), (1, false), (0, true)];

    fn of(rules: &TrafficRules, site: &SignalSite, plan: SignalPlan) -> Self {
        let (yellow_s, all_red_s) = clears_s(rules);
        let clears_s = yellow_s + all_red_s;
        let arrow_s = plan.arrow_s(rules);
        let lefts_s = site.lefts.map(|has_lane| {
            if has_lane && arrow_s > 0.0 {
                arrow_s + clears_s
            } else {
                0.0
            }
        });
        let least_s = clears_s + GREEN_LEAST_S;
        let round_s = plan.round_s(rules);
        let on_s = (round_s - lefts_s[0] - lefts_s[1]).max(least_s * 2.0);
        let share = if site.is_greater {
            rules.lights_main_share.clamp(0.0, 1.0)
        } else {
            0.5
        };
        // What is left of it for driving on is shared out.
        let main_s = clears_s + ((on_s - clears_s * 2.0) * share);
        let main_s = main_s.clamp(least_s, on_s - least_s);
        let all_s = on_s + lefts_s[0] + lefts_s[1];
        let begins_s = if rules.lights_in_step > 0.5 {
            // Every half round later by as far as is driven in that time, so that it is the same
            // for those who come the other way.
            let wave_m = rules.lights_in_step_m_s.max(1.0) * all_s * 0.5;
            (site.along_m / wave_m).round().rem_euclid(2.0) * all_s * 0.5
        } else {
            site.own * all_s
        };
        Self {
            stages_s: [main_s, lefts_s[1], on_s - main_s, lefts_s[0]],
            begins_s,
        }
    }

    fn long_s(&self) -> f64 {
        self.stages_s.iter().sum()
    }

    /// The stage at a time in seconds.
    fn at(&self, seconds: f64) -> Stage {
        let mut into_s = (seconds - self.begins_s).rem_euclid(self.long_s());
        for ((group, is_for_lefts), long_s) in Self::STAGES.into_iter().zip(self.stages_s) {
            if into_s < long_s {
                return Stage {
                    group,
                    is_for_lefts,
                    left_s: long_s - into_s,
                };
            }
            into_s -= long_s;
        }
        // The very end of a round, for want of digits.
        Stage {
            group: 0,
            is_for_lefts: false,
            left_s: self.stages_s[0],
        }
    }

    /// How long it is from a time until the main street has green, in seconds.
    fn until_main_s(&self, seconds: f64, rules: &TrafficRules) -> f64 {
        let stage = self.at(seconds);
        if (stage.group, stage.is_for_lefts) == (0, false) && stage.lamp(rules) == Lamp::Green {
            return 0.0;
        }
        // A little later, or for want of digits it is still the end of the round before.
        self.long_s() - (seconds - self.begins_s).rem_euclid(self.long_s()) + 1e-6
    }
}

/// The plan that the lights of a town are run by, and the one they are going over from.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Signals {
    plan: Option<SignalPlan>,
    before: Option<(SignalPlan, f64)>,
}

impl Signals {
    /// Has the lights go over to a plan at a time in seconds. Until all have gone over to the
    /// last one they keep to that.
    pub fn go_over_to(&mut self, plan: SignalPlan, seconds: f64, rules: &TrafficRules) {
        let Some(now) = self.plan else {
            self.plan = Some(plan);
            return;
        };
        if now == plan {
            return;
        }
        let longest_s = [SignalPlan::Quiet, SignalPlan::Usual, SignalPlan::Busy]
            .map(|plan| plan.round_s(rules))
            .into_iter()
            .fold(0.0, f64::max);
        let is_done = self.before.is_none_or(|(_, since_s)| {
            !(since_s..since_s + longest_s * GOES_OVER_WITHIN).contains(&seconds)
        });
        if is_done {
            self.before = Some((now, seconds));
            self.plan = Some(plan);
        }
    }

    /// The stage of a junction, where an arrow nobody waits for has gone to the rest of its street.
    fn stage(&self, rules: &TrafficRules, site: &SignalSite, seconds: f64) -> Stage {
        let stage = self.planned(rules, site, seconds);
        let is_called = site.called.get(usize::from(stage.group)) == Some(&true);
        if !stage.is_for_lefts || is_called {
            return stage;
        }
        let next = self.planned(rules, site, seconds + stage.left_s + 1e-6);
        Stage {
            group: stage.group,
            is_for_lefts: false,
            left_s: stage.left_s + next.left_s,
        }
    }

    /// The street whose turn for an arrow it is by the plan, whether anybody waits for it or not.
    pub fn arrow_turn(&self, rules: &TrafficRules, site: &SignalSite, seconds: f64) -> Option<u8> {
        let stage = self.planned(rules, site, seconds);
        stage.is_for_lefts.then_some(stage.group)
    }

    /// The stage of a junction by its plan. One that goes over to another plan holds the main
    /// street's green until that street has it under the new plan too, so that no light jumps.
    fn planned(&self, rules: &TrafficRules, site: &SignalSite, seconds: f64) -> Stage {
        let now = Round::of(rules, site, self.plan.unwrap_or_default());
        let Some((before, since_s)) = self.before.filter(|(_, since_s)| seconds >= *since_s) else {
            return now.at(seconds);
        };
        let before = Round::of(rules, site, before);
        let holds_from_s = since_s + before.until_main_s(since_s, rules);
        if seconds < holds_from_s {
            return before.at(seconds);
        }
        let holds_to_s = holds_from_s + now.until_main_s(holds_from_s, rules);
        if seconds < holds_to_s {
            return Stage {
                group: 0,
                is_for_lefts: false,
                left_s: holds_to_s - seconds + now.stages_s[0],
            };
        }
        now.at(seconds)
    }

    /// What the lights show those who come by the street numbered `group` at a time in seconds.
    /// `goes_with_lefts` is for those whom nobody who turns left from there crosses: they have
    /// green as soon as these do.
    pub fn lamp(
        &self,
        rules: &TrafficRules,
        site: &SignalSite,
        (group, goes_with_lefts): (u8, bool),
        seconds: f64,
    ) -> Lamp {
        let stage = self.stage(rules, site, seconds);
        if stage.group != group {
            Lamp::Red
        } else if stage.is_for_lefts {
            if goes_with_lefts {
                Lamp::Green
            } else {
                Lamp::Red
            }
        } else {
            stage.lamp(rules)
        }
    }

    /// What the arrow shows those who turn left from a lane of their own.
    pub fn arrow(&self, rules: &TrafficRules, site: &SignalSite, group: u8, seconds: f64) -> Lamp {
        let stage = self.stage(rules, site, seconds);
        if stage.group == group && stage.is_for_lefts {
            stage.lamp(rules)
        } else {
            Lamp::Red
        }
    }

    /// How long people have to walk across the street numbered `group`, in seconds: for as long
    /// as the other street has its stage. It is 0 while anybody else has, who may turn into it.
    pub fn walk_left_s(
        &self,
        rules: &TrafficRules,
        site: &SignalSite,
        group: u8,
        seconds: f64,
    ) -> f64 {
        let stage = self.stage(rules, site, seconds);
        if stage.group != group && !stage.is_for_lefts {
            stage.left_s
        } else {
            0.0
        }
    }

    /// How long the street numbered `group` goes on having red, in seconds: 0 unless it has.
    pub fn red_left_s(
        &self,
        rules: &TrafficRules,
        site: &SignalSite,
        (group, goes_with_lefts): (u8, bool),
        seconds: f64,
    ) -> f64 {
        let who = (group, goes_with_lefts);
        let mut left_s = 0.0;
        // The stages one after another, until theirs comes.
        for _ in 0..=Round::STAGES.len() {
            if self.lamp(rules, site, who, seconds + left_s) != Lamp::Red {
                break;
            }
            left_s += self.stage(rules, site, seconds + left_s).left_s + 1e-6;
        }
        left_s
    }

    /// The longest anybody has to wait for the lights to come round, in seconds.
    pub fn round_s(&self, rules: &TrafficRules) -> f64 {
        self.plan.unwrap_or_default().round_s(rules)
    }
}

impl TrafficRules {
    /// Whether a driver going at `speed_m_s` with `to_line_m` metres
    /// between their front bumper and the stop line stops for a lamp.
    pub fn stops_for(&self, lamp: Lamp, speed_m_s: f64, to_line_m: f64) -> bool {
        match lamp {
            Lamp::Green => false,
            Lamp::Red => to_line_m > 0.0,
            Lamp::Yellow => {
                to_line_m > 0.0
                    && speed_m_s * speed_m_s / (2.0 * to_line_m) <= self.braking_m_s2.max(0.1)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANS: [SignalPlan; 3] = [SignalPlan::Quiet, SignalPlan::Usual, SignalPlan::Busy];

    fn run_by(plan: SignalPlan) -> Signals {
        let mut signals = Signals::default();
        signals.go_over_to(plan, 0.0, &TrafficRules::default());
        signals
    }

    fn sites() -> Vec<SignalSite> {
        let mut sites = Vec::new();
        for lefts in [[false; 2], [true, false], [false, true], [true; 2]] {
            for along_m in [0.0, 130.0, 420.0, 777.0] {
                sites.push(SignalSite {
                    lefts,
                    called: lefts,
                    is_greater: along_m > 200.0,
                    along_m,
                    own: along_m / 1_000.0,
                });
            }
        }
        sites
    }

    /// Who may go at a time: each street straight on and by its arrow.
    fn shown(signals: &Signals, site: &SignalSite, seconds: f64) -> [Lamp; 4] {
        let rules = TrafficRules::default();
        let on = |group| signals.lamp(&rules, site, (group, false), seconds);
        let arrow = |group| signals.arrow(&rules, site, group, seconds);
        [on(0), on(1), arrow(0), arrow(1)]
    }

    #[test]
    fn only_one_stage_has_the_junction_at_a_time_and_each_gets_its_turn() {
        for plan in PLANS {
            let signals = run_by(plan);
            for site in sites() {
                let mut green = [0_u32; 4];
                for tenth in 0..6_000 {
                    let lamps = shown(&signals, &site, f64::from(tenth) * 0.1);
                    let going = lamps.iter().filter(|lamp| **lamp != Lamp::Red).count();
                    assert!(going <= 1, "{plan:?} {site:?}: {lamps:?}");
                    for (count, lamp) in green.iter_mut().zip(lamps) {
                        *count += u32::from(lamp == Lamp::Green);
                    }
                }
                let has_arrow = |group: usize| site.lefts[group] && plan != SignalPlan::Quiet;
                assert!(green[0] > 1_300 && green[1] > 1_000, "{plan:?} {green:?}");
                assert_eq!((green[2] > 0, green[3] > 0), (has_arrow(0), has_arrow(1)));
                assert!(!site.is_greater || green[0] > green[1]);
            }
        }
    }

    #[test]
    fn an_arrow_nobody_waits_for_goes_to_the_rest_of_the_street() {
        let (rules, signals) = (TrafficRules::default(), run_by(SignalPlan::Busy));
        for site in sites() {
            let none = SignalSite {
                called: [false; 2],
                ..site
            };
            let mut took_over = 0;
            for tenth in 0..3_000 {
                let seconds = f64::from(tenth) * 0.1;
                let (with, without) = (
                    shown(&signals, &site, seconds),
                    shown(&signals, &none, seconds),
                );
                assert_eq!(without[2..], [Lamp::Red; 2]);
                let Some(street) = signals.arrow_turn(&rules, &site, seconds) else {
                    assert_eq!(with[..2], without[..2], "at {seconds} s");
                    continue;
                };
                // Green at once and until their own stage is over.
                assert_eq!(without[usize::from(street)], Lamp::Green, "at {seconds} s");
                took_over += 1;
            }
            assert_eq!(took_over > 0, site.lefts.contains(&true));
        }
    }

    /// How long somebody waits at red lights who drives along a main street with a light every
    /// 130 m, one way and the other, in seconds for each light.
    fn waits_s(rules: &TrafficRules, plan: SignalPlan) -> f64 {
        let signals = run_by(plan);
        let (mut waited_s, mut lights) = (0.0, 0.0);
        for towards in [1.0, -1.0] {
            for start in 0..40 {
                let mut now_s = f64::from(start) * 2.3;
                for block in 1..=16 {
                    let along_m = f64::from(block) * 130.0 * towards;
                    let site = SignalSite {
                        along_m,
                        is_greater: true,
                        // Any share, another one at each.
                        own: (along_m * 0.618).rem_euclid(1.0),
                        ..SignalSite::default()
                    };
                    now_s += 130.0 / rules.lights_in_step_m_s;
                    let red_s = signals.red_left_s(rules, &site, (0, false), now_s);
                    now_s += red_s;
                    waited_s += red_s;
                    lights += 1.0;
                }
            }
        }
        waited_s / lights
    }

    #[test]
    fn whoever_drives_along_a_main_street_waits_less_where_lights_are_in_step() {
        let in_step = TrafficRules::default();
        let alone = TrafficRules {
            lights_in_step: 0.0,
            ..in_step
        };
        for plan in PLANS {
            let (waits_s, alone_s) = (waits_s(&in_step, plan), waits_s(&alone, plan));
            assert!(waits_s < alone_s * 0.6, "{plan:?}: {waits_s} {alone_s}");
        }
    }

    #[test]
    fn no_light_jumps_when_the_plan_changes() {
        let rules = TrafficRules::default();
        for (from, to) in [
            (SignalPlan::Quiet, SignalPlan::Usual),
            (SignalPlan::Usual, SignalPlan::Busy),
            (SignalPlan::Busy, SignalPlan::Quiet),
        ] {
            for site in sites() {
                for start_s in [100.0, 117.0, 139.0, 158.0] {
                    let mut signals = run_by(from);
                    let mut before = shown(&signals, &site, 0.0);
                    let mut since_s = [99.0_f64; 4];
                    for tenth in 1..8_000 {
                        let now_s = f64::from(tenth) * 0.1;
                        if now_s >= start_s {
                            signals.go_over_to(to, now_s, &rules);
                        }
                        let lamps = shown(&signals, &site, now_s);
                        for at in 0..4 {
                            since_s[at] += 0.1;
                            if lamps[at] == before[at] {
                                continue;
                            }
                            let is_in_turn = matches!(
                                (before[at], lamps[at]),
                                (Lamp::Green, Lamp::Yellow)
                                    | (Lamp::Yellow, Lamp::Red)
                                    | (Lamp::Red, Lamp::Green)
                            );
                            assert!(is_in_turn, "{site:?} {now_s}: {before:?} {lamps:?}");
                            if lamps[at] == Lamp::Red {
                                assert!(since_s[at] > rules.yellow_s - 0.2);
                            }
                            since_s[at] = 0.0;
                        }
                        before = lamps;
                    }
                    let settled = run_by(to);
                    assert_eq!(before, shown(&settled, &site, 799.9));
                }
            }
        }
    }

    #[test]
    fn people_have_time_to_walk_only_while_nobody_turns_into_their_way() {
        let rules = TrafficRules::default();
        for plan in PLANS {
            let signals = run_by(plan);
            for site in sites() {
                let mut longest_s = [0.0_f64; 2];
                for tenth in 0..3_000 {
                    let now_s = f64::from(tenth) * 0.1;
                    for group in [0, 1_u8] {
                        let left_s = signals.walk_left_s(&rules, &site, group, now_s);
                        longest_s[usize::from(group)] = longest_s[usize::from(group)].max(left_s);
                        if left_s <= 0.0 {
                            continue;
                        }
                        for later in [0.0, left_s - 0.01] {
                            let lamps = shown(&signals, &site, now_s + later);
                            assert_eq!(lamps[usize::from(group)], Lamp::Red);
                            assert_eq!([lamps[2], lamps[3]], [Lamp::Red; 2]);
                        }
                    }
                }
                // Long enough for a street of 12 m.
                assert!(longest_s.iter().all(|left_s| *left_s > 15.0), "{plan:?}");
            }
        }
    }

    #[test]
    fn red_lasts_until_the_light_is_green_again() {
        let rules = TrafficRules::default();
        for plan in PLANS {
            let signals = run_by(plan);
            for site in sites() {
                for (group, goes_with_lefts) in [(0, false), (1, false), (1, true)] {
                    let who = (group, goes_with_lefts);
                    let lamp = |seconds| signals.lamp(&rules, &site, who, seconds);
                    for second in 0..120 {
                        let now = f64::from(second) + 0.35;
                        let left_s = signals.red_left_s(&rules, &site, who, now);
                        if lamp(now) == Lamp::Red {
                            assert_eq!(lamp(now + left_s - 0.01), Lamp::Red);
                            assert_eq!(lamp(now + left_s + 0.01), Lamp::Green);
                        } else {
                            assert_eq!(left_s, 0.0);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_plan_follows_how_many_are_out() {
        use crate::{DriversDay::School, share_on_road};
        let at = |hour| SignalPlan::when(share_on_road(hour, School));
        assert_eq!(at(3.0), SignalPlan::Quiet);
        assert_eq!(at(8.0), SignalPlan::Busy);
        assert_eq!(at(13.0), SignalPlan::Usual);
        assert_eq!(at(17.5), SignalPlan::Busy);
    }

    #[test]
    fn a_yellow_light_stops_only_those_who_can() {
        let rules = TrafficRules::default();
        assert!(rules.stops_for(Lamp::Yellow, 12.0, 60.0));
        assert!(!rules.stops_for(Lamp::Yellow, 12.0, 10.0));
        assert!(rules.stops_for(Lamp::Red, 12.0, 10.0));
        assert!(!rules.stops_for(Lamp::Red, 12.0, -0.5));
        assert!(!rules.stops_for(Lamp::Green, 12.0, 60.0));
    }
}
