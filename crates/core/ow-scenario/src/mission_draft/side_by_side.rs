//! The tasks of a scene that has several side by side, and the teams that score.

use super::{GONE, MissionDraft, Refused};
use crate::sharing::{MAX_TASKS, MAX_TITLE_CHARS};
use crate::{Effect, Goal, Task, Team};

impl MissionDraft {
    /// The teams that score in it; none where everybody is on one side.
    pub fn teams(&self) -> &[Team] {
        &self.it.plot.teams
    }

    /// Has two teams score in it, or nobody any more: then nothing scores either.
    pub fn toggle_teams(&mut self) -> Result<(), Refused> {
        if self.it.plot.teams.is_empty() {
            let team = |id: &str, name: &str| Team {
                id: id.to_owned(),
                name: name.to_owned(),
            };
            self.it.plot.teams = vec![team("red", "Red"), team("blue", "Blue")];
            self.changed();
            return Ok(());
        }
        let about = |goal: Goal| match goal {
            Goal::Score(_) | Goal::Leads(_) => None,
            other => Some(other),
        };
        if self.is_asked_about(&about) {
            return Err("A scene is about it: change that first");
        }
        self.it.plot.teams.clear();
        self.renumber_goals(&about);
        for part in self.parts() {
            if let Some(effects) = self.effects_mut(part) {
                effects.retain(|effect| !matches!(effect, Effect::Score(_)));
            }
        }
        self.drop_idle_whens();
        self.changed();
        Ok(())
    }

    /// The tasks of a scene.
    pub fn tasks(&self, scene: usize) -> &[Task] {
        (self.it.steps.get(scene)).map_or(&[], |step| step.tasks.as_slice())
    }

    pub(super) fn task(&self, scene: usize, task: usize) -> Option<&Task> {
        self.it.steps.get(scene)?.tasks.get(task)
    }

    pub(super) fn task_mut(&mut self, scene: usize, task: usize) -> Option<&mut Task> {
        self.it.steps.get_mut(scene)?.tasks.get_mut(task)
    }

    /// Adds something to do side by side with the other tasks of a scene. Returns its number.
    pub fn add_task(&mut self, scene: usize, goal: Goal, item: &str) -> Result<usize, Refused> {
        if matches!(goal, Goal::Talk(_) | Goal::Script | Goal::Tasks(_)) {
            return Err("A talk is a scene of its own");
        }
        let text = self.words_for(goal, item);
        let step = self.it.steps.get_mut(scene).ok_or(GONE)?;
        if step.tasks.len() >= MAX_TASKS {
            return Err("That is as many tasks as a scene has");
        }
        step.tasks.push(Task {
            text,
            goal,
            function: item.to_owned(),
            needs: Vec::new(),
            effects: Vec::new(),
        });
        let number = step.tasks.len() - 1;
        self.changed();
        Ok(number)
    }

    /// Changes the words that say what there is to do for a task.
    pub fn say_task(&mut self, scene: usize, task: usize, text: &str) {
        let text = super::one_line(text, MAX_TITLE_CHARS * 2);
        if let Some(task) = self.task_mut(scene, task).filter(|_| !text.is_empty()) {
            task.text = text;
            self.changed();
        }
    }

    /// Takes a task out of a scene.
    pub fn drop_task(&mut self, scene: usize, task: usize) {
        if let Some(step) = self.it.steps.get_mut(scene)
            && task < step.tasks.len()
        {
            step.tasks.remove(task);
            self.changed();
        }
    }
}
