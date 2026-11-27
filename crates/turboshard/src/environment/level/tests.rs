//! Properties of the log level.

use bolero::check;

use super::LogLevel;
use crate::environment::{Environment, EnvironmentError, VarName, VarValue};

#[test]
fn the_log_level_is_turboshard_log_else_debug_under_runner_debug_else_warn() {
    check!()
        .with_type::<(Option<LogLevel>, bool, bool)>()
        .for_each(|(level, debug, shout)| {
            let text = level.map(|l| format!("{l:?}").to_lowercase());
            let text = text.map(|t| if *shout { t.to_uppercase() } else { t });
            let debug = debug
                .then(|| (VarName::from("RUNNER_DEBUG"), VarValue::from("1")));
            let log = text
                .map(|t| (VarName::from("TURBOSHARD_LOG"), VarValue::from(t)));
            let environment =
                Environment::from_pairs(debug.iter().cloned().chain(log))?;
            let fallback = if debug.is_some() {
                LogLevel::Debug
            } else {
                LogLevel::Warn
            };
            assert_eq!(environment.log, level.unwrap_or(fallback));
            Ok::<(), EnvironmentError>(())
        });
}
