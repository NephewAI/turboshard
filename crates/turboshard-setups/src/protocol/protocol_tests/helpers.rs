//! The helpers that the tests of this module share.

use bolero_generator::TypeGenerator;
use std::path::{Path, PathBuf};

use crate::protocol::RunnerFile;

/// # File Presence
///
/// Whether the runner named a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum FilePresence {
    /// The runner named the file.
    Named,
    /// The runner did not name the file.
    Unnamed,
}

/// # Runner Layout
///
/// Which of the three runner files the runner named.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub struct RunnerLayout {
    /// Whether the `GITHUB_OUTPUT` file is named.
    output: FilePresence,
    /// Whether the `GITHUB_STEP_SUMMARY` file is named.
    summary: FilePresence,
    /// Whether the `GITHUB_PATH` file is named.
    path: FilePresence,
}

/// # Runner Paths
///
/// The paths of the runner's files that a case names, or `None` for a file that
/// it does not name.
pub struct RunnerPaths {
    /// The `GITHUB_OUTPUT` path.
    pub output: Option<PathBuf>,
    /// The `GITHUB_STEP_SUMMARY` path.
    pub summary: Option<PathBuf>,
    /// The `GITHUB_PATH` path.
    pub path: Option<PathBuf>,
}

impl FilePresence {
    /// Returns the path of a file in a directory, when the runner named the
    /// file.
    fn locate_in_directory(
        self,
        directory: &Path,
        name: &str,
    ) -> Option<PathBuf> {
        (self == Self::Named).then(|| directory.join(name))
    }
}

impl RunnerLayout {
    /// # Locate Runner Files
    ///
    /// Returns the output, summary and path files in a directory, for the files
    /// that the layout names.
    pub fn locate_files(self, directory: &Path) -> RunnerPaths {
        RunnerPaths {
            output: self.output.locate_in_directory(directory, "output"),
            summary: self.summary.locate_in_directory(directory, "summary"),
            path: self.path.locate_in_directory(directory, "path"),
        }
    }

    /// # First Missing File
    ///
    /// Returns the first file that the runner did not name, in the order in
    /// which the live protocol opens them, with its variable name.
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

/// # Plain Entry Name
///
/// A name that a `name=value` line can carry, which may be empty and may hold a
/// lone `<`, a carriage return or a NUL.
#[derive(Debug, Clone, TypeGenerator)]
pub struct PlainName(
    #[generator(
        ::bolero_generator::ValueGenerator::filter_gen(
            <String as ::bolero_generator::TypeGeneratorWithParams>::gen_with()
                .len(0usize..=6)
                .chars(::bolero_generator::one_of((
                    ::bolero_generator::one_value_of([
                        '<', '\r', '\0', ' ', ':', 'a', 'A', 'ß', 'é',
                    ]),
                    ::bolero_generator::ValueGenerator::filter_gen(
                        ::bolero_generator::produce::<char>(),
                        |c| !matches!(*c, '=' | '\n'),
                    ),
                ))),
            |name| !name.contains("<<"),
        )
    )]
    pub String,
);

/// # Heredoc Entry Name
///
/// A name that a `name<<DELIMITER` line can carry: not empty, with no `=`,
/// line break or `<<`, and not ending in `<`, which would join the `<<`.
#[derive(Debug, Clone, TypeGenerator)]
pub struct HeredocName(
    #[generator(
        ::bolero_generator::ValueGenerator::filter_gen(
            <String as ::bolero_generator::TypeGeneratorWithParams>::gen_with()
                .len(1usize..=6)
                .chars(::bolero_generator::one_of((
                    ::bolero_generator::one_value_of([
                        '<', '\r', '\0', ' ', ':', 'a', 'A', 'ß', 'é',
                    ]),
                    ::bolero_generator::ValueGenerator::filter_gen(
                        ::bolero_generator::produce::<char>(),
                        |c| !matches!(*c, '=' | '\n'),
                    ),
                ))),
            |name| !name.contains("<<") && !name.ends_with('<'),
        )
    )]
    pub String,
);
