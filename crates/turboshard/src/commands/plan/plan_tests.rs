//! Properties of the plan command: outputs, weights, `defer-to`, errors and
//! `plan.json`.

mod affected;
mod base;
mod defer;
mod defer_fails;
mod event;
mod fault_setups;
mod faults;
mod fleets;
pub(crate) mod helpers;
mod live;
mod outputs;
mod queued;
mod recent;
mod recipes;
mod replan;
mod store_fails;
mod vars;
mod workflow_ref;
