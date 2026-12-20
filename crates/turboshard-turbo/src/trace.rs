//! Forward tracing: records the files a task's process tree reads, and holds
//! the trace format and the keys that traces are stored under.

mod access;
mod accessors;
mod blob;
mod builder;
mod codec;
mod finish;
mod format;
mod hazard;
mod ignored;
mod key;
mod paths;
mod probe;
mod recorder;
mod resolution;
mod settings;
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

pub use blob::BlobId;
pub use codec::TraceJson;
pub use format::{
    DirectoryListing, FileRead, PathIndex, Trace, TraceIdentity, TraceVersion,
};
pub use hazard::{Hazard, RecordedTrace};
pub use key::{TaskBasis, TraceKey, WeakKey};
pub use recorder::TraceRecorder;
pub use resolution::{PackageResolution, PackageVersion};
pub use settings::{TraceSettings, TraceUnavailable};
