//! Shards that cannot run, and how their errors classify.

use bolero_generator::TypeGenerator;
use turboshard_plan::TaskKey;

use crate::exit::{Classified, Exit};
use crate::turbo::shard::{Shard, ShardError, ShardOptions};
use crate::turbo::summary::SummaryError;
use crate::turbo::tests::support::{Entries, Failure, Git};

/// What went wrong with a shard.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum Faults {
    /// The signal handlers could not be registered.
    Signals(u8),
    /// The summary is missing.
    NoSummary,
    /// The directory is no workspace.
    NoWorkspace(u8),
}

impl Faults {
    /// Whether the fault classifies as the exit it should.
    pub(super) async fn check(self) -> Result<(), Failure> {
        let (error, exit) = match self {
            Self::Signals(n) => (ShardError::signals(n), Exit::Other),
            Self::NoSummary => {
                (ShardError::from(SummaryError::Missing), Exit::Other)
            }
            Self::NoWorkspace(n) => (Self::run(n).await?, Exit::Turbo),
        };
        assert_eq!(error.exit(), exit, "{error:?}");
        Ok(())
    }

    /// The error of running a shard in an empty directory.
    async fn run(n: u8) -> Result<ShardError, Failure> {
        let dir = Git::scratch()?;
        let root = turbopath::AbsoluteSystemPathBuf::try_from(dir.path())?;
        let key = TaskKey {
            package: "p".into(),
            task: format!("t{n}").into(),
        };
        let entry = Entries::entry(&crate::turbo::Graph::default(), &[key], 1);
        let readiness = std::sync::Arc::new(
            crate::turbo::tests::support::Recording::default(),
        );
        let ran = Shard::run(root, &entry, readiness, ShardOptions::default());
        let error = Box::pin(ran).await.err();
        Ok(error.unwrap_or(ShardError::signals("the run passed")))
    }
}
