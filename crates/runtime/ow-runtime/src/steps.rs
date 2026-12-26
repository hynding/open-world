//! Long work cut into short steps.
//!
//! Where several threads run jobs, a job may take as long as it likes. A page
//! in a browser has one thread for everything, and a job of 50 ms there is a
//! picture that hangs. So what makes a tile is written as steps, each of which
//! says what comes after it. With threads to spare the steps run as one job;
//! with a single one, each is a job of its own and the frame goes on between.

use ow_port_task::{TaskCapabilities, TaskId, TaskOutput, TaskPort};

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
    acts: &'static [Act<W>],
    finish: fn(W) -> T,
) -> Step<T> {
    match acts.split_first() {
        None => Step::Done(finish(work)),
        Some((act, later)) => Step::more(move || {
            act(&mut work);
            go_through(work, later, finish)
        }),
    }
}

/// True where the frame waits while a job runs, though jobs wait their turn.
fn one_by_one(capabilities: &TaskCapabilities) -> bool {
    capabilities.parallelism <= 1 && !capabilities.runs_inline
}

/// Hands work to the task port: one step of it where jobs hold up the frame,
/// and all of it elsewhere. [`outcome`] reads what comes back.
pub(crate) fn spawn<T: Send + 'static>(
    task: &mut dyn TaskPort,
    priority: f32,
    rest: Rest<T>,
) -> TaskId {
    if one_by_one(&task.capabilities()) {
        task.spawn(priority, Box::new(move || Box::new(rest())))
    } else {
        task.spawn(
            priority,
            Box::new(move || Box::new(Step::Done(rest().finish()))),
        )
    }
}

/// What came of a job that [`spawn`] handed over, or `None` when the job
/// failed.
pub(crate) fn outcome<T: Send + 'static>(output: TaskOutput) -> Option<Step<T>> {
    output.downcast::<Step<T>>().ok().map(|step| *step)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::InlineTasks;
    use ow_port_task::Job;

    /// A port that runs one job each time it is asked, as a page does.
    #[derive(Default)]
    struct OneByOne(Vec<(TaskId, Job)>, u64);

    impl TaskPort for OneByOne {
        fn capabilities(&self) -> TaskCapabilities {
            TaskCapabilities {
                adapter_name: "one by one".to_owned(),
                parallelism: 1,
                runs_inline: false,
            }
        }

        fn spawn(&mut self, _priority: f32, job: Job) -> TaskId {
            self.1 += 1;
            self.0.push((TaskId(self.1), job));
            TaskId(self.1)
        }

        fn poll(&mut self) -> Vec<(TaskId, TaskOutput)> {
            let next = (!self.0.is_empty()).then(|| self.0.remove(0));
            next.into_iter().map(|(id, job)| (id, job())).collect()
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

    /// Does the work over a port; gives what came of it and how many jobs it
    /// took.
    fn work_over(task: &mut dyn TaskPort) -> (Vec<u32>, u32) {
        let mut rest: Rest<Vec<u32>> = Box::new(|| go_through(vec![0], &ACTS, |done| done));
        for jobs in 1.. {
            spawn(task, 0.0, rest);
            let (_, output) = task.poll().pop().unwrap();
            match outcome(output).unwrap() {
                Step::More(more) => rest = more,
                Step::Done(done) => return (done, jobs),
            }
        }
        unreachable!()
    }

    #[test]
    fn steps_are_jobs_of_their_own_only_where_the_frame_waits_for_them() {
        let all = vec![0, 1, 2, 3];
        assert_eq!(work_over(&mut InlineTasks::new()), (all.clone(), 1));
        assert_eq!(work_over(&mut OneByOne::default()), (all, 4));
    }
}
