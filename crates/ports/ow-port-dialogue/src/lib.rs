//! The dialogue port.
//!
//! Dialogue is scripted by default. This optional port lets an adapter supply
//! generated lines from a language model. The core always has a scripted line
//! to fall back on, so nothing waits on this port.

use std::fmt;

/// One requested line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DialogueRequestId(pub u64);

/// Why a line could not be generated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogueError {
    /// No generator is available. The scripted line is used.
    Unavailable,
    /// The generator failed; the text says why.
    Failed(String),
    /// The generated line broke the content limits and was withheld.
    Rejected,
}

impl fmt::Display for DialogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => write!(f, "no dialogue generator is available"),
            Self::Failed(why) => write!(f, "dialogue generation failed: {why}"),
            Self::Rejected => write!(f, "the generated line was withheld by the content limits"),
        }
    }
}

impl std::error::Error for DialogueError {}

/// What to generate a line for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueRequest {
    /// Who is speaking, as a short description such as `lifeguard, on duty`.
    pub speaker: String,
    /// What is going on, in a sentence or two.
    pub situation: String,
    /// What the player said or did, if anything.
    pub player_line: Option<String>,
    /// The line to use if generation fails.
    pub scripted_fallback: String,
    /// The longest reply wanted, in characters.
    pub max_characters: u32,
}

/// A finished request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueResponse {
    /// The request this answers.
    pub id: DialogueRequestId,
    /// The generated line, or the failure.
    pub result: Result<String, DialogueError>,
}

/// What the core needs from an optional dialogue generator.
pub trait DialoguePort: Send {
    /// True when a generator is connected and ready.
    fn available(&self) -> bool;
    /// Asks for a line. The result arrives through [`DialoguePort::poll`].
    fn request(&mut self, request: DialogueRequest) -> DialogueRequestId;
    /// Collects every request that has finished since the last call.
    fn poll(&mut self) -> Vec<DialogueResponse>;
}
