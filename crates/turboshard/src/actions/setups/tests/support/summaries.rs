//! A step summary appended to the run's real one.

use std::io;
use std::path::PathBuf;

use super::pick::Pick;
use super::repo::Repo;
use super::scene::Scene;
use crate::actions::setups::Setup;
use crate::readiness::Readiness;

/// A text a step adds to its summary, and a step that adds nothing.
pub(in super::super) struct Summaries(String);

impl Summaries {
    /// A summary of this text, without NULs.
    pub(in super::super) fn new(text: &str) -> Self {
        Self(text.replace('\0', ""))
    }

    /// Runs both steps with `real` as the run's summary.
    async fn through(&self, repo: &Repo, real: PathBuf) -> io::Result<()> {
        let steps = concat!(
            "- shell: bash\n  run: cat text.md >> \"$GITHUB_STEP_SUMMARY\"\n",
            "- shell: bash\n  run: true\n"
        );
        let contexts = Scene::of(repo).contexts()?.with_summary(real);
        let setups = vec![Setup::steps("s", steps)];
        let running = repo.start_with(setups, &["s"], contexts)?;
        let waited = running.wait(&Pick::caps(&["s"])).await;
        waited.map(drop).map_err(io::Error::other)
    }

    /// Reads the real summary back, and survives one that can't be opened.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        repo.write("text.md", &self.0)?;
        let real = repo.dir.path().join("summary.md");
        self.through(&repo, real.clone()).await?;
        let summary = tokio::fs::read_to_string(real).await.unwrap_or_default();
        assert_eq!(summary, self.0);
        self.through(&repo, repo.work()).await
    }
}
