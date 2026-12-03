//! Why a capability is not exactly one of host, setup and steps.

/// A capability that isn't exactly one of host, setup and steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CapabilityError {
    /// None of the three.
    #[error(
        "a capability needs `host: true`, `setup` or `steps`, and has none; \
         add `setup:` with an action, or `steps:`, or mark it `host: true`"
    )]
    NoKind,
    /// More than one.
    #[error(
        "a capability is exactly one of `host: true`, `setup` and `steps`, \
         and has more than one; keep one"
    )]
    SeveralKinds,
    /// A host with setup keys.
    #[error(
        "`host: true` takes no `after` or `setup-seconds`; \
         remove them, or use `setup` or `steps`"
    )]
    HostWithSetupKeys,
    /// Steps with none listed.
    #[error("`steps` is empty; list a step, or use `host: true`")]
    NoSteps,
    /// `post` without `steps`.
    #[error(
        "`post` needs `steps`; a `setup` action has its own post step, \
         so remove `post`"
    )]
    PostWithoutSteps,
}
