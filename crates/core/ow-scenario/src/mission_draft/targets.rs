//! What a mission that is being made has to take pictures of, to mend and to keep whole.

use super::{GONE, MissionDraft, Part, Refused, Spot, free_id, one_line, without};
use crate::sharing::{MAX_OBJECTS, MAX_SIGHTS, MAX_TITLE_CHARS};
use crate::{Effect, Goal, Object, Sight, Subject};

/// How high above the ground the middle of a new sight is, and how large it is, in metres:
/// about as somebody who stands there.
const SIGHT_UP_M: f64 = 1.5;
const SIGHT_SIZE_M: f64 = 3.0;
/// From when on somebody who is followed from the start walks, in seconds: once whoever
/// follows them has read what there is to do.
const WALKS_AFTER_S: f64 = 10.0;
/// How long they have to have whoever follows them in sight to know it, in seconds, and how
/// far away they are lost, in metres.
const KNOWS_AFTER_S: f64 = 2.0;
const LOST_BEYOND_M: f64 = 120.0;
/// What goes wrong then.
const SEEN: &str = "They saw that you follow them";
const LOST: &str = "You lost them";
/// The sizes of a sight that are offered, in metres.
const SIGHT_SIZES_M: [f64; 8] = [1.0, 2.0, 3.0, 5.0, 10.0, 20.0, 40.0, 80.0];
/// How far up the middle of a sight is, as a share of its size, once that is changed.
const MIDDLE: f64 = 0.5;

fn goal_of_sight(goal: Goal, to: &dyn Fn(usize) -> Option<usize>) -> Option<Goal> {
    match goal {
        Goal::Photo(Subject::Sight(sight)) => to(sight).map(|it| Goal::Photo(Subject::Sight(it))),
        other => Some(other),
    }
}

fn goal_of_object(goal: Goal, to: &dyn Fn(usize) -> Option<usize>) -> Option<Goal> {
    let mut goal = goal;
    match &mut goal {
        Goal::Repair(object)
        | Goal::Ruined(object)
        | Goal::Defend { object, .. }
        | Goal::Photo(Subject::Object(object)) => *object = to(*object)?,
        _ => {}
    }
    Some(goal)
}

impl MissionDraft {
    /// What there is to take pictures of.
    pub fn sights(&self) -> &[Sight] {
        &self.it.plot.sights
    }

    /// Whether anything in it does something like this.
    pub fn does(&self, like: impl Fn(&Effect) -> bool) -> bool {
        self.it.effects().any(like)
    }

    /// What there is to mend or to keep whole.
    pub fn objects(&self) -> &[Object] {
        &self.it.plot.objects
    }

    /// The word for something new that there can be a picture of.
    fn free_word(&self, name: &str) -> String {
        let plot = &self.it.plot;
        let taken = (plot.cast.iter().map(|it| it.id.as_str()))
            .chain(plot.sights.iter().map(|it| it.id.as_str()))
            .chain(plot.objects.iter().map(|it| it.id.as_str()));
        free_id(name, taken)
    }

