//! This module holds two setups, one after the other.

use std::io;

use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::{
    pick_caps, pick_env_of,
};
use crate::{ConditionStatus, SetupRecipe};

/// Two setups, one after the other.
pub(crate) struct OrderedCase {
    /// Whether the second setup reads the output of the first or only comes
    /// after it.
    reads: bool,
}

impl OrderedCase {
    /// Creates a pair that reads the output when `reads` is true and otherwise
    /// only comes after.
    pub(crate) fn new(pick: u8) -> Self {
        Self { reads: pick == 0 }
    }

    /// Builds the slow first setup, which writes an output, and the second
    /// setup, which reads or follows it.
    fn build_slow_first_setups(&self) -> Vec<SetupRecipe> {
        let first = SetupRecipe::from_steps_yaml(
            "first",
            concat!(
                "- id: gen\n  shell: bash\n  run: |\n    sleep 0.3\n",
                "    echo \"v=ready\" >> \"$GITHUB_OUTPUT\"\n"
            ),
        );
        let reading = concat!(
            "- shell: bash\n",
            "  run: echo \"got=${{ steps.gen.outputs.v }}\" ",
            ">> \"$GITHUB_ENV\"\n"
        );
        let plain =
            "- shell: bash\n  run: echo \"got=ready\" >> \"$GITHUB_ENV\"\n";
        let second = if self.reads {
            SetupRecipe::from_steps_yaml("second", reading)
        } else {
            SetupRecipe::from_steps_yaml("second", plain)
                .with_waits_after(&["first"])
        };
        vec![first, second]
    }

    /// Runs both setups and checks that the second started after the first was
    /// ready.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let running =
            repo.start_setups(self.build_slow_first_setups(), &["second"])?;
        let exports = running
            .wait_for(&pick_caps(&["second"]))
            .await
            .map_err(io::Error::other)?;
        running.finish_posts(ConditionStatus::Success).await;
        let timings = running.setup_timings().await;
        let at = |name: &str| timings.iter().find(|t| t.capability.0 == name);
        let (Some(first), Some(second)) = (at("first"), at("second")) else {
            return Err(io::Error::other("a setup never started"));
        };
        assert!(second.started >= first.ready);
        assert_eq!(pick_env_of(&exports, "got").as_deref(), Some("ready"));
        let outputs = running.step_outputs().await;
        let named: Vec<(&str, &str)> = outputs
            .iter()
            .map(|o| (o.name.as_str(), o.value.as_str()))
            .collect();
        assert_eq!(named, [("gen-v", "ready")]);
        Ok(())
    }
}
