//! This module holds a step that reads the `runner` context on every kind of
//! runner.

use std::io;

use crate::SetupRecipe;
use crate::lib_tests::helpers::SceneBuilder;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;
use crate::{RunnerArch, RunnerOs};

/// A runner of one system and one architecture.
pub(crate) struct RunnerMatrix {
    /// The system and how GitHub spells it.
    os: (RunnerOs, &'static str),
    /// The architecture and how GitHub spells it.
    arch: (RunnerArch, &'static str),
}

impl RunnerMatrix {
    /// Creates the runner that two indexes pick.
    pub(crate) fn new(os: usize, arch: usize) -> Self {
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

    /// Runs a step that prints the runner context and compares it.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let yaml = concat!(
            "- shell: bash\n  run: echo \"RUNNER ${{ runner.os }} ",
            "${{ runner.arch }}\"\n"
        );
        let scene = SceneBuilder::from_repo(&repo).with_runner(
            self.os.0,
            self.arch.0,
            true,
        );
        let setup = SetupRecipe::from_steps_yaml("r", yaml);
        let running = repo.start_setups_with(
            vec![setup],
            &["r"],
            scene.build_contexts()?,
        )?;
        running
            .wait_for(&pick_caps(&["r"]))
            .await
            .map_err(io::Error::other)?;
        let want = format!("RUNNER {} {}", self.os.1, self.arch.1);
        assert!(repo.printed_output().lines().any(|line| line == want));
        Ok(())
    }
}
