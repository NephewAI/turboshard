//! Properties of the plan command: outputs, weights, `defer-to`, errors and
//! `plan.json`.

mod faults;
mod fleets;
pub(crate) mod helpers;
mod history;
mod hooks;
mod outputs;
mod overlays;
mod pools;
mod properties;
mod selection;
mod sparse;
mod stores;
mod trace_hooks;
mod traces;
mod wall;
