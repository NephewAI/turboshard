//! Hand-built repositories for the awkward cases.

use std::{fs, path::Path};

use crate::{
    key::InputKey,
    pattern::GlobPattern,
    repo::{InputDefaults, make_symlink, write_manifests},
};

/// What a hand-built file is.
#[derive(Debug)]
pub(crate) enum FileContent {
    /// A regular file.
    File,
    /// A link to the path given.
    LinkTo(&'static str),
}

impl FileContent {
    /// Writes the content at `target`.
    fn write_to(&self, target: &Path) -> std::io::Result<()> {
        match self {
            Self::File => fs::write(target, "x"),
            Self::LinkTo(to) => make_symlink(Path::new(to), target),
        }
    }
}

/// A hand-built repository: its files, and what git ignores.
#[derive(Debug)]
pub(crate) struct HandmadeRepo {
    /// The case's name.
    pub(crate) name: &'static str,
    /// The `.gitignore`'s text.
    pub(crate) ignore: &'static str,
    /// The files, as paths under the repository.
    pub(crate) entries: &'static [(&'static str, FileContent)],
}

impl HandmadeRepo {
    /// Writes the repository to `repo`, with a file for links in `outside`.
    pub(crate) fn write_to(
        &self,
        repo: &Path,
        outside: &Path,
    ) -> std::io::Result<()> {
        fs::create_dir_all(outside)?;
        fs::write(outside.join("elsewhere.ts"), "x")?;
        fs::create_dir_all(repo)?;
        fs::write(repo.join(".gitignore"), self.ignore)?;
        self.entries.iter().try_for_each(|(path, content)| {
            let target = repo.join(path);
            fs::create_dir_all(target.parent().unwrap_or(repo))?;
            content.write_to(&target)
        })?;
        write_manifests(
            repo,
            InputKey::from_include(GlobPattern::SourceTree),
            InputDefaults::Included,
        )
    }
}
