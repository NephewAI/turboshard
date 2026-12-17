//! The helpers that the tests of the commands share.

mod git_commit;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;
use std::time::Duration;
use std::{fs, io};
use turboshard_plan::{
    CapFlag, CapName, CpuCount, JobGroup, MatrixEntry, MatrixTask, PoolName,
    Rendered, RenderedRunsOn, RunnerRam, ShardIndex, ShardName,
    TaskConcurrency, TaskWorkers,
};

pub(crate) use crate::lib_tests::helpers::CaseError;
pub(crate) use crate::lib_tests::helpers::run_case_on_runtime;
pub(crate) use git_commit::{commit_all, init_and_commit};

/// Clones the repository at `from` into `target`.
pub(crate) fn clone_repository(from: &Path, target: &Path) -> io::Result<()> {
    let status = Command::new("git")
        .args(["clone", "-q"])
        .arg(from)
        .arg(target)
        .status()?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| io::Error::other("git clone"))
}

/// Builds the matrix entry that lists `tasks` and the setups it needs.
pub(crate) fn build_matrix_entry(
    tasks: Vec<MatrixTask>,
    needs: BTreeMap<CapName, CapFlag>,
) -> MatrixEntry {
    MatrixEntry {
        name: ShardName::from("linux 1/1 · test"),
        group: JobGroup::from("default"),
        index: ShardIndex(1),
        pool: PoolName::from("linux"),
        runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
        cpus: CpuCount::default(),
        ram: RunnerRam(8),
        concurrency: TaskConcurrency::default(),
        workers: TaskWorkers(1),
        seconds: Duration::from_secs(1),
        needs,
        has: BTreeMap::new(),
        env: BTreeMap::new(),
        sparse: String::new(),
        holds: BTreeMap::new(),
        tasks,
        dependencies: BTreeMap::new(),
    }
}

/// The root `package.json` content, which pins the linked turbo.
const ROOT: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The root files of a workspace with `packages` packages named
/// `packages/p<n>`.
pub(crate) struct PnpmRoot<'a> {
    /// The content of `turbo.json`.
    pub(crate) turbo_json: &'a str,
    /// The content of `turboshard.yml`.
    pub(crate) config: &'a str,
    /// The number of packages that the workspace has.
    pub(crate) packages: usize,
}

impl PnpmRoot<'_> {
    /// Writes the files that every workspace shares under `root`.
    pub(crate) fn write_shared_files(
        &self,
        root: &Path,
    ) -> Result<(), CaseError> {
        fs::create_dir_all(root.join(".github"))?;
        let workspace =
            "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n";
        let files = [
            (".gitignore", ".turbo\n.turboshard\nout\nnode_modules\n"),
            ("package.json", ROOT),
            ("pnpm-workspace.yaml", workspace),
            ("turbo.json", self.turbo_json),
            (".github/turboshard.yml", self.config),
        ];
        files
            .into_iter()
            .try_for_each(|(name, text)| fs::write(root.join(name), text))?;
        Ok(fs::write(
            root.join("pnpm-lock.yaml"),
            self.lockfile_text(),
        )?)
    }

    /// Gives a pnpm lockfile with no external dependencies.
    fn lockfile_text(&self) -> String {
        let head = "lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n";
        (0..self.packages).fold(head.to_owned(), |mut text, at| {
            write!(text, "\n  packages/p{at}: {{}}\n").ok();
            text
        })
    }
}
