//! Which of the runner's files a case provides.

use std::path::Path;

use bolero_generator::TypeGenerator;

use crate::actions::protocol::RunnerFile;
use crate::environment::RunnerFiles;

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

impl Presence {
    /// The path of a file in a directory, when the runner named it.
    fn in_directory(
        self,
        directory: &Path,
        name: &str,
    ) -> Option<std::path::PathBuf> {
        (self == Self::Named).then(|| directory.join(name))
    }
}

impl Layout {
    /// The runner's files in a directory.
    pub fn files(self, directory: &Path) -> RunnerFiles {
        RunnerFiles {
            output: self.output.in_directory(directory, "output"),
            summary: self.summary.in_directory(directory, "summary"),
            path: self.path.in_directory(directory, "path"),
            ..RunnerFiles::default()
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
