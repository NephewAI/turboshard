//! Properties of the task output sinks.

use bolero::check;

use super::TaskOutput;
use crate::tests::support::{CaseBudget, CaseCount};

/// Installs the sinks; only the first install takes effect.
static INSTALLS: CaseBudget = CaseBudget::with_cases(CaseCount::SOME);

#[test]
fn installing_the_sinks_again_is_harmless() {
    check!().with_type::<u8>().for_each(|_| {
        if INSTALLS.spend_case() {
            TaskOutput::install_sinks();
            assert!(turborepo_log::global_logger().is_some());
        }
    });
}
