//! Properties of the log level.

use bolero::check;

use super::LogLevel;
use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::tests::support::hosted_step_variables;

#[test]
fn the_log_level_is_turboshard_log_else_debug_under_runner_debug_else_warn() {
    check!()
        .with_type::<(Option<LogLevel>, bool, bool)>()
        .for_each(|(level, debug, shout)| {
            let text = level.map(|l| format!("{l:?}").to_lowercase());
            let text = text.map(|t| if *shout { t.to_uppercase() } else { t });
            let debug = debug
                .then(|| (String::from("RUNNER_DEBUG"), String::from("1")));
            let log = text.map(|t| (String::from("TURBOSHARD_LOG"), t));
            let environment = ProcessEnvironment::from_pairs(
                hosted_step_variables(debug.iter().cloned().chain(log)),
            )?;
            let fallback = if debug.is_some() {
                LogLevel::Debug
            } else {
                LogLevel::Warn
            };
            assert_eq!(environment.log, level.unwrap_or(fallback));
            Ok::<(), EnvironmentError>(())
        });
}
