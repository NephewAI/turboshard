//! This module holds inline `post:` steps, which the shard's status judges,
//! with the last setup first.

use std::io;

use super::capability_picks::pick_caps;
use super::post_if::PostIf;
use super::test_repo::TestRepo;
use crate::{ConditionStatus, PostResult, SetupRecipe};

/// The post step of a setup, with one `if`, and the status in which the shard
/// ends.
pub(in super::super) struct InlinePostCase {
    /// The status in which the shard ends.
    status: ConditionStatus,
    /// The `if` of the post step.
    kind: PostIf,
}

impl InlinePostCase {
    /// Creates the case from a status index and an `if` index.
    pub(in super::super) fn new(status: usize, kind: usize) -> Self {
        let statuses = [
            ConditionStatus::Success,
            ConditionStatus::Failure,
            ConditionStatus::Cancelled,
        ];
        Self {
            status: statuses
                .get(status)
                .copied()
                .unwrap_or(ConditionStatus::Success),
            kind: PostIf::ALL.get(kind).copied().unwrap_or(PostIf::Default),
        }
    }

    /// Runs one setup with a step and an inline post step, then finishes the
    /// shard.
    pub(in super::super) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let name = self.kind.safe_dir_name();
        let condition = self
            .kind
            .write_condition_text()
            .map(|text| format!("  if: {text}\n"))
            .unwrap_or_default();
        let post =
            format!("- run: echo \"POST {name}\"\n{condition}- run: exit 1\n");
        let setup = SetupRecipe::from_steps_yaml("s", "- run: echo STEP\n")
            .with_post_yaml(&post);
        let running = repo.start_setups(vec![setup], &["s"])?;
        running
            .wait_for(&pick_caps(&["s"]))
            .await
            .map_err(io::Error::other)?;
        let outcomes = running.finish_posts(self.status).await;
        let failed = outcomes
            .iter()
            .all(|outcome| matches!(outcome.result, PostResult::Failed(_)));
        assert!(failed, "the exit 1 post step must be reported as failed");
        let expected = (self.kind.runs_when_shard_ends(self.status))
            .then(|| format!("POST {name}"));
        assert_eq!(post_lines(&repo), Vec::from_iter(expected));
        Ok(())
    }
}

/// Two setups, the first slower, whose post steps print what the first wrote.
pub(in super::super) struct PostOrderCase {
    /// The value that the step of the first setup writes to its outputs.
    value: u8,
}

impl PostOrderCase {
    /// Creates a case whose output is `v<value>`.
    pub(in super::super) fn new(value: u8) -> Self {
        Self { value }
    }

    /// Runs both setups, finishes a passing shard and checks the reads.
    pub(in super::super) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let value = format!("v{}", self.value);
        let first_steps = format!(
            concat!(
                "- run: sleep 0.3\n- id: made\n  run: |\n",
                "    echo \"value={}\" >> \"$GITHUB_OUTPUT\"\n",
                "    echo \"KEY=k\" >> \"$GITHUB_ENV\"\n",
            ),
            value
        );
        let first_post =
            "- run: echo \"POST a $KEY ${{ steps.made.outputs.value }}\"\n";
        let first = SetupRecipe::from_steps_yaml("a", &first_steps)
            .with_post_yaml(first_post);
        let second = SetupRecipe::from_steps_yaml("b", "- run: echo STEP\n")
            .with_post_yaml("- run: echo \"POST b\"\n");
        let running = repo.start_setups(vec![first, second], &["a", "b"])?;
        running
            .wait_for(&pick_caps(&["a", "b"]))
            .await
            .map_err(io::Error::other)?;
        running.finish_posts(ConditionStatus::Success).await;
        assert_eq!(
            post_lines(&repo),
            vec!["POST b".to_owned(), format!("POST a k {value}")]
        );
        Ok(())
    }
}

/// Returns the lines that the post steps printed.
fn post_lines(repo: &TestRepo) -> Vec<String> {
    repo.printed_output()
        .lines()
        .filter(|line| line.starts_with("POST "))
        .map(str::to_owned)
        .collect()
}
