//! This module holds a step that prints a log group of its own, without a final
//! newline.

use std::io;

use crate::SetupRecipe;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;

/// The title of a group that a step prints itself.
pub(crate) struct GroupedLog(String);

impl GroupedLog {
    /// Creates a group titled by the letters and digits of `title`.
    pub(crate) fn new(title: &str) -> Self {
        let kept = title.chars().filter(char::is_ascii_alphanumeric);
        Self(format!("t{}", kept.collect::<String>()))
    }

    /// Runs the step and checks that the setup's group holds the inner group as
    /// plain lines.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let text = format!("::group::{0}\nbody {0}\n::endgroup::", self.0);
        repo.write_file("out.txt", &text)?;
        let steps = "- shell: bash\n  run: cat out.txt\n";
        let running = repo.start_setups(
            vec![SetupRecipe::from_steps_yaml("g", steps)],
            &["g"],
        )?;
        running
            .wait_for(&pick_caps(&["g"]))
            .await
            .map_err(io::Error::other)?;
        let printed = repo.printed_output();
        let lines: Vec<&str> = printed.lines().collect();
        let count = |prefix: &str| {
            lines.iter().filter(|l| l.starts_with(prefix)).count()
        };
        assert_eq!(count("::group::"), 1);
        assert_eq!(count("::endgroup::"), 1);
        assert!(lines.contains(&self.0.as_str()));
        assert!(lines.contains(&format!("body {}", self.0).as_str()));
        Ok(())
    }
}
