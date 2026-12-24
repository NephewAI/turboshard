//! What one call touches and what the file system said about it.

use std::fs::Metadata;
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::time::{Duration, SystemTime};

use bolero_generator::TypeGenerator;

use super::searched_names::SearchedNames;

/// How a call touches its path.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum AccessKind {
    /// A call that observes the path: an open for reading, a status check or
    /// the read of a link.
    Observe,
    /// An open that may create or change the file.
    Write,
    /// A listing of a directory.
    List,
    /// A listing of a directory by a program that only looks up names in it.
    LookUp,
    /// A listing of the tracked files below a directory, through git's index.
    ListTracked,
    /// The start of a program.
    Execute,
}

impl AccessKind {
    /// Whether the call lists the names in a directory.
    pub(crate) const fn is_listing(self) -> bool {
        matches!(self, Self::List | Self::LookUp)
    }
}

/// What a file looked like when the task first touched it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub(crate) struct FileStamp {
    /// The length in bytes.
    pub(crate) size: u64,
    /// The seconds of the last status change.
    pub(crate) changed_seconds: i64,
    /// The nanoseconds of the last status change.
    pub(crate) changed_nanos: i64,
}

impl FileStamp {
    /// Takes the stamp of a file's metadata.
    pub(crate) fn stamp_metadata(meta: &Metadata) -> Self {
        Self {
            size: meta.len(),
            changed_seconds: meta.ctime(),
            changed_nanos: meta.ctime_nsec(),
        }
    }

    /// Returns the stamp as it is, unless the file changed at or after
    /// `started`. Then it returns a stamp that no later look at the file
    /// matches, so the finisher reports the file as changed.
    pub(crate) fn mark_changed_since(self, started: SystemTime) -> Self {
        let changed = u64::try_from(self.changed_seconds)
            .ok()
            .zip(u32::try_from(self.changed_nanos).ok())
            .and_then(|(seconds, nanos)| {
                SystemTime::UNIX_EPOCH
                    .checked_add(Duration::new(seconds, nanos))
            });
        if changed.is_some_and(|at| at >= started) {
            Self {
                changed_seconds: i64::MIN,
                ..self
            }
        } else {
            self
        }
    }
}

/// What the file system said about a path while the call was paused.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub(crate) enum Probe {
    /// A file, or a link, with this stamp.
    File(FileStamp),
    /// A directory, with the names that count when the call lists it.
    Directory(Option<Vec<String>>),
    /// Nothing is there.
    Absent,
    /// The path could not be told, as when the call failed for another reason.
    Unknown,
}

impl Probe {
    /// Returns the probe with a file that changed at or after `started`
    /// stamped as changed.
    pub(crate) fn mark_changed_since(self, started: SystemTime) -> Self {
        match self {
            Self::File(stamp) => Self::File(stamp.mark_changed_since(started)),
            other => other,
        }
    }

    /// Probes what lies at `path` for a call of `kind`, which may list a
    /// directory it finds.
    pub(crate) fn probe_path(path: &Path, kind: AccessKind) -> Self {
        match std::fs::symlink_metadata(path) {
            Ok(meta) if meta.is_dir() => {
                Self::Directory(Self::list_counted(path, kind))
            }
            Ok(meta) if meta.is_file() || meta.file_type().is_symlink() => {
                Self::File(FileStamp::stamp_metadata(&meta))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Self::Absent
            }
            Ok(_) | Err(_) => Self::Unknown,
        }
    }

    /// Lists the names in a directory that count for a call of `kind`, or
    /// gives `None` when it lists none or the directory cannot be read.
    pub(crate) fn list_counted(
        directory: &Path,
        kind: AccessKind,
    ) -> Option<Vec<String>> {
        match kind {
            AccessKind::List => Self::list_names(directory),
            AccessKind::LookUp => SearchedNames::list_present(directory),
            AccessKind::Observe
            | AccessKind::Write
            | AccessKind::ListTracked
            | AccessKind::Execute => None,
        }
    }

    /// Lists the sorted names in a directory, or `None` when it cannot be
    /// read.
    pub(crate) fn list_names(directory: &Path) -> Option<Vec<String>> {
        let mut names = std::fs::read_dir(directory)
            .ok()?
            .map(|entry| {
                entry.map(|entry| {
                    entry.file_name().to_string_lossy().into_owned()
                })
            })
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        names.sort();
        Some(names)
    }
}
