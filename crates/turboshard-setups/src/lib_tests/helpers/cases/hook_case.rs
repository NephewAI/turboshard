//! This module holds a node action with a `pre-if`, a `post-if` and a phase
//! that may fail.

use std::io;

use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;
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

/// The phase that exits with 1 in each of the three setups of a case: none,
/// `pre` and `post`.
const FAILS: [&str; 3] = ["none", "pre", "post"];

/// The names of the three setups, in the order of `FAILS`.
const NAMES: [&str; 3] = ["hooks0", "hooks1", "hooks2"];

/// The hooks of a node action: its two conditions, run in three setups in which
/// no phase, `pre` and `post` fail.
pub(crate) struct HookCase {
    /// Which `pre-if` is written: none, `true`, `false` or `success()`.
    pre_if: usize,
    /// Which `post-if` is written: none, `true`, `false` or one that fails when
    /// read.
    post_if: usize,
}

impl HookCase {
    /// Creates the hooks picked by two indexes.
    pub(crate) fn new(pre_if: usize, post_if: usize) -> Self {
        Self { pre_if, post_if }
    }

    /// Writes the action: its metadata and one script per phase, which prints
    /// its name and the failing phase.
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
        ["pre", "main", "post"].iter().try_for_each(|phase| {
            let js = format!(
                concat!(
                    "console.log('HOOK {phase} ' + process.env.INPUT_FAIL);\n",
                    "if (process.env.INPUT_FAIL === '{phase}') ",
                    "process.exit(1);\n"
                ),
                phase = phase
            );
            repo.write_file(&format!(".github/actions/hooks/{phase}.js"), &js)
        })
    }

    /// Returns whether the setup that fails in phase `fail` fails, which is the
    /// case when `pre` runs and fails.
    fn fails_in_pre(&self, fail: usize) -> bool {
        self.pre_if != 2 && fail == 1
    }

    /// Returns what the post step of the setup that fails in phase `fail` ends
    /// as, when one is registered.
    fn post_result(&self, fail: usize) -> Option<PostResult> {
        let failed = |text: &str| PostResult::Failed(text.into());
        Some(match (self.post_if, fail) {
            _ if self.fails_in_pre(fail) => return None,
            (2, _) => PostResult::Skipped,
            (3, _) => failed("an expression"),
            (_, 2) => failed("post"),
            _ => PostResult::Succeeded,
        })
    }

    /// Builds the three setups of the action, one per failing phase.
    fn build_hook_setups() -> io::Result<Vec<SetupRecipe>> {
        FAILS
            .iter()
            .zip(NAMES)
            .map(|(input, name)| {
                SetupRecipe::from_local_action(
                    name,
                    ".github/actions/hooks",
                    &[("fail", input)],
                )
            })
            .collect()
    }

    /// Runs the three setups, finishes the shard and checks every phase.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        self.write_hook_action(&repo)?;
        let running = repo.start_setups(Self::build_hook_setups()?, &NAMES)?;
        for (fail, name) in NAMES.iter().enumerate() {
            let waited = running.wait_for(&pick_caps(&[name])).await;
            assert_eq!(waited.is_err(), self.fails_in_pre(fail));
        }
        let outcomes = running.finish_posts(ConditionStatus::Success).await;
        let printed = repo.printed_output();
        NAMES.iter().enumerate().for_each(|(fail, name)| {
            let got = outcomes
                .iter()
                .filter(|outcome| outcome.capability.0 == **name)
                .map(|outcome| std::mem::discriminant(&outcome.result));
            let want = self
                .post_result(fail)
                .into_iter()
                .map(|result| std::mem::discriminant(&result));
            assert!(got.eq(want));
            self.check_printed_phases(&printed, fail);
        });
        Ok(())
    }

    /// Checks which phases printed for the setup that fails in phase `fail`.
    fn check_printed_phases(&self, printed: &str, fail: usize) {
        let input = FAILS.get(fail).copied().unwrap_or("none");
        let said =
            |phase: &str| printed.contains(&format!("HOOK {phase} {input}"));
        assert_eq!(said("pre"), self.pre_if != 2);
        assert_eq!(said("main"), !self.fails_in_pre(fail));
        let post = matches!(
            self.post_result(fail),
            Some(PostResult::Succeeded | PostResult::Failed(_))
        ) && self.post_if != 3;
        assert_eq!(said("post"), post);
    }
}
