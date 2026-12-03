//! Properties of the terminal logger.

use bolero::check;

use super::TerminalLogger;
use crate::tests::support::{CaseBudget, CaseCount};

/// Installs the logger; only the first install takes effect.
static INSTALLS: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[test]
fn installing_the_logger_again_is_harmless() {
    check!().with_type::<u8>().for_each(|_| {
        if INSTALLS.spend_case() {
            let logger = TerminalLogger::default();
            assert!(format!("{logger:?}").starts_with("TerminalLogger"));
            logger.install_globally();
            assert!(turborepo_log::global_logger().is_some());
        }
    });
}
