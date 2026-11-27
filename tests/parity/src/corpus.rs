//! The corpus: turbo's own fixtures, its kitchen-sink example and small
//! hand-built repositories for the awkward cases.

use std::{
    fs,
    path::{Path, PathBuf},
};

use globwalk::TreeSnapshot;
use tempfile::TempDir;
use turbopath::AbsoluteSystemPathBuf;
use turboshard::turbo::graph::{
    ConfigEnvironment, ConfigFiles, LoadOptions, PackageManagerCheck, Probe,
    RequestedTask, Walk,
};

use crate::{
    compare::{Agreement, Comparison},
    error::ParityError,
    key::{InputKey, Pattern},
    tree::{Defaults, commit_all, write_manifests},
};

const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../vendor/turborepo/turborepo-tests/integration/fixtures"
);
const KITCHEN_SINK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../vendor/turborepo/examples/kitchen-sink"
);

/// Turbo's own fixture workspaces the corpus takes.
const TURBO_FIXTURES: [&str; 14] = [
    "basic_monorepo",
    "dir_globs",
    "global_deps",
    "global_inputs",
    "nested_packages",
    "monorepo_with_shared_file_deps",
    "composable_config",
    "task_dependencies",
    "task_hash",
    "task_tags_extends",
    "task_extends",
    "root_deps",
    "single_package",
    "affected_tasks_inputs",
];

/// What a hand-built file is.
enum Content {
    File,
    LinkTo(&'static str),
}

/// A hand-built repository: its files, and what git ignores.
struct Handmade {
    name: &'static str,
    ignore: &'static str,
    entries: &'static [(&'static str, Content)],
}

const HANDMADE: [Handmade; 7] = [
    Handmade {
        name: "gitignored inputs",
        ignore: "dist\n*.log\n.env.local\n",
        entries: &[
            ("packages/a/dist/out.js", Content::File),
            ("packages/a/debug.log", Content::File),
            ("packages/a/.env.local", Content::File),
            ("packages/a/src/keep.ts", Content::File),
        ],
    },
    Handmade {
        name: "symlinks inside",
        ignore: "",
        entries: &[
            ("packages/a/real/file.ts", Content::File),
            ("packages/a/link.ts", Content::LinkTo("real/file.ts")),
            ("packages/a/linked", Content::LinkTo("real")),
            ("packages/a/cycle", Content::LinkTo(".")),
        ],
    },
    Handmade {
        name: "symlinks outside and dangling",
        ignore: "",
        entries: &[
            ("packages/a/escape", Content::LinkTo("../../../outside")),
            ("packages/a/dangling.ts", Content::LinkTo("missing.ts")),
            ("packages/a/src/a.ts", Content::File),
        ],
    },
    Handmade {
        name: "nested packages",
        ignore: "",
        entries: &[
            ("packages/a/nested/package.json", Content::File),
            ("packages/a/nested/src/inner.ts", Content::File),
            ("packages/a/nested/deeper/more/package.json", Content::File),
            ("packages/a/src/outer.ts", Content::File),
        ],
    },
    Handmade {
        name: "dotfiles",
        ignore: "",
        entries: &[
            ("packages/a/.env", Content::File),
            ("packages/a/.env.local", Content::File),
            ("packages/a/.hidden/x.ts", Content::File),
            ("packages/a/.dotfile", Content::File),
            ("packages/a/src/.gitkeep", Content::File),
        ],
    },
    Handmade {
        name: "negations",
        ignore: "",
        entries: &[
            ("packages/a/src/a.ts", Content::File),
            ("packages/a/src/gen/g.ts", Content::File),
            ("packages/a/src/gen/deep/d.ts", Content::File),
            ("packages/a/dist/o.js", Content::File),
            ("packages/a/lib/l.ts", Content::File),
        ],
    },
    Handmade {
        name: "unicode names",
        ignore: "",
        entries: &[
            ("packages/a/日本語/файл.ts", Content::File),
            ("packages/a/has space/two words.ts", Content::File),
            ("packages/a/src/Ünï.ts", Content::File),
            ("packages/a/src/index.ts", Content::File),
        ],
    },
];

