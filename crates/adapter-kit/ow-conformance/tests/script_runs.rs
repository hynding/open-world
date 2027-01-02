//! The checks for adapters that run scripts, tried on a stand-in adapter
//! whose "language" is a list of function names.

use ow_conformance::{self as conformance, ScriptSamples};
use ow_port_script::{
    ScriptCapabilities, ScriptError, ScriptHandle, ScriptHost, ScriptPort, ScriptValue,
};
use std::collections::BTreeMap;

/// An adapter whose scripts are function names separated by spaces; each
/// name it knows behaves as the samples require. `careless` makes it give
/// a wrong answer, to show the checks notice.
#[derive(Default)]
struct Listed {
    next: u64,
    scripts: BTreeMap<ScriptHandle, Vec<String>>,
    careless: bool,
}

impl ScriptPort for Listed {
    fn capabilities(&self) -> ScriptCapabilities {
        ScriptCapabilities {
            adapter_name: "listed".to_owned(),
            language: "names".to_owned(),
            executes: true,
        }
    }

    fn load(&mut self, _name: &str, source: &str) -> Result<ScriptHandle, ScriptError> {
        if source.contains('!') {
            return Err(ScriptError::Compile("1:1 a name cannot hold !".to_owned()));
        }
        self.next += 1;
        let handle = ScriptHandle(self.next);
        self.scripts.insert(
            handle,
            source.split_whitespace().map(str::to_owned).collect(),
        );
        Ok(handle)
    }

    fn unload(&mut self, script: ScriptHandle) -> Result<(), ScriptError> {
        self.scripts
            .remove(&script)
            .map(|_| ())
            .ok_or(ScriptError::UnknownScript(script))
    }

    fn has_function(&self, script: ScriptHandle, function: &str) -> bool {
        self.scripts
            .get(&script)
            .is_some_and(|names| names.iter().any(|name| name == function))
    }

    fn call(
        &mut self,
        script: ScriptHandle,
        function: &str,
        arguments: &[ScriptValue],
        host: &mut dyn ScriptHost,
        operation_budget: u64,
    ) -> Result<ScriptValue, ScriptError> {
        if !self.scripts.contains_key(&script) {
            return Err(ScriptError::UnknownScript(script));
        }
        if !self.has_function(script, function) {
            return Err(ScriptError::UnknownFunction(function.to_owned()));
        }
        match (function, arguments) {
            ("add_one", [ScriptValue::Int(n)]) => {
                Ok(ScriptValue::Int(n + if self.careless { 2 } else { 1 }))
            }
            ("pass", [value]) => host
                .call_host("echo", std::slice::from_ref(value))
                .map_err(ScriptError::Runtime),
            ("twice", []) => {
                for _ in 0..2 {
                    host.call_host("count", &[]).map_err(ScriptError::Runtime)?;
                }
                Ok(ScriptValue::Unit)
            }
            ("spin", []) => {
                let mut used = 0_u64;
                while used <= operation_budget {
                    used += 1;
                }
                Err(ScriptError::BudgetExceeded)
            }
            _ => Err(ScriptError::Runtime(
                "the script raised an error".to_owned(),
            )),
        }
    }
}

const SAMPLES: ScriptSamples<'static> = ScriptSamples {
    source: "add_one pass twice spin fail",
    broken: "add_one!",
};

#[test]
fn an_adapter_that_runs_the_samples_passes() {
    let mut port = Listed::default();
    conformance::check_script(&mut port).into_result().unwrap();
    let report = conformance::check_script_runs(&mut port, &SAMPLES);
    assert!(report.check_count() >= 9);
    report.into_result().unwrap();
}

#[test]
fn a_wrong_answer_is_noticed() {
    let mut port = Listed {
        careless: true,
        ..Listed::default()
    };
    let report = conformance::check_script_runs(&mut port, &SAMPLES);
    assert!(!report.failures().is_empty());
}