    /// Has there be something to take a picture of where its maker stands. Returns its number.
    pub fn add_sight(&mut self, name: &str, at: Spot) -> Result<usize, Refused> {
        if self.it.plot.sights.len() >= MAX_SIGHTS {
            return Err("That is as many sights as a mission has");
        }
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return Err("Give it a name first");
        }
        let at = at.rounded();
        let id = self.free_word(&name);
        self.it.plot.sights.push(Sight {
            id,
            name,
            latitude_deg: at.latitude_deg,
            longitude_deg: at.longitude_deg,
            up_m: SIGHT_UP_M,
            size_m: SIGHT_SIZE_M,
        });
        self.changed();
        Ok(self.it.plot.sights.len() - 1)
    }

    /// Calls a sight something else.
    pub fn rename_sight(&mut self, sight: usize, name: &str) {
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return;
        }
        self.keep_words(|it| {
            if let Some(sight) = it.plot.sights.get_mut(sight) {
                sight.name = name;
            }
        });
        self.changed();
    }

    /// Has a sight be where its maker stands.
    pub fn move_sight(&mut self, sight: usize, at: Spot) {
        let at = at.rounded();
        if let Some(sight) = self.it.plot.sights.get_mut(sight) {
            (sight.latitude_deg, sight.longitude_deg) = (at.latitude_deg, at.longitude_deg);
            self.changed();
        }
    }

    /// Makes a sight a step larger, or smaller. It stands on the ground.
    pub fn step_sight(&mut self, sight: usize, more: bool) {
        if let Some(sight) = self.it.plot.sights.get_mut(sight) {
            sight.size_m = super::amounts::beside(&SIGHT_SIZES_M, sight.size_m, more);
            sight.up_m = sight.size_m * MIDDLE;
            self.changed();
        }
    }

    /// Takes a sight out of the mission. None goes that a scene is about.
    pub fn drop_sight(&mut self, sight: usize) -> Result<(), Refused> {
        let to = without(sight);
        if self.is_asked_about(&|goal| goal_of_sight(goal, &to)) {
            return Err("A scene is about it: change that first");
        }
        if sight >= self.it.plot.sights.len() {
            return Err(GONE);
        }
        self.it.plot.sights.remove(sight);
        self.renumber_goals(&|goal| goal_of_sight(goal, &to));
        self.changed();
        Ok(())
    }

    /// Adds a scene in which somebody walks to a place and is followed there unseen. It goes
    /// wrong when they see who follows them, and when they are lost. Returns its number.
    pub fn add_following(&mut self, member: usize, to: Spot) -> Result<usize, Refused> {
        let to = to.rounded();
        let (latitude_deg, longitude_deg) = (to.latitude_deg, to.longitude_deg);
        let before = self.it.steps.len().checked_sub(1);
        let goal = Goal::Arrive {
            member,
            latitude_deg,
            longitude_deg,
            within_m: crate::NEAR_M,
        };
        let scene = self.add_scene(goal, "")?;
        let name = (self.it.plot.cast.get(member)).map_or("them", |it| it.name.as_str());
        let text = format!("Follow {name} without being seen.");
        self.say_scene(scene, &text);
        let walks = Effect::Send(member, latitude_deg, longitude_deg);
        // They set out as what comes before is done.
        match before {
            None => {
                self.add_when(Goal::Wait(WALKS_AFTER_S), "", walks)?;
            }
            Some(before) => {
                let answers = self.talk(before).map_or(0, |talk| talk.answers.len());
                for answer in 0..answers {
                    if self.next(Part::Answer(before, answer)).is_none() {
                        self.add_effect(Part::Answer(before, answer), walks.clone())?;
                    }
                }
                if self.talk(before).is_none() {
                    self.add_effect(Part::Scene(before), walks)?;
                }
            }
        }
        let seen = Goal::Seen {
            member,
            for_s: KNOWS_AFTER_S,
        };
        let lost = Goal::Far {
            member,
            beyond_m: LOST_BEYOND_M,
        };
        for (goal, words) in [(seen, SEEN), (lost, LOST)] {
            let known = (self.failures().iter()).position(|it| it.text == words);
            let failure = match known {
                Some(failure) => failure,
                None => self.add_failure(words)?,
            };
            let way = self.add_way(scene, goal, "")?;
            self.lead(Part::Way(scene, way), Some(crate::Next::Fail(failure)));
        }
        Ok(scene)
    }

    /// Puts up an object, as `model` of the model library, where its maker stands. Returns its
    /// number.
    pub fn add_object(&mut self, name: &str, model: &str, at: Spot) -> Result<usize, Refused> {
        if self.it.plot.objects.len() >= MAX_OBJECTS {
            return Err("That is as many objects as a mission has");
        }
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return Err("Give it a name first");
        }
        let at = at.rounded();
        let id = self.free_word(&name);
        self.it.plot.objects.push(Object {
            id,
            name,
            model: model.to_owned(),
            latitude_deg: at.latitude_deg,
            longitude_deg: at.longitude_deg,
            heading_deg: at.heading_deg,
            deck_m: at.height_m,
            broken: false,
            needs: None,
        });
        self.changed();
        Ok(self.it.plot.objects.len() - 1)
    }

    /// Calls an object something else.
    pub fn rename_object(&mut self, object: usize, name: &str) {
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return;
        }
        self.keep_words(|it| {
            if let Some(object) = it.plot.objects.get_mut(object) {
                object.name = name;
            }
        });
        self.changed();
    }

    /// Has an object stand where its maker stands.
    pub fn move_object(&mut self, object: usize, at: Spot) {
        let at = at.rounded();
        if let Some(object) = self.it.plot.objects.get_mut(object) {
            (object.latitude_deg, object.longitude_deg) = (at.latitude_deg, at.longitude_deg);
            (object.heading_deg, object.deck_m) = (at.heading_deg, at.height_m);
            self.changed();
        }
    }

    /// Has an object be broken from the start, or whole.
    pub fn toggle_broken(&mut self, object: usize) {
        if let Some(object) = self.it.plot.objects.get_mut(object) {
            object.broken = !object.broken;
            self.changed();
        }
    }

    /// Has it take an item to mend an object, or none.
    pub fn mend_with(&mut self, object: usize, item: Option<&str>) {
        if let Some(object) = self.it.plot.objects.get_mut(object) {
            object.needs = item.map(str::to_owned);
            self.changed();
        }
    }

    /// Takes an object out of the mission, and whoever was to be after it is after nothing.
    /// None goes that a scene is about.
    pub fn drop_object(&mut self, object: usize) -> Result<(), Refused> {
        let to = without(object);
        if self.is_asked_about(&|goal| goal_of_object(goal, &to)) {
            return Err("A scene is about it: change that first");
        }
        if object >= self.it.plot.objects.len() {
            return Err(GONE);
        }
        self.it.plot.objects.remove(object);
        self.renumber_goals(&|goal| goal_of_object(goal, &to));
        for part in self.parts() {
            if let Some(effects) = self.effects_mut(part) {
                effects.retain_mut(|effect| match effect {
                    Effect::Raid(_, object) | Effect::Break(object) => match to(*object) {
                        Some(now) => {
                            *object = now;
                            true
                        }
                        None => false,
                    },
                    _ => true,
                });
            }
        }
        self.drop_idle_whens();
        self.changed();
        Ok(())
    }
}
