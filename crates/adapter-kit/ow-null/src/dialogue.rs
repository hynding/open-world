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

/// A generator that answers from a list of lines, in turn, a call to
/// [`DialoguePort::poll`] later: for tests, and to try the port without a
/// language model behind it.
#[derive(Debug, Default)]
pub struct ScriptedDialogue {
    lines: Vec<String>,
    requests: Vec<DialogueRequest>,
    waiting: Vec<DialogueResponse>,
}

impl ScriptedDialogue {
    /// A generator that says these lines over and over.
    pub fn new(lines: impl IntoIterator<Item = String>) -> Self {
        Self {
            lines: lines.into_iter().collect(),
            ..Self::default()
        }
    }

    /// Everything that was asked for, in order.
    pub fn requests(&self) -> &[DialogueRequest] {
        &self.requests
    }
}

impl DialoguePort for ScriptedDialogue {
    fn available(&self) -> bool {
        !self.lines.is_empty()
    }

    fn request(&mut self, request: DialogueRequest) -> DialogueRequestId {
        let id = DialogueRequestId(self.requests.len() as u64 + 1);
        let most = request.max_characters as usize;
        let line = self
            .lines
            .get(self.requests.len() % self.lines.len().max(1))
            .map(|line| line.chars().take(most).collect())
            .ok_or(DialogueError::Unavailable);
        self.requests.push(request);
        self.waiting.push(DialogueResponse { id, result: line });
        id
    }

    fn poll(&mut self) -> Vec<DialogueResponse> {
        std::mem::take(&mut self.waiting)
    }
}
