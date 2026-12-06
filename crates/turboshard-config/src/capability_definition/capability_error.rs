//! Why a capability is not exactly one of host and steps.

/// A capability that isn't exactly one of host and steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CapabilityError {
    /// Neither.
    #[error(
        "a capability needs `host: true` or `steps`, and has neither; \
         add `steps:`, or mark it `host: true`"
    )]
    NoKind,
    /// Both.
    #[error(
        "a capability is exactly one of `host: true` and `steps`, \
         and has both; keep one"
    )]
    SeveralKinds,
    /// A host with setup keys.
    #[error(
        "`host: true` takes no `after` or `setup-seconds`; \
         remove them, or use `steps`"
    )]
    HostWithSetupKeys,
    /// Steps with none listed.
    #[error("`steps` is empty; list a step, or use `host: true`")]
    NoSteps,
    /// `post` without `steps`.
    #[error("`post` needs `steps`; list the steps, or remove `post`")]
    PostWithoutSteps,
}
