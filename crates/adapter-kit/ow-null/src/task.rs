//! A task adapter that runs each job straight away.

use ow_port_task::{Job, TaskCapabilities, TaskId, TaskOutput, TaskPort};

/// A task adapter with no threads. Each job runs inside `spawn`, and its
/// result waits for the next `poll`. Results arrive in submission order, which
/// makes headless runs repeatable.
#[derive(Default)]
pub struct InlineTasks {
    next_id: u64,
    finished: Vec<(TaskId, TaskOutput)>,
}

impl InlineTasks {
    /// A new adapter with nothing queued.
    pub fn new() -> Self {
        Self::default()
    }
}

impl TaskPort for InlineTasks {
    fn capabilities(&self) -> TaskCapabilities {
        TaskCapabilities {
            adapter_name: "inline".to_owned(),
            parallelism: 1,
            runs_inline: true,
        }
    }

    fn spawn(&mut self, _priority: f32, job: Job) -> TaskId {
        self.next_id += 1;
        let id = TaskId(self.next_id);
        self.finished.push((id, job()));
        id
    }

    fn poll(&mut self) -> Vec<(TaskId, TaskOutput)> {
        std::mem::take(&mut self.finished)
    }

    fn pending(&self) -> usize {
        self.finished.len()
    }
}
