//! Following a player through a scenario.

mod escort;
mod tasks;

use crate::timing::minutes;
use crate::{
    Effect, Goal, Leaves, Need, Next, Outcome, Past, PropKind, Scenario, Subject, Talk, Way, Went,
};
use ow_games::StuntKind;
use std::collections::{BTreeMap, BTreeSet};

/// The mean radius of the Earth in metres, for distances between two places.
const EARTH_RADIUS_M: f64 = 6_371_008.8;

/// How long the result of a timed scenario is shown before it can be tried
/// again, in seconds.
const RESULT_FOR_S: f64 = 10.0;

/// How long a player is told why an attempt failed, in seconds.
const FAILURE_FOR_S: f64 = 6.0;

/// Distances from here up are told in kilometres, in metres.
const KILOMETRES_FROM_M: f64 = 1_000.0;

/// How fast somebody who saw a player who follows them thinks no more of it, as a share of how
/// fast they grew suspicious.
const FORGETS_SHARE: f64 = 0.4;
/// How far from where a mission has a player direct the traffic the junction may be that they
/// do it at, in metres.
const JUNCTION_M: f64 = 60.0;

/// The eight compass directions, clockwise from north.
const COMPASS: [&str; 8] = [
    "north",
    "north-east",
    "east",
    "south-east",
    "south",
    "south-west",
    "west",
    "north-west",
];

/// What the player is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Activity {
    /// On foot, on the ground or in a jump.
    #[default]
    OnFoot,
    /// Off the ground without a vehicle: falling from high up, gliding,
    /// under a parachute, on a jetpack or on a rope.
    Airborne,
    /// Afloat.
    Swimming,
    /// At the controls of a vehicle.
    Driving,
}

/// What the player did during one tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Observation {
    /// The length of the tick in seconds.
    pub dt_seconds: f64,
    /// What the player is doing.
    pub activity: Activity,
    /// How far the player moved over the ground, in metres.
    pub moved_m: f64,
    /// How fast the player is moving, in metres per second.
    pub speed_m_s: f64,
    /// True while sprinting.
    pub sprinting: bool,
    /// True on the tick a jump begins.
    pub jumped: bool,
    /// How far the camera turned, in radians.
    pub looked_rad: f64,
    /// Where the player is: latitude in degrees.
    pub latitude_deg: f64,
    /// Where the player is: longitude in degrees.
    pub longitude_deg: f64,
    /// True when the scenario's script says the step in progress is
    /// done. Only a `script` step reads it.
    pub script_done: bool,
    /// A stunt that ended, and how large it was, in metres, or turns for flips.
    pub stunt: Option<(StuntKind, f64)>,
    /// What the player drives, rides, steers or flies, if it is of a kind a scenario puts
    /// out.
    pub vehicle: Option<PropKind>,
}

/// Something the runner has to tell.
#[derive(Debug, Clone, PartialEq)]
pub enum ScenarioEvent {
    /// The step with this index, counted from 0, is done.
    StepDone(usize),
    /// Every step is done. A timed scenario says how it went.
    Finished(Option<Outcome>),
    /// The attempt failed, for the reason given, and the scenario is back
    /// at its first step.
    Failed(String),
    /// A finished timed scenario is back at its first step, to be tried
    /// again.
    Again,
    /// A mission does something to its world.
    Does(Effect),
    /// A mission is over, with this of its endings, counted from 0.
    Ended(usize),
    /// A mission was dropped before it ended.
    Left,
    /// What a mission does from here on was brought about by this one of those who are on it:
    /// 0 for whoever took it on, and the friends from 1 in the order they are told of in
    /// [`Runner::see_friends`].
    By(usize),
}

/// What is known of a member of a mission's cast.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct KnownMember {
    /// Where they are, as a latitude and a longitude in degrees; `None` while
    /// they are not in the world.
    pub at: Option<(f64, f64)>,
    /// Whether they are on their way to somewhere by themselves.
    pub goes: bool,
    /// Whether the player has done them harm since the last checkpoint.
    pub harmed: bool,
    /// Whether they went along with the player and were left behind.
    pub lost: bool,
    /// Whether they have the player or a friend who is on it as well in sight.
    pub sees: bool,
    /// Whether they go along with the player and do not sit in anything with them.
    pub outside: bool,
}

/// A talk as it is held: what is said and can be answered by somebody with their past.
#[derive(Debug, Clone, PartialEq)]
pub struct Spoken<'a> {
    /// Which member of the cast speaks.
    pub member: usize,
    /// The whole of the talk.
    pub talk: &'a Talk,
    /// What is said, a line on the screen each.
    pub says: Vec<&'a str>,
    /// Which of the answers can be given, by their number in the talk.
    pub answers: Vec<usize>,
}

/// What a mission has to know of its world.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Known {
    /// Each member of the cast.
    pub cast: Vec<KnownMember>,
    /// What the player has in money, in cents.
    pub money_cents: i64,
    /// How many of each item that the mission names the player carries.
    pub items: BTreeMap<String, u32>,
}

/// Where a mission goes on from after something went wrong, or another day.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Checkpoint {
    /// The step, counted from 0.
    pub step: usize,
    /// What was noted by then.
    pub marks: BTreeSet<String>,
    /// Which of its things had been picked up.
    pub taken: BTreeSet<usize>,
    /// Which of what comes about once had come about.
    pub come_about: BTreeSet<usize>,
    /// How long it had been on, in seconds.
    pub on_for_s: f64,
    /// Which of the tasks of its step had been done.
    pub tasks: BTreeSet<usize>,
    /// How whole each object was that was not as at the start, from 0 to 1.
    pub objects: BTreeMap<usize, f64>,
    /// The points of each team, where any had been scored.
    pub scores: Vec<i64>,
    /// Who of its cast was after which object.
    pub raids: BTreeMap<usize, usize>,
    /// Who of it was after which other of them.
    pub menaces: BTreeMap<usize, usize>,
    /// Who of those had given up.
    pub routed: BTreeSet<usize>,
    /// How much heart everybody had left who had not all of it, from 0 to 1.
    pub hearts: BTreeMap<usize, f64>,
}

/// What something that came about and how long a mission was on are kept under among the words
/// that were noted. No word of a mission has a colon.
const KEPT_WHEN: &str = "when:";
const KEPT_FOR: &str = "for:";
/// The same for tasks that were done, objects, points, and who was after what.
const KEPT_TASK: &str = "task:";
const KEPT_OBJECT: &str = "object:";
const KEPT_SCORE: &str = "score:";
const KEPT_RAID: &str = "raid:";
const KEPT_MENACE: &str = "menace:";
const KEPT_ROUTED: &str = "routed:";
const KEPT_HEART: &str = "heart:";

/// Two numbers with a colon between them, such as `3:0.5`.
fn pair<T: std::str::FromStr>(words: &str) -> Option<(usize, T)> {
    let (one, other) = words.split_once(':')?;
    Some((one.parse().ok()?, other.parse().ok()?))
}

