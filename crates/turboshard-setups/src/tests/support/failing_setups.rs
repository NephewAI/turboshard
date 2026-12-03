//! Which setups fail and which a task needs.

use std::io;

use super::capability_picks::pick_caps;
use super::test_repo::TestRepo;
use crate::SetupRecipe;

/// Which setups fail and which a task needs.
pub(in super::super) struct FailingSetups {
    /// Bits of `a`, `b` and `c` that fail.
    failing: u8,
    /// Bits of `a`, `b`, `c` and `d` that are needed.
    needed: u8,
}

impl FailingSetups {
    /// Which of `a`, `b`, `c` fail, and which of `a`, `b`, `c`, `d` are needed.
    pub(in super::super) fn new(failing: u8, needed: u8) -> Self {
        Self { failing, needed }
    }

    /// Whether setup `n` fails by itself; `d` never does.
    fn fails_by_itself(&self, n: usize) -> bool {
        n < 3 && self.failing & (1_u8 << n) != 0
    }

    /// Whether setup `n` ends failed: by itself, or `d` after a failed `a`.
    fn ends_failed(&self, n: usize) -> bool {
        self.fails_by_itself(n) || (n == 3 && self.fails_by_itself(0))
    }

    /// The setups, `d` after `a`.
    fn build_failing_setups(&self) -> Vec<SetupRecipe> {
        ["a", "b", "c", "d"]
            .iter()
            .enumerate()
            .map(|(n, name)| {
                let run = if self.fails_by_itself(n) {
                    "exit 1"
                } else {
                    "true"
                };
                let setup = SetupRecipe::from_steps_yaml(
                    name,
                    &format!("- shell: bash\n  run: {run}\n"),
                );
                if n == 3 {
                    setup.with_waits_after(&["a"])
                } else {
                    setup
                }
            })
            .collect()
    }

    /// The needed setups' names.
    fn needed_setup_names(&self) -> Vec<&'static str> {
        let names = ["a", "b", "c", "d"];
        let picked = names.iter().enumerate();
        picked
            .filter(|(n, _)| self.needed & (1_u8 << n) != 0)
            .map(|(_, name)| *name)
            .collect()
    }

    /// Waits for the needed setups; the wait fails when one needed is broken.
    pub(in super::super) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let wanted = self.needed_setup_names();
        let running =
            repo.start_setups(self.build_failing_setups(), &wanted)?;
        let result = running.wait_for(&pick_caps(&wanted)).await;
        let position =
            |name: &str| ["a", "b", "c", "d"].iter().position(|x| *x == name);
        let should_fail = wanted
            .iter()
            .filter_map(|name| position(name))
            .any(|n| self.ends_failed(n));
        assert_eq!(result.is_err(), should_fail);
        if let Err(failed) = result {
            assert!(
                position(&failed.capability.0)
                    .is_some_and(|n| self.ends_failed(n))
            );
            let inherited = failed.capability.0 == "d";
            let said = failed.reason.clone().contains("`a` failed first");
            assert_eq!(said, inherited);
        }
        Ok(())
    }
}
