//! Batching: ready tasks that share a batch definition run as one tool
//! invocation, and its report splits back per task.
//!
//! Each member stays a turbo task whose command is replaced by a stand-in. The
//! broker runs the batch's command once and answers each stand-in with its
//! member's share of the report. When the report cannot be trusted, each
//! stand-in runs its member's own command instead.
//!
//! A ready member does not start alone. It waits in a pool of its definition's
//! members, which starts one batch when it is full, when no other member can
//! still become ready, or when a free slot would idle.

mod alone;
mod broker;
mod checkstyle;
mod discovery;
mod judge;
mod pool;
mod report;
mod script_path;
mod solo;
mod split;
mod stand_in;
mod tool;

pub(crate) use alone::AloneTally;
pub(crate) use broker::BatchBroker;
pub(crate) use discovery::discover_members;
pub(crate) use pool::{BatchPools, TaskDependents};
pub(crate) use script_path::ScriptPath;

/// The tracing target of the batching lines. The binary prints it at info level
/// whatever the log level is, and it never becomes an annotation.
const BATCH_LOG_TARGET: &str = "turboshard::phase";

#[cfg(test)]
mod batch_tests;
