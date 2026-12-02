//! Where a corpus case's repository comes from.

use std::{path::Path, process::Command};

use turboshard_turbo::graph::PackageManagerCheck;

use crate::{
    catalog::HANDMADE, handmade::HandmadeRepo, repo::pin_package_manager,
};

/// Turbo's integration fixtures.
const FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.enter-the-dev-shell/turborepo-patched",
    "/turborepo-tests/integration/fixtures"
);

/// Turbo's kitchen-sink example.
const KITCHEN_SINK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.enter-the-dev-shell/turborepo-patched",
    "/examples/kitchen-sink"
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

/// Where a case's repository comes from.
#[derive(Debug, Clone, Copy)]
pub(crate) enum CaseOrigin {
    /// One of turbo's integration fixtures.
    Turbo(&'static str),
    /// Turbo's kitchen-sink example.
    KitchenSink,
    /// A hand-built repository.
    Handmade(&'static HandmadeRepo),
}

impl CaseOrigin {
    /// Every origin of the corpus.
    pub(crate) fn all_origins() -> Vec<Self> {
        let turbo = TURBO_FIXTURES.iter().copied().map(Self::Turbo);
        let handmade = HANDMADE.iter().map(Self::Handmade);
        turbo.chain([Self::KitchenSink]).chain(handmade).collect()
    }

    /// The case's name.
    pub(crate) fn case_name(self) -> &'static str {
        match self {
            Self::Turbo(name) => name,
            Self::KitchenSink => "kitchen-sink",
            Self::Handmade(handmade) => handmade.name,
        }
    }

    /// Whether the package manager must be one turbo knows.
    pub(crate) fn package_manager(self) -> PackageManagerCheck {
        match self {
            Self::Turbo(_) | Self::KitchenSink => PackageManagerCheck::Required,
            Self::Handmade(_) => PackageManagerCheck::Skipped,
        }
    }

    /// Writes the repository to `repo`.
    pub(crate) fn write_to(self, repo: &Path) -> std::io::Result<()> {
        match self {
            Self::Handmade(handmade) => handmade.write_to(repo),
            Self::Turbo(name) => {
                Self::copy_fixture(&Path::new(FIXTURES).join(name), repo)
            }
            Self::KitchenSink => {
                Self::copy_fixture(Path::new(KITCHEN_SINK), repo)
            }
        }
    }

    /// Copies the fixture at `source` to `repo` and pins its package manager.
    fn copy_fixture(source: &Path, repo: &Path) -> std::io::Result<()> {
        Self::run_command(Command::new("cp").arg("-R").arg(source).arg(repo))?;
        // A read-only source, as the Nix store's is, must not make the copy so.
        Self::run_command(
            Command::new("chmod").arg("-R").arg("u+w").arg(repo),
        )?;
        pin_package_manager(repo)
    }

    /// Runs a command, which fails the copy unless it succeeds.
    fn run_command(command: &mut Command) -> std::io::Result<()> {
        command
            .status()?
            .success()
            .then_some(())
            .ok_or_else(|| std::io::Error::other("a copy step failed"))
    }
}
