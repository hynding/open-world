//! The scripting port.
//!
//! Scenarios and packages carry logic as scripts. The core loads a script,
//! calls its functions with plain values, and offers a fixed set of host
//! functions back. Scripts run sandboxed: they can reach the simulation only
//! through the host, and each call has an operation budget.

use std::fmt;

/// A loaded script.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScriptHandle(pub u64);

/// A value passed between the core and a script.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptValue {
    /// No value.
    Unit,
    /// True or false.
    Bool(bool),
    /// A whole number.
    Int(i64),
    /// A number with a fraction.
    Float(f64),
    /// Text.
    Text(String),
    /// An ordered list.
    List(Vec<ScriptValue>),
}

/// Why a script call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptError {
    /// The script is not loaded.
    UnknownScript(ScriptHandle),
    /// The script has no function of that name.
    UnknownFunction(String),
    /// The source did not compile; the text gives the position and reason.
    Compile(String),
    /// The script raised an error while running.
    Runtime(String),
    /// The script used more operations than its budget allows.
    BudgetExceeded,
    /// The adapter cannot run scripts.
    Unsupported,
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownScript(s) => write!(f, "unknown script {}", s.0),
            Self::UnknownFunction(name) => write!(f, "script has no function named {name}"),
            Self::Compile(why) => write!(f, "script did not compile: {why}"),
            Self::Runtime(why) => write!(f, "script failed: {why}"),
            Self::BudgetExceeded => write!(f, "script exceeded its operation budget"),
            Self::Unsupported => write!(f, "this adapter cannot run scripts"),
        }
    }
}

impl std::error::Error for ScriptError {}

/// What a scripting adapter can do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptCapabilities {
    /// A name for logs.
    pub adapter_name: String,
    /// The language scripts are written in, or empty when scripts cannot run.
    pub language: String,
    /// Scripts can actually be run. False for the null adapter.
    pub executes: bool,
}

/// The functions a script may call back into. The core implements this.
pub trait ScriptHost {
    /// Calls a host function by name. Unknown names are an error, which stops
    /// the script.
    fn call_host(
        &mut self,
        function: &str,
        arguments: &[ScriptValue],
    ) -> Result<ScriptValue, String>;
}

/// What the core needs from a scripting engine.
pub trait ScriptPort: Send {
    /// What this adapter can do.
    fn capabilities(&self) -> ScriptCapabilities;
    /// Compiles a script. `name` is used in error messages.
    fn load(&mut self, name: &str, source: &str) -> Result<ScriptHandle, ScriptError>;
    /// Unloads a script.
    fn unload(&mut self, script: ScriptHandle) -> Result<(), ScriptError>;
    /// True when the script defines a function of that name.
    fn has_function(&self, script: ScriptHandle, function: &str) -> bool;
    /// Calls a function, allowing at most `operation_budget` operations.
    fn call(
        &mut self,
        script: ScriptHandle,
        function: &str,
        arguments: &[ScriptValue],
        host: &mut dyn ScriptHost,
        operation_budget: u64,
    ) -> Result<ScriptValue, ScriptError>;
}
