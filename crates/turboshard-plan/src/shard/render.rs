//! Numbering drafts and rendering them as shards.

use std::collections::BTreeMap;

use super::Shard;
use super::draft::{Draft, Position};
use super::members::Members;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::prepared::Prepared;
use crate::routing::{PoolIndex, UnitIndex};
use crate::units::UnitData;

/// Renders drafts as shards.
pub(crate) struct Renderer<'p, 'a> {
    /// The prepared request.
    pub(super) prepared: &'p Prepared<'a>,
    /// The plan's units.
    pub(super) units: &'p [UnitData],
}

impl<'p, 'a> Renderer<'p, 'a> {
    /// A renderer over the plan's units.
    pub(crate) fn new(
        prepared: &'p Prepared<'a>,
        units: &'p [UnitData],
    ) -> Self {
        Self { prepared, units }
    }

    /// Orders drafts within their groups, numbers them and renders them.
    pub(crate) fn shards(
        &self,
        drafts: Vec<Draft<'_>>,
    ) -> Result<Vec<Shard>, PlanError> {
        let mut by_group: BTreeMap<&JobGroup, Vec<Draft<'_>>> = BTreeMap::new();
        for draft in drafts {
            by_group.entry(&draft.pool.group).or_default().push(draft);
        }
        let mut shards = Vec::new();
        for group in self.prepared.groups() {
            let mut drafts = by_group.remove(&group).unwrap_or_default();
            drafts.sort_by(|a, b| a.precedes(b, self.units));
            let total = drafts.len();
            for (nth, draft) in drafts.iter().enumerate() {
                let index = u16::try_from(nth.saturating_add(1));
                let position = Position {
                    index: index.unwrap_or(u16::MAX),
                    total,
                };
                shards.push(self.render(&group, position, draft)?);
            }
        }
        Ok(shards)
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
