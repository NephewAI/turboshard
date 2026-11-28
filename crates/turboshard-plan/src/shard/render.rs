//! Numbering drafts and rendering them as shards.

use std::collections::BTreeMap;

use super::RunnerShard;
use super::draft::{ShardDraft, ShardPosition};
use super::members::DraftMembers;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::prepared::PreparedRequest;
use crate::routing::{PoolIndex, UnitIndex};
use crate::units::ShardUnit;
use crate::weigh::TaskWeight;

/// Renders drafts as shards.
pub(crate) struct ShardRenderer<'p, 'a> {
    /// The prepared request.
    pub(super) prepared: &'p PreparedRequest<'a>,
    /// The plan's units.
    pub(super) units: &'p [ShardUnit],
    /// Every task's weight, by position.
    pub(super) weights: &'p [TaskWeight],
}

impl<'p, 'a> ShardRenderer<'p, 'a> {
    /// A renderer over the plan's units and weights.
    pub(crate) fn new(
        prepared: &'p PreparedRequest<'a>,
        units: &'p [ShardUnit],
        weights: &'p [TaskWeight],
    ) -> Self {
        Self {
            prepared,
            units,
            weights,
        }
    }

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
                drafts.sort_by(|a, b| a.compare_precedence(b, self.units));
                let total = drafts.len();
                let numbered = drafts.into_iter().enumerate();
                numbered.map(move |(nth, draft)| {
                    let index = u16::try_from(nth.saturating_add(1));
                    let index = index.unwrap_or(u16::MAX);
                    self.render_draft(
                        &group,
                        ShardPosition { index, total },
                        &draft,
                    )
                })
            })
            .collect()
    }

    /// Renders one draft at its position in its group.
    fn render_draft(
        &self,
        group: &JobGroup,
        position: ShardPosition,
        draft: &ShardDraft<'_>,
    ) -> Result<RunnerShard, PlanError> {
        let members = DraftMembers::from_draft(draft, self.units);
        let entry = self.matrix_entry(group, position, draft, &members)?;
        let units = draft.units.iter().copied().map(UnitIndex).collect();
        Ok(RunnerShard {
            entry,
            pool: PoolIndex(draft.at),
            units,
            planned: members.planned_keys(),
            setup: members.setup_caps(),
        })
    }
}
