//! Sparse clones of a repository and the task hashes that they give.

mod clone;
mod package_set;
mod probe;

pub use probe::{SparseOutcome, SparseProbe};
