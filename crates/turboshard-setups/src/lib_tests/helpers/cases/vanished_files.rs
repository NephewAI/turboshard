//! This module holds a step that removes the files its commands write to.

use std::io;

use crate::SetupRecipe;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;

/// A step that either leaves its file-command files alone or removes them.
pub(crate) struct VanishedFiles {
    /// Whether the step removes the directory of its files.
    removes: bool,
}

impl VanishedFiles {
    /// Creates the case from whether the step removes its files.
    pub(crate) fn new(removes: bool) -> Self {
        Self { removes }
    }

    /// Runs the step and checks that its setup fails exactly when the files
    /// it wrote to are gone, naming the read that failed.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let run = if self.removes {
            "rm -rf \"$(dirname \"$GITHUB_OUTPUT\")\""
        } else {
            "true"
        };
        let steps = format!("- shell: bash\n  run: {run}\n");
        let repo = TestRepo::new()?;
        let setup = SetupRecipe::from_steps_yaml("v", &steps);
        let running = repo.start_setups(vec![setup], &["v"])?;
        let waited = running.wait_for(&pick_caps(&["v"])).await;
        assert_eq!(waited.is_err(), self.removes);
        if let Err(failed) = waited {
            assert!(failed.reason.contains("read "), "{}", failed.reason);
        }
        Ok(())
    }
}
