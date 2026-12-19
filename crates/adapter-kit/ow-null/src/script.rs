//! A scripting adapter that runs nothing.

use ow_port_script::{
    ScriptCapabilities, ScriptError, ScriptHandle, ScriptHost, ScriptPort, ScriptValue,
};
use std::collections::BTreeSet;

/// A scripting adapter with no interpreter. Scripts load so that packages
/// validate, but no function exists and every call reports that scripts
/// cannot run.
#[derive(Debug, Default)]
pub struct NullScript {
    next_id: u64,
    loaded: BTreeSet<ScriptHandle>,
}

impl NullScript {
    /// A new adapter with no scripts.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ScriptPort for NullScript {
    fn capabilities(&self) -> ScriptCapabilities {
        ScriptCapabilities {
            adapter_name: "null".to_owned(),
            language: String::new(),
            executes: false,
        }
    }

    fn load(&mut self, _name: &str, _source: &str) -> Result<ScriptHandle, ScriptError> {
        self.next_id += 1;
        let handle = ScriptHandle(self.next_id);
        self.loaded.insert(handle);
        Ok(handle)
    }

    fn unload(&mut self, script: ScriptHandle) -> Result<(), ScriptError> {
        if self.loaded.remove(&script) {
            Ok(())
        } else {
            Err(ScriptError::UnknownScript(script))
        }
    }

    fn has_function(&self, _script: ScriptHandle, _function: &str) -> bool {
        false
    }

    fn call(
        &mut self,
        script: ScriptHandle,
        _function: &str,
        _arguments: &[ScriptValue],
        _host: &mut dyn ScriptHost,
        _operation_budget: u64,
    ) -> Result<ScriptValue, ScriptError> {
        if self.loaded.contains(&script) {
            Err(ScriptError::Unsupported)
        } else {
            Err(ScriptError::UnknownScript(script))
        }
    }
}
