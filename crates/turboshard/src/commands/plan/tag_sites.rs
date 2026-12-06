//! Finds a refused tag in a package's turbo.json, or the root's.

mod tag_refusal;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use itertools::Itertools;
use jsonc_parser::ast::Value;
use jsonc_parser::{CollectOptions, ParseOptions, parse_to_ast};
use miette::{NamedSource, SourceSpan};
use turboshard_plan::{PackageName, PlanError, PlanRequest, ShardPlan};

use self::tag_refusal::TagRefusal;
use super::command_error::{PlanCommandError, RefusedTagError};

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
        text: &'t str,
        refused: &'t TagRefusal,
    ) -> impl Iterator<Item = (TagLiteralRank, SourceSpan)> + 't {
        let own = [refused.task.task.0.clone(), refused.task.to_string()];
        let (collect, parse) = (CollectOptions::default(), ParseOptions::default());
        parse_to_ast(text, &collect, &parse)
            .ok()
            .and_then(|parsed| parsed.value)
            .and_then(|root| match root {
                Value::Object(root) => root.get_object("tasks").cloned(),
                _ => None,
            })
            .into_iter()
            .flat_map(|tasks| tasks.properties)
            .filter_map(move |task| {
                let fit = if own.iter().any(|name| name == task.name.as_str())
                {
                    TagLiteralRank::Task
                } else {
                    TagLiteralRank::Tags
                };
                let tags = task.value.as_object()?.get_array("tags")?.clone();
                Some((fit, tags.elements))
            })
            .flat_map(|(fit, tags)| {
                tags.into_iter().map(move |tag| (fit, tag))
            })
            .filter_map(|(fit, tag)| {
                let literal = tag.as_string_lit()?;
                let range = &literal.range;
                (literal.value == refused.tag)
                    .then(|| (fit, SourceSpan::from(range.start..range.end)))
            })
    }
}

#[cfg(test)]
mod tests;
