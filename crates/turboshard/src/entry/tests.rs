//! Properties of the entry point, short of the process itself.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::environment::{EnvironmentError, VarName, VarValue};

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
    Environment(#[from] EnvironmentError),
    /// The command failed in a way the property didn't expect.
    #[error("the command failed: {0}")]
    Command(String),
}

/// What running the entry gave.
type Ran = Result<ExitCode, Failure>;

impl GateInputs {
    /// Runs the entry on these inputs.
    fn execute(&self) -> Result<Ran, EnvironmentError> {
        let inputs = [
            ("INPUT_COMMAND", "gate"),
            ("INPUT_FAIL", &self.fail),
            ("INPUT_PASS", &self.pass),
        ];
        let set = |(n, v): (&str, &str)| (VarName::from(n), VarValue::from(v));
        let environment = Environment::from_pairs(inputs.into_iter().map(set))?;
        Ok(Entry::execute(&environment))
    }
}

#[test]
fn a_gate_exits_by_fail_then_pass_and_with_neither_is_a_config_error() {
    check!().with_type::<GateInputs>().for_each(|gate| {
        let blank = |text: &String| text.trim().is_empty();
        let expected = match (blank(&gate.fail), blank(&gate.pass)) {
            (false, _) => Ok(Exit::TaskFailed),
            (true, false) => Ok(Exit::Success),
            (true, true) => Err(Exit::Config),
        };
        match (gate.execute()?, expected) {
            (Ok(code), Ok(exit)) => {
                assert_eq!(format!("{code:?}"), format!("{:?}", exit.code()));
            }
            (Err(failure), Err(exit)) => assert_eq!(failure.exit(), exit),
            (other, _) => return Err(CaseError::Command(format!("{other:?}"))),
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_unknown_or_missing_command_is_a_config_error_and_unbuilt_ones_are_not() {
    check!().with_type::<Option<String>>().for_each(|command| {
        let set = |c: &String| {
            (VarName::from("INPUT_COMMAND"), VarValue::from(c.as_str()))
        };
        let environment = Environment::from_pairs(command.iter().map(set))?;
        let report = Entry::execute(&environment).err();
        let expected = match command.as_deref().map(str::trim) {
            Some(text) if ["plan", "run", "install"].contains(&text) => {
                Exit::Other
            }
            _ => Exit::Config,
        };
        assert_eq!(report.map(|failure| failure.exit()), Some(expected));
        Ok::<(), CaseError>(())
    });
}
