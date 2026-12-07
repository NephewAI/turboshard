//! This module holds a node action with a `pre-if`, a `post-if` and a phase
//! that may fail.

use std::io;

use super::capability_picks::pick_caps;
use super::test_repo::TestRepo;
use crate::{ConditionStatus, PostResult, SetupRecipe};

/// The `pre-if` lines: none, `true`, `false` and `success()`.
const PRE: [&str; 4] = [
    "",
    "  pre-if: true\n",
    "  pre-if: false\n",
    "  pre-if: success()\n",
];

/// The `post-if` lines: none, `true`, `false` and one that fails when read.
const POST: [&str; 4] = [
    "",
    "  post-if: true\n",
    "  post-if: false\n",
    "  post-if: fromJSON('{')\n",
];

/// The hooks of a node action: its two conditions and which phase fails.
pub(in super::super) struct HookCase {
    /// Which `pre-if` is written: none, `true`, `false` or `success()`.
    pre_if: usize,
    /// Which `post-if` is written: none, `true`, `false` or one that fails when
    /// read.
    post_if: usize,
    /// Which phase exits with 1: none, `pre` or `post`.
    fail: usize,
}

impl HookCase {
    /// Creates the hooks picked by three indexes.
    pub(in super::super) fn new(
        pre_if: usize,
        post_if: usize,
        fail: usize,
    ) -> Self {
        Self {
            pre_if,
            post_if,
            fail,
        }
    }

    /// Writes the action: its metadata and one script per phase.
    fn write_hook_action(&self, repo: &TestRepo) -> io::Result<()> {
        let yaml = format!(
            concat!(
                "name: hooks\ninputs:\n  fail:\n    default: none\nruns:\n",
                "  using: node24\n  pre: pre.js\n  main: main.js\n",
                "  post: post.js\n{}{}"
            ),
            PRE.get(self.pre_if).unwrap_or(&""),
            POST.get(self.post_if).unwrap_or(&"")
        );
        repo.write_file(".github/actions/hooks/action.yml", &yaml)?;
        for phase in ["pre", "main", "post"] {
            let js = format!(
                concat!(
                    "console.log('HOOK {phase}');\n",
                    "if (process.env.INPUT_FAIL === '{phase}') ",
                    "process.exit(1);\n"
                ),
                phase = phase
            );
            repo.write_file(&format!(".github/actions/hooks/{phase}.js"), &js)?;
        }
        Ok(())
    }

    /// Returns whether `pre` runs, which is the case unless its `pre-if` is
    /// false.
    fn is_pre_run(&self) -> bool {
        self.pre_if != 2
    }

    /// Returns whether the setup fails, which is the case when `pre` runs and
    /// fails.
    fn fails_in_pre(&self) -> bool {
        self.is_pre_run() && self.fail == 1
    }

    /// Returns what the post step ends as, when one is registered.
    fn post_result(&self) -> Option<PostResult> {
        let failed = |text: &str| PostResult::Failed(text.into());
        Some(match (self.post_if, self.fail) {
            _ if self.fails_in_pre() => return None,
            (2, _) => PostResult::Skipped,
            (3, _) => failed("an expression"),
            (_, 2) => failed("post"),
            _ => PostResult::Succeeded,
        })
    }

    /// Runs the action, finishes the shard and checks every phase.
    pub(in super::super) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        self.write_hook_action(&repo)?;
        let fail = ["none", "pre", "post"]
            .get(self.fail)
            .copied()
            .unwrap_or("none");
        let setup = SetupRecipe::from_local_action(
            "hooks",
            ".github/actions/hooks",
            &[("fail", fail)],
        )?;
        let running = repo.start_setups(vec![setup], &["hooks"])?;
        let waited = running.wait_for(&pick_caps(&["hooks"])).await;
        assert_eq!(waited.is_err(), self.fails_in_pre());
        let outcomes = running.finish_posts(ConditionStatus::Success).await;
        let results: Vec<PostResult> =
            outcomes.into_iter().map(|o| o.result).collect();
        let want: Vec<PostResult> = self.post_result().into_iter().collect();
        assert_eq!(results.len(), want.len());
        for (got, want) in results.iter().zip(&want) {
            assert_eq!(
                std::mem::discriminant(got),
                std::mem::discriminant(want)
            );
        }
        self.verify_printed_phases(&repo.printed_output());
        Ok(())
    }

    /// Checks which phases printed.
    fn verify_printed_phases(&self, printed: &str) {
        let said = |phase: &str| printed.contains(&format!("HOOK {phase}"));
        assert_eq!(said("pre"), self.is_pre_run());
        assert_eq!(said("main"), !self.fails_in_pre());
        let post = matches!(
            self.post_result(),
            Some(PostResult::Succeeded | PostResult::Failed(_))
        ) && self.post_if != 3;
        assert_eq!(said("post"), post);
    }
}
