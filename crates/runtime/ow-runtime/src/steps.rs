//! Long work cut into short steps.
//!
//! Where several threads run jobs, a job may take as long as it likes. A page
//! in a browser has one thread for everything, and a job of 50 ms there is a
//! picture that hangs. So what makes a tile is written as steps, each of which
//! says what comes after it, and the task port does as many of them at a time as
//! suits it: all of them on a thread of its own, and in a page as many as there
//! is time for between two frames.

use ow_port_task::{TaskId, TaskOutput, TaskPort};

/// What is left to do of some work.
pub(crate) type Rest<T> = Box<dyn FnOnce() -> Step<T> + Send>;

/// What a step of some work leads to.
pub(crate) enum Step<T> {
    /// There is more to do.
    More(Rest<T>),
    /// The work is done, and this came of it.
    Done(T),
}

impl<T> Step<T> {
    /// More to do after this.
    pub(crate) fn more(rest: impl FnOnce() -> Self + Send + 'static) -> Self {
        Self::More(Box::new(rest))
    }

    /// Goes on with `next` once this is done.
    pub(crate) fn then<U>(self, next: impl FnOnce(T) -> Step<U> + Send + 'static) -> Step<U>
    where
        T: Send + 'static,
    {
        match self {
            Self::More(rest) => Step::more(move || rest().then(next)),
            Self::Done(made) => Step::more(move || next(made)),
        }
    }

    /// Does all that is left.
    pub(crate) fn finish(mut self) -> T {
        loop {
            match self {
                Self::More(rest) => self = rest(),
                Self::Done(made) => return made,
            }
        }
    }
}

/// What one step does to work that has begun.
pub(crate) type Act<W> = fn(&mut W);

/// Goes through `acts` on `work`, a step each, and ends with `finish`.
pub(crate) fn go_through<W: Send + 'static, T: 'static>(
    mut work: W,
    mut acts: impl Iterator<Item = Act<W>> + Send + 'static,
    finish: fn(W) -> T,
) -> Step<T> {
    match acts.next() {
        None => Step::Done(finish(work)),
        Some(act) => Step::more(move || {
            act(&mut work);
            go_through(work, acts, finish)
        }),
    }
}

/// Hands work to the task port as one job in steps. [`outcome`] reads what
/// comes back.
pub(crate) fn spawn<T: Send + 'static>(
    task: &mut dyn TaskPort,
    priority: f32,
    rest: Rest<T>,
) -> TaskId {
    let mut left = Some(rest);
    task.spawn_stepped(
        priority,
        Box::new(move || match left.take().map(|rest| rest()) {
            Some(Step::More(rest)) => {
                left = Some(rest);
                None
            }
            Some(Step::Done(made)) => Some(Box::new(made)),
            // Nobody asks again after the last step. If one did, this is no
            // `T`, which `outcome` says.
            None => Some(Box::new(())),
        }),
    )
}

/// What came of work that [`spawn`] handed over, or `None` when the job
/// failed.
pub(crate) fn outcome<T: Send + 'static>(output: TaskOutput) -> Option<T> {
    output.downcast::<T>().ok().map(|made| *made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::InlineTasks;
    use ow_port_task::{Job, SteppedJob, TaskCapabilities};

    /// A port that does one step each time it is asked, as a page may.
    #[derive(Default)]
    struct StepByStep(Vec<(TaskId, SteppedJob)>, u64);

    impl TaskPort for StepByStep {
        fn capabilities(&self) -> TaskCapabilities {
            TaskCapabilities {
                adapter_name: "step by step".to_owned(),
                parallelism: 1,
                runs_inline: false,
            }
        }

        fn spawn(&mut self, priority: f32, job: Job) -> TaskId {
            let mut job = Some(job);
            self.spawn_stepped(priority, Box::new(move || job.take().map(|job| job())))
        }

        fn spawn_stepped(&mut self, _priority: f32, job: SteppedJob) -> TaskId {
            self.1 += 1;
            self.0.push((TaskId(self.1), job));
            TaskId(self.1)
        }

        fn poll(&mut self) -> Vec<(TaskId, TaskOutput)> {
            let done = self.0.first_mut().and_then(|(id, job)| Some((*id, job()?)));
            if done.is_some() {
                drop(self.0.remove(0));
            }
            done.into_iter().collect()
        }

        fn pending(&self) -> usize {
            self.0.len()
        }
    }

    const ACTS: [Act<Vec<u32>>; 3] = [
        |done| done.push(1),
        |done| done.push(2),
        |done| {
            done.push(3);
        },
    ];

    #[test]
    fn work_goes_on_with_what_comes_after_it() {
        let begun = go_through(vec![0], ACTS.into_iter(), |done| done);
        let both = begun.then(|mut done| {
            done.push(4);
            Step::more(move || Step::Done(done.len()))
        });
        assert_eq!(both.finish(), 5);
    }

    /// Does the work over a port; gives what came of it and how often the
    /// port was asked.
    fn work_over(task: &mut dyn TaskPort) -> (Vec<u32>, u32) {
        spawn(
            task,
            0.0,
            Box::new(|| go_through(vec![0], ACTS.into_iter(), |done| done)),
        );
        for asked in 1.. {
            if let Some((_, output)) = task.poll().pop() {
                return (outcome(output).unwrap(), asked);
            }
        }
        unreachable!()
    }

    #[test]
    fn a_port_may_do_other_things_between_two_steps() {
        let all = vec![0, 1, 2, 3];
        assert_eq!(work_over(&mut InlineTasks::new()), (all.clone(), 1));
        assert_eq!(work_over(&mut StepByStep::default()), (all, 4));
    }
}
