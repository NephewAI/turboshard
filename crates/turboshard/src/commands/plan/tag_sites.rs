//! Finds a refused tag in a package's turbo.json, or the root's.

mod literal_scan;
mod tag_refusal;
mod text_cursor;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use turboshard_plan::{PackageName, PlanError, PlanRequest, ShardPlan};

use self::literal_scan::{DocumentLiteral, LiteralKey, LiteralScan};
use self::tag_refusal::TagRefusal;
use super::command_error::{PlanCommandError, RefusedTagError};
use miette::{NamedSource, SourceSpan};

/// The turbo.json names turbo reads, in the order it prefers.
const FILES: [&str; 2] = ["turbo.json", "turbo.jsonc"];

/// Where tags are written: the checkout and where its packages live.
pub(super) struct TagSites<'a> {
    /// The checkout.
    workspace: &'a Path,
    /// The packages' directories.
    dirs: &'a BTreeMap<PackageName, String>,
}

/// A tag's literal in a turbo.json: the file, and where in it.
type TagSpot = (NamedSource<Arc<str>>, SourceSpan);

/// How well a literal sits in the definition it should be in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum TagLiteralRank {
    /// In the task's own `tags`.
    Task,
    /// In some other `tags` array.
    Tags,
}

impl<'a> TagSites<'a> {
    /// Sites in `workspace`, for packages in `dirs`.
    pub(super) const fn new(
        workspace: &'a Path,
        dirs: &'a BTreeMap<PackageName, String>,
    ) -> Self {
        Self { workspace, dirs }
    }

    /// Plans `request`; a refused tag is blamed on its place in turbo.json.
    pub(super) fn plan_or_blame_tag(
        &self,
        request: &PlanRequest,
    ) -> Result<ShardPlan, PlanCommandError> {
        let planned = tracing::debug_span!("plan_shards")
            .in_scope(|| request.plan_shards());
        planned.map_err(|error| self.blame_error_on_tag(error))
    }

    /// The failure for `error`, with its tag's place when it refuses a tag.
    fn blame_error_on_tag(&self, error: PlanError) -> PlanCommandError {
        match TagRefusal::from_plan_error(&error) {
            Some(refused) => {
                let (src, at) = self.locate_tag_place(&refused).unzip();
                PlanCommandError::Tagged(RefusedTagError {
                    src,
                    at,
                    help: refused
                        .near
                        .map(|near| format!("did you mean `{near}`?")),
                    error,
                })
            }
            None => PlanCommandError::Plan(error),
        }
    }

    /// The best place for the tag: the package's file, then the root's.
    fn locate_tag_place(&self, refused: &TagRefusal) -> Option<TagSpot> {
        let package = self.dirs.get(&refused.task.package)?;
        let own: &str = package.as_ref();
        let dirs = if own.is_empty() {
            vec![""]
        } else {
            vec![own, ""]
        };
        let found = dirs.into_iter().enumerate().flat_map(|(order, dir)| {
            self.find_literals_in_directory(dir, refused)
                .into_iter()
                .map(move |(fit, location)| ((fit, order), location))
        });
        found
            .min_by_key(|(rank, _)| *rank)
            .map(|(_, location)| location)
    }

    /// Where the tag sits in one directory's turbo.json, and how well.
    fn find_literals_in_directory(
        &self,
        dir: &str,
        refused: &TagRefusal,
    ) -> Vec<(TagLiteralRank, TagSpot)> {
        let read = FILES.iter().find_map(|name| {
            let relative = if dir.is_empty() {
                (*name).to_owned()
            } else {
                format!("{dir}/{name}")
            };
            let text = fs::read_to_string(self.workspace.join(&relative));
            Some((relative, text.ok()?))
        });
        let Some((file, text)) = read else {
            return Vec::new();
        };
        let source = NamedSource::new(file, Arc::<str>::from(text.as_str()));
        LiteralScan::scan_value_literals(&text)
            .iter()
            .filter(|literal| literal.quoted == refused.literal)
            .filter_map(|literal| {
                let fit = Self::rank_literal(literal, refused)?;
                Some((fit, (source.clone(), literal.at)))
            })
            .collect()
    }

    /// How well a literal sits among the keys of the task's definition.
    fn rank_literal(
        literal: &DocumentLiteral<'_>,
        refused: &TagRefusal,
    ) -> Option<TagLiteralRank> {
        let task = &refused.task;
        let bare = task.task.0.as_str();
        let full = task.to_string();
        match literal.keys.as_slice() {
            [LiteralKey::Tasks, LiteralKey::Other(name), LiteralKey::Tags]
                if *name == bare || *name == full =>
            {
                Some(TagLiteralRank::Task)
            }
            [.., LiteralKey::Tags] => Some(TagLiteralRank::Tags),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
