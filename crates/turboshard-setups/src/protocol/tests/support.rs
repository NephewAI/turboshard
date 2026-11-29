//! Which of the runner's files a case provides.

use std::path::Path;

use bolero_generator::TypeGenerator;

use crate::protocol::RunnerFile;
use std::path::PathBuf;

/// Whether the runner named a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Presence {
    /// The file is named.
    Named,
    /// The file is not.
    Unnamed,
}

/// Which of the three files the runner named.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub struct Layout {
    /// `GITHUB_OUTPUT`.
    output: Presence,
    /// `GITHUB_STEP_SUMMARY`.
    summary: Presence,
    /// `GITHUB_PATH`.
    path: Presence,
}

/// The paths of the runner's files a case names.
pub struct Paths {
    /// `GITHUB_OUTPUT`.
    pub output: Option<PathBuf>,
    /// `GITHUB_STEP_SUMMARY`.
    pub summary: Option<PathBuf>,
    /// `GITHUB_PATH`.
    pub path: Option<PathBuf>,
}

impl Presence {
    /// The path of a file in a directory, when the runner named it.
    fn in_directory(self, directory: &Path, name: &str) -> Option<PathBuf> {
        (self == Self::Named).then(|| directory.join(name))
    }
}

impl Layout {
    /// The output, summary and path files in a directory, when named.
    pub fn paths(self, directory: &Path) -> Paths {
        Paths {
            output: self.output.in_directory(directory, "output"),
            summary: self.summary.in_directory(directory, "summary"),
            path: self.path.in_directory(directory, "path"),
        }
    }

    /// The first file the runner did not name, in the order `live` opens.
    pub fn missing(self) -> Option<RunnerFile> {
        [
            (self.output, RunnerFile::Output),
            (self.summary, RunnerFile::Summary),
            (self.path, RunnerFile::Path),
        ]
        .into_iter()
        .find(|(presence, _)| *presence == Presence::Unnamed)
        .map(|(_, file)| file)
    }
}
