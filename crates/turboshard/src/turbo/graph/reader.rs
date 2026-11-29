//! Reads a built run's tasks.

use std::collections::HashMap;
use std::sync::Arc;

use turborepo_query_api::{QueryRun, QueryTaskHash, QueryTaskId};
use turborepo_repository::package_graph::PackageName as TurboPackage;
use turborepo_run::Run;
use turboshard_plan::{PackageName, TaskKey, TaskList, TaskName};

use super::affectedness::Affectedness;
use super::listed::Listed;
use super::reading::Reading;
use super::{Graph, GraphError, LoadOptions};

/// Reads a built run's tasks.
pub(super) struct Reader<'a> {
    /// The run.
    pub(super) run: &'a Run,
    /// Every task's hash.
    pub(super) hashes: Arc<HashMap<QueryTaskId, QueryTaskHash>>,
    /// The names the config lists.
    pub(super) listed: Listed,
    /// The packages in the affected scope.
    pub(super) affected: Affectedness,
}

impl<'a> Reader<'a> {
    /// Hashes the run and resolves its affected scope.
    pub(super) async fn new(
        run: &'a Run,
        options: &LoadOptions,
    ) -> Result<Self, GraphError> {
        let hashes = run.task_hashes().await?;
        let affected =
            Affectedness::since(run, options.affected_base.as_ref())?;
        Ok(Self {
            run,
            hashes,
            listed: Listed::of(options),
            affected,
        })
    }

    /// The graph of every task in the run.
    pub(super) fn graph(&self) -> Result<Graph, GraphError> {
        let mut ids: Vec<(TaskKey, QueryTaskId)> = self
            .run
            .task_ids()
            .into_iter()
            .map(|id| (Self::key(&id), id))
            .collect();
        ids.sort_by(|(first, _), (second, _)| first.cmp(second));
        let keys: Vec<&TaskKey> = ids.iter().map(|(key, _)| key).collect();
        let tasks = ids.iter().map(|(key, id)| {
            let definition = self
                .run
                .task_definition(id)
                .ok_or_else(|| GraphError::MissingDefinition(key.clone()))?;
            let reading = Reading {
                reader: self,
                id,
                definition,
                package: TurboPackage::from(id.package.as_str()),
                keys: &keys,
            };
            Ok((key.clone(), reading.task()))
        });
        let tasks = TaskList::new(tasks.collect::<Result<_, GraphError>>()?)?;
        Ok(Graph { tasks })
    }

    /// The planner's id for turbo's.
    pub(super) fn key(id: &QueryTaskId) -> TaskKey {
        TaskKey {
            package: PackageName::from(id.package.as_str()),
            task: TaskName::from(id.task.as_str()),
        }
    }
}
