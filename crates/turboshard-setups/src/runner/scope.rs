//! What a capability's steps see: what it inherited and what they wrote.

use std::sync::{Arc, Mutex};

use crate::running::exports::SetupExports;

/// A capability's effects: what it inherited and what its own steps wrote.
#[derive(Debug, Default)]
pub(crate) struct CapabilityScope {
    /// What the setups it waited for left.
    pub(crate) inherited: SetupExports,
    /// What its own steps wrote.
    pub(crate) own: SetupExports,
}

/// A scope shared by a setup's steps and its post steps.
pub(crate) type ScopeCell = Arc<Mutex<CapabilityScope>>;

impl CapabilityScope {
    /// What a step sees: inherited, then own.
    pub(crate) fn view_as_step(&self) -> SetupExports {
        let mut all = self.inherited.clone();
        all.overlay_later(&self.own);
        all
    }
}
