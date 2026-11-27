//! One generated file or link under package `a`.

use std::{fs, path::Path};

use bolero_generator::{TypeGenerator, produce};

use crate::{
    names::{Leaf, Segment},
    repo::symlink,
};

/// What a generated entry is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Kind {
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

/// One generated entry under package `a`.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct Entry {
    /// The directories above it.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub directories: Vec<Segment>,
    /// Its name.
    pub leaf: Leaf,
    /// What it is.
    pub kind: Kind,
}

impl Entry {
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
                path.join(segment.name())
            });
        fs::create_dir_all(&directory)?;
        let path = directory.join(self.leaf.name());
        let target = match self.kind {
            Kind::File => return fs::write(path, format!("entry {index}")),
            Kind::LinkToFile => package.join("src").join("index.ts"),
            Kind::LinkToDirectory => package.join("src"),
            Kind::LinkToAncestor => package.to_owned(),
            Kind::LinkOutside => outside.to_owned(),
            Kind::Dangling => repo.join("missing"),
        };
        symlink(&target, &path)
    }
}
