use std::collections::BTreeSet;
use std::sync::Mutex;

use turboshard_plan::CapName;

use crate::readiness::{Exports, Readiness, Waiting};

/// A readiness that records every wait.
#[derive(Default)]
pub(in crate::turbo) struct Recording {
    /// The needs of each wait.
    asked: Mutex<BTreeSet<BTreeSet<CapName>>>,
}

impl Recording {
    /// The distinct needs asked so far.
    pub(in crate::turbo) fn asked(&self) -> BTreeSet<BTreeSet<CapName>> {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }
}

impl Readiness for Recording {
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting {
        self.asked
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(needs.clone());
        Box::pin(async { Ok(Exports::default()) })
    }
}