/// One repository of the corpus, with the snapshot taken of it.
#[derive(Debug)]
pub struct ParityCase {
    name: String,
    _directory: TempDir,
    root: AbsoluteSystemPathBuf,
    snapshot: TreeSnapshot,
    packages: Vec<String>,
    tasks: Vec<RequestedTask>,
    package_manager: PackageManagerCheck,
}

impl std::fmt::Display for ParityCase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl ParityCase {
    /// Every case of the corpus, each written to a directory of its own.
    pub fn corpus() -> Result<Vec<Self>, ParityError> {
        let mut cases = Vec::new();
        for name in TURBO_FIXTURES {
            let source = Path::new(FIXTURES).join(name);
            cases.push(Self::copied(
                name,
                &source,
                PackageManagerCheck::Required,
            )?);
        }
        cases.push(Self::copied(
            "kitchen-sink",
            Path::new(KITCHEN_SINK),
            PackageManagerCheck::Required,
        )?);
        for handmade in &HANDMADE {
            cases.push(Self::handmade(handmade)?);
        }
        Ok(cases)
    }

    /// The case's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    fn copied(
        name: &str,
        source: &Path,
        package_manager: PackageManagerCheck,
    ) -> Result<Self, ParityError> {
        let directory = tempfile::tempdir()?;
        let repo = directory.path().join("repo");
        copy_tree(source, &repo)?;
        commit_all(&repo)?;
        Self::finish(name, directory, &repo, package_manager)
    }

    fn handmade(handmade: &Handmade) -> Result<Self, ParityError> {
        let directory = tempfile::tempdir()?;
        let repo = directory.path().join("repo");
        fs::create_dir_all(directory.path().join("outside"))?;
        fs::write(directory.path().join("outside").join("elsewhere.ts"), "x")?;
        fs::create_dir_all(&repo)?;
        fs::write(repo.join(".gitignore"), handmade.ignore)?;
        for (path, content) in handmade.entries {
            let target = repo.join(path);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            match content {
                Content::File => fs::write(&target, "x")?,
                Content::LinkTo(to) => link(to, &target)?,
            }
        }
        write_manifests(
            &repo,
            &InputKey::of(Pattern::SourceTree),
            Defaults::Included,
        )?;
        commit_all(&repo)?;
        Self::finish(
            handmade.name,
            directory,
            &repo,
            PackageManagerCheck::Skipped,
        )
    }

    fn finish(
        name: &str,
        directory: TempDir,
        repo: &Path,
        package_manager: PackageManagerCheck,
    ) -> Result<Self, ParityError> {
        let root = AbsoluteSystemPathBuf::try_from(repo)?;
        let snapshot = TreeSnapshot::capture(&root)?;
        let mut packages = vec![String::new()];
        find_packages(repo, "", &mut packages)?;
        Ok(Self {
            name: name.to_owned(),
            tasks: task_names(repo),
            _directory: directory,
            root,
            snapshot,
            packages,
            package_manager,
        })
    }

    /// Walks every key of the battery in every package both ways, and counts
    /// the walks the snapshot answered.
    pub fn walks(&self) -> Result<usize, ParityError> {
        let comparison = Comparison::new(
            self.root.clone(),
            &self.snapshot,
            self.name.clone(),
        );
        let mut from_memory = 0usize;
        for package in &self.packages {
            for key in InputKey::battery() {
                if comparison.key(package, &key)? == Agreement::Memory {
                    from_memory = from_memory.saturating_add(1);
                }
            }
        }
        Ok(from_memory)
    }

    /// Builds turbo's run both ways and compares every task's hash.
    pub fn hashes(&self) -> Result<(), ParityError> {
        let load = |walk| self.probe(walk);
        let (stock, shared) = (load(Walk::Stock), load(Walk::Shared));
        match (stock, shared) {
            (Err(a), Err(b)) if a.to_string() == b.to_string() => Ok(()),
            (Err(error), _) | (_, Err(error)) => Err(error),
            (Ok(stock), Ok(shared)) => {
                Self::same_hashes(&self.name, &stock, &shared)
            }
        }
    }

    fn same_hashes(
        case: &str,
        stock: &Probe,
        shared: &Probe,
    ) -> Result<(), ParityError> {
        if stock.tasks.len() != shared.tasks.len() {
            return Err(ParityError::TasksDiffer {
                case: case.to_owned(),
            });
        }
        for (a, b) in stock.tasks.iter().zip(&shared.tasks) {
            if a.id != b.id
                || a.hash != b.hash
                || a.hash_reason != b.hash_reason
            {
                return Err(ParityError::HashesDiffer {
                    case: case.to_owned(),
                    task: a.id.to_string(),
                    stock: format!("{:?}", a.hash),
                    shared: format!("{:?}", b.hash),
                });
            }
        }
        Ok(())
    }

    fn probe(&self, walk: Walk) -> Result<Probe, ParityError> {
        probe(
            self.root.clone(),
            self.tasks.clone(),
            walk,
            self.package_manager,
        )
    }
}

