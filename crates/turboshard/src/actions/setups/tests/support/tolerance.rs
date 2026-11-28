//! A failing step with an `if` and a `continue-on-error`, and what follows.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use crate::actions::setups::Setup;
use crate::readiness::Readiness;

/// A failing step written with one of several `if`s and tolerances.
pub(in super::super) struct Tolerance {
    /// Which `if`: none, `false`, an expression that holds, one that doesn't.
    when: usize,
    /// Which `continue-on-error`: none, `true`, an expression, `false`.
    tolerate: usize,
}

impl Tolerance {
    /// The failing step written by two indexes.
    pub(in super::super) fn new(when: usize, tolerate: usize) -> Self {
        Self { when, tolerate }
    }

    /// Whether the failing step runs.
    fn runs(&self) -> bool {
        self.when == 0 || self.when == 2
    }

    /// Whether its failure is let through.
    fn tolerated(&self) -> bool {
        self.tolerate == 1 || self.tolerate == 2
    }

    /// The steps: the failing one, then one that reports on it.
    fn yaml(&self) -> String {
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
                "- if: always()\n  shell: bash\n",
                "  run: echo \"TOL ${{{{ steps.a.outcome }}}}/",
                "${{{{ steps.a.conclusion }}}}\"\n"
            ),
            when.get(self.when).unwrap_or(&""),
            tolerate.get(self.tolerate).unwrap_or(&"")
        )
    }

    /// Runs the steps and checks how the failing one is recorded and judged.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        repo.write("sub/mark.txt", "m")?;
        let setup = Setup::steps("tol", &self.yaml());
        let running = repo.start(vec![setup], &["tol"])?;
        let waited = running.wait(&Pick::caps(&["tol"])).await;
        assert_eq!(waited.is_err(), self.runs() && !self.tolerated());
        let (outcome, conclusion) = match (self.runs(), self.tolerated()) {
            (false, _) => ("skipped", "skipped"),
            (true, true) => ("failure", "success"),
            (true, false) => ("failure", "failure"),
        };
        let printed = repo.printed();
        assert_eq!(printed.contains("DIR m"), self.runs());
        assert!(printed.contains(&format!("TOL {outcome}/{conclusion}")));
        assert_eq!(
            printed.contains("ignored: "),
            self.runs() && self.tolerated()
        );
        Ok(())
    }
}
