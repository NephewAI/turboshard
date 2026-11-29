//! Properties of the task output sinks.

use bolero::check;

use super::TaskOutput;
use crate::tests::support::{Budget, Cases};

/// Installs the sinks; only the first install takes effect.
static INSTALLS: Budget = Budget::of(Cases::SOME);

#[test]
fn installing_the_sinks_again_is_harmless() {
    check!().with_type::<u8>().for_each(|_| {
        if INSTALLS.spend() {
            TaskOutput::install();
        }
    });
}
