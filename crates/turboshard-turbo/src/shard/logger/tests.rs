//! Properties of installing the terminal logger.

use bolero::check;

use super::TerminalLogger;

#[test]
fn installing_any_number_of_times_leaves_turbos_global_logger_set() {
    check!()
        .with_generator(1..4usize)
        .exhaustive()
        .for_each(|times| {
            let installs = (0..*times).map(|_| TerminalLogger::default());
            installs.for_each(TerminalLogger::install_globally);
            assert!(turborepo_log::global_logger().is_some());
        });
}
