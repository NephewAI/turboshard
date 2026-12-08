//! Properties of the log level read at startup.

use bolero::{check, produce};
use tracing_subscriber::filter::LevelFilter;

use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::lib_tests::helpers::shared_mocks::{
    generate_log_levels, hosted_step_variables,
};

#[test]
fn the_log_level_is_turboshard_log_else_debug_under_runner_debug_else_warn() {
    check!()
        .with_generator((
            generate_log_levels(),
            produce::<(bool, bool, bool)>(),
        ))
        .for_each(|(level, (named, debug, shout))| {
            let text = level.to_string().to_lowercase();
            let text = if *shout { text.to_uppercase() } else { text };
            let debug = debug
                .then(|| (String::from("RUNNER_DEBUG"), String::from("1")));
            let log = named.then(|| (String::from("TURBOSHARD_LOG"), text));
            let environment = ProcessEnvironment::from_pairs(
                hosted_step_variables(debug.iter().cloned().chain(log)),
            )?;
            let fallback = if debug.is_some() {
                LevelFilter::DEBUG
            } else {
                LevelFilter::WARN
            };
            let expected = if *named { *level } else { fallback };
            assert_eq!(environment.log, expected);
            Ok::<(), EnvironmentError>(())
        });
}
