//! This module holds the state that every setup of a shard shares.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::contexts::SetupContexts;
use crate::expr::ExprClient;
use crate::runner::QueuedPost;
use crate::runner::record::StepMap;
use serde_json::Value;

/// The state that every setup of a shard shares.
pub(crate) struct SharedSetupState {
    /// What the run supplies to the setups.
    pub(crate) contexts: SetupContexts,
    /// The expression helper client of the shard.
    pub(crate) expressions: Arc<ExprClient>,
    /// The `github` context, which is built once.
    pub(crate) github: Value,
    /// The `runner` context, which is built once.
    pub(crate) runner: Value,
    /// The result of every top-level step, which `steps.<id>` reads.
    pub(crate) steps: Arc<Mutex<StepMap>>,
    /// The post steps, in the order in which they registered.
    pub(crate) posts: Mutex<Vec<QueuedPost>>,
    /// The time when the shard's setups began.
    pub(crate) began: Instant,
}

impl SharedSetupState {
    /// Creates the state for a shard's setups from what the run supplies.
    pub(crate) fn new(contexts: SetupContexts) -> Self {
        if let Some(token) = &contexts.token {
            contexts.sink.mask_secret_lines(token);
        }
        Self {
            expressions: Arc::new(ExprClient::new(
                contexts.expressions.clone(),
            )),
            github: contexts.github_value(),
            runner: Value::from(&contexts.runner),
            contexts,
            steps: Arc::default(),
            posts: Mutex::default(),
            began: Instant::now(),
        }
    }

    /// Locks a mutex and takes the value that a panicked holder left.
    pub(crate) fn lock_cell<T>(cell: &Mutex<T>) -> MutexGuard<'_, T> {
        cell.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
