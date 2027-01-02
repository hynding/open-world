//! What friends on a mission do side by side: its tasks, its objects, the
//! pictures they take, the traffic they direct and the points of their teams.

use super::{Activity, Checkpoint, Observation, Runner, ScenarioEvent, distance_m};
use crate::{Effect, Goal, Subject};
use std::collections::{BTreeMap, BTreeSet};

/// How far off somebody's own task has to be for one that they stand by to become theirs, and
/// how near they have to be to that, in metres.
const OWN_BEYOND_M: f64 = 40.0;
const OTHER_WITHIN_M: f64 = 20.0;

/// What was done since the last tick that only the world can tell, each with who did it: 0
/// for whoever took the mission on, and their friends from 1.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Deeds {
    /// What there are pictures of.
    pub(super) pictured: Vec<(Subject, usize)>,
    /// How many cars went through a junction, and where it is, in degrees.
    pub(super) cars: Vec<((f64, f64), u32, usize)>,
    /// Which items were used in the hand.
    pub(super) tried: BTreeSet<String>,
    pub(super) took: BTreeMap<usize, usize>,
    pub(super) mended: BTreeMap<usize, usize>,
}

impl Runner {
    /// One of those who are on the mission takes a picture with this in it.
    pub fn picture(&mut self, of: Subject, by: usize) {
        self.deeds.pictured.push((of, by));
    }

    /// The player uses an item they have in their hand.
    pub fn tried(&mut self, item: &str) {
        if !self.scenario.steps.is_empty() {
            self.deeds.tried.insert(item.to_owned());
        }
    }

    /// So many cars went through a junction, at a latitude and a longitude in degrees, where
    /// one of those who are on the mission directs the traffic.
    pub fn directed(&mut self, junction: (f64, f64), cars: u32, by: usize) {
        self.deeds.cars.push((junction, cars, by));
    }

    /// One of those who are on the mission mends an object by a share of the whole of it.
    pub fn mend(&mut self, object: usize, share: f64, by: usize) {
        if let Some(whole) = self.objects.get_mut(object) {
            *whole = (*whole + share).clamp(0.0, 1.0);
            self.deeds.mended.insert(object, by);
        }
    }

    /// Somebody breaks a share of an object.
    pub fn damage(&mut self, object: usize, share: f64) {
        if let Some(whole) = self.objects.get_mut(object) {
            *whole = (*whole - share).clamp(0.0, 1.0);
        }
    }

    /// How whole an object is, from 0 to 1.
    pub fn whole(&self, object: usize) -> f64 {
        self.objects.get(object).copied().unwrap_or(1.0)
    }

    /// The object that somebody of the cast is after, unless they have given up.
    pub fn raids(&self, member: usize) -> Option<usize> {
        let object = self.raids.get(&member).copied()?;
        (!self.routed.contains(&member)).then_some(object)
    }

    /// Somebody of the cast who was after an object or somebody else gives up.
    pub fn rout(&mut self, member: usize) {
        self.routed.insert(member);
    }

    /// The points of each team, in the order of its lines.
    pub fn scores(&self) -> Vec<i64> {
        let teams = 0..self.scenario.plot.teams.len();
        teams
            .map(|team| self.scores.get(team).copied().unwrap_or(0))
            .collect()
    }

    /// Everything that is to be done now: what the step asks, its tasks that are open, its
    /// other ways on, and what comes about whatever the step is.
    pub fn asked(&self) -> Vec<Goal> {
        let Some(step) = self.scenario.steps.get(self.step) else {
            return Vec::new();
        };
        let tasks = step.tasks.iter().enumerate();
        let whens = self.scenario.plot.whens.iter().enumerate();
        let whens = whens.filter(|(index, _)| !self.come_about.contains(index));
        std::iter::once(step.goal)
            .chain((step.ways.iter().filter(|way| self.is_way(way))).map(|way| way.goal))
            .chain(
                tasks
                    .filter(|(index, _)| self.is_open(*index))
                    .map(|(_, task)| task.goal),
            )
            .chain(whens.map(|(_, when)| when.goal))
            .collect()
    }

    /// Whether that is one of the things to be done now.
    pub(super) fn asks(&self, goal: Goal) -> bool {
        self.asked().contains(&goal)
    }

    /// Whether a task of the step in progress is there to do and not done.
    fn is_open(&self, task: usize) -> bool {
        let step = self.scenario.steps.get(self.step);
        let it = step.and_then(|step| step.tasks.get(task));
        !self.tasks_done.contains(&task)
            && it.is_some_and(|it| it.needs.iter().all(|need| self.has(need, &self.known)))
    }

