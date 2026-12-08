//! Properties of the application, short of the process itself.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::commands::gate::error::GateError;
use crate::environment::EnvironmentError;
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;
use crate::lib_tests::helpers::shared_mocks::{
    CaptureBuffer, CaseError, StoppedBlocks,
};
use crate::logging::LoggingSetup;
use tracing_subscriber::filter::LevelFilter;

/// The `fail` and `pass` inputs of a gate command, which the generated cases
/// vary.
#[derive(Debug, Clone, TypeGenerator)]
struct GateInputs {
    /// The text of the gate's `fail` input.
    fail: String,
    /// The text of the gate's `pass` input.
    pass: String,
}

impl GateInputs {
    /// Runs the application's command on these inputs and returns its result.
    fn run_gate_application(
        &self,
    ) -> Result<eyre::Result<()>, EnvironmentError> {
        let inputs = [
            ("INPUT_COMMAND", "gate"),
            ("INPUT_FAIL", &self.fail),
            ("INPUT_PASS", &self.pass),
        ];
        let set = |(n, v): (&str, &str)| (String::from(n), String::from(v));
        let pairs = inputs.into_iter().map(set);
        let environment =
            ProcessEnvironment::from_pairs(hosted_step_variables(pairs))?;
        Ok(ActionApplication { environment }.run_command())
    }
}

#[test]
fn a_gate_fails_by_fail_then_passes_by_pass_and_with_neither_is_an_error() {
    check!().with_type::<GateInputs>().for_each(|gate| {
        let blank = |text: &String| text.trim().is_empty();
        let ran = gate.run_gate_application()?;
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
        let report = ActionApplication { environment }.run_command().err();
        assert!(report.is_some());
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_failure_is_annotated_before_commands_stop_on_the_same_stream() {
    check!().with_type::<String>().for_each(|text| {
        let marker: String =
            text.chars().filter(char::is_ascii_alphanumeric).collect();
        let stream = CaptureBuffer::default();
        let subscriber = LoggingSetup::with_level(LevelFilter::ERROR)
            .build_subscriber(stream.clone());
        tracing::subscriber::with_default(subscriber, || {
            ActionApplication::annotate_then_stop(
                &eyre::eyre!(marker.clone()),
                stream.clone(),
            );
        });
        let written = stream.written_text();
        let split = StoppedBlocks::split_stop_blocks(&written);
        assert!(split.open.is_some());
        let annotated = split.outside.iter().any(|line| {
            line.starts_with("::error::") && line.contains(&marker)
        });
        assert!(annotated, "{written:?}");
    });
}
