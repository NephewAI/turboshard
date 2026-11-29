//! Two setups, one after the other.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use crate::actions::setups::{Setup, ShardStatus};
use crate::readiness::Readiness;

/// Two setups, one after the other.
pub(in super::super) struct Ordered {
    /// Whether the second reads the first's output or only comes after it.
    reads: bool,
}

impl Ordered {
    /// A pair that reads output if `reads`, else is only after.
    pub(in super::super) fn new(pick: u8) -> Self {
        Self { reads: pick == 0 }
    }

    /// The slow first setup writing an output; the second reads or follows it.
    fn setups(&self) -> Vec<Setup> {
        let first = Setup::steps(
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
            Setup::steps("second", reading)
        } else {
            Setup::steps("second", plain).after(&["first"])
        };
        vec![first, second]
    }

    /// Runs both and checks that the second started after the first was ready.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        let running = repo.start(self.setups(), &["second"])?;
        let exports = running
            .wait(&Pick::caps(&["second"]))
            .await
            .map_err(io::Error::other)?;
        running.finish(ShardStatus::Success).await;
        let timings = running.timings().await;
        let at = |name: &str| timings.iter().find(|t| t.capability.0 == name);
        let (Some(first), Some(second)) = (at("first"), at("second")) else {
            return Err(io::Error::other("a setup never started"));
        };
        assert!(second.started >= first.ready);
        assert_eq!(Pick::env_of(&exports, "got").as_deref(), Some("ready"));
        Ok(())
    }
}
