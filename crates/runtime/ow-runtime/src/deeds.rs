//! What a player has done so far: how far they went and how, how fast and how high, what they
//! earned, and the milestones on the way.
//!
//! It is the player's own and is kept with their settings, so it goes with them into every
//! world. Only what they did themselves counts, never what was done to somebody they watch.

use ow_inventory::money_text;
use ow_session::{PlayerActivity, PlayerStatus};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// How often what was done is put with the rest, in seconds: each time the settings are stored.
const KEPT_EVERY_S: f64 = 60.0;
/// The longest a frame counts for, in seconds: after a stop nothing was done meanwhile.
const FRAME_AT_MOST_S: f64 = 0.5;
/// Faster than this nobody goes, in metres per second: more is a leap to another place.
const FASTEST_M_S: f64 = 700.0;
/// How long a speed or a height is kept up before it counts, in seconds.
const KEPT_UP_S: f64 = 1.0;
/// Most of the words for ways of getting about that are kept.
const WAYS_AT_MOST: usize = 64;

/// What a player has done so far.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Deeds {
    /// How long they have played, in seconds.
    pub played_s: u64,
    /// How far they went on foot, in metres.
    pub on_foot_m: u64,
    /// How far they drove or rode themselves, in metres.
    pub on_road_m: u64,
    /// How far they swam, dived, sailed and went in boats, in metres.
    pub on_water_m: u64,
    /// How far they flew, fell and glided, in metres.
    pub in_air_m: u64,
    /// The fastest they drove or rode, in kilometres an hour.
    pub fastest_km_h: u64,
    /// The highest they were over the ground, in metres.
    pub highest_m: u64,
    /// What they were paid, in cents.
    pub earned_cents: u64,
    /// How many challenges they finished.
    pub challenges: u64,
    /// The ways they got about in, a word each.
    pub ways: BTreeSet<String>,
}

/// Something to come to, in three steps of which each is farther.
struct Goal {
    /// What there is of it.
    now: fn(&Deeds) -> u64,
    steps: [u64; 3],
    /// What it is called for a step.
    words: fn(u64) -> String,
}

const GOALS: [Goal; 9] = [
    Goal {
        now: |deeds| deeds.on_foot_m,
        steps: [5_000, 42_000, 200_000],
        words: |metres| format!("Go {} km on foot", metres / 1_000),
    },
    Goal {
        now: |deeds| deeds.on_road_m,
        steps: [50_000, 300_000, 1_000_000],
        words: |metres| format!("Go {} km on the road", metres / 1_000),
    },
    Goal {
        now: |deeds| deeds.on_water_m,
        steps: [3_000, 30_000, 150_000],
        words: |metres| format!("Go {} km through the water", metres / 1_000),
    },
    Goal {
        now: |deeds| deeds.in_air_m,
        steps: [20_000, 200_000, 1_000_000],
        words: |metres| format!("Go {} km through the air", metres / 1_000),
    },
    Goal {
        now: |deeds| deeds.fastest_km_h,
        steps: [120, 180, 240],
        words: |km_h| format!("Reach {km_h} km/h on the road"),
    },
    Goal {
        now: |deeds| deeds.highest_m,
        steps: [300, 1_000, 2_500],
        words: |metres| format!("Be {metres} m above the ground"),
    },
    Goal {
        now: |deeds| deeds.earned_cents,
        steps: [50_000, 500_000, 5_000_000],
        words: |cents| format!("Earn {}", money_text(cents as i64)),
    },
    Goal {
        now: |deeds| deeds.challenges,
        steps: [1, 5, 20],
        words: |many| match many {
            1 => "Finish a challenge".to_owned(),
            many => format!("Finish {many} challenges"),
        },
    },
    Goal {
        now: |deeds| deeds.ways.len() as u64,
        steps: [6, 12, 20],
        words: |many| format!("Get about in {many} ways"),
    },
];

/// The names the numbers are kept by among the settings.
const NAMES: [&str; 9] = [
    "done_played_s",
    "done_on_foot_m",
    "done_on_road_m",
    "done_on_water_m",
    "done_in_air_m",
    "done_fastest_km_h",
    "done_highest_m",
    "done_earned_cents",
    "done_challenges",
];
/// The name a way of getting about is kept by there.
const WAY: &str = "done_way";

