//! Forward tracing: records the files a task's process tree reads, and holds
//! the trace format and the keys that traces are stored under.

mod access;
mod accessors;
mod blob;
mod blob_reader;
mod builder;
mod bundle;
mod checker;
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
mod judging;
mod key;
mod listing_match;
mod listings;
mod lock;
mod lock_key;
mod log_hazards;
mod manifest;
mod matching;
mod memory_head;
mod miss;
mod outside;
mod paths;
mod probe;
mod program_tally;
mod reads;
mod recorder;
mod repo_path;
mod repo_root;
mod resolution;
mod settings;
mod shim_log;
mod shim_replay;
mod stored;
mod subpaths;
mod system_paths;
#[cfg(feature = "mock")]
mod test_shim;
mod tracked;
mod tracked_index;
mod tracked_listings;
mod tracked_names;
mod verdict;
mod wanted;
mod watched;
mod whole_listing;
mod workspace_file;

pub use blob::BlobId;
pub use bundle::TraceBundle;
pub use codec::TraceJson;
pub use finder::TraceFinder;
pub use findings::{MissPath, TraceFindings};
pub use format::{
    DirectoryListing, FileRead, ManifestRead, PathIndex, Trace, TraceIdentity,
    TraceVersion,
};
pub use hazard::{Hazard, RecordedTrace};
pub use head::{GitHead, HeadView};
pub use installed::InstalledSets;
pub use judging::{TraceBytes, TraceJudging};
pub use key::{BundleKey, BundlePart, TaskBasis, WeakKey};
pub use lock::LockClosures;
pub use manifest::ManifestFingerprint;
pub use matching::{MatchContext, TraceMatcher};
pub use memory_head::MemoryHead;
pub use miss::{MissKind, TraceMiss};
pub use recorder::TraceRecorder;
pub use resolution::{PackageResolution, PackageVersion};
pub use settings::{ShardTracing, TraceSettings, TraceUnavailable};
pub use stored::{StoredBundle, StoredTrace};
#[cfg(feature = "mock")]
pub use test_shim::TestShim;
