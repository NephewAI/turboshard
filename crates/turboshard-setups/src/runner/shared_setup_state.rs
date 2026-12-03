//! What every setup of a shard shares.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::capability_scope::StepMap;
use crate::expr::ExprClient;
use crate::runner::QueuedPost;
use crate::setup_contexts::SetupContexts;
use serde_json::Value;

/// What every setup of a shard shares.
pub(crate) struct SharedSetupState {
    /// What the run supplies.
    pub(crate) contexts: SetupContexts,
    /// The shard's expression helper.
    pub(crate) expressions: Arc<ExprClient>,
    /// The `github` context, made once.
    pub(crate) github: Value,
    /// The `runner` context, made once.
    pub(crate) runner: Value,
    /// Every top-level step's result, for `steps.<id>`.
    pub(crate) steps: Arc<Mutex<StepMap>>,
    /// Post steps, in the order they registered.
    pub(crate) posts: Mutex<Vec<QueuedPost>>,
    /// When the shard's setups began.
    pub(crate) began: Instant,
}

impl SharedSetupState {
    /// The state for a shard's setups, from what the run supplies.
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

    /// Locks a mutex, taking what a panicked holder left.
    pub(crate) fn lock_cell<T>(cell: &Mutex<T>) -> MutexGuard<'_, T> {
        cell.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