/// A distance as it is read, from metres.
fn far(metres: u64) -> String {
    match metres {
        0..1_000 => format!("{metres} m"),
        _ => format!("{:.1} km", metres as f64 / 1_000.0),
    }
}

impl Deeds {
    /// How many milestones there are.
    pub(crate) const MILESTONES: usize = GOALS.len() * 3;

    fn numbers(&mut self) -> [&mut u64; NAMES.len()] {
        [
            &mut self.played_s,
            &mut self.on_foot_m,
            &mut self.on_road_m,
            &mut self.on_water_m,
            &mut self.in_air_m,
            &mut self.fastest_km_h,
            &mut self.highest_m,
            &mut self.earned_cents,
            &mut self.challenges,
        ]
    }

    /// How many milestones the player has come to.
    pub(crate) fn reached(&self) -> usize {
        let done = |goal: &Goal| {
            let now = (goal.now)(self);
            goal.steps.iter().filter(|step| now >= **step).count()
        };
        GOALS.iter().map(done).sum()
    }

    /// The milestones that are reached now and were not in `before`.
    fn reached_since(&self, before: &Self) -> Vec<String> {
        let mut words = Vec::new();
        for goal in &GOALS {
            let (was, now) = ((goal.now)(before), (goal.now)(self));
            let mut passed = goal
                .steps
                .iter()
                .filter(|step| was < **step && now >= **step);
            // Whoever passes two at once is told the farther.
            words.extend(passed.next_back().map(|step| (goal.words)(*step)));
        }
        words
    }

    /// What was done, a line each.
    pub(crate) fn lines(&self) -> Vec<String> {
        let minutes = self.played_s / 60;
        vec![
            format!("Played: {} h {} min", minutes / 60, minutes % 60),
            format!("On foot: {}", far(self.on_foot_m)),
            format!("On the road: {}", far(self.on_road_m)),
            format!("On the water: {}", far(self.on_water_m)),
            format!("In the air: {}", far(self.in_air_m)),
            format!("Fastest on the road: {} km/h", self.fastest_km_h),
            format!("Highest above the ground: {}", far(self.highest_m)),
            format!("Earned: {}", money_text(self.earned_cents as i64)),
        ]
    }

    /// The next milestone of each kind and how far the player has come to it, a line each.
    pub(crate) fn goals(&self) -> Vec<String> {
        let line = |goal: &Goal| {
            let now = (goal.now)(self);
            match goal.steps.iter().find(|step| now < **step) {
                Some(step) => format!("{}: {}%", (goal.words)(*step), now * 100 / step),
                None => format!("{}: done", (goal.words)(goal.steps[2])),
            }
        };
        GOALS.iter().map(line).collect()
    }

    /// Writes them among settings, a name and a value to a line.
    pub(crate) fn write(&self, text: &mut String) {
        let mut kept = self.clone();
        for (name, number) in NAMES.iter().zip(kept.numbers()) {
            if *number > 0 {
                let _ = writeln!(text, "{name} {number}");
            }
        }
        for way in &self.ways {
            let _ = writeln!(text, "{WAY} {way}");
        }
    }

    /// Reads a line written by [`Deeds::write`]. Returns whether it was one.
    pub(crate) fn read(&mut self, name: &str, value: &str) -> bool {
        let value = value.trim();
        if name == WAY {
            if self.ways.len() < WAYS_AT_MOST && !value.is_empty() {
                self.ways.insert(value.to_owned());
            }
            return true;
        }
        let Some(place) = NAMES.iter().position(|known| *known == name) else {
            return false;
        };
        // No more than money can be counted in.
        let number = value.parse().ok().filter(|it| *it <= i64::MAX as u64);
        if let (Some(number), Some(to)) = (number, self.numbers().into_iter().nth(place)) {
            *to = number;
        }
        true
    }
}

/// Where the way somebody gets about in counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Over {
    Foot,
    Road,
    Water,
    Air,
}

