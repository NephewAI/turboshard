//! Forward tracing: records the files a task's process tree reads, and holds
//! the trace format and the keys that traces are stored under.

mod access;
mod accessors;
mod blob;
mod builder;
mod bundle;
mod candidates;
mod codec;
mod finder;
mod findings;
mod finish;
mod format;
mod hazard;
mod head;
mod hollow;
mod ignored;
mod installed;
mod key;
mod listing_match;
mod listings;
mod lock;
mod lock_key;
mod manifest;
mod matching;
mod memory_head;
mod miss;
mod paths;
mod probe;
mod reads;
mod recorder;
mod resolution;
mod settings;
mod subpaths;
mod tool_state;
mod tracked;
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
mod whole_listing;
mod workspace_file;

pub use blob::BlobId;
pub use bundle::TraceBundle;
pub use codec::TraceJson;
pub use finder::TraceFinder;
pub use findings::TraceFindings;
pub use format::{
    DirectoryListing, FileRead, ManifestRead, PathIndex, Trace, TraceIdentity,
    TraceVersion,
};
pub use hazard::{Hazard, RecordedTrace};
pub use head::{GitHead, HeadView};
pub use key::{BundleKey, TaskBasis, WeakKey};
pub use lock::LockClosures;
pub use manifest::ManifestFingerprint;
pub use matching::{MatchContext, TraceMatcher};
pub use memory_head::MemoryHead;
pub use miss::{MissKind, TraceMiss};
pub use recorder::TraceRecorder;
pub use resolution::{PackageResolution, PackageVersion};
pub use settings::{TraceSettings, TraceUnavailable};
