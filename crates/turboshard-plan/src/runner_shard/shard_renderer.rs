//! Numbering drafts and rendering them as shards.

use std::collections::BTreeMap;

use super::RunnerShard;
use super::shard_draft::ShardDraft;
use crate::names::JobGroup;
use crate::plan_error::PlanError;
use crate::prepared_request::PreparedRequest;
use crate::task_weight::TaskWeight;

/// Renders drafts as shards.
pub(crate) struct ShardRenderer<'p, 'a> {
    /// The prepared request.
    pub(crate) prepared: &'p PreparedRequest<'a>,
    /// Every task's weight, by position.
    pub(crate) weights: &'p [TaskWeight],
}

impl ShardRenderer<'_, '_> {
    /// Orders drafts within their groups, numbers them and renders them.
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
                    self.render_draft(
                        &group,
                        index.unwrap_or(u16::MAX),
                        total,
                        draft,
                    )
                })
            })
            .collect()
    }

    /// Renders one draft as shard `index` of `total` in its group.
    fn render_draft(
        &self,
        group: &JobGroup,
        index: u16,
        total: usize,
        draft: ShardDraft<'_>,
    ) -> Result<RunnerShard, PlanError> {
        let entry = self.matrix_entry(group, (index, total), &draft)?;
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
