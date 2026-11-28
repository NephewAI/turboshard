//! What every setup of a shard shares.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use crate::actions::setups::context::Contexts;
use crate::actions::setups::expr::Value;
use crate::actions::setups::node::PostStep;
use crate::actions::setups::scope::StepMap;

/// What every setup of a shard shares.
pub(crate) struct Shared {
    /// What the run supplies.
    pub(crate) contexts: Contexts,
    /// The `github` context, made once.
    pub(crate) github: Value,
    /// The `runner` context, made once.
    pub(crate) runner: Value,
    /// Every top-level step's result, for `steps.<id>`.
    pub(crate) steps: Arc<Mutex<StepMap>>,
    /// Post steps, in the order they registered.
    pub(crate) posts: Mutex<Vec<PostStep>>,
    /// Numbers the steps' file directories.
    pub(crate) serial: AtomicU64,
    /// When the shard's setups began.
    pub(crate) began: Instant,
}

impl Shared {
    /// The state for a shard's setups, from what the run supplies.
    pub(crate) fn new(contexts: Contexts) -> Self {
        if let Some(token) = &contexts.token {
            contexts.sink.mask(token);
        }
        Self {
            github: contexts.github_value(),
            runner: contexts.runner_value(),
            contexts,
            steps: Arc::default(),
            posts: Mutex::default(),
            serial: AtomicU64::new(0),
            began: Instant::now(),
        }
    }

    /// Locks a mutex, taking what a panicked holder left.
    pub(crate) fn lock<T>(cell: &Mutex<T>) -> MutexGuard<'_, T> {
        cell.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The next serial number.
    pub(crate) fn next(&self) -> u64 {
        self.serial.fetch_add(1, Ordering::Relaxed)
    }
}
