//! Batching: ready tasks that share a batch definition run as one tool
//! invocation, and its report splits back per task.
//!
//! Each member stays a turbo task whose command is replaced by a stand-in. The
//! broker runs the batch's command once and answers each stand-in with its
//! member's share of the report. When the report cannot be trusted, each
//! stand-in runs its member's own command instead.

mod broker;
mod checkstyle;
mod discovery;
mod report;
mod split;
mod stand_in;
mod tool;

pub(crate) use broker::BatchBroker;
pub(crate) use discovery::discover_members;

#[cfg(test)]
mod batch_tests;