impl Checkpoint {
    /// What was noted by then in words to keep, with what came about and how long it was on.
    pub fn kept_words(&self) -> Vec<String> {
        let whens = (self.come_about.iter()).map(|when| format!("{KEPT_WHEN}{when}"));
        let on_for = (self.on_for_s > 0.0).then(|| format!("{KEPT_FOR}{:.1}", self.on_for_s));
        let tasks = self.tasks.iter().map(|it| format!("{KEPT_TASK}{it}"));
        let objects = self.objects.iter();
        let objects = objects.map(|(it, whole)| format!("{KEPT_OBJECT}{it}:{whole:.3}"));
        let scores = self.scores.iter().enumerate();
        let scores = scores.map(|(team, points)| format!("{KEPT_SCORE}{team}:{points}"));
        let raids = self.raids.iter();
        let raids = raids.map(|(who, object)| format!("{KEPT_RAID}{who}:{object}"));
        let menaces = self.menaces.iter();
        let menaces = menaces.map(|(who, whom)| format!("{KEPT_MENACE}{who}:{whom}"));
        let hearts = self.hearts.iter();
        let hearts = hearts.map(|(who, heart)| format!("{KEPT_HEART}{who}:{heart:.3}"));
        let routed = self.routed.iter().map(|who| format!("{KEPT_ROUTED}{who}"));
        (self.marks.iter().cloned())
            .chain(whens)
            .chain(on_for)
            .chain(tasks)
            .chain(objects)
            .chain(scores)
            .chain(raids)
            .chain(menaces)
            .chain(routed)
            .chain(hearts)
            .collect()
    }

    /// The checkpoint at a step of which these words and these things were kept.
    pub fn from_kept(step: usize, words: Vec<String>, taken: BTreeSet<usize>) -> Self {
        let mut checkpoint = Self {
            step,
            taken,
            ..Self::default()
        };
        for word in words {
            if let Some(when) = word.strip_prefix(KEPT_WHEN) {
                checkpoint.come_about.extend(when.parse::<usize>());
            } else if let Some(on_for) = word.strip_prefix(KEPT_FOR) {
                let on_for_s = on_for.parse().ok().filter(|s: &f64| s.is_finite());
                checkpoint.on_for_s = on_for_s.unwrap_or(0.0).max(0.0);
            } else if let Some(task) = word.strip_prefix(KEPT_TASK) {
                checkpoint.tasks.extend(task.parse::<usize>());
            } else if let Some(object) = word.strip_prefix(KEPT_OBJECT) {
                let whole = pair::<f64>(object).filter(|(_, it)| it.is_finite());
                checkpoint.objects.extend(whole);
            } else if let Some(score) = word.strip_prefix(KEPT_SCORE) {
                // They are kept in the order of the teams.
                checkpoint
                    .scores
                    .extend(pair::<i64>(score).map(|(_, points)| points));
            } else if let Some(raid) = word.strip_prefix(KEPT_RAID) {
                checkpoint.raids.extend(pair::<usize>(raid));
            } else if let Some(menace) = word.strip_prefix(KEPT_MENACE) {
                checkpoint.menaces.extend(pair::<usize>(menace));
            } else if let Some(heart) = word.strip_prefix(KEPT_HEART) {
                let heart = pair::<f64>(heart).filter(|(_, it)| it.is_finite());
                checkpoint.hearts.extend(heart);
            } else if let Some(who) = word.strip_prefix(KEPT_ROUTED) {
                checkpoint.routed.extend(who.parse::<usize>());
            } else {
                checkpoint.marks.insert(word);
            }
        }
        checkpoint
    }
}

/// A scenario in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct Runner {
    scenario: Scenario,
    step: usize,
    progress: f64,
    /// How many of those who are on it were in or on a vehicle a tick ago.
    aboard: usize,
    /// How long this attempt has taken, in seconds, once its first step is
    /// done.
    clock_s: f64,
    /// How the last attempt went, while it is shown.
    outcome: Option<Outcome>,
    /// How long the last thing that ended an attempt has been shown, in
    /// seconds.
    ended_for_s: f64,
    /// Why the last attempt failed, while the player is told.
    failure: Option<String>,
    /// Whether the player still stands at the start line, where they finished the last
    /// attempt: the next begins when they come back to it.
    lingers: bool,
    /// How far each of the other ways on from the step in progress is done.
    ways: Vec<f64>,
    /// What the mission has noted, and which of its things were picked up.
    marks: BTreeSet<String>,
    taken: BTreeSet<usize>,
    /// What came of earlier missions.
    past: Past,
    checkpoint: Checkpoint,
    /// How far each thing that comes about once is done, and which have come about.
    whens: Vec<f64>,
    come_about: BTreeSet<usize>,
    /// What was done before the stage a mission was taken up at, if that is not its first.
    caught_up: Vec<Effect>,
    /// How the mission ended, once it has.
    ending: Option<usize>,
    known: Known,
    /// What friends who are on it as well were seen to do last.
    friends: Vec<Observation>,
    /// The team of the player and then of each friend, by its number.
    sides: Vec<usize>,
    /// How far each of the tasks of the step in progress is done, and which are.
    tasks: Vec<f64>,
    tasks_done: BTreeSet<usize>,
    /// Which task the player and then each friend is told of.
    given: Vec<Option<usize>>,
    /// How whole each of the mission's objects is, from 0 to 1.
    objects: Vec<f64>,
    scores: Vec<i64>,
    raids: BTreeMap<usize, usize>,
    /// Who of the cast is after which other of them, and who has given up.
    menaces: BTreeMap<usize, usize>,
    routed: BTreeSet<usize>,
    /// How much heart everybody has left who has not all of it.
    hearts: BTreeMap<usize, f64>,
    /// What was done since the last tick that only the world can tell.
    deeds: tasks::Deeds,
}

/// The distance over the ground between two places, each a latitude and a
/// longitude in degrees, in metres.
pub fn distance_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (lat_a, lat_b) = (a.0.to_radians(), b.0.to_radians());
    let d_lat = lat_b - lat_a;
    let d_lon = (b.1 - a.1).to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat_a.cos() * lat_b.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// Which way one place lies from another, in compass words. Both are a
/// latitude and a longitude in degrees.
fn direction(from: (f64, f64), to: (f64, f64)) -> &'static str {
    let north = to.0 - from.0;
    let east = (to.1 - from.1) * from.0.to_radians().cos();
    let turns = east.atan2(north) / std::f64::consts::TAU;
    let index = (turns * COMPASS.len() as f64).round() as i64;
    COMPASS[index.rem_euclid(COMPASS.len() as i64) as usize]
}

/// A distance in words, coarse enough to read at a glance.
fn far(metres: f64) -> String {
    if metres >= KILOMETRES_FROM_M {
        format!("{:.1} km", metres / 1_000.0)
    } else if metres >= 100.0 {
        format!("{:.0} m", (metres / 10.0).round() * 10.0)
    } else {
        format!("{metres:.0} m")
    }
}

impl Runner {
    /// Starts a scenario at its first step, or a mission at the one it says it is taken up at.
    pub fn new(scenario: Scenario) -> Self {
        let taken_up = scenario.plot.taken_up;
        let past = Past::supposing(&scenario.plot.supposing);
        let mut runner = Self {
            scenario,
            step: 0,
            progress: 0.0,
            aboard: 0,
            clock_s: 0.0,
            outcome: None,
            ended_for_s: 0.0,
            failure: None,
            lingers: false,
            ways: Vec::new(),
            marks: BTreeSet::new(),
            taken: BTreeSet::new(),
            past,
            checkpoint: Checkpoint::default(),
            ending: None,
            known: Known::default(),
            friends: Vec::new(),
            whens: Vec::new(),
            come_about: BTreeSet::new(),
            caught_up: Vec::new(),
            sides: Vec::new(),
            tasks: Vec::new(),
            tasks_done: BTreeSet::new(),
            given: Vec::new(),
            objects: Vec::new(),
            scores: Vec::new(),
            raids: BTreeMap::new(),
            menaces: BTreeMap::new(),
            routed: BTreeSet::new(),
            hearts: BTreeMap::new(),
            deeds: tasks::Deeds::default(),
        };
        runner.objects = runner.objects_at(&Checkpoint::default());
        if let Some(step) = taken_up {
            runner.catch_up(step);
        }
        runner
    }

