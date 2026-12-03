//! Why a capacity names no probe, or two.

/// A capacity that names no probe, or two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CapacityError {
    /// Neither.
    #[error(
        "a capacity needs a probe, and has none; \
         set `runner-group: <name>` or `repo-runners: true`, \
         or leave `capacity` out for no limit"
    )]
    NoProbe,
    /// Both.
    #[error(
        "a capacity has two probes, `runner-group` and `repo-runners`; keep one"
    )]
    TwoProbes,
}
