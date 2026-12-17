//! The [`TaskEnd`] type: how a task of a shard ended.

/// # Task End
///
/// How a task ended: it ran or hit the cache, or it failed.
///
/// # Examples
///
/// ```
/// use turboshard_plan::TaskEnd;
///
/// assert_eq!(TaskEnd::from(true), TaskEnd::Succeeded);
/// assert_eq!(TaskEnd::from(false), TaskEnd::Failed);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskEnd {
    /// The task ran and passed, or its outputs came from the cache.
    Succeeded,
    /// The task failed.
    Failed,
}

impl From<bool> for TaskEnd {
    fn from(succeeded: bool) -> Self {
        if succeeded {
            Self::Succeeded
        } else {
            Self::Failed
        }
    }
}
