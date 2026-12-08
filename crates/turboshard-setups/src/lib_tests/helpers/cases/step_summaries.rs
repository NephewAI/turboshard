//! This module holds a step summary that is appended to the run's real one.

use std::io;
use std::path::PathBuf;

use crate::SetupRecipe;
use crate::lib_tests::helpers::SceneBuilder;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;

/// The text that a step adds to its summary, and a step that adds nothing.
pub(crate) struct StepSummaries(String);

impl StepSummaries {
    /// Creates the case from this text, which holds no NUL.
    pub(crate) fn new(text: &str) -> Self {
        Self(text.replace('\0', ""))
    }

    /// Runs both steps with `real` as the run's summary.
    async fn run_both_steps_with(
        &self,
        repo: &TestRepo,
        real: PathBuf,
    ) -> io::Result<()> {
        let steps = concat!(
            "- shell: bash\n  run: cat text.md >> \"$GITHUB_STEP_SUMMARY\"\n",
            "- shell: bash\n  run: true\n"
        );
        let contexts = SceneBuilder::from_repo(repo)
            .build_contexts()?
            .with_summary(real);
        let setups = vec![SetupRecipe::from_steps_yaml("s", steps)];
        let running = repo.start_setups_with(setups, &["s"], contexts)?;
        let waited = running.wait_for(&pick_caps(&["s"])).await;
        waited.map(drop).map_err(io::Error::other)
    }

    /// Reads the real summary back, and survives a summary that cannot be
    /// opened.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        repo.write_file("text.md", &self.0)?;
        let real = repo.dir.path().join("summary.md");
        self.run_both_steps_with(&repo, real.clone()).await?;
        let summary = tokio::fs::read_to_string(real).await.unwrap_or_default();
        assert_eq!(summary, self.0);
        self.run_both_steps_with(&repo, repo.work_dir()).await
    }
}
