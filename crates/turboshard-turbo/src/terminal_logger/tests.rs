//! Properties of the terminal logger.

use bolero::check;

use super::TerminalLogger;

#[test]
fn installing_the_logger_again_is_harmless() {
    check!()
        .with_type::<u8>()
        .with_iterations(12)
        .for_each(|_| {
            let logger = TerminalLogger::default();
            assert!(format!("{logger:?}").starts_with("TerminalLogger"));
            logger.install_globally();
            assert!(turborepo_log::global_logger().is_some());
        });
}