/// Where getting about like this counts, if it is the player's own doing.
fn over(activity: PlayerActivity) -> Option<Over> {
    Some(match activity {
        PlayerActivity::OnFoot
        | PlayerActivity::Climbing
        | PlayerActivity::InDrain
        | PlayerActivity::InSewer => Over::Foot,
        PlayerActivity::Driving | PlayerActivity::Riding => Over::Road,
        PlayerActivity::Swimming
        | PlayerActivity::Diving
        | PlayerActivity::Boating
        | PlayerActivity::Submerged
        | PlayerActivity::Surfing
        | PlayerActivity::Sailing
        | PlayerActivity::JetSkiing
        | PlayerActivity::Paddling
        | PlayerActivity::Windsurfing
        | PlayerActivity::Kayaking => Over::Water,
        PlayerActivity::Falling
        | PlayerActivity::Freefall
        | PlayerActivity::Wingsuit
        | PlayerActivity::Parachute
        | PlayerActivity::Jetpack
        | PlayerActivity::Swinging
        | PlayerActivity::Flying
        | PlayerActivity::Helicopter => Over::Air,
        _ => return None,
    })
}

/// What of the frame before is held against the next.
#[derive(Debug, Clone, Copy)]
struct Before {
    tick: u64,
    money_cents: i64,
    on_challenge: bool,
}

/// Counts what a player does, and puts it with the rest now and then.
#[derive(Debug, Default)]
pub(crate) struct Tally {
    before: Option<Before>,
    /// What was done since it was last put with the rest: seconds, and metres on foot, on the
    /// road, on the water and in the air.
    played_s: f64,
    went_m: [f64; 4],
    /// The speed and the height that have been kept up, for how long, and the best of each.
    fast: Peak,
    high: Peak,
    earned_cents: u64,
    challenges: u64,
    ways: BTreeSet<String>,
    since_s: f64,
}

/// The most of something that was kept up for a while.
#[derive(Debug, Default)]
struct Peak {
    /// The least there was of it in this while, and for how long that has been, in seconds.
    least: f64,
    for_s: f64,
    best: f64,
}

impl Peak {
    fn look(&mut self, now: f64, dt: f64) {
        self.least = if self.for_s > 0.0 {
            self.least.min(now)
        } else {
            now
        };
        self.for_s += dt;
        if self.for_s >= KEPT_UP_S {
            self.best = self.best.max(self.least);
            self.for_s = 0.0;
        }
    }
}

impl Tally {
    /// Takes in what the player does in a frame of `dt` seconds.
    pub(crate) fn look(&mut self, dt: f64, status: &PlayerStatus) {
        let is_own = status.watches.is_empty() && status.activity != PlayerActivity::Waiting;
        if !is_own {
            self.before = None;
            return;
        }
        let dt = dt.clamp(0.0, FRAME_AT_MOST_S);
        self.since_s += dt;
        self.played_s += dt;
        let (step, steps) = status.scenario_step;
        let now = Before {
            tick: status.tick,
            money_cents: status.money_cents,
            on_challenge: step > 0,
        };
        // A game that was gone back to is no pay.
        if let Some(before) = self.before.replace(now).filter(|it| it.tick <= now.tick) {
            let paid = now.money_cents.saturating_sub(before.money_cents).max(0);
            self.earned_cents += paid as u64;
            if before.on_challenge && step == 0 && steps > 0 {
                self.challenges += 1;
            }
        }
        let Some(over) = over(status.activity) else {
            return;
        };
        let speed_m_s = f64::from(status.speed_m_s);
        if !(0.0..FASTEST_M_S).contains(&speed_m_s) {
            return;
        }
        if let Some(way_m) = self.went_m.get_mut(over as usize) {
            *way_m += speed_m_s * dt;
        }
        // Nobody has got about who only stands there.
        if speed_m_s > 1.0 {
            let way = format!("{:?}", status.activity).to_lowercase();
            if !self.ways.contains(&way) {
                self.ways.insert(way);
            }
        }
        match over {
            Over::Road => self.fast.look(speed_m_s * 3.6, dt),
            Over::Air => self.high.look(f64::from(status.above_m), dt),
            _ => {}
        }
    }

    /// Whether it is time to put what was done with the rest.
    pub(crate) fn is_due(&self) -> bool {
        self.since_s >= KEPT_EVERY_S
    }

