//! A dialogue adapter with no generator.

use ow_port_dialogue::{
    DialogueError, DialoguePort, DialogueRequest, DialogueRequestId, DialogueResponse,
};

/// A dialogue adapter that reports no generator, so the scripted line is
/// always used.
#[derive(Debug, Default)]
pub struct NullDialogue {
    next_id: u64,
    finished: Vec<DialogueResponse>,
}

impl NullDialogue {
    /// A new adapter with nothing queued.
    pub fn new() -> Self {
        Self::default()
    }
}

impl DialoguePort for NullDialogue {
    fn available(&self) -> bool {
        false
    }

    fn request(&mut self, _request: DialogueRequest) -> DialogueRequestId {
        self.next_id += 1;
        let id = DialogueRequestId(self.next_id);
        self.finished.push(DialogueResponse {
            id,
            result: Err(DialogueError::Unavailable),
        });
        id
    }

    fn poll(&mut self) -> Vec<DialogueResponse> {
        std::mem::take(&mut self.finished)
    }
}