    /// Puts a mission at a step as if everything on the shortest way there had been done.
    fn catch_up(&mut self, step: usize) {
        let Some(route) = self.scenario.route_to(step) else {
            return;
        };
        for (step, leaves) in &route {
            let Some(step) = self.scenario.steps.get(*step) else {
                continue;
            };
            match leaves {
                Leaves::Done => {
                    let tasks = step.tasks.iter().map(|task| task.goal);
                    for goal in std::iter::once(step.goal).chain(tasks) {
                        match goal {
                            Goal::Take(thing) => {
                                self.taken.insert(thing);
                            }
                            Goal::Repair(object) => {
                                if let Some(whole) = self.objects.get_mut(object) {
                                    *whole = 1.0;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Leaves::When(when) => {
                    self.come_about.insert(*when);
                }
                _ => {}
            }
        }
        self.caught_up = self.scenario.done_on(&route);
        for effect in self.caught_up.clone() {
            self.note(&effect, 0);
        }
        let checkpoint = Checkpoint { step, ..self.now() };
        self.go_on_from(checkpoint);
    }

    /// Tells the runner what the player has been through before, for the mission to ask about.
    pub fn remember(&mut self, past: Past) {
        self.past = past.with(Past::supposing(&self.scenario.plot.supposing));
    }

    /// What is to be remembered of the mission once it has ended: how, and what was noted.
    pub fn went(&self) -> Option<Went> {
        let ending = self.scenario.plot.endings.get(self.ending?)?;
        let last = ending.effects.iter().filter_map(|effect| match effect {
            Effect::Mark(word) => Some(word.clone()),
            _ => None,
        });
        Some(Went {
            ending: ending.id.clone(),
            notes: self.marks.iter().cloned().chain(last).collect(),
        })
    }

    /// What had been done before the stage the mission was taken up at, for its world to be as
    /// it is then. Empty for one that was taken up at its beginning.
    pub fn caught_up(&self) -> &[Effect] {
        &self.caught_up
    }

    /// Takes up a mission at a checkpoint. One that is not in it is taken for
    /// its beginning.
    pub fn go_on_from(&mut self, checkpoint: Checkpoint) {
        let is_there = checkpoint.step < self.scenario.steps.len();
        self.checkpoint = if is_there {
            checkpoint
        } else {
            Checkpoint::default()
        };
        self.back_to_checkpoint();
        self.failure = None;
    }

    /// How the mission stands now, as something to go on from.
    pub fn now(&self) -> Checkpoint {
        Checkpoint {
            step: self.step,
            marks: self.marks.clone(),
            taken: self.taken.clone(),
            come_about: self.come_about.clone(),
            on_for_s: self.clock_s,
            tasks: self.tasks_done.clone(),
            objects: self.changed_objects(),
            scores: self.scores.clone(),
            raids: self.raids.clone(),
            menaces: self.menaces.clone(),
            routed: self.routed.clone(),
            hearts: self.hearts.clone(),
        }
    }

    /// Where the mission goes on from after something went wrong.
    pub fn checkpoint(&self) -> &Checkpoint {
        &self.checkpoint
    }

    /// Whether this of the mission's things has been picked up, and whether
    /// the step in progress is about it.
    pub fn thing(&self, thing: usize) -> (bool, bool) {
        let is_asked = self.asks(Goal::Take(thing));
        (self.taken.contains(&thing), is_asked)
    }

    /// One of those who are on the mission picks up this of its things: 0 for whoever took it
    /// on, and their friends from 1.
    pub fn pick_up(&mut self, thing: usize, by: usize) {
        self.taken.insert(thing);
        self.deeds.took.insert(thing, by);
    }

    /// Tells the runner how the mission's world stands.
    pub fn know(&mut self, known: Known) {
        self.known = known;
    }

    /// Tells the runner what friends who are on the mission as well do. Where one of them
    /// comes to a place, gets into a vehicle or is near somebody, it counts for all. How far
    /// or how long somebody goes is counted for the player alone.
    ///
    /// `sides` has the team of the player and then of each friend, by its number.
    pub fn see_friends(&mut self, friends: Vec<Observation>, sides: Vec<usize>) {
        self.friends = friends;
        self.sides = sides;
    }

    /// Those on the mission are counted anew, for one of them has come or gone: `was` has, for
    /// the player and then for each friend, the number they had before, if they had one. Each
    /// goes on with the task that was theirs.
    pub fn count_anew(&mut self, was: &[Option<usize>]) {
        let before = std::mem::take(&mut self.given);
        let theirs = was.iter().map(|was| before.get((*was)?).copied().flatten());
        self.given = theirs.collect();
    }

    /// Whether what an answer asks for is there.
    fn has(&self, need: &Need, known: &Known) -> bool {
        match need {
            Need::Money(cents) => known.money_cents >= *cents,
            Need::Item(item, count) => known.items.get(item).is_some_and(|has| has >= count),
            Need::Mark(word) => self.marks.contains(word),
            Need::NoMark(word) => !self.marks.contains(word),
            Need::Done(fact) => self.past.holds(fact),
            Need::NotDone(fact) => !self.past.holds(fact),
        }
    }

    /// The talk the step in progress asks for.
    pub fn talk(&self) -> Option<Spoken<'_>> {
        self.talk_with(&self.known)
    }

    /// The same for somebody who has what `known` says: friends on one mission can each
    /// pay for what they have the money for.
    pub fn talk_with(&self, known: &Known) -> Option<Spoken<'_>> {
        let step = self.scenario.steps.get(self.step)?;
        let Goal::Talk(member) = step.goal else {
            return None;
        };
        let talk = step.talk.as_ref()?;
        let has = |needs: &[Need]| needs.iter().all(|need| self.has(need, known));
        let said = talk.says.iter().filter(|line| has(&line.needs));
        let open = (talk.answers.iter().enumerate()).filter(|(_, answer)| has(&answer.needs));
        Some(Spoken {
            member,
            talk,
            says: said.map(|line| line.text.as_str()).collect(),
            answers: open.map(|(index, _)| index).collect(),
        })
    }

    /// The player gives this answer, by its number in the talk. Nothing
    /// happens if it cannot be given.
    pub fn answer(&mut self, answer: usize) -> Vec<ScenarioEvent> {
        let Some(Spoken { talk, answers, .. }) = self.talk() else {
            return Vec::new();
        };
        let given = talk.answers.get(answer);
        let Some(given) = given.filter(|_| answers.contains(&answer)) else {
            return Vec::new();
        };
        let (next, effects) = (given.next, given.effects.clone());
        self.failure = None;
        self.go_on(next, effects, 0)
    }

    /// Leaves the step in progress of a mission for another.
    /// `by` is who brought that about, for the points.
    fn go_on(&mut self, next: Option<Next>, effects: Vec<Effect>, by: usize) -> Vec<ScenarioEvent> {
        let mut events = vec![ScenarioEvent::StepDone(self.step)];
        let had_tasks = self.tasks_needed() > 0;
        let mut is_kept = !effects.is_empty() || had_tasks;
        for effect in &effects {
            self.note(effect, by);
        }
        events.extend(effects.into_iter().map(ScenarioEvent::Does));
        self.progress = 0.0;
        self.ways.clear();
        self.forget_tasks();
        match next.unwrap_or(Next::Step(self.step + 1)) {
            Next::Step(step) => {
                self.step = step;
                let steps = &self.scenario.steps;
                is_kept |= steps.get(step).is_some_and(|step| step.stage.is_some());
                if is_kept {
                    self.checkpoint = self.now();
                }
            }
            Next::End(ending) => {
                self.step = self.scenario.steps.len();
                self.ending = Some(ending);
                self.failure = None;
                let effects = self.scenario.plot.endings.get(ending);
                let effects = effects.map(|ending| ending.effects.clone());
                events.extend(effects.into_iter().flatten().map(ScenarioEvent::Does));
                events.push(ScenarioEvent::Ended(ending));
            }
            Next::Fail(failure) => {
                let reason = self.scenario.plot.failures.get(failure);
                let reason = reason.map(|failure| failure.text.clone());
                events.extend(self.fail(&reason.unwrap_or_default()));
            }
            Next::Leave => events.push(ScenarioEvent::Left),
        }
        events
    }

    fn back_to_checkpoint(&mut self) {
        self.step = self.checkpoint.step;
        self.marks.clone_from(&self.checkpoint.marks);
        self.taken.clone_from(&self.checkpoint.taken);
        self.come_about.clone_from(&self.checkpoint.come_about);
        self.clock_s = self.checkpoint.on_for_s;
        self.whens.clear();
        self.progress = 0.0;
        self.ways.clear();
        self.forget_tasks();
        self.tasks_done.clone_from(&self.checkpoint.tasks);
        self.objects = self.objects_at(&self.checkpoint);
        self.scores.clone_from(&self.checkpoint.scores);
        self.raids.clone_from(&self.checkpoint.raids);
        self.menaces.clone_from(&self.checkpoint.menaces);
        self.routed.clone_from(&self.checkpoint.routed);
        self.hearts = Self::hearts_at(&self.checkpoint);
        self.ending = None;
        self.ended_for_s = 0.0;
        for member in &mut self.known.cast {
            (member.harmed, member.lost, member.sees) = (false, false, false);
        }
    }

    /// Where the step in progress puts a marker for everybody to see: its
    /// place, or whoever it is about, also while they are on their way, as
    /// nobody could tell them from others in the street. What is to be found
    /// has none.
    pub fn marker(&self) -> Option<(f64, f64)> {
        self.marker_for(0)
    }

    /// The same for one of those who are on a mission: 0 for whoever took it on, and their
    /// friends from 1. Each is shown the way to their own task.
    pub fn marker_for(&self, who: usize) -> Option<(f64, f64)> {
        let is_sought = matches!(self.goal_for(who)?, Goal::Take(_));
        let (latitude_deg, longitude_deg, _) = self.target_for(who).filter(|_| !is_sought)?;
        Some((latitude_deg, longitude_deg))
    }

    /// Puts the scenario at a step, counted from 0, so much of it done and
    /// so many seconds into the attempt. A step past the last finishes it.
    pub fn resume(&mut self, step: Option<usize>, progress: f64, clock_s: f64) {
        self.step = step.unwrap_or(self.scenario.steps.len());
        self.progress = progress;
        self.clock_s = clock_s;
        self.failure = None;
        self.lingers = false;
        self.ended_for_s = 0.0;
        self.outcome = if self.is_finished() {
            self.finish()
        } else {
            None
        };
    }

    /// How far into the step in progress the player is, in the unit of its
    /// goal: metres, seconds, radians or times.
    pub fn step_progress(&self) -> f64 {
        self.progress
    }

    /// How long this attempt has taken, in seconds: zero before the first step is done. Of a
    /// mission, how long it has been on. Always zero in any other scenario that is not timed.
    pub fn clock_s(&self) -> f64 {
        self.clock_s
    }

    /// How the last attempt at a timed scenario went, while it is shown.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Where the step in progress asks the player to go: a latitude and a
    /// longitude in degrees, and how near counts, in metres.
    pub fn target(&self) -> Option<(f64, f64, f64)> {
        self.target_for(0)
    }

    /// The same for one of those who are on a mission, as [`Self::marker_for`] counts them.
    pub fn target_for(&self, who: usize) -> Option<(f64, f64, f64)> {
        self.target_of(self.goal_for(who)?)
    }

    /// Where a goal asks somebody to go.
    fn target_of(&self, goal: Goal) -> Option<(f64, f64, f64)> {
        let plot = &self.scenario.plot;
        let object_at = |object: usize| {
            let object = plot.objects.get(object)?;
            Some((object.latitude_deg, object.longitude_deg, 0.0))
        };
        let step = self.scenario.steps.get(self.step);
        let talk = step.and_then(|step| step.talk.as_ref());
        match goal {
            // Whoever rings up is nowhere to go to.
            Goal::Talk(_) if talk.is_some_and(|talk| talk.by_phone) => None,
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                within_m,
                ..
            } => Some((latitude_deg, longitude_deg, within_m)),
            Goal::Arrive {
                member,
                latitude_deg,
                longitude_deg,
                within_m,
            }
            | Goal::Escort {
                member,
                latitude_deg,
                longitude_deg,
                within_m,
            } => match self.known.cast.get(member) {
                // Where they go is for the player to find out.
                Some(KnownMember {
                    at: Some((latitude_deg, longitude_deg)),
                    goes: true,
                    ..
                }) => Some((*latitude_deg, *longitude_deg, 0.0)),
                _ => Some((latitude_deg, longitude_deg, within_m)),
            },
            Goal::Photo(Subject::Sight(sight)) => {
                let sight = plot.sights.get(sight)?;
                Some((sight.latitude_deg, sight.longitude_deg, 0.0))
            }
            Goal::Photo(Subject::Object(object))
            | Goal::Repair(object)
            | Goal::Defend { object, .. } => object_at(object),
            Goal::Direct {
                latitude_deg,
                longitude_deg,
                ..
            } => Some((latitude_deg, longitude_deg, 0.0)),
            Goal::Talk(member)
            | Goal::Near { member, .. }
            | Goal::Photo(Subject::Member(member)) => {
                let known = self.known.cast.get(member).and_then(|known| known.at);
                let (latitude_deg, longitude_deg) = known.or_else(|| {
                    let member = self.scenario.plot.cast.get(member)?;
                    Some((member.latitude_deg, member.longitude_deg))
                })?;
                Some((latitude_deg, longitude_deg, 0.0))
            }
            _ => None,
        }
    }

    /// Whether a latitude and longitude in degrees are where the step in progress asks the
    /// player to go.
    fn is_at_target(&self, here: (f64, f64)) -> bool {
        self.target()
            .is_some_and(|(latitude_deg, longitude_deg, within_m)| {
                distance_m(here, (latitude_deg, longitude_deg)) <= within_m
            })
    }

    /// Ends the attempt as a failure: the scenario is back at its first
    /// step, and the player is told why for a while. Nothing happens to a
    /// scenario that is finished or has no steps.
    pub fn fail(&mut self, reason: &str) -> Option<ScenarioEvent> {
        self.current_step()?;
        if self.scenario.is_mission() {
            self.back_to_checkpoint();
        } else {
            self.rewind();
        }
        self.failure = Some(reason.to_owned());
        Some(ScenarioEvent::Failed(reason.to_owned()))
    }

    fn rewind(&mut self) {
        self.step = 0;
        self.progress = 0.0;
        self.clock_s = 0.0;
        self.outcome = None;
        self.failure = None;
        self.lingers = false;
        self.ended_for_s = 0.0;
    }

    /// How the attempt that has just been finished went, if it was timed.
    fn finish(&self) -> Option<Outcome> {
        let timing = self.scenario.timing;
        timing.is_timed().then(|| Outcome {
            seconds: self.clock_s,
            medal: timing.earned(self.clock_s),
        })
    }

    /// What to tell a player who stands at a latitude and longitude in
    /// degrees: the step's text, how far off and which way its place is,
    /// and the clock.
    pub fn told(&self, latitude_deg: f64, longitude_deg: f64) -> String {
        self.told_to(0, latitude_deg, longitude_deg)
    }

    /// The same for one of those who are on a mission, as [`Self::marker_for`] counts them.
    pub fn told_to(&self, who: usize, latitude_deg: f64, longitude_deg: f64) -> String {
        let here = (latitude_deg, longitude_deg);
        if let Some(outcome) = self.outcome {
            let medal = outcome
                .medal
                .map_or("Finished".to_owned(), |medal| match medal.word() {
                    "gold" => "Gold".to_owned(),
                    "silver" => "Silver".to_owned(),
                    _ => "Bronze".to_owned(),
                });
            return format!("{medal}! {:.1} seconds.", outcome.seconds);
        }
        let Some(step) = self.scenario.steps.get(self.step) else {
            let ending = self
                .ending
                .and_then(|at| self.scenario.plot.endings.get(at));
            return ending.map_or(String::new(), |ending| ending.text.clone());
        };
        let mut told = String::new();
        if let Some(reason) = &self.failure {
            told.push_str(reason);
            told.push(' ');
        }
        if self.lingers && self.is_at_target(here) {
            told.push_str("Step away from the start line to go again.");
            return told;
        }
        told.push_str(&step.text);
        if let Some(task) = self.task_words(who) {
            told.push(' ');
            told.push_str(&task);
        }
        if let Some((latitude_deg, longitude_deg, _)) = self.target_for(who) {
            let there = (latitude_deg, longitude_deg);
            told.push_str(&format!(
                " ({} {})",
                far(distance_m(here, there)),
                direction(here, there)
            ));
        }
        if self.scenario.timing.is_timed() && self.step > 0 {
            let of = self
                .scenario
                .timing
                .limit_s
                .map_or(String::new(), |limit| format!(" of {}", minutes(limit)));
            told.push_str(&format!("  {}{of}", minutes(self.clock_s)));
        }
        if let Some(left_s) = self.left_s() {
            told.push_str(&format!("  {} left", minutes(left_s.ceil())));
        }
        told.push_str(&self.standing_words(who));
        told
    }

    /// How long it takes until the step in progress goes another way because of the time alone,
    /// in seconds. `None` where there is no hurry.
    pub fn left_s(&self) -> Option<f64> {
        let step = self.scenario.steps.get(self.step)?;
        let done = self.ways.iter().copied().chain(std::iter::repeat(0.0));
        let waits = step.ways.iter().zip(done);
        waits
            .filter(|(way, _)| self.is_way(way))
            .filter_map(|(way, done_s)| match way.goal {
                Goal::Wait(s) => Some((s - done_s).max(0.0)),
                _ => None,
            })
            .min_by(f64::total_cmp)
    }

    /// The scenario being run.
    pub fn scenario(&self) -> &Scenario {
        &self.scenario
    }

    /// The index of the step in progress, or `None` when all are done (or
    /// there were none, as in free play).
    pub fn current_step(&self) -> Option<usize> {
        (self.step < self.scenario.steps.len()).then_some(self.step)
    }

    /// The text of the step in progress.
    pub fn text(&self) -> Option<&str> {
        self.scenario
            .steps
            .get(self.step)
            .map(|step| step.text.as_str())
    }

    /// The script function that decides the step in progress, when it
    /// is a `script` step.
    pub fn script_function(&self) -> Option<&str> {
        self.scenario
            .steps
            .get(self.step)
            .filter(|step| step.goal == Goal::Script)
            .map(|step| step.function.as_str())
    }

    /// True when the scenario had steps and all are done.
    pub fn is_finished(&self) -> bool {
        !self.scenario.steps.is_empty() && self.step >= self.scenario.steps.len()
    }

    /// How much of the step in progress is done, 0 to 1.
    pub fn progress(&self) -> f64 {
        let Some(step) = self.scenario.steps.get(self.step) else {
            return if self.is_finished() { 1.0 } else { 0.0 };
        };
        let needed = match step.goal {
            Goal::Travel(m) | Goal::Swim(m) | Goal::Drive(m) | Goal::Ride(_, m) => m,
            Goal::Sprint(s) | Goal::Wait(s) => s,
            Goal::Jump(n) => n,
            Goal::Look(rad) => rad,
            Goal::Speed(m_s) => m_s,
            Goal::Near { for_s, .. } => for_s,
            Goal::Have(count) => count,
            Goal::Defend { for_s, .. } | Goal::Seen { for_s, .. } => for_s,
            Goal::Direct { cars, .. } => cars,
            Goal::Score(points) => points,
            Goal::Tasks(_) => return self.tasks_share(),
            Goal::Enter
            | Goal::Try
            | Goal::Exit
            | Goal::Reach { .. }
            | Goal::Script
            | Goal::Stunt(..)
            | Goal::Talk(_)
            | Goal::Arrive { .. }
            | Goal::Escort { .. }
            | Goal::Disheartened(_)
            | Goal::Far { .. }
            | Goal::Harm(_)
            | Goal::Photo(_)
            | Goal::Repair(_)
            | Goal::Ruined(_)
            | Goal::Leads(_)
            | Goal::Take(_) => 1.0,
        };
        (self.progress / needed.max(f64::EPSILON)).clamp(0.0, 1.0)
    }

    /// Takes in one tick of what the player did.
    pub fn observe(&mut self, seen: &Observation) -> Vec<ScenarioEvent> {
        let events = self.take_in(seen);
        self.deeds = tasks::Deeds::default();
        events
    }

    fn take_in(&mut self, seen: &Observation) -> Vec<ScenarioEvent> {
        let mut events = Vec::new();
        let was = self.aboard;
        self.aboard = self.count_aboard(seen);
        let dt = seen.dt_seconds.max(0.0);
        self.ended_for_s += dt;
        if self.failure.is_some() && self.ended_for_s >= FAILURE_FOR_S {
            self.failure = None;
        }
        if self.outcome.is_some() && self.ended_for_s >= RESULT_FOR_S {
            self.rewind();
            let here = (seen.latitude_deg, seen.longitude_deg);
            self.lingers = self.is_at_target(here);
            events.push(ScenarioEvent::Again);
            return events;
        }
        let timing = self.scenario.timing;
        if timing.is_timed() && self.step > 0 && self.current_step().is_some() {
            self.clock_s += dt;
            if timing.limit_s.is_some_and(|limit| self.clock_s > limit) {
                events.extend(self.fail("Out of time. Try again."));
                return events;
            }
        }
        if self.scenario.is_mission() && self.current_step().is_some() {
            self.clock_s += dt;
            events.extend(self.bring_about((seen, was)));
            if self.current_step().is_none() || self.failure.is_some() && !events.is_empty() {
                return events;
            }
        }
        let Some(step) = self.scenario.steps.get(self.step) else {
            return events;
        };
        if let Goal::Reach { .. } = step.goal {
            self.lingers &= self.is_at_target((seen.latitude_deg, seen.longitude_deg));
        }
        events.extend(self.do_tasks((seen, was)));
        let Some(step) = self.scenario.steps.get(self.step) else {
            return events;
        };
        let mut progress = self.progress;
        let done =
            self.is_done((step.goal, &step.function), &mut progress, (seen, was)) && !self.lingers;
        // Whoever got out on the way, or swam the last of it, need not get in again for that.
        let is_out = step.goal == Goal::Exit && self.step > 0 && self.aboard == 0;
        let done = done || is_out;
        self.progress = progress;
        if self.scenario.is_mission() {
            events.extend(self.observe_mission(done, (seen, was)));
            return events;
        }
        if done {
            events.push(ScenarioEvent::StepDone(self.step));
            self.step += 1;
            self.progress = 0.0;
            if self.step >= self.scenario.steps.len() {
                self.outcome = self.finish();
                self.ended_for_s = 0.0;
                self.failure = None;
                events.push(ScenarioEvent::Finished(self.outcome));
            }
        }
        events
    }

    /// Has what comes about once in a mission, whatever step the player is at, do so.
    fn bring_about(&mut self, seen: (&Observation, usize)) -> Vec<ScenarioEvent> {
        let mut events = Vec::new();
        self.whens.resize(self.scenario.plot.whens.len(), 0.0);
        for index in 0..self.scenario.plot.whens.len() {
            if self.come_about.contains(&index) {
                continue;
            }
            let (Some(when), Some(done)) =
                (self.scenario.plot.whens.get(index), self.whens.get(index))
            else {
                continue;
            };
            let mut done = *done;
            let is_done = match when.goal {
                // By the clock, which goes back with the player when something goes wrong.
                Goal::Wait(seconds) => self.clock_s >= seconds,
                goal => self.is_done((goal, &when.function), &mut done, seen),
            };
            let may = when.needs.iter().all(|need| self.has(need, &self.known));
            let (next, effects) = (when.next, when.effects.clone());
            if let Some(slot) = self.whens.get_mut(index) {
                *slot = done;
            }
            if !is_done || !may {
                continue;
            }
            self.come_about.insert(index);
            match next {
                // The rest waits for the next tick: they may be somewhere else by then.
                Some(next) => {
                    events.extend(self.go_on(Some(next), effects, 0));
                    break;
                }
                None => {
                    for effect in &effects {
                        self.note(effect, 0);
                    }
                    events.extend(effects.into_iter().map(ScenarioEvent::Does));
                }
            }
        }
        events
    }

    /// What becomes of a mission in one tick, `done` saying whether what the
    /// step in progress asks is.
    fn observe_mission(&mut self, done: bool, seen: (&Observation, usize)) -> Vec<ScenarioEvent> {
        let Some(step) = self.scenario.steps.get(self.step) else {
            return Vec::new();
        };
        if done {
            let (next, effects, goal) = (step.next, step.effects.clone(), step.goal);
            let by = self.done_by(goal, seen.0);
            self.is_safe(goal);
            return self.go_on(next, effects, by);
        }
        let mut ways = std::mem::take(&mut self.ways);
        ways.resize(step.ways.len(), 0.0);
        // Every one goes on, even in the tick another is taken.
        let mut taken = None;
        for (way, progress) in step.ways.iter().zip(&mut ways) {
            let is_done =
                self.is_way(way) && self.is_done((way.goal, &way.function), progress, seen);
            if is_done && taken.is_none() {
                taken = Some((way.next, way.effects.clone(), way.goal));
            }
        }
        if let Some((next, effects, goal)) = taken {
            let by = self.done_by(goal, seen.0);
            return self.go_on(Some(next), effects, by);
        }
        // Nobody goes on with a player who harms them or leaves them behind,
        // unless the step says what comes of it.
        let reason = self
            .known
            .cast
            .iter()
            .zip(&self.scenario.plot.cast)
            .find_map(|(known, member)| match (known.harmed, known.lost) {
                (true, _) => Some(format!("You hurt {}.", member.name)),
                (_, true) => Some(format!("You left {} behind.", member.name)),
                _ => None,
            });
        let reason = reason
            .or_else(|| self.lost_object())
            .or_else(|| self.lost_heart());
        self.ways = ways;
        reason
            .and_then(|reason| self.fail(&reason))
            .into_iter()
            .collect()
    }

    /// How many of those who are on it are in or on a vehicle.
    fn count_aboard(&self, seen: &Observation) -> usize {
        let all = std::iter::once(seen).chain(&self.friends);
        all.filter(|one| one.activity == Activity::Driving).count()
    }

    /// Whether another way on from a step is there after what was noted.
    fn is_way(&self, way: &Way) -> bool {
        way.needs.iter().all(|need| self.has(need, &self.known))
    }

    /// Whether a goal is reached, adding what was done this tick to how far
    /// it was: metres, seconds, radians or times.
    fn is_done(
        &self,
        (goal, item): (Goal, &str),
        progress: &mut f64,
        (seen, was): (&Observation, usize),
    ) -> bool {
        let dt = seen.dt_seconds.max(0.0);
        let moved = seen.moved_m.max(0.0);
        let member = |member: usize| self.known.cast.get(member).copied().unwrap_or_default();
        let all = || std::iter::once(seen).chain(&self.friends);
        // From whoever is nearest.
        let from_m = |who: usize| {
            let at = member(who).at?;
            all()
                .map(|one| distance_m((one.latitude_deg, one.longitude_deg), at))
                .min_by(f64::total_cmp)
        };
        let mut counts = |is_so: bool, by: f64, needed: f64| {
            if is_so {
                *progress += by;
            }
            *progress >= needed
        };
        match goal {
            Goal::Travel(m) => counts(
                matches!(seen.activity, Activity::OnFoot | Activity::Airborne),
                moved,
                m,
            ),
            Goal::Swim(m) => counts(seen.activity == Activity::Swimming, moved, m),
            Goal::Drive(m) => counts(seen.activity == Activity::Driving, moved, m),
            Goal::Ride(kind, m) => counts(seen.vehicle == Some(kind), moved, m),
            Goal::Try => self.deeds.tried.contains(item),
            Goal::Sprint(s) => counts(seen.sprinting, dt, s),
            Goal::Wait(s) => counts(true, dt, s),
            Goal::Jump(n) => counts(seen.jumped, 1.0, n),
            Goal::Look(rad) => counts(true, seen.looked_rad.abs(), rad),
            Goal::Speed(m_s) => {
                for one in all().filter(|one| one.activity == Activity::Driving) {
                    *progress = progress.max(one.speed_m_s);
                }
                *progress >= m_s
            }
            Goal::Stunt(kind, amount) => all()
                .filter_map(|one| one.stunt)
                .any(|(did, how_much)| did == kind && how_much >= amount),
            Goal::Script => seen.script_done,
            // Nobody drives off before whoever comes along has sat down.
            Goal::Enter => {
                let all_in = self.known.cast.iter().all(|member| !member.outside);
                all().any(|one| one.activity == Activity::Driving) && all_in
            }
            // Whichever of them it is.
            Goal::Exit => self.count_aboard(seen) < was,
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                within_m,
                on_foot,
            } => {
                let is_there = |one: &Observation| {
                    let at = (one.latitude_deg, one.longitude_deg);
                    (!on_foot || one.activity == Activity::OnFoot)
                        && distance_m(at, (latitude_deg, longitude_deg)) <= within_m
                };
                all().any(is_there)
            }
            // It is done by an answer.
            Goal::Talk(_) => false,
            Goal::Arrive {
                member: who,
                latitude_deg,
                longitude_deg,
                within_m,
            } => (member(who).at)
                .is_some_and(|at| distance_m(at, (latitude_deg, longitude_deg)) <= within_m),
            Goal::Escort {
                member: who,
                latitude_deg,
                longitude_deg,
                within_m,
            } => {
                let is_there = (member(who).at)
                    .is_some_and(|at| distance_m(at, (latitude_deg, longitude_deg)) <= within_m);
                is_there && self.heart(who) > 0.0
            }
            Goal::Disheartened(who) => self.heart(who) <= 0.0,
            Goal::Near {
                member: who,
                within_m,
                for_s,
            } => {
                if from_m(who).is_some_and(|away_m| away_m <= within_m) {
                    *progress += dt;
                } else {
                    *progress = 0.0;
                }
                *progress >= for_s
            }
            Goal::Far {
                member: who,
                beyond_m,
            } => from_m(who).is_some_and(|away_m| away_m > beyond_m),
            Goal::Harm(who) => member(who).harmed,
            Goal::Take(thing) => self.taken.contains(&thing),
            Goal::Seen { member: who, for_s } => {
                // They forget again what they only caught a glimpse of.
                let by = if member(who).sees {
                    dt
                } else {
                    -dt * FORGETS_SHARE
                };
                *progress = (*progress + by).max(0.0);
                *progress >= for_s
            }
            Goal::Photo(subject) => self.deeds.pictured.iter().any(|(it, _)| *it == subject),
            Goal::Repair(object) => {
                *progress = self.whole(object);
                *progress >= 1.0
            }
            Goal::Defend { object, for_s } => {
                let mut after = (self.raids.iter()).filter(|(_, it)| **it == object);
                let is_over = self.raids.values().any(|it| *it == object)
                    && after.all(|(who, _)| self.routed.contains(who));
                let is_whole = self.whole(object) > 0.0;
                if is_whole {
                    *progress += dt;
                }
                is_whole && (*progress >= for_s || is_over)
            }
            Goal::Ruined(object) => self.whole(object) <= 0.0,
            Goal::Direct {
                latitude_deg,
                longitude_deg,
                cars,
            } => {
                let here = (latitude_deg, longitude_deg);
                let through = self.deeds.cars.iter();
                let through = through.filter(|(at, ..)| distance_m(*at, here) <= JUNCTION_M);
                *progress += through.map(|(_, cars, _)| f64::from(*cars)).sum::<f64>();
                *progress >= cars
            }
            Goal::Score(points) => {
                let most = self.scores.iter().max().copied().unwrap_or(0);
                *progress = (most as f64).max(0.0);
                *progress >= points
            }
            Goal::Leads(team) => {
                let points = |team: usize| self.scores.get(team).copied().unwrap_or(0);
                let mut others = (0..self.scenario.plot.teams.len()).filter(|it| *it != team);
                others.all(|other| points(team) > points(other))
            }
            Goal::Tasks(_) => self.tasks_done.len() >= self.tasks_needed(),
            Goal::Have(count) => {
                *progress = f64::from(self.known.items.get(item).copied().unwrap_or(0));
                *progress >= count
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Medal;

    fn tick() -> Observation {
        Observation {
            dt_seconds: 0.5,
            ..Observation::default()
        }
    }

    #[test]
    fn steps_complete_in_order_and_only_for_the_right_activity() {
        let text = "scenario t\nstep travel 3 | Walk.\nstep enter | Get in.\n\
                    step drive 10 | Drive.\nstep speed 36 | Faster.\nstep exit | Get out.\n\
                    step swim 2 | Swim.\nstep jump 2 | Jump.\nstep sprint 1 | Sprint.\n\
                    step look 90 | Look.\nstep wait 1 | Wait.\n";
        let mut runner = Runner::new(Scenario::parse(text).unwrap());
        assert_eq!(runner.text(), Some("Walk."));
        let walk = Observation {
            moved_m: 2.0,
            ..tick()
        };
        // Driving does not count as walking.
        let drive = Observation {
            activity: Activity::Driving,
            moved_m: 6.0,
            speed_m_s: 5.0,
            ..tick()
        };
        assert!(
            runner
                .observe(&Observation {
                    activity: Activity::Swimming,
                    ..walk
                })
                .is_empty()
        );
        assert!(runner.observe(&walk).is_empty());
        assert!((runner.progress() - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(runner.observe(&walk), [ScenarioEvent::StepDone(0)]);
        assert_eq!(runner.observe(&walk), []);
        assert_eq!(runner.observe(&drive), [ScenarioEvent::StepDone(1)]);
        assert_eq!(runner.observe(&drive), []);
        assert_eq!(runner.observe(&drive), [ScenarioEvent::StepDone(2)]);
        assert_eq!(runner.observe(&drive), []);
        let fast = Observation {
            speed_m_s: 11.0,
            ..drive
        };
        assert_eq!(runner.observe(&fast), [ScenarioEvent::StepDone(3)]);
        assert_eq!(runner.observe(&drive), []);
        assert_eq!(runner.observe(&walk), [ScenarioEvent::StepDone(4)]);
        let swim = Observation {
            activity: Activity::Swimming,
            moved_m: 2.5,
            ..tick()
        };
        assert_eq!(runner.observe(&swim), [ScenarioEvent::StepDone(5)]);
        let jump = Observation {
            jumped: true,
            ..tick()
        };
        assert_eq!(runner.observe(&jump), []);
        assert_eq!(runner.observe(&jump), [ScenarioEvent::StepDone(6)]);
        let sprint = Observation {
            sprinting: true,
            ..tick()
        };
        assert_eq!(runner.observe(&sprint), []);
        assert_eq!(runner.observe(&sprint), [ScenarioEvent::StepDone(7)]);
        let look = Observation {
            looked_rad: -1.0,
            ..tick()
        };
        assert_eq!(runner.observe(&look), []);
        assert_eq!(runner.observe(&look), [ScenarioEvent::StepDone(8)]);
        assert_eq!(runner.observe(&tick()), []);
        assert_eq!(
            runner.observe(&tick()),
            [ScenarioEvent::StepDone(9), ScenarioEvent::Finished(None)]
        );
        assert!(runner.is_finished());
        assert_eq!(runner.text(), None);
        assert_eq!(runner.observe(&tick()), []);
    }

    #[test]
    fn reaching_a_place_uses_distance_over_the_ground() {
        let text = "scenario t\nstep reach 34.0100 -118.4960 30 | Go there.\n";
        let mut runner = Runner::new(Scenario::parse(text).unwrap());
        let far = Observation {
            latitude_deg: 34.0110,
            longitude_deg: -118.4960,
            ..tick()
        };
        // 0.001 degrees of latitude is about 111 m.
        assert!(runner.observe(&far).is_empty());
        let near = Observation {
            latitude_deg: 34.0102,
            ..far
        };
        assert_eq!(
            runner.observe(&near),
            [ScenarioEvent::StepDone(0), ScenarioEvent::Finished(None)]
        );
    }

    const DASH: &str = "scenario dash\nlimit 10\nmedal gold 3\nmedal bronze 8\n\
                        step reach 34.0100 -118.4960 30 | Go to the line.\n\
                        step wait 2 | Hold on.\nstep reach 34.0110 -118.4960 30 | Go north.\n";

    fn at(latitude_deg: f64) -> Observation {
        Observation {
            latitude_deg,
            longitude_deg: -118.4960,
            ..tick()
        }
    }

    #[test]
    fn a_challenge_is_timed_from_its_first_step_to_its_last_and_can_be_tried_again() {
        let mut runner = Runner::new(Scenario::parse(DASH).unwrap());
        for _ in 0..50 {
            assert!(runner.observe(&at(34.0)).is_empty());
        }
        assert_eq!(runner.clock_s(), 0.0);
        assert_eq!(
            runner.told(34.0, -118.4960),
            "Go to the line. (1.1 km north)"
        );
        assert_eq!(runner.observe(&at(34.01)), [ScenarioEvent::StepDone(0)]);
        for _ in 0..4 {
            runner.observe(&at(34.01));
        }
        assert_eq!(
            runner.told(34.01, -118.4960),
            "Go north. (110 m north)  0:02 of 0:10"
        );
        let events = runner.observe(&at(34.011));
        let ScenarioEvent::Finished(Some(outcome)) = &events[1] else {
            panic!("{events:?}");
        };
        assert_eq!((outcome.seconds, outcome.medal), (2.5, Some(Medal::Gold)));
        assert_eq!(runner.told(34.011, -118.4960), "Gold! 2.5 seconds.");
        assert!(runner.is_finished());
        let again = (0..20).flat_map(|_| runner.observe(&at(34.011))).count();
        assert_eq!((again, runner.current_step()), (1, Some(0)));
        // The second attempt has a clock of its own.
        runner.observe(&at(34.01));
        for _ in 0..8 {
            runner.observe(&at(34.01));
        }
        runner.observe(&at(34.011));
        let outcome = runner.outcome().unwrap();
        assert_eq!((outcome.seconds, outcome.medal), (4.5, Some(Medal::Bronze)));
    }

    #[test]
    fn an_attempt_that_takes_too_long_or_is_failed_begins_again() {
        let mut runner = Runner::new(Scenario::parse(DASH).unwrap());
        runner.observe(&at(34.01));
        let events: Vec<_> = (0..21).flat_map(|_| runner.observe(&at(34.01))).collect();
        assert_eq!(events[0], ScenarioEvent::StepDone(1));
        assert!(matches!(&events[1], ScenarioEvent::Failed(why) if why.starts_with("Out of")));
        assert_eq!((runner.current_step(), runner.clock_s()), (Some(0), 0.0));
        assert!(
            runner
                .told(34.01, -118.4960)
                .starts_with("Out of time. Try again. Go")
        );
        runner.observe(&at(34.01));
        assert!(runner.fail("You sank.").is_some());
        assert_eq!(runner.current_step(), Some(0));
        let mut free = Runner::new(Scenario::parse("scenario free-play").unwrap());
        assert_eq!(free.fail("No."), None);
    }

    #[test]
    fn a_place_to_stand_at_is_not_reached_from_the_air() {
        let text = "scenario land\ntitle Land\nstep stand 34 -118 10 | Land.\n";
        let scenario = Scenario::parse(text).unwrap();
        assert_eq!(Scenario::parse(&scenario.to_text()).unwrap(), scenario);
        let mut runner = Runner::new(scenario);
        let over = Observation {
            activity: Activity::Airborne,
            latitude_deg: 34.0,
            longitude_deg: -118.0,
            ..Observation::default()
        };
        assert!(runner.observe(&over).is_empty());
        let down = Observation {
            activity: Activity::OnFoot,
            ..over
        };
        assert_eq!(runner.observe(&down)[0], ScenarioEvent::StepDone(0));
    }

    #[test]
    fn a_scenario_can_be_taken_up_where_it_was() {
        let mut runner = Runner::new(Scenario::parse(DASH).unwrap());
        runner.resume(Some(1), 1.5, 4.0);
        assert_eq!((runner.step_progress(), runner.clock_s()), (1.5, 4.0));
        assert_eq!(runner.observe(&tick()), [ScenarioEvent::StepDone(1)]);
        runner.resume(None, 0.0, 7.0);
        assert!(runner.is_finished());
        assert_eq!(runner.outcome().unwrap().medal, Some(Medal::Bronze));
    }

    #[test]
    fn directions_go_round_the_compass() {
        let from = (34.0, -118.0);
        assert_eq!(direction(from, (34.1, -118.0)), "north");
        assert_eq!(direction(from, (34.0, -117.9)), "east");
        assert_eq!(direction(from, (33.9, -118.0)), "south");
        assert_eq!(direction(from, (34.1, -118.12)), "north-west");
    }

    #[test]
    fn a_stunt_counts_when_it_is_of_the_kind_and_large_enough() {
        let text = "scenario s\nstep stunt wheelie 40 | Ride on the back wheel.\n\
                    step stunt flips 1 | Turn right over.\n";
        let scenario = Scenario::parse(text).unwrap();
        assert_eq!(Scenario::parse(&scenario.to_text()).unwrap(), scenario);
        assert!(Scenario::parse("scenario s\nstep stunt dance 4 | No.\n").is_err());
        let mut runner = Runner::new(scenario);
        let did = |kind, amount| Observation {
            stunt: Some((kind, amount)),
            ..tick()
        };
        assert!(runner.observe(&did(StuntKind::Wheelie, 39.0)).is_empty());
        assert!(runner.observe(&did(StuntKind::Drift, 90.0)).is_empty());
        let done = runner.observe(&did(StuntKind::Wheelie, 41.0));
        assert_eq!(done, [ScenarioEvent::StepDone(0)]);
        assert!(!runner.observe(&did(StuntKind::Flips, 1.0)).is_empty());
        assert!(runner.is_finished());
    }

    #[test]
    fn free_play_never_finishes() {
        let mut runner = Runner::new(Scenario::parse("scenario free-play").unwrap());
        assert!(runner.observe(&tick()).is_empty());
        assert!(!runner.is_finished());
        assert_eq!(runner.current_step(), None);
        assert_eq!(runner.progress(), 0.0);
    }

    #[test]
    fn whoever_finishes_at_the_start_line_goes_again_when_they_come_back_to_it() {
        let text = "scenario t\nmedal gold 5\nstep reach 34.0 -118.5 5 | To the line.\n\
                    step reach 34.001 -118.5 5 | Out.\nstep reach 34.0 -118.5 5 | Home.\n";
        let mut runner = Runner::new(Scenario::parse(text).unwrap());
        let at = |latitude_deg| Observation {
            latitude_deg,
            longitude_deg: -118.5,
            ..tick()
        };
        // Whoever starts there need not leave first.
        for latitude_deg in [34.0, 34.001, 34.0] {
            runner.observe(&at(latitude_deg));
        }
        assert!(runner.is_finished());
        for _ in 0..100 {
            runner.observe(&at(34.0));
        }
        assert_eq!((runner.current_step(), runner.clock_s()), (Some(0), 0.0));
        assert!(runner.told(34.0, -118.5).starts_with("Step away"));
        runner.observe(&at(34.0002));
        assert!(runner.told(34.0002, -118.5).starts_with("To the line."));
        runner.observe(&at(34.0));
        assert_eq!(runner.current_step(), Some(1));
    }

    #[test]
    fn whoever_gets_out_has_got_out_for_all() {
        let text = "scenario t\nstep enter | Get in.\nstep reach 34.0100 -118.4960 30 | Go.\n\
                    step exit | Get out.\nstep exit | Get out.\nstep travel 4 | Walk.\n";
        let mut runner = Runner::new(Scenario::parse(text).unwrap());
        let drives = Observation {
            activity: Activity::Driving,
            ..at(34.0101)
        };
        let done = |runner: &mut Runner, seen: &Observation, friend: Observation| {
            runner.see_friends(vec![friend], vec![0, 0]);
            runner.observe(seen)
        };
        assert_eq!(
            done(&mut runner, &at(34.02), drives),
            [ScenarioEvent::StepDone(0)]
        );
        assert_eq!(
            done(&mut runner, &at(34.02), drives),
            [ScenarioEvent::StepDone(1)]
        );
        assert!(done(&mut runner, &at(34.02), drives).is_empty());
        assert_eq!(
            done(&mut runner, &at(34.02), at(34.0101)),
            [ScenarioEvent::StepDone(2)]
        );
        // Nobody sits in anything any more.
        assert_eq!(
            done(&mut runner, &at(34.02), at(34.0101)),
            [ScenarioEvent::StepDone(3)]
        );
    }

    #[test]
    fn a_friend_who_comes_to_the_place_has_come_for_both() {
        let text = "scenario t\nstep reach 34.0100 -118.4960 30 on_foot | Go there.\n\
                    step enter | Get in.\nstep travel 4 | Walk.\n";
        let text = text.replace(" on_foot", "");
        let mut runner = Runner::new(Scenario::parse(&text).unwrap());
        assert!(runner.observe(&at(34.02)).is_empty());
        runner.see_friends(vec![at(34.0101)], vec![0, 0]);
        assert_eq!(runner.observe(&at(34.02)), [ScenarioEvent::StepDone(0)]);
        let drives = Observation {
            activity: Activity::Driving,
            ..at(34.0101)
        };
        runner.see_friends(vec![drives], vec![0, 0]);
        assert_eq!(runner.observe(&at(34.02)), [ScenarioEvent::StepDone(1)]);
        // How far somebody walks is their own.
        let walks = Observation {
            moved_m: 5.0,
            ..at(34.02)
        };
        runner.see_friends(vec![walks], vec![0, 0]);
        assert!(runner.observe(&at(34.02)).is_empty());
        assert!(!runner.observe(&walks).is_empty());
    }
}
