//! This module holds which setups fail and which setups a task needs.

use std::io;

use futures::future::join_all;

use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;
use crate::{RunningSetups, SetupRecipe};

/// The setup names, in the order of their bits.
const NAMES: [&str; 4] = ["a", "b", "c", "d"];

/// Which setups fail, checked against every selection of setups that a task
/// could need.
pub(crate) struct FailingSetups {
    /// The bits of `a`, `b` and `c` that fail.
    failing: u8,
}

impl FailingSetups {
    /// Creates the case from the failing `a`, `b` and `c` bits.
    pub(crate) fn new(failing: u8) -> Self {
        Self { failing }
    }

    /// Returns whether setup `n` fails by itself. Setup `d` never does.
    fn fails_by_itself(&self, n: usize) -> bool {
        n < 3 && self.failing & (1_u8 << n) != 0
    }

    /// Returns whether setup `n` ends failed, either by itself or as `d` after
    /// a failed `a`.
    fn ends_failed(&self, n: usize) -> bool {
        self.fails_by_itself(n) || (n == 3 && self.fails_by_itself(0))
    }

    /// Builds the setups, with `d` after `a`.
    fn build_failing_setups(&self) -> Vec<SetupRecipe> {
        NAMES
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

    /// Waits for the setups that the bits of `needed` pick, which fails when
    /// one of them is broken.
    async fn check_selection(&self, running: &RunningSetups, needed: u8) {
        let picked: Vec<usize> = (0..NAMES.len())
            .filter(|n| needed & (1_u8 << n) != 0)
            .collect();
        let wanted: Vec<&str> = picked
            .iter()
            .filter_map(|n| NAMES.get(*n).copied())
            .collect();
        let result = running.wait_for(&pick_caps(&wanted)).await;
        let should_fail = picked.iter().any(|n| self.ends_failed(*n));
        assert_eq!(result.is_err(), should_fail);
        if let Err(failed) = result {
            let name = failed.capability.0.as_str();
            let culprit = picked
                .iter()
                .any(|n| NAMES.get(*n) == Some(&name) && self.ends_failed(*n));
            assert!(culprit);
            let said = failed.reason.contains("`a` failed first");
            assert_eq!(said, name == "d");
        }
    }

    /// Starts the four setups once and waits for every selection of them.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let running = repo.start_setups(self.build_failing_setups(), &NAMES)?;
        let checks =
            (1_u8..16).map(|needed| self.check_selection(&running, needed));
        join_all(checks).await;
        Ok(())
    }
}
