//! The path of an input file as turbo's run summary records it.

use std::fmt;

use bolero_generator::{TypeGenerator, produce};
use serde::Deserialize;

/// # Input File Path
///
/// The path of one input file of a task, relative to the task's package
/// directory, as turbo writes it in the run summary.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, TypeGenerator,
)]
#[serde(transparent)]
pub struct InputPath(
    #[generator(produce::<String>().with().chars('a'..='c').len(1usize..=2))]
    pub String,
);

impl InputPath {
    /// # Locate From Root
    ///
    /// Returns the path from the repository root, given the package's
    /// `directory`, which is empty for the root package.
    #[must_use]
    pub fn locate_in(&self, directory: &str) -> String {
        if directory.is_empty() {
            self.0.clone()
        } else {
            format!("{directory}/{self}")
        }
    }
}

impl fmt::Display for InputPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
