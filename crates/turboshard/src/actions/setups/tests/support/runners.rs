//! A step reading the `runner` context on every kind of runner.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use super::scene::Scene;
use crate::actions::setups::Setup;
use crate::environment::{RunnerArch, RunnerOs};
use crate::readiness::Readiness;

/// A runner of one system and architecture.
pub(in super::super) struct Runners {
    /// The system and how GitHub spells it.
    os: (RunnerOs, &'static str),
    /// The architecture and how GitHub spells it.
    arch: (RunnerArch, &'static str),
}

impl Runners {
    /// The runner picked by two indexes.
    pub(in super::super) fn new(os: usize, arch: usize) -> Self {
        let systems = [
            (RunnerOs::Linux, "Linux"),
            (RunnerOs::Windows, "Windows"),
            (RunnerOs::MacOs, "macOS"),
        ];
        let archs = [
            (RunnerArch::X86, "X86"),
            (RunnerArch::X64, "X64"),
            (RunnerArch::Arm, "ARM"),
            (RunnerArch::Arm64, "ARM64"),
        ];
        Self {
            os: systems
                .get(os)
                .copied()
                .unwrap_or((RunnerOs::Linux, "Linux")),
            arch: archs.get(arch).copied().unwrap_or((RunnerArch::X64, "X64")),
        }
    }

    /// Runs a step that prints the runner context, and compares.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        let yaml = concat!(
            "- shell: bash\n  run: echo \"RUNNER ${{ runner.os }} ",
            "${{ runner.arch }}\"\n"
        );
        let scene = Scene::of(&repo).on(self.os.0, self.arch.0, true);
        let setup = Setup::steps("r", yaml);
        let running =
            repo.start_with(vec![setup], &["r"], scene.contexts()?)?;
        running
            .wait(&Pick::caps(&["r"]))
            .await
            .map_err(io::Error::other)?;
        let want = format!("RUNNER {} {}", self.os.1, self.arch.1);
        assert!(repo.printed().lines().any(|line| line == want));
        Ok(())
    }
}
