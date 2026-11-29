//! A run's stored state: the plan, if it got that far, and each shard's list.

use std::path::PathBuf;

use bolero_generator::{TypeGenerator, produce};

use super::{CaseError, Step, Stored, Summary};
use crate::actions::protocol::{EntryFile, Keys};
use crate::commands::RunError;
use crate::commands::gate::{
    Decision, Failed, GateIo, JobCount, Outcome, StoredPlan,
};
use crate::commands::run::Cell;
use crate::commands::tests::support::mock::{Block, Case};
use crate::turbo::cache::{RemoteCache, RunKey};
use crate::turbo::settings::TurboSettings;

/// A run's stored state: the plan, if it got that far, and each shard's list.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct Run {
    /// Whether the plan was stored.
    pub(crate) planned: bool,
    /// The shards.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub(crate) shards: Vec<Stored>,
}

impl Run {
    /// The plan as the plan job stored it.
    fn plan(&self) -> StoredPlan {
        let shards = self.shards.iter().enumerate();
        StoredPlan {
            shards: shards.map(|(at, shard)| shard.planned(at)).collect(),
        }
    }

    /// Stores the plan and the lists under `key`, as the jobs do.
    fn store(
        &self,
        case: Case,
        key: &RunKey,
        staging: PathBuf,
    ) -> Result<(), CaseError> {
        let settings = TurboSettings::from_pairs(case.turbo());
        Block::on(async {
            let cache = RemoteCache::connect(&settings, staging)?;
            if self.planned {
                cache.put_plan(key, &self.plan()).await?;
            }
            for (at, shard) in self.shards.iter().enumerate() {
                if let Some(list) = &shard.list {
                    let name = &shard.planned(at).name;
                    cache.put_failed(key, name, list).await?;
                }
            }
            cache.finish().await
        })??;
        Ok(())
    }

    /// The task cells the stored lists should be named by.
    fn expected(&self) -> Vec<String> {
        let lists = self.shards.iter().filter_map(|shard| shard.list.as_ref());
        let records = lists.flat_map(|list| &list.0);
        let mut cells: Vec<String> = records
            .filter(|_| self.planned)
            .map(|record| Cell::code(&record.task.to_string()).to_string())
            .collect();
        cells.sort();
        cells
    }

    /// Gates the stored run as failed; the summary names the stored tasks.
    pub(crate) fn explained(&self) -> Result<(), CaseError> {
        let step = Step::open(Case::open())?;
        self.store(step.case, &step.key, step.dir.path().to_path_buf())?;
        let environment = step.environment(&[])?;
        let failed = Decision::Failure(Failed(JobCount(1)));
        let verdict = GateIo::new(&environment).verdict(failed)?;
        assert_eq!(verdict.outcome, Outcome::Fail);
        let text = step.written("summary");
        let mut named = Summary(&text).first_cells();
        named.sort();
        let stored = self.expected();
        assert_eq!(named, stored, "{text}");
        assert_eq!(text.contains("timed out or broke"), stored.is_empty());
        let outputs: EntryFile = step.written("output").parse()?;
        let latest = outputs.latest(Keys::IgnoreCase);
        let ids = latest.get("failed").map(ToString::to_string);
        let count =
            |ids: String| ids.split(' ').filter(|id| !id.is_empty()).count();
        assert_eq!(ids.map(count), Some(stored.len()));
        Ok(())
    }
}

impl Run {
    /// Explains the stored run in a step with no runner files, or no temp.
    pub(crate) fn explained_without_files(&self) -> Result<(), CaseError> {
        let step = Step::open(Case::open())?;
        self.store(step.case, &step.key, step.dir.path().to_path_buf())?;
        let environment = step.environment_without_files()?;
        let why = Block::on(GateIo::new(&environment).explain())??;
        assert_eq!(why.0.len(), self.expected().len());
        let bare = step.environment_without_temp()?;
        let refused = Block::on(GateIo::new(&bare).explain())?;
        assert!(matches!(
            refused,
            Err(RunError::Missing { name }) if name.as_str() == "RUNNER_TEMP"
        ));
        Ok(())
    }
}