    /// How many of the tasks of the step in progress have to be done.
    pub(super) fn tasks_needed(&self) -> usize {
        match self.scenario.steps.get(self.step) {
            Some(step) => match step.goal {
                Goal::Tasks(count) if count > 0.0 => (count as usize).min(step.tasks.len()),
                _ => step.tasks.len(),
            },
            None => 0,
        }
    }

    /// How much of the tasks is done, 0 to 1.
    pub(super) fn tasks_share(&self) -> f64 {
        let needed = self.tasks_needed().max(1) as f64;
        (self.tasks_done.len() as f64 / needed).min(1.0)
    }

    /// The tasks of the step in progress, each with whether it is done. Those that are not
    /// there to do yet are left out.
    pub fn tasks(&self) -> Vec<(&str, bool)> {
        let Some(step) = self.scenario.steps.get(self.step) else {
            return Vec::new();
        };
        let tasks = step.tasks.iter().enumerate();
        tasks
            .filter(|(index, _)| self.tasks_done.contains(index) || self.is_open(*index))
            .map(|(index, task)| (task.text.as_str(), self.tasks_done.contains(&index)))
            .collect()
    }

    pub(super) fn forget_tasks(&mut self) {
        self.tasks.clear();
        self.tasks_done.clear();
        self.given.clear();
    }

    /// Keeps of what the mission does what is its own affair: what was noted, points, and how
    /// its objects are. `by` is who brought it about.
    pub(super) fn note(&mut self, effect: &Effect, by: usize) {
        match effect {
            Effect::Mark(word) => {
                self.marks.insert(word.clone());
            }
            Effect::Score(points) => {
                self.scores.resize(self.scenario.plot.teams.len(), 0);
                let side = self.sides.get(by).copied().unwrap_or(0);
                if let Some(score) = self.scores.get_mut(side) {
                    *score += points;
                }
            }
            Effect::Break(object) => {
                if let Some(whole) = self.objects.get_mut(*object) {
                    *whole = 0.0;
                }
            }
            Effect::Raid(member, object) => {
                self.raids.insert(*member, *object);
                self.menaces.remove(member);
                self.routed.remove(member);
            }
            Effect::Menace(member, whom) => {
                self.menaces.insert(*member, *whom);
                self.raids.remove(member);
                self.routed.remove(member);
            }
            // Whoever is sent elsewhere is after nothing any more.
            Effect::Follow(member)
            | Effect::Stay(member)
            | Effect::Go(member)
            | Effect::Send(member, ..) => {
                self.raids.remove(member);
                self.menaces.remove(member);
                self.routed.remove(member);
            }
            _ => {}
        }
    }

    /// How whole the mission's objects are at a checkpoint.
    pub(super) fn objects_at(&self, checkpoint: &Checkpoint) -> Vec<f64> {
        let objects = self.scenario.plot.objects.iter().enumerate();
        objects
            .map(|(index, object)| {
                let first = if object.broken { 0.0 } else { 1.0 };
                let kept = checkpoint.objects.get(&index).copied();
                kept.unwrap_or(first).clamp(0.0, 1.0)
            })
            .collect()
    }

    /// The objects that are not as they were at the start.
    pub(super) fn changed_objects(&self) -> BTreeMap<usize, f64> {
        let first = self.objects_at(&Checkpoint::default());
        (self.objects.iter().zip(first).enumerate())
            .filter(|(_, (now, first))| *now != first)
            .map(|(index, (now, _))| (index, *now))
            .collect()
    }

