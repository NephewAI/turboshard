//! Generated workspaces: a few packages, files, links and ignores.

use std::fs;

use bolero_generator::{TypeGenerator, produce};

use crate::{
    entry::GeneratedEntry,
    key::InputKey,
    repo::{InputDefaults, commit_all, write_manifests},
    scratch::ScratchDirectory,
};

/// What `.gitignore` ignores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum IgnoreRule {
    /// Nothing.
    Nothing,
    /// `dist`
    Dist,
    /// `.hidden` and `*.json`
    HiddenAndJson,
    /// `lib/`
    Lib,
}

impl IgnoreRule {
    /// The `.gitignore`'s text.
    fn ignore_text(self) -> &'static str {
        match self {
            Self::Nothing => "",
            Self::Dist => "dist\n",
            Self::HiddenAndJson => ".hidden\n*.json\n!package.json\n",
            Self::Lib => "lib/\n",
        }
    }
}

/// The files of package `a`.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct FixtureTree {
    /// Generated entries.
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    pub entries: Vec<GeneratedEntry>,
    /// What git ignores.
    pub ignore: IgnoreRule,
}

impl FixtureTree {
    /// Writes the tree as `packages/a` of the scratch repo.
    pub fn write_to(&self, scratch: &ScratchDirectory) -> std::io::Result<()> {
        let (repo, outside) = (scratch.repo_path(), scratch.outside_path());
        let package = repo.join("packages").join("a");
        fs::create_dir_all(package.join("src"))?;
        fs::write(package.join("src").join("index.ts"), "export {}")?;
        self.entries.iter().enumerate().for_each(|(index, entry)| {
            // A name taken by an earlier entry is a collision, not an error.
            entry.write_to(&package, &repo, &outside, index).ok();
        });
        fs::write(repo.join(".gitignore"), self.ignore.ignore_text())
    }
}

/// A workspace of packages `a` and `b`, whose task `a#build` has one key.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct FixtureWorkspace {
    /// The files of package `a`.
    pub tree: FixtureTree,
    /// The inputs of `a#build`.
    pub key: InputKey,
    /// Whether `$TURBO_DEFAULT$` is among them.
    pub defaults: InputDefaults,
}

impl FixtureWorkspace {
    /// Writes and commits the workspace as the scratch repo.
    pub fn write_to(&self, scratch: &ScratchDirectory) -> std::io::Result<()> {
        self.tree.write_to(scratch)?;
        write_manifests(&scratch.repo_path(), self.key, self.defaults)?;
        commit_all(&scratch.repo_path())
    }
}
