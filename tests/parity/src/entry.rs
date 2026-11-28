//! One generated file or link under package `a`.

use std::{
    fs,
    path::{Path, PathBuf},
};

use bolero_generator::{TypeGenerator, produce};

use crate::{
    names::{DirSegment, FileLeaf},
    repo::make_symlink,
};

/// What a generated entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum EntryKind {
    /// A regular file.
    File,
    /// A link to a file inside the repository.
    LinkToFile,
    /// A link to a directory inside the repository.
    LinkToDirectory,
    /// A link to a directory above it, which makes a cycle.
    LinkToAncestor,
    /// A link to a directory outside the repository.
    LinkOutside,
    /// A link to nothing.
    Dangling,
}

impl EntryKind {
    /// What a link of this kind points at, none for a file.
    fn link_target(
        self,
        package: &Path,
        repo: &Path,
        outside: &Path,
    ) -> Option<PathBuf> {
        match self {
            Self::File => None,
            Self::LinkToFile => Some(package.join("src").join("index.ts")),
            Self::LinkToDirectory => Some(package.join("src")),
            Self::LinkToAncestor => Some(package.to_owned()),
            Self::LinkOutside => Some(outside.to_owned()),
            Self::Dangling => Some(repo.join("missing")),
        }
    }
}

/// One generated entry under package `a`.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct GeneratedEntry {
    /// The directories above it.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub directories: Vec<DirSegment>,
    /// Its name.
    pub leaf: FileLeaf,
    /// What it is.
    pub kind: EntryKind,
}

impl GeneratedEntry {
    /// Writes the entry under `package`, as entry `index`.
    pub(crate) fn write_to(
        &self,
        package: &Path,
        repo: &Path,
        outside: &Path,
        index: usize,
    ) -> std::io::Result<()> {
        let directory = self
            .directories
            .iter()
            .fold(package.to_owned(), |path, segment| {
                path.join(segment.dir_name())
            });
        fs::create_dir_all(&directory)?;
        let path = directory.join(self.leaf.file_name());
        let target = self.kind.link_target(package, repo, outside);
        target.map_or_else(
            || fs::write(&path, format!("entry {index}")),
            |target| make_symlink(&target, &path),
        )
    }
}
