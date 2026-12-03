//! Which of the runner's files a case provides.

use std::path::Path;

use bolero_generator::TypeGenerator;

use crate::protocol::RunnerFile;
use std::path::PathBuf;

/// Whether the runner named a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum FilePresence {
    /// The file is named.
    Named,
    /// The file is not.
    Unnamed,
}

/// Which of the three files the runner named.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub struct RunnerLayout {
    /// `GITHUB_OUTPUT`.
    output: FilePresence,
    /// `GITHUB_STEP_SUMMARY`.
    summary: FilePresence,
    /// `GITHUB_PATH`.
    path: FilePresence,
}

/// The paths of the runner's files a case names.
pub struct RunnerPaths {
    /// `GITHUB_OUTPUT`.
    pub output: Option<PathBuf>,
    /// `GITHUB_STEP_SUMMARY`.
    pub summary: Option<PathBuf>,
    /// `GITHUB_PATH`.
    pub path: Option<PathBuf>,
}

impl FilePresence {
    /// The path of a file in a directory, when the runner named it.
    fn locate_in_directory(
        self,
        directory: &Path,
        name: &str,
    ) -> Option<PathBuf> {
        (self == Self::Named).then(|| directory.join(name))
    }
}

impl RunnerLayout {
    /// The output, summary and path files in a directory, when named.
    pub fn locate_files(self, directory: &Path) -> RunnerPaths {
        RunnerPaths {
            output: self.output.locate_in_directory(directory, "output"),
            summary: self.summary.locate_in_directory(directory, "summary"),
            path: self.path.locate_in_directory(directory, "path"),
        }
    }

    /// The first file the runner did not name, in the order `live` opens.
    pub fn missing_file(self) -> Option<(RunnerFile, &'static str)> {
        [
            (self.output, RunnerFile::Output, "GITHUB_OUTPUT"),
            (self.summary, RunnerFile::Summary, "GITHUB_STEP_SUMMARY"),
            (self.path, RunnerFile::Path, "GITHUB_PATH"),
        ]
        .into_iter()
        .find(|(presence, ..)| *presence == FilePresence::Unnamed)
        .map(|(_, file, name)| (file, name))
    }
}
