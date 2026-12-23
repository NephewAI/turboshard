//! The types of the members that wait in pools.

use std::sync::Arc;

use tokio::sync::oneshot;
use turboshard_plan::{BatchDefinition, TaskKey, TaskName};

use super::decision::PoolRelease;

/// A member that waits in its pool.
pub(super) struct Waiter {
    /// The member's task.
    pub(super) task: TaskKey,
    /// The member's priority, lowest first.
    pub(super) priority: f64,
    /// Opens the member's gate once its batch starts.
    pub(super) open: oneshot::Sender<()>,
}

/// The members of one task name that wait together.
pub(super) struct Pool {
    /// The definition that the members share.
    pub(super) definition: Arc<BatchDefinition>,
    /// The members, in the order they arrived.
    pub(super) held: Vec<Waiter>,
}

/// The pool that starts its batch next, and why.
pub(super) struct NextRelease {
    /// The task name of the pool.
    pub(super) name: TaskName,
    /// Why its batch starts.
    pub(super) why: PoolRelease,
    /// The member of the best priority.
    pub(super) first: TaskKey,
    /// The best priority among its members, lowest first.
    pub(super) best: f64,
}
