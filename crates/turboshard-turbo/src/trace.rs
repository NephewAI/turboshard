//! Forward tracing: records the files a task's process tree reads, and holds
//! the trace format and the keys that traces are stored under.
//!
//! A trace only matters when turbo's own cache missed, so it must account for
//! everything turbo hashes for a task: its input files, its dependencies'
//! outputs, its lockfile closure, its environment variables, the global
//! dependencies and the task's definition. Where turbo hashes nothing, a trace
//! is no looser than turbo's cache, so these are left out on purpose:
//!
//! - the runner image, the toolchain and the paths under `/usr`;
//! - existence checks outside the repository;
//! - pass-through environment variables;
//! - the commit SHA behind `.git/HEAD`;
//! - ignored files that no task declares as outputs.
//!
//! Two reads that turbo may hash go unrecorded: what a daemon reads that the
//! task did not start, such as a database a setup runs, and what a library
//! reads when it makes file calls itself and not through libc, other than a
//! check of a file's type.

mod access;
mod access_wants;
mod accessors;
mod blob;
mod blob_reader;
mod builder;
mod checker;
mod codec;
mod finder;
mod findings;
mod finish;
mod finish_changes;
mod format;
mod hazard;
mod head;
mod hollow;
mod ignored;
mod installed;
mod judging;
mod key;
mod link_check;
mod links;
mod listing_match;
mod listings;
mod lock;
mod lock_document;
mod lock_edges;
mod lock_key;
mod log_hazards;
mod lookup;
mod matching;
mod memory_head;
mod miss;
mod outputs;
mod outside;
mod paths;
mod probe;
mod program_tally;
mod reads;
mod recorded_links;
mod recorder;
mod repo_path;
mod repo_root;
mod resolution;
mod settings;
mod shim_log;
mod shim_replay;
mod store_name;
mod stored;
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

pub use blob::BlobId;
pub use codec::TraceJson;
pub use finder::TraceFinder;
pub use findings::{MissPath, TraceFindings};
pub use format::{
    DirectoryListing, FileRead, PathIndex, Trace, TraceIdentity, TraceVersion,
};
pub use hazard::{Hazard, RecordedTrace};
pub use head::{GitHead, HeadView};
pub use installed::InstalledSets;
pub use judging::{TraceBytes, TraceJudging};
pub use key::{BundleKey, BundlePart, TaskBasis, WeakKey};
pub use lock::LockClosures;
pub use matching::{MatchContext, TraceMatcher};
pub use memory_head::MemoryHead;
pub use miss::{MissKind, TraceMiss};
pub use recorder::TraceRecorder;
pub use resolution::{PackageResolution, PackageVersion};
pub use settings::{ShardTracing, TraceSettings, TraceUnavailable};
pub use stored::{StoredBundle, StoredTrace};
#[cfg(feature = "mock")]
pub use test_shim::TestShim;
