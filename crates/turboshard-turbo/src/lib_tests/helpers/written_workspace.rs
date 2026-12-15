//! A fixture workspace written to disk and committed, with the options to load
//! and run it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::{EnvVar, TaskKey};

use super::git_clone::{commit_all, run_git};
use super::workspace_spec::PackageSpec;
use crate::TurboError;
use crate::cache::{CacheConnections, CacheMock};
use crate::graph::{GraphWalk, LoadOptions, LoadedGraph, TaskGraph};
use crate::settings::TurboSettings;
use crate::shard::ShardOptions;

/// The root `package.json` text that every workspace shares.
const ROOT_PACKAGE: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The `turbo.json` text that most workspaces share.
const TURBO_JSON: &str = r#"{
  "tasks": {
    "build": {
      "dependsOn": ["^build"],
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**"]
    },
    "test": {
      "dependsOn": ["build"],
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**"]
    }
  }
}
"#;

/// How many cases have opened in this process.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// Returns a number that no other case of this process has had, which keeps
/// the names and path prefixes of concurrent cases apart.
pub(crate) fn open_case_number() -> usize {
    OPENED.fetch_add(1, Ordering::Relaxed)
}

/// Writes every root file, for the packages named `names` and with `turbo_json`
/// as the `turbo.json`.
fn write_root_files(root: &Path, names: &[String], turbo_json: &str) {
    let mut lockfile =
        String::from("lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n");
    (0..names.len()).for_each(|n| {
        write!(lockfile, "\n  packages/p{n}: {{}}\n").expect("a string");
    });
    let files = [
        (".gitignore", ".turbo\nout\nnode_modules\n"),
        ("package.json", ROOT_PACKAGE),
        (
            "pnpm-workspace.yaml",
            "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
        ),
        ("pnpm-lock.yaml", lockfile.as_str()),
        ("turbo.json", turbo_json),
    ];
    for (name, text) in files {
        fs::write(root.join(name), text).expect(name);
    }
}

/// A workspace written to disk and committed.
pub(crate) struct WrittenWorkspace {
    /// The temporary directory that holds the workspace.
    pub(crate) dir: tempfile::TempDir,
    /// This case's number, which appears in every package name.
    pub(crate) case: usize,
    /// The packages that were written, in order.
    packages: Vec<PackageSpec>,
}

impl WrittenWorkspace {
    /// Creates an empty temporary directory with a new case number.
    pub(crate) fn create_empty() -> Self {
        Self {
            dir: tempfile::tempdir().expect("a temporary directory"),
            case: open_case_number(),
            packages: Vec::new(),
        }
    }

    /// Writes `packages` under a new temporary directory and commits them.
    pub(crate) fn write_packages(packages: &[PackageSpec]) -> Self {
        Self::write_packages_with(packages, TURBO_JSON)
    }

    /// Writes `packages` with the given `turbo.json` and commits them.
    pub(crate) fn write_packages_with(
        packages: &[PackageSpec],
        turbo_json: &str,
    ) -> Self {
        let written = Self {
            packages: packages.to_vec(),
            ..Self::create_empty()
        };
        let root = written.dir.path();
        let names: Vec<String> = (0..packages.len())
            .map(|n| written.name_package(n))
            .collect();
        write_root_files(root, &names, turbo_json);
        packages.iter().enumerate().for_each(|(n, package)| {
            package.write_package_dir(root, n, &names);
        });
        run_git(root, &["init", "-q", "-b", "main"]);
        commit_all(root);
        written
    }

    /// Returns the name of package `at`, made unique by the case number.
    pub(crate) fn name_package(&self, at: usize) -> String {
        format!("c{}-p{at}", self.case)
    }

    /// Returns the key of `task` in package `at`.
    pub(crate) fn key_task(&self, at: usize, task: &str) -> TaskKey {
        TaskKey {
            package: self.name_package(at).into(),
            task: task.into(),
        }
    }

    /// Returns every task that a package defines, in package order.
    pub(crate) fn list_tasks(&self) -> Vec<TaskKey> {
        self.packages
            .iter()
            .enumerate()
            .flat_map(|(at, package)| {
                package.list_tasks().into_iter().map(move |task| (at, task))
            })
            .map(|(at, task)| self.key_task(at, task))
            .collect()
    }

    /// Returns the repository root.
    pub(crate) fn root_dir(&self) -> PathBuf {
        self.dir.path().to_path_buf()
    }

    /// Returns the root as an absolute path that turbo takes.
    pub(crate) fn turbo_root(&self) -> AbsoluteSystemPathBuf {
        AbsoluteSystemPathBuf::try_from(self.dir.path())
            .expect("an absolute workspace path")
    }

    /// Returns turbo's settings: the shared mock server and the case's own
    /// team.
    pub(crate) fn turbo_settings(&self) -> TurboSettings {
        let vars = [
            ("TURBO_API", CacheMock::shared_instance().api_url()),
            ("TURBO_TEAMID", format!("team_case_{}", self.case)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        vars.into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect()
    }

    /// Returns load options that list `build` and `test` of every package.
    pub(crate) fn load_options(&self, walk: GraphWalk) -> LoadOptions {
        let settings = self.turbo_settings();
        let staging = self.root_dir();
        LoadOptions {
            tasks: vec![String::from("build"), String::from("test")],
            walk,
            affected_base: None,
            connections: CacheConnections::open_connections(
                &settings, &staging,
            )
            .ok(),
            settings,
            staging,
        }
    }

    /// Loads turbo's graph at `root` with `walk`.
    pub(crate) async fn load_graph(
        &self,
        root: &Path,
        walk: GraphWalk,
    ) -> Result<LoadedGraph, TurboError> {
        let root = AbsoluteSystemPathBuf::try_from(root)
            .expect("an absolute workspace path");
        TaskGraph::load_graph(root, self.load_options(walk)).await
    }

    /// Loads the graph of the workspace root on the shared walk.
    pub(crate) async fn load_shared_graph(&self) -> LoadedGraph {
        self.load_graph(&self.root_dir(), GraphWalk::Shared)
            .await
            .expect("the workspace loads")
    }

    /// Returns the options that every shard of the case runs with.
    pub(crate) fn shard_options(&self) -> ShardOptions {
        ShardOptions {
            settings: self.turbo_settings(),
            environment: BTreeMap::from([(
                EnvVar::from("PATH"),
                String::from(env!("PATH")),
            )]),
            ..ShardOptions::default()
        }
    }
}