    /// Who of those on the mission brought a goal about, as far as it can be told.
    pub(super) fn done_by(&self, goal: Goal, seen: &Observation) -> usize {
        let first = |is_so: &dyn Fn(&Observation) -> bool| {
            let mut all = std::iter::once(seen).chain(&self.friends);
            all.position(is_so).unwrap_or(0)
        };
        let is_near = |one: &Observation, at: (f64, f64), within_m: f64| {
            distance_m((one.latitude_deg, one.longitude_deg), at) <= within_m
        };
        match goal {
            Goal::Take(thing) => self.deeds.took.get(&thing).copied().unwrap_or(0),
            Goal::Repair(object) => self.deeds.mended.get(&object).copied().unwrap_or(0),
            Goal::Photo(subject) => {
                let mut pictured = self.deeds.pictured.iter();
                pictured
                    .find(|(it, _)| *it == subject)
                    .map_or(0, |(_, by)| *by)
            }
            Goal::Direct { .. } => self.deeds.cars.last().map_or(0, |(.., by)| *by),
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                within_m,
                on_foot,
            } => first(&|one| {
                (!on_foot || one.activity == Activity::OnFoot)
                    && is_near(one, (latitude_deg, longitude_deg), within_m)
            }),
            Goal::Near {
                member, within_m, ..
            } => {
                let at = self.known.cast.get(member).and_then(|it| it.at);
                at.map_or(0, |at| first(&|one| is_near(one, at, within_m)))
            }
            Goal::Enter => first(&|one| one.activity == Activity::Driving),
            _ => 0,
        }
    }

    /// Goes on with every task that is open, and does what comes of those that are done.
    pub(super) fn do_tasks(&mut self, seen: (&Observation, Activity)) -> Vec<ScenarioEvent> {
        let count = (self.scenario.steps.get(self.step)).map_or(0, |step| step.tasks.len());
        if count == 0 {
            return Vec::new();
        }
        let mut events = Vec::new();
        self.tasks.resize(count, 0.0);
        for index in 0..count {
            if !self.is_open(index) {
                continue;
            }
            let step = self.scenario.steps.get(self.step);
            let (Some(task), Some(done)) = (
                step.and_then(|it| it.tasks.get(index)),
                self.tasks.get(index),
            ) else {
                continue;
            };
            let mut done = *done;
            let is_done = self.is_done((task.goal, &task.function), &mut done, seen);
            let (effects, goal) = (task.effects.clone(), task.goal);
            if let Some(slot) = self.tasks.get_mut(index) {
                *slot = done;
            }
            if !is_done {
                continue;
            }
            let by = self.done_by(goal, seen.0);
            self.tasks_done.insert(index);
            self.is_safe(goal);
            for effect in &effects {
                self.note(effect, by);
            }
            if by != 0 && !effects.is_empty() {
                events.push(ScenarioEvent::By(by));
            }
            events.extend(effects.into_iter().map(ScenarioEvent::Does));
            if by != 0 && matches!(events.last(), Some(ScenarioEvent::Does(_))) {
                events.push(ScenarioEvent::By(0));
            }
            self.checkpoint = self.now();
        }
        self.share_out(seen.0);
        events
    }

    /// Gives everybody one of the open tasks to be told of: the nearest that nobody else has,
    /// until it is done or they stand by another.
    fn share_out(&mut self, seen: &Observation) {
        let Some(step) = self.scenario.steps.get(self.step) else {
            return;
        };
        let open: Vec<usize> = (0..step.tasks.len())
            .filter(|task| self.is_open(*task))
            .collect();
        let all: Vec<(f64, f64)> = std::iter::once(seen)
            .chain(&self.friends)
            .map(|one| (one.latitude_deg, one.longitude_deg))
            .collect();
        // One without a place comes last.
        let away_m = |from: (f64, f64), task: usize| {
            let target = step.tasks.get(task).and_then(|it| self.target_of(it.goal));
            target.map_or(f64::MAX, |(latitude_deg, longitude_deg, _)| {
                distance_m(from, (latitude_deg, longitude_deg))
            })
        };
        let nearest = |from: (f64, f64), of: &mut dyn Iterator<Item = usize>| {
            of.map(|task| (task, away_m(from, task)))
                .min_by(|one, other| one.1.total_cmp(&other.1))
        };
        let mut given: Vec<Option<usize>> = (0..all.len())
            .map(|who| {
                let own = self.given.get(who).copied().flatten();
                own.filter(|task| open.contains(task))
            })
            .collect();
        for (who, from) in all.iter().enumerate() {
            let own = given.get(who).copied().flatten();
            let by_them = nearest(*from, &mut open.iter().copied())
                .filter(|(_, away_m)| *away_m <= OTHER_WITHIN_M);
            let is_far = own.is_none_or(|task| away_m(*from, task) > OWN_BEYOND_M);
            let taken: BTreeSet<usize> = given.iter().copied().flatten().collect();
            let next = match (own, by_them) {
                (_, Some((task, _))) if is_far => Some(task),
                (Some(own), _) => Some(own),
                (None, _) => {
                    let mut free = open.iter().copied().filter(|it| !taken.contains(it));
                    nearest(*from, &mut free)
                        .or_else(|| nearest(*from, &mut open.iter().copied()))
                        .map(|(task, _)| task)
                }
            };
            if let Some(slot) = given.get_mut(who) {
                *slot = next;
            }
        }
        self.given = given;
    }

    /// The task that one of those on the mission is told of, by its number in the step.
    pub fn task_of(&self, who: usize) -> Option<usize> {
        let given = self.given.get(who).copied().flatten();
        given
            .filter(|task| self.is_open(*task))
            .or_else(|| (0..self.tasks_len()).find(|task| self.is_open(*task)))
    }

    /// Gives somebody another task of the step than the one they have: the next that nobody else
    /// has, or else the next. Returns whether there is another.
    pub fn take_another_task(&mut self, who: usize) -> bool {
        let count = self.tasks_len();
        let now = self.task_of(who).unwrap_or(0);
        let others: Vec<usize> = (self.given.iter().enumerate())
            .filter(|(other, _)| *other != who)
            .filter_map(|(_, task)| *task)
            .collect();
        let next: Vec<usize> = (1..count)
            .map(|step| (now + step) % count)
            .filter(|task| self.is_open(*task))
            .collect();
        let free = next.iter().find(|task| !others.contains(task));
        let Some(task) = free.or_else(|| next.first()).copied() else {
            return false;
        };
        if self.given.len() <= who {
            self.given.resize(who + 1, None);
        }
        if let Some(given) = self.given.get_mut(who) {
            *given = Some(task);
        }
        true
    }

    fn tasks_len(&self) -> usize {
        (self.scenario.steps.get(self.step)).map_or(0, |step| step.tasks.len())
    }

    /// What one of those on the mission has to do: what the step asks, or their own task.
    pub fn goal_for(&self, who: usize) -> Option<Goal> {
        let step = self.scenario.steps.get(self.step)?;
        match step.goal {
            Goal::Tasks(_) => Some(step.tasks.get(self.task_of(who)?)?.goal),
            goal => Some(goal),
        }
    }

    /// How many of the tasks are done, and the one that somebody is told of.
    pub(super) fn task_words(&self, who: usize) -> Option<String> {
        let step = self.scenario.steps.get(self.step)?;
        if step.tasks.is_empty() {
            return None;
        }
        let task = step.tasks.get(self.task_of(who)?)?;
        Some(format!(
            "{} of {} done. {}",
            self.tasks_done.len().min(self.tasks_needed()),
            self.tasks_needed(),
            task.text
        ))
    }

    /// How things stand with what somebody is at, and the points of the teams, each after two
    /// spaces.
    pub(super) fn standing_words(&self, who: usize) -> String {
        let Some(step) = self.scenario.steps.get(self.step) else {
            return String::new();
        };
        let mut words = String::new();
        let task = self.task_of(who).filter(|_| !step.tasks.is_empty());
        let progress = match task {
            Some(task) => self.tasks.get(task).copied().unwrap_or(0.0),
            None => self.progress,
        };
        match self.goal_for(who) {
            Some(Goal::Direct { cars, .. }) => {
                words.push_str(&format!("  {progress:.0} of {cars:.0} cars"));
            }
            Some(Goal::Defend { object, .. }) => {
                let whole = (self.whole(object) * 100.0).ceil();
                words.push_str(&format!("  {whole:.0}% whole"));
            }
            Some(Goal::Escort { member, .. }) => {
                let heart = (self.heart(member) * 100.0).ceil();
                words.push_str(&format!("  Heart left: {heart:.0}%"));
            }
            _ => {}
        }
        if let Some(name) = self.noticed_by() {
            words.push_str(&format!("  Careful: {name} is looking your way."));
        }
        let teams = &self.scenario.plot.teams;
        for (team, points) in teams.iter().zip(self.scores()) {
            words.push_str(&format!("  {}: {points}", team.name));
        }
        words
    }

    /// Somebody of the cast who has begun to notice that they are followed.
    fn noticed_by(&self) -> Option<&str> {
        let step = self.scenario.steps.get(self.step)?;
        let ways = step.ways.iter().zip(&self.ways);
        let ways = ways.filter(|(way, _)| self.is_way(way));
        let ways = ways.map(|(way, done)| (way.goal, done));
        let whens = self.scenario.plot.whens.iter().map(|when| when.goal);
        let mut wary = ways.chain(whens.zip(&self.whens));
        let member = wary.find_map(|(goal, far)| match goal {
            Goal::Seen { member, .. } if *far > 0.0 => Some(member),
            _ => None,
        })?;
        (self.scenario.plot.cast.get(member)).map(|it| it.name.as_str())
    }

    /// Why a mission has gone wrong if something that was to be defended is broken, unless the
    /// step says what comes of that.
    pub(super) fn lost_object(&self) -> Option<String> {
        let step = self.scenario.steps.get(self.step)?;
        let tasks = step.tasks.iter().enumerate();
        let tasks = tasks
            .filter(|(index, _)| self.is_open(*index))
            .map(|(_, task)| task.goal);
        let lost = std::iter::once(step.goal)
            .chain(tasks)
            .find_map(|goal| match goal {
                Goal::Defend { object, .. } if self.whole(object) <= 0.0 => Some(object),
                _ => None,
            })?;
        let is_told = |goal: Goal| goal == Goal::Ruined(lost);
        let ways = step.ways.iter().filter(|way| self.is_way(way));
        let mut ways = ways.map(|way| way.goal);
        let mut whens = self.scenario.plot.whens.iter().map(|when| when.goal);
        if ways.any(is_told) || whens.any(is_told) {
            return None;
        }
        let object = self.scenario.plot.objects.get(lost)?;
        Some(format!("It is broken: {}.", object.name))
    }
}
