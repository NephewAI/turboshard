//! The [`ShardRenderer`] type, which numbers drafts within their groups and
//! renders them as shards.

use std::collections::{BTreeMap, BTreeSet};

use super::RunnerShard;
use super::draft::ShardDraft;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::request::prepared::PreparedRequest;
use crate::rules::datalog::PlanRules;
use crate::runners::pool::RunnerPool;
use crate::shards::context::ShardIndex;

/// Renders shard drafts as shards, using the prepared request and the task
/// weights.
pub(crate) struct ShardRenderer<'p, 'a> {
    /// The prepared request.
    pub(crate) prepared: &'p PreparedRequest<'a>,
    /// The positions of the kept tasks that wait for each task.
    pub(crate) dependents: BTreeMap<usize, BTreeSet<usize>>,
}

impl<'p, 'a> ShardRenderer<'p, 'a> {
    /// Builds a renderer that ranks each shard's tasks by the rules.
    pub(crate) fn new(
        prepared: &'p PreparedRequest<'a>,
        rules: &PlanRules,
    ) -> Self {
        Self {
            prepared,
            dependents: rules.list_dependents(),
        }
    }
}

impl ShardRenderer<'_, '_> {
    /// Orders the drafts within their groups, numbers them and renders them.
    pub(crate) fn render_shards(
        &self,
        drafts: Vec<ShardDraft<'_>>,
    ) -> Result<Vec<RunnerShard>, PlanError> {
        let mut by_group = drafts.into_iter().fold(
            BTreeMap::<&JobGroup, Vec<ShardDraft<'_>>>::new(),
            |mut by_group, draft| {
                by_group.entry(&draft.pool.group).or_default().push(draft);
                by_group
            },
        );
        let groups = RunnerPool::list_job_groups(&self.prepared.request.pools);
        groups
            .into_iter()
            .flat_map(|group| {
                let mut drafts = by_group.remove(&group).unwrap_or_default();
                drafts.sort_by(ShardDraft::compare_precedence);
                let total = drafts.len();
                let numbered = drafts.into_iter().enumerate();
                numbered.map(move |(nth, draft)| {
                    let index = u16::try_from(nth.saturating_add(1));
                    let index = ShardIndex(index.unwrap_or(u16::MAX));
                    self.render_draft(&group, index, total, draft)
                })
            })
            .collect()
    }

    /// Renders one draft as shard number `index` of `total` in its group.
    fn render_draft(
        &self,
        group: &JobGroup,
        index: ShardIndex,
        total: usize,
        draft: ShardDraft<'_>,
    ) -> Result<RunnerShard, PlanError> {
        let entry = self.render_entry(group, index, total, &draft)?;
        Ok(RunnerShard {
            entry,
            pool: draft.at,
            units: draft.units,
            planned: draft.planned.into_iter().collect(),
            setup: draft.setup,
            needs: draft.needs,
        })
    }
}
