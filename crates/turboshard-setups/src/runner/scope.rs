//! This module holds what a capability's steps see: the effects that they
//! inherited and the ones that they wrote.

use std::sync::{Arc, Mutex};

use crate::running::exports::SetupExports;

/// The effects of a capability: what it inherited and what its own steps wrote.
#[derive(Debug, Default)]
pub(crate) struct CapabilityScope {
    /// The effects of the setups that this capability waited for.
    pub(crate) inherited: SetupExports,
    /// The effects of the capability's own steps.
    pub(crate) own: SetupExports,
}

/// A scope that a setup's steps and post steps share.
pub(crate) type ScopeCell = Arc<Mutex<CapabilityScope>>;

impl CapabilityScope {
    /// Returns what a step sees, which is the inherited effects followed by the
    /// own ones.
    pub(crate) fn view_as_step(&self) -> SetupExports {
        let mut all = self.inherited.clone();
        all.overlay_later(&self.own);
        all
    }
}
