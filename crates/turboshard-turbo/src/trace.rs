//! Forward tracing: records the files a task's process tree reads, and holds
//! the trace format and the keys that traces are stored under.

mod access;
mod finish;
mod format;
mod key;
mod paths;
mod recorder;
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod watching;
#[cfg(not(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
#[path = "trace/watching_unsupported.rs"]
mod watching;

pub use finish::{Hazard, RecordedTrace};
pub use format::{
    BlobId, DirectoryListing, FileRead, PathIndex, Trace, TraceIdentity, TraceVersion,
};
pub use key::{TaskBasis, TraceKey, WeakKey};
pub use paths::{PackageResolution, PackageVersion};
pub use recorder::{TraceRecorder, TraceSettings, TraceUnavailable};
