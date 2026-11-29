//! A node action with a `pre-if`, a `post-if` and a phase that may fail.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use crate::{PostResult, SetupRecipe, ShardStatus};

/// The `pre-if` lines: none, `true`, `false`, `success()`.
const PRE: [&str; 4] = [
    "",
    "  pre-if: true\n",
    "  pre-if: false\n",
    "  pre-if: success()\n",
];

/// The `post-if` lines: none, `true`, `false`, one that fails when read.
const POST: [&str; 4] = [
    "",
    "  post-if: true\n",
    "  post-if: false\n",
    "  post-if: fromJSON('{')\n",
];

/// A node action's hooks: its two conditions and which phase fails.
pub(in super::super) struct Hooks {
    /// Which `pre-if` is written: none, `true`, `false`, `success()`.
    pre_if: usize,
    /// Which `post-if`: none, `true`, `false`, one that fails when read.
    post_if: usize,
    /// Which phase exits 1: none, `pre`, `post`.
    fail: usize,
}

impl Hooks {
    /// The hooks picked by three indexes.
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
    fn install(&self, repo: &Repo) -> io::Result<()> {
        let yaml = format!(
            concat!(
                "name: hooks\ninputs:\n  fail:\n    default: none\nruns:\n",
                "  using: node24\n  pre: pre.js\n  main: main.js\n",
                "  post: post.js\n{}{}"
            ),
            PRE.get(self.pre_if).unwrap_or(&""),
            POST.get(self.post_if).unwrap_or(&"")
        );
        repo.write(".github/actions/hooks/action.yml", &yaml)?;
        for phase in ["pre", "main", "post"] {
            let js = format!(
                concat!(
                    "console.log('HOOK {phase}');\n",
                    "if (process.env.INPUT_FAIL === '{phase}') ",
                    "process.exit(1);\n"
                ),
                phase = phase
            );
            repo.write(&format!(".github/actions/hooks/{phase}.js"), &js)?;
        }
        Ok(())
    }

    /// Whether `pre` runs: unless its `pre-if` is false.
    fn pre_runs(&self) -> bool {
        self.pre_if != 2
    }

    /// Whether the setup fails: a `pre` that runs and fails.
    fn broken(&self) -> bool {
        self.pre_runs() && self.fail == 1
    }

    /// What the post step ends as, when one is registered.
    fn post_result(&self) -> Option<PostResult> {
        let failed = |text: &str| PostResult::Failed(text.into());
        Some(match (self.post_if, self.fail) {
            _ if self.broken() => return None,
            (2, _) => PostResult::Skipped,
            (3, _) => failed("an expression"),
            (_, 2) => failed("post"),
            _ => PostResult::Succeeded,
        })
    }

    /// Runs the action, finishes the shard, and checks every phase.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        self.install(&repo)?;
        let fail = ["none", "pre", "post"]
            .get(self.fail)
            .copied()
            .unwrap_or("none");
        let setup = SetupRecipe::action(
            "hooks",
            ".github/actions/hooks",
            &[("fail", fail)],
        )?;
        let running = repo.start(vec![setup], &["hooks"])?;
        let waited = running.wait_for(&Pick::caps(&["hooks"])).await;
        assert_eq!(waited.is_err(), self.broken());
        let outcomes = running.finish_posts(ShardStatus::Success).await;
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
        self.verify(&repo.printed());
        Ok(())
    }

    /// Checks which phases printed.
    fn verify(&self, printed: &str) {
        let said = |phase: &str| printed.contains(&format!("HOOK {phase}"));
        assert_eq!(said("pre"), self.pre_runs());
        assert_eq!(said("main"), !self.broken());
        let post = matches!(
            self.post_result(),
            Some(PostResult::Succeeded | PostResult::Failed(_))
        ) && self.post_if != 3;
        assert_eq!(said("post"), post);
    }
}
