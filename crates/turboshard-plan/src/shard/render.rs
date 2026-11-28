//! Numbering drafts and rendering them as shards.

use std::collections::BTreeMap;

use super::Shard;
use super::draft::{Draft, Position};
use super::members::Members;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::prepared::Prepared;
use crate::routing::{PoolIndex, UnitIndex};
use crate::units::Unit;

/// Renders drafts as shards.
pub(crate) struct Renderer<'p, 'a> {
    /// The prepared request.
    pub(super) prepared: &'p Prepared<'a>,
    /// The plan's units.
    pub(super) units: &'p [Unit],
}

impl<'p, 'a> Renderer<'p, 'a> {
    /// A renderer over the plan's units.
    pub(crate) fn new(prepared: &'p Prepared<'a>, units: &'p [Unit]) -> Self {
        Self { prepared, units }
    }

    /// Orders drafts within their groups, numbers them and renders them.
    pub(crate) fn shards(
        &self,
        drafts: Vec<Draft<'_>>,
    ) -> Result<Vec<Shard>, PlanError> {
        let mut by_group = drafts.into_iter().fold(
            BTreeMap::<&JobGroup, Vec<Draft<'_>>>::new(),
            |mut by_group, draft| {
                by_group.entry(&draft.pool.group).or_default().push(draft);
                by_group
            },
        );
        let groups = self.prepared.groups();
        groups
            .into_iter()
            .flat_map(|group| {
                let mut drafts = by_group.remove(&group).unwrap_or_default();
                drafts.sort_by(|a, b| a.precedes(b, self.units));
                let total = drafts.len();
                let numbered = drafts.into_iter().enumerate();
                numbered.map(move |(nth, draft)| {
                    let index = u16::try_from(nth.saturating_add(1));
                    let index = index.unwrap_or(u16::MAX);
                    self.render(&group, Position { index, total }, &draft)
                })
            })
            .collect()
    }

    /// Renders one draft at its position in its group.
    fn render(
        &self,
        group: &JobGroup,
        position: Position,
        draft: &Draft<'_>,
    ) -> Result<Shard, PlanError> {
        let members = Members::of(draft, self.units);
        let entry = self.entry(group, position, draft, &members)?;
        let units = draft.units.iter().copied().map(UnitIndex).collect();
        Ok(Shard {
            entry,
            pool: PoolIndex(draft.at),
            units,
            planned: members.planned(),
            setup: members.setup(),
        })
    }
}
