//! The [`ShardRenderer`] type, which numbers drafts within their groups and
//! renders them as shards.

use std::collections::BTreeMap;

use super::RunnerShard;
use super::draft::ShardDraft;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::request::prepared::PreparedRequest;
use crate::shards::context::ShardIndex;
use crate::tasks::weight::TaskWeight;

/// Renders shard drafts as shards, using the prepared request and the task
/// weights.
pub(crate) struct ShardRenderer<'p, 'a> {
    /// The prepared request.
    pub(crate) prepared: &'p PreparedRequest<'a>,
    /// The weight of every task, by task position.
    pub(crate) weights: &'p [TaskWeight],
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
        let groups = self.prepared.request.job_groups();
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
