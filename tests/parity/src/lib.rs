//! The shared walk against turbo's stock walk.

mod catalog;
mod compare;
mod corpus;
mod entry;
mod error;
mod handmade;
mod key;
mod layout;
mod names;
mod origin;
mod pattern;
mod probe;
mod repo;
mod scratch;
mod sparse;
mod tree;
mod walk;

pub use compare::{SnapshotComparison, WalkAgreement};
pub use corpus::ParityCase;
pub use entry::{EntryKind, GeneratedEntry};
pub use error::ParityError;
pub use key::InputKey;
pub use names::{DirSegment, FileLeaf};
pub use pattern::GlobPattern;
pub use probe::{HashOutcome, HashProbe};
pub use repo::InputDefaults;
pub use scratch::ScratchDirectory;
pub use sparse::{SparseOutcome, SparseProbe};
pub use tree::{FixtureTree, FixtureWorkspace, IgnoreRule};

#[cfg(test)]
mod lib_tests;
