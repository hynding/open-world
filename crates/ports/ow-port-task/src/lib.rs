//! The task port.
//!
//! The core describes a job as a closure and collects its result later. An
//! adapter decides where it runs: a thread pool, a web worker, or straight
//! away on the calling thread. The core must give the same results whichever
//! it is, so jobs never share mutable state.

use std::any::Any;

/// One submitted job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaskId(pub u64);

/// What a job produces. The submitter knows the real type and downcasts it.
pub type TaskOutput = Box<dyn Any + Send>;

/// A job to run.
pub type Job = Box<dyn FnOnce() -> TaskOutput + Send>;

/// What a task adapter can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// The number of jobs that can run at the same time. 1 means jobs run
    /// one after another.
    pub parallelism: u32,
    /// Jobs run inside `spawn` itself, before it returns.
    pub runs_inline: bool,
}

/// What the core needs from a job scheduler.
pub trait TaskPort: Send {
    /// What this adapter can do.
    fn capabilities(&self) -> TaskCapabilities;
    /// Submits a job. `priority` orders waiting jobs, larger first.
    fn spawn(&mut self, priority: f32, job: Job) -> TaskId;
    /// Collects the results of jobs that have finished since the last call,
    /// in the order they finished.
    fn poll(&mut self) -> Vec<(TaskId, TaskOutput)>;
    /// The number of jobs submitted but not yet collected.
    fn pending(&self) -> usize;
}
