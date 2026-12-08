//! Test code that stores a run's plan and each shard's failed list.

use std::path::PathBuf;

use bolero_generator::{TypeGenerator, produce};

use super::{CaseError, StepFixture, StoredPlanFixture};
use crate::commands::StoredPlan;
use crate::commands::commands_tests::command_cases::mock::{
    MockCase, run_case_on_runtime,
};
use crate::commands::run::TableCell;
use turboshard_setups::protocol::{EntryFile, NameComparison};
use turboshard_turbo::TurboSettings;
use turboshard_turbo::{RemoteCache, RunKey};

/// The stored state of a run: the plan, if the run got that far, and the failed
/// list of each shard.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct RunFixture {
    /// Whether the plan was stored.
    pub(crate) planned: bool,
    /// The shards of the plan.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub(crate) shards: Vec<StoredPlanFixture>,
}

impl RunFixture {
    /// Builds the plan as the plan job stored it.
    fn stored_plan(&self) -> StoredPlan {
        let shards = self.shards.iter().enumerate();
        StoredPlan {
            shards: shards
                .map(|(at, shard)| shard.planned_shard_at(at))
                .collect(),
            ..StoredPlan::default()
        }
    }

    /// Stores the plan and the failed lists under `key`, as the jobs do.
    fn store_in_cache(
        &self,
        case: MockCase,
        key: &RunKey,
        staging: PathBuf,
    ) -> Result<(), CaseError> {
        let settings = case
            .turbo_team_values()
            .into_iter()
            .collect::<TurboSettings>();
        run_case_on_runtime(async {
            let cache = RemoteCache::connect_remote_cache(&settings, staging)?;
            if self.planned {
                cache.put_plan(key, &self.stored_plan()).await?;
            }
            for (at, shard) in self.shards.iter().enumerate() {
                if let Some(list) = &shard.list {
                    let name = &shard.planned_shard_at(at).name;
                    cache.put_failed(key, name, list).await?;
                }
            }
            cache.finish_uploads().await
        })??;
        Ok(())
    }

    /// Gives the task cells that the stored lists should be named by.
    fn expected_failures(&self) -> Vec<String> {
        let lists = self.shards.iter().filter_map(|shard| shard.list.as_ref());
        let records = lists.flatten();
        let mut cells: Vec<String> = records
            .filter(|_| self.planned)
            .map(|record| {
                TableCell::from_code(&record.task.to_string()).to_string()
            })
            .collect();
        cells.sort();
        cells
    }

    /// Gates the stored run as failed, and the summary names the stored tasks.
    pub(crate) fn check_explanation(&self) -> Result<(), CaseError> {
        let step = StepFixture::open_step(MockCase::open_mock_case())?;
        self.store_in_cache(
            step.case,
            &step.key,
            step.dir.path().to_path_buf(),
        )?;
        let environment = step.build_step_environment(&[])?;
        let why = run_case_on_runtime(environment.explain_failed_run())?
            .map_err(|error| CaseError::msg(format!("{error:?}")))?;
        assert_eq!(why.0.len(), self.expected_failures().len());
        let text = step.read_written_file("summary");
        let mut named = FailureSummary(&text).first_cells();
        named.sort();
        let stored = self.expected_failures();
        assert_eq!(named, stored, "{text}");
        assert_eq!(text.contains("timed out or broke"), stored.is_empty());
        let outputs: EntryFile = step.read_written_file("output").parse()?;
        let latest = outputs.latest_values(NameComparison::IgnoreCase);
        let ids = latest.get("failed").map(ToString::to_string);
        let count =
            |ids: String| ids.split(' ').filter(|id| !id.is_empty()).count();
        assert_eq!(ids.map(count), Some(stored.len()));
        Ok(())
    }
}

/// A step summary.
pub(super) struct FailureSummary<'a>(pub(super) &'a str);

impl FailureSummary<'_> {
    /// Gives the first cell of every data row of the table.
    pub(super) fn first_cells(&self) -> Vec<String> {
        let rows = self.0.lines().filter(|line| line.starts_with("| "));
        rows.skip(2)
            .filter_map(|row| {
                let cell = row.strip_prefix("| ")?.split(" | ").next()?;
                Some(cell.to_owned())
            })
            .collect()
    }
}
