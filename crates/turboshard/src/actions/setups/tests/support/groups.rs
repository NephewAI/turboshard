//! A step that prints a log group of its own, without a final newline.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use crate::actions::setups::Setup;
use crate::readiness::Readiness;

/// The title of a group a step prints itself.
pub(in super::super) struct Groups(String);

impl Groups {
    /// A group titled by the letters and digits of `title`.
    pub(in super::super) fn new(title: &str) -> Self {
        let kept = title.chars().filter(char::is_ascii_alphanumeric);
        Self(format!("t{}", kept.collect::<String>()))
    }

    /// Runs the step and checks the setup's group holds the inner one plain.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        let text = format!("::group::{0}\nbody {0}\n::endgroup::", self.0);
        repo.write("out.txt", &text)?;
        let steps = "- shell: bash\n  run: cat out.txt\n";
        let running = repo.start(vec![Setup::steps("g", steps)], &["g"])?;
        running
            .wait(&Pick::caps(&["g"]))
            .await
            .map_err(io::Error::other)?;
        let printed = repo.printed();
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
