//! Properties of the entry point, short of the process itself.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::commands::GateError;
use crate::environment::EnvironmentError;
use crate::tests::support::hosted_step_variables;

/// A gate's `fail` and `pass` inputs.
#[derive(Debug, Clone, TypeGenerator)]
struct GateInputs {
    /// The `fail` input.
    fail: String,
    /// The `pass` input.
    pass: String,
}

/// Why a property's setup went wrong.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// The environment didn't build.
    #[error(transparent)]
    ProcessEnvironment(#[from] EnvironmentError),
}

impl GateInputs {
    /// Runs the entry on these inputs.
    fn run_gate_entry(&self) -> Result<eyre::Result<()>, EnvironmentError> {
        let inputs = [
            ("INPUT_COMMAND", "gate"),
            ("INPUT_FAIL", &self.fail),
            ("INPUT_PASS", &self.pass),
        ];
        let set = |(n, v): (&str, &str)| (String::from(n), String::from(v));
        let pairs = inputs.into_iter().map(set);
        let environment =
            ProcessEnvironment::from_pairs(hosted_step_variables(pairs))?;
        Ok(ProcessEntry::run_command_on_runtime(&environment))
    }
}

#[test]
fn a_gate_fails_by_fail_then_passes_by_pass_and_with_neither_is_an_error() {
    check!().with_type::<GateInputs>().for_each(|gate| {
        let blank = |text: &String| text.trim().is_empty();
        let ran = gate.run_gate_entry()?;
        let said = ran.as_ref().err().map(ToString::to_string);
        let nothing = GateError::NothingToJudge.to_string();
        match (blank(&gate.fail), blank(&gate.pass)) {
            (false, _) => {
                assert!(said.is_some_and(|s| s.starts_with("the gate failed")));
            }
            (true, false) => assert!(ran.is_ok()),
            (true, true) => assert_eq!(said, Some(nothing)),
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_unknown_or_missing_command_is_an_error() {
    check!().with_type::<Option<String>>().for_each(|command| {
        let set = |c: &String| {
            (String::from("INPUT_COMMAND"), String::from(c.as_str()))
        };
        let environment = ProcessEnvironment::from_pairs(
            hosted_step_variables(command.iter().map(set)),
        )?;
        let report = ProcessEntry::run_command_on_runtime(&environment).err();
        assert!(report.is_some());
        Ok::<(), CaseError>(())
    });
}