/// Builds turbo's run for `root` on a runtime of its own.
pub(crate) fn probe(
    root: AbsoluteSystemPathBuf,
    tasks: Vec<RequestedTask>,
    walk: Walk,
    package_manager: PackageManagerCheck,
) -> Result<Probe, ParityError> {
    let options = LoadOptions {
        tasks,
        walk,
        affected_base: None,
        environment: ConfigEnvironment::default(),
        files: ConfigFiles {
            global_config: root.join_component(".no-global-config"),
            global_auth: root.join_component(".no-global-auth"),
        },
        package_manager,
    };
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(|error| ParityError::Runtime(error.to_string()))?
        .block_on(Probe::load(root, options))
        .map_err(ParityError::from)
}

fn task_names(repo: &Path) -> Vec<RequestedTask> {
    let from_turbo_json = fs::read_to_string(repo.join("turbo.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|json| {
            json.get("tasks")
                .and_then(serde_json::Value::as_object)
                .map(|tasks| {
                    tasks
                        .keys()
                        .filter(|name| !name.contains('#'))
                        .take(4)
                        .cloned()
                        .collect::<Vec<_>>()
                })
        })
        .filter(|names| !names.is_empty());
    from_turbo_json
        .unwrap_or_else(|| vec!["build".to_owned()])
        .into_iter()
        .map(RequestedTask::from)
        .collect()
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == "node_modules" || name == ".git" {
            continue;
        }
        let target = to.join(&name);
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_symlink() {
            link(&fs::read_link(entry.path())?.to_string_lossy(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn find_packages(
    repo: &Path,
    relative: &str,
    found: &mut Vec<String>,
) -> std::io::Result<()> {
    if found.len() >= 8 {
        return Ok(());
    }
    let directory = if relative.is_empty() {
        repo.to_owned()
    } else {
        repo.join(relative)
    };
    let mut names = fs::read_dir(&directory)?
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name != "node_modules" && name != ".git")
        .collect::<Vec<_>>();
    names.sort();
    for name in names {
        let child = if relative.is_empty() {
            name
        } else {
            format!("{relative}/{name}")
        };
        if repo.join(&child).join("package.json").is_file() {
            found.push(child.clone());
        }
        if child.matches('/').count() < 3 {
            find_packages(repo, &child, found)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn link(target: &str, path: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, path)
}

#[cfg(not(unix))]
fn link(_target: &str, _path: &Path) -> std::io::Result<()> {
    Ok(())
}

/// The path of a case's repository, for tests that open it.
impl ParityCase {
    /// Where the case's repository is.
    pub fn path(&self) -> PathBuf {
        self.root.as_std_path().to_owned()
    }
}
