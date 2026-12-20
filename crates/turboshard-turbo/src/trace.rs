//! Forward tracing: records the files a task's process tree reads, and holds
//! the trace format and the keys that traces are stored under.

mod access;
mod accessors;
mod blob;
mod bundle;
mod builder;
mod codec;
mod finish;
mod format;
mod hazard;
mod ignored;
mod finder;
mod head;
mod key;
mod lock;
mod matching;
mod manifest;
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
pub use bundle::TraceBundle;
pub use manifest::ManifestFingerprint;
pub use codec::TraceJson;
pub use format::{
    DirectoryListing, FileRead, ManifestRead, PathIndex, Trace, TraceIdentity,
    TraceVersion,
};
pub use hazard::{Hazard, RecordedTrace};
pub use finder::{TraceFinder, TraceFindings};
pub use head::{GitHead, HeadView, MemoryHead};
pub use lock::LockClosures;
pub use matching::{MatchContext, MissKind, TraceMatcher, TraceMiss};
pub use key::{BundleKey, TaskBasis, WeakKey};
pub use recorder::TraceRecorder;
pub use resolution::{PackageResolution, PackageVersion};
pub use settings::{TraceSettings, TraceUnavailable};
