//! Generated workspaces: a few packages, files, links and ignores.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use bolero_generator::{TypeGenerator, produce};

use crate::key::InputKey;

/// A directory name from a small vocabulary that collides on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Segment {
    /// `src`
    Src,
    /// `lib`
    Lib,
    /// `dist`
    Dist,
    /// `.hidden`
    Hidden,
    /// `nested`
    Nested,
    /// `node_modules`
    Modules,
    /// `日本語`
    Unicode,
    /// `has space`
    Spaced,
}

impl Segment {
    fn name(self) -> &'static str {
        match self {
            Self::Src => "src",
            Self::Lib => "lib",
            Self::Dist => "dist",
            Self::Hidden => ".hidden",
            Self::Nested => "nested",
            Self::Modules => "node_modules",
            Self::Unicode => "日本語",
            Self::Spaced => "has space",
        }
    }
}

/// A file name from a small vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Leaf {
    /// `index.ts`
    Index,
    /// `Upper.ts`
    Upper,
    /// `main.js`
    Main,
    /// `package.json`, which makes its directory a nested package
    Manifest,
    /// `.env.local`
    Env,
    /// `.dotfile`
    Dotfile,
    /// `файл.ts`
    Unicode,
    /// `data.json`
    Data,
}

impl Leaf {
    fn name(self) -> &'static str {
        match self {
            Self::Index => "index.ts",
            Self::Upper => "Upper.ts",
            Self::Main => "main.js",
            Self::Manifest => "package.json",
            Self::Env => ".env.local",
            Self::Dotfile => ".dotfile",
            Self::Unicode => "файл.ts",
            Self::Data => "data.json",
        }
    }
}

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

impl Kind {
    fn is_link(self) -> bool {
        !matches!(self, Self::File)
    }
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

/// What `.gitignore` ignores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Ignore {
    /// Nothing.
    Nothing,
    /// `dist`
    Dist,
    /// `.hidden` and `*.json`
    HiddenAndJson,
    /// `lib/`
    Lib,
}

/// Whether the task lists `$TURBO_DEFAULT$` among its inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Defaults {
    /// Only the key's globs.
    Omitted,
    /// `$TURBO_DEFAULT$` first, then the key's globs.
    Included,
}

/// The files of package `a`.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct FixtureTree {
    /// Generated entries.
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    pub entries: Vec<Entry>,
    /// What git ignores.
    pub ignore: Ignore,
}

/// A workspace of packages `a` and `b`, whose task `a#build` has one key.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub struct FixtureWorkspace {
    /// The files of package `a`.
    pub tree: FixtureTree,
    /// The inputs of `a#build`.
    pub key: InputKey,
    /// Whether `$TURBO_DEFAULT$` is among them.
    pub defaults: Defaults,
}

impl FixtureTree {
    /// Writes the tree, with `packages/a` its package, under `repo`, and a
    /// directory for links to point outside at next to it.
    pub fn write_to(&self, repo: &Path, outside: &Path) -> std::io::Result<()> {
        let package = repo.join("packages").join("a");
        fs::create_dir_all(package.join("src"))?;
        fs::write(package.join("src").join("index.ts"), "export {}")?;
        fs::create_dir_all(outside)?;
        fs::write(outside.join("elsewhere.ts"), "export {}")?;
        for (index, entry) in self.entries.iter().enumerate() {
            // A name taken by an earlier entry is a collision, not an error.
            entry.write_to(&package, repo, outside, index).ok();
        }
        fs::write(repo.join(".gitignore"), self.ignore.contents())
    }
}

impl Ignore {
    fn contents(self) -> &'static str {
        match self {
            Self::Nothing => "",
            Self::Dist => "dist\n",
            Self::HiddenAndJson => ".hidden\n*.json\n!package.json\n",
            Self::Lib => "lib/\n",
        }
    }
}

impl Entry {
    fn write_to(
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
        if !self.kind.is_link() {
            return fs::write(path, format!("entry {index}"));
        }
        let target = match self.kind {
            Kind::LinkToFile => package.join("src").join("index.ts"),
            Kind::LinkToDirectory => package.join("src"),
            Kind::LinkToAncestor => package.to_owned(),
            Kind::LinkOutside => outside.to_owned(),
            Kind::Dangling | Kind::File => repo.join("missing"),
        };
        symlink(&target, &path)
    }
}

#[cfg(unix)]
fn symlink(target: &Path, path: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, path)
}

#[cfg(not(unix))]
fn symlink(_target: &Path, _path: &Path) -> std::io::Result<()> {
    Ok(())
}

impl FixtureWorkspace {
    /// Writes the workspace under `base/repo`, commits it, and returns the
    /// repository's path.
    pub fn write_to(&self, base: &Path) -> std::io::Result<PathBuf> {
        let repo = base.join("repo");
        self.tree.write_to(&repo, &base.join("outside"))?;
        write_manifests(&repo, &self.key, self.defaults)?;
        commit_all(&repo)?;
        Ok(repo)
    }
}

pub(crate) fn write_manifests(
    repo: &Path,
    key: &InputKey,
    defaults: Defaults,
) -> std::io::Result<()> {
    let mut inputs = key
        .globs()
        .iter()
        .map(|glob| format!("{glob:?}"))
        .collect::<Vec<_>>();
    if defaults == Defaults::Included {
        inputs.insert(0, "\"$TURBO_DEFAULT$\"".to_owned());
    }
    fs::write(
        repo.join("package.json"),
        r#"{"name":"root","private":true,"workspaces":["packages/*"],"packageManager":"npm@10.0.0"}"#,
    )?;
    fs::write(
        repo.join("turbo.json"),
        format!(
            r#"{{"tasks":{{"build":{{"inputs":[{}]}},"check":{{"dependsOn":["build"]}}}}}}"#,
            inputs.join(",")
        ),
    )?;
    for package in ["a", "b"] {
        let directory = repo.join("packages").join(package);
        fs::create_dir_all(directory.join("src"))?;
        fs::write(
            directory.join("src").join(format!("{package}.ts")),
            "export {}",
        )?;
        let manifest = directory.join("package.json");
        fs::remove_file(&manifest).ok();
        fs::write(
            manifest,
            format!(
                r#"{{"name":"{package}","scripts":{{"build":"echo {package}","check":"echo ok"}}}}"#
            ),
        )?;
    }
    Ok(())
}

/// Initialises a git repository in `repo` and commits everything.
pub(crate) fn commit_all(repo: &Path) -> std::io::Result<()> {
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["add", "-A"],
        &[
            "-c",
            "user.name=parity",
            "-c",
            "user.email=parity@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "gc.auto=0",
            "-c",
            "maintenance.auto=false",
            "commit",
            "-q",
            "-m",
            "fixture",
            "--allow-empty",
        ],
    ] {
        let status = Command::new("git")
            .args(args)
            .current_dir(repo)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        if !status.success() {
            return Err(std::io::Error::other(format!("git {args:?} failed")));
        }
    }
    Ok(())
}
