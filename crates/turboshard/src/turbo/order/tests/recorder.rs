//! A readiness that records what each gate asked for.

use std::collections::BTreeSet;
use std::sync::Mutex;

use turboshard_plan::{CapName, EnvVar};

use crate::readiness::{EnvValue, Exports, Readiness, Waiting};

/// Records what each gate asked for, and exports one variable and a directory.
#[derive(Default)]
pub(super) struct Recorder {
    /// The needs of each wait, in order.
    asked: Mutex<Vec<BTreeSet<CapName>>>,
}

impl Readiness for Recorder {
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(needs.clone());
        let mut exports = Exports::default();
        exports.path.push("/exported".into());
        exports
            .env
            .insert(EnvVar::from("A"), EnvValue::from("export"));
        Box::pin(async move { Ok(exports) })
    }
}