    /// Puts what was done since with the rest. Returns the milestones that brings.
    pub(crate) fn keep(&mut self, deeds: &mut Deeds) -> Vec<String> {
        let whole = |part: &mut f64| {
            let whole = part.floor().max(0.0);
            *part -= whole;
            whole as u64
        };
        let before = deeds.clone();
        self.since_s = 0.0;
        deeds.played_s += whole(&mut self.played_s);
        let [foot, road, water, air] = &mut self.went_m;
        deeds.on_foot_m += whole(foot);
        deeds.on_road_m += whole(road);
        deeds.on_water_m += whole(water);
        deeds.in_air_m += whole(air);
        deeds.fastest_km_h = deeds.fastest_km_h.max(self.fast.best as u64);
        deeds.highest_m = deeds.highest_m.max(self.high.best as u64);
        deeds.earned_cents = deeds
            .earned_cents
            .saturating_add(std::mem::take(&mut self.earned_cents));
        deeds.challenges += std::mem::take(&mut self.challenges);
        deeds.ways.append(&mut self.ways);
        deeds.reached_since(&before)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(activity: PlayerActivity, speed_m_s: f32, tick: u64) -> PlayerStatus {
        PlayerStatus {
            tick,
            activity,
            speed_m_s,
            above_m: 320.0,
            ..PlayerStatus::default()
        }
    }

    #[test]
    fn what_is_done_is_counted_where_it_belongs() {
        let (mut tally, mut deeds) = (Tally::default(), Deeds::default());
        for tick in 0..1_000 {
            tally.look(0.1, &at(PlayerActivity::Driving, 50.1, tick));
        }
        assert!(tally.is_due());
        for tick in 1_000..1_100 {
            tally.look(0.1, &at(PlayerActivity::Helicopter, 40.0, tick));
            tally.look(0.1, &at(PlayerActivity::OnBus, 9.0, tick));
        }
        let told = tally.keep(&mut deeds);
        assert!((5_000..=5_010).contains(&deeds.on_road_m), "{deeds:?}");
        assert!((399..=400).contains(&deeds.in_air_m), "{deeds:?}");
        assert_eq!((deeds.on_foot_m, deeds.on_water_m), (0, 0));
        assert_eq!(deeds.fastest_km_h, 180);
        assert_eq!((deeds.highest_m, deeds.ways.len()), (320, 2));
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(tally.keep(&mut deeds).is_empty() && !tally.is_due());
        assert_eq!(deeds.reached(), 3, "two of speed and one of height");
    }

    #[test]
    fn pay_counts_and_going_back_to_a_game_or_watching_does_not() {
        let (mut tally, mut deeds) = (Tally::default(), Deeds::default());
        let mut status = at(PlayerActivity::OnFoot, 0.0, 10);
        let mut look = |status: &PlayerStatus| tally.look(0.1, status);
        status.money_cents = 20_000;
        status.scenario_step = (3, 3);
        look(&status);
        (status.tick, status.money_cents, status.scenario_step) = (11, 21_500, (0, 3));
        look(&status);
        (status.tick, status.money_cents) = (12, 21_000);
        look(&status);
        (status.tick, status.money_cents) = (4, 90_000);
        look(&status);
        (status.tick, status.money_cents) = (5, 99_000);
        status.watches = "Ana".to_owned();
        look(&status);
        let told = tally.keep(&mut deeds);
        assert_eq!((deeds.earned_cents, deeds.challenges), (1_500, 1));
        assert_eq!(told, ["Finish a challenge"]);
    }

    #[test]
    fn deeds_come_back_from_their_text() {
        let mut deeds = Deeds {
            ways: ["driving", "surfing"].map(str::to_owned).into(),
            ..Deeds::default()
        };
        for (number, to) in deeds.numbers().into_iter().enumerate() {
            *to = number as u64 * 7_000;
        }
        let mut text = String::new();
        deeds.write(&mut text);
        let mut again = Deeds::default();
        for line in text.lines() {
            let (name, value) = line.split_once(' ').unwrap();
            assert!(again.read(name, value), "{line}");
        }
        assert_eq!(again, deeds);
        assert!(!again.read("text_percent", "100"));
        assert!(again.read("done_on_foot_m", "many") && again == deeds);
    }

    #[test]
    fn a_goal_goes_on_to_its_next_step() {
        let mut deeds = Deeds {
            on_foot_m: 2_500,
            ..Deeds::default()
        };
        assert_eq!(deeds.goals()[0], "Go 5 km on foot: 50%");
        deeds.on_foot_m = 21_000;
        assert_eq!(deeds.goals()[0], "Go 42 km on foot: 50%");
        deeds.on_foot_m = 400_000;
        assert_eq!(deeds.goals()[0], "Go 200 km on foot: done");
        assert_eq!(deeds.reached(), 3);
        for goal in &GOALS {
            assert!(goal.steps.is_sorted());
        }
    }
}
