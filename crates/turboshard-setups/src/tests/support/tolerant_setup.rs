//! A failing step with an `if` and a `continue-on-error`, and what follows.

use std::io;

use super::capability_picks::pick_caps;
use super::test_repo::TestRepo;
use crate::SetupRecipe;

/// A failing step written with one of several `if`s and tolerances.
pub(in super::super) struct TolerantSetup {
    /// Which `if`: none, `false`, an expression that holds, one that doesn't.
    when: usize,
    /// Which `continue-on-error`: none, `true`, an expression, `false`.
    tolerate: usize,
}

impl TolerantSetup {
    /// The failing step written by two indexes.
    pub(in super::super) fn new(when: usize, tolerate: usize) -> Self {
        Self { when, tolerate }
    }

    /// Whether the failing step runs.
    fn is_failing_step_run(&self) -> bool {
        self.when == 0 || self.when == 2
    }

    /// Whether its failure is let through.
    fn is_failure_tolerated(&self) -> bool {
        self.tolerate == 1 || self.tolerate == 2
    }

    /// The steps: the failing one, then one that reports on it.
    fn build_steps_yaml(&self) -> String {
        let when = [
            "",
            "  if: false\n",
            "  if: ${{ matrix.name == 'test 1/1' }}\n",
            "  if: matrix.name == 'other'\n",
        ];
        let tolerate = [
            "",
            "  continue-on-error: true\n",
            "  continue-on-error: ${{ matrix.name == 'test 1/1' }}\n",
            "  continue-on-error: false\n",
        ];
        format!(
            concat!(
                "- id: a\n  shell: ${{{{ 'bash' }}}}\n",
                "  working-directory: sub\n",
                "{}{}  run: echo \"DIR $(cat mark.txt)\"; exit 1\n",
                "- if: always()\n",
                "  run: echo \"TOL ${{{{ steps.a.outcome }}}}/",
                "${{{{ steps.a.conclusion }}}}\"\n"
            ),
            when.get(self.when).unwrap_or(&""),
            tolerate.get(self.tolerate).unwrap_or(&"")
        )
    }

    /// Runs the steps and checks how the failing one is recorded and judged.
    pub(in super::super) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        repo.write_file("sub/mark.txt", "m")?;
        let setup =
            SetupRecipe::from_steps_yaml("tol", &self.build_steps_yaml());
        let running = repo.start_setups(vec![setup], &["tol"])?;
        let waited = running.wait_for(&pick_caps(&["tol"])).await;
        assert_eq!(
            waited.is_err(),
            self.is_failing_step_run() && !self.is_failure_tolerated()
        );
        let (outcome, conclusion) =
            match (self.is_failing_step_run(), self.is_failure_tolerated()) {
                (false, _) => ("skipped", "skipped"),
                (true, true) => ("failure", "success"),
                (true, false) => ("failure", "failure"),
            };
        let printed = repo.printed_output();
        assert_eq!(printed.contains("DIR m"), self.is_failing_step_run());
        assert!(printed.contains(&format!("TOL {outcome}/{conclusion}")));
        assert_eq!(
            printed.contains("ignored: "),
            self.is_failing_step_run() && self.is_failure_tolerated()
        );
        Ok(())
    }
}
