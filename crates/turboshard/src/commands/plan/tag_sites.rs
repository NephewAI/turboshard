//! Finds a refused tag in a package's turbo.json, or the root's.

mod refused;
mod tag_literal;
mod tag_refusal;

pub use refused::RefusedTagError;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use itertools::Itertools;
use miette::{NamedSource, SourceSpan};
use turboshard_plan::{PackageName, PlanError, PlanRequest, ShardPlan};

use self::tag_literal::TagLiteral;
use self::tag_refusal::TagRefusal;

use crate::environment::ProcessEnvironment;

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
    /// In some other task's `tags`.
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
        environment: &ProcessEnvironment,
    ) -> eyre::Result<ShardPlan> {
        let planned = tracing::debug_span!("plan_shards")
            .in_scope(|| request.plan_shards());
        planned.map_err(|error| {
            self.blame_error_on_tag(error)
                .map_or_else(eyre::Report::new, |refused| {
                    environment.draw_located(&refused)
                })
        })
    }

    /// The tag `error` refuses with its place, else the error as it was.
    fn blame_error_on_tag(
        &self,
        error: PlanError,
    ) -> Result<RefusedTagError, PlanError> {
        let Some(refused) = TagRefusal::from_plan_error(&error) else {
            return Err(error);
        };
        let (src, at) = self.locate_tag_place(&refused).unzip();
        Ok(RefusedTagError {
            src,
            at,
            help: refused.near.map(|near| format!("did you mean `{near}`?")),
            error,
        })
    }

    /// The best place for the tag: the package's file, then the root's.
    fn locate_tag_place(&self, refused: &TagRefusal) -> Option<TagSpot> {
        let package = self.dirs.get(&refused.task.package)?;
        let own: &str = package.as_ref();
        [own, ""]
            .into_iter()
            .unique()
            .enumerate()
            .flat_map(|(order, dir)| {
                self.find_literals_in_directory(dir, refused)
                    .into_iter()
                    .map(move |(fit, location)| ((fit, order), location))
            })
            .min_by_key(|(rank, _)| *rank)
            .map(|(_, location)| location)
    }

    /// Where the tag sits in one directory's turbo.json, and how well.
    fn find_literals_in_directory(
        &self,
        dir: &str,
        refused: &TagRefusal,
    ) -> Vec<(TagLiteralRank, TagSpot)> {
        FILES
            .iter()
            .find_map(|name| {
                let relative = Path::new(dir).join(name);
                let text = fs::read_to_string(self.workspace.join(&relative));
                Some((relative, text.ok()?))
            })
            .map(|(file, text)| {
                let name = file.display().to_string();
                let source = NamedSource::new(name, Arc::<str>::from(&*text));
                Self::find_tag_spans(&text, refused)
                    .map(|(fit, at)| (fit, (source.clone(), at)))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The spans of the tag among the `tags` of the file's tasks.
    fn find_tag_spans<'t>(
        text: &str,
        refused: &'t TagRefusal,
    ) -> impl Iterator<Item = (TagLiteralRank, SourceSpan)> + 't {
        let own = [refused.task.task.0.clone(), refused.task.to_string()];
        TagLiteral::list_in_tasks(text)
            .into_iter()
            .filter(|literal| literal.tag == refused.tag)
            .map(move |literal| {
                let own = own.contains(&literal.task);
                let fit = if own {
                    TagLiteralRank::Task
                } else {
                    TagLiteralRank::Tags
                };
                (fit, literal.at)
            })
    }
}

#[cfg(test)]
mod tests;
