//! The search for the `turbo.json` position of a tag that the planner refused,
//! in the package or at the root.

mod refused;
mod tag_refusal;

pub use refused::RefusedTagError;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use itertools::Itertools;
use miette::{NamedSource, SourceSpan};
use turboshard_plan::{PackageName, PlanError, PlanRequest, ShardPlan};
use turboshard_turbo::{TaskTagLiteral, TurboJsonScope};

use self::tag_refusal::TagRefusal;
use super::phase_timer::PhaseTimer;

use crate::environment::ProcessEnvironment;

/// The `turbo.json` file names turbo reads, in the order it prefers them.
const FILES: [&str; 2] = ["turbo.json", "turbo.jsonc"];

/// The places where tags are written: the checkout and the directory of each
/// package.
pub(super) struct TagSites<'a> {
    /// The root directory of the checkout.
    workspace: &'a Path,
    /// The directory of each package, relative to the checkout root.
    dirs: &'a BTreeMap<PackageName, String>,
}

/// The `turbo.json` file that holds a tag literal, together with the literal's
/// span in it.
type TagSpot = (NamedSource<Arc<str>>, SourceSpan);

/// How well a tag literal fits the task definition that it should sit in; a
/// lower rank fits better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum TagLiteralRank {
    /// The literal is in the refused task's own `tags`.
    Task,
    /// The literal is in the `tags` of some other task.
    Tags,
}

impl<'a> TagSites<'a> {
    /// Creates the sites for a checkout at `workspace` with packages in `dirs`.
    pub(super) const fn new(
        workspace: &'a Path,
        dirs: &'a BTreeMap<PackageName, String>,
    ) -> Self {
        Self { workspace, dirs }
    }

    /// Plans `request`; when the planner refuses a tag, the error points at the
    /// tag's place in `turbo.json`.
    pub(super) fn plan_or_blame_tag(
        &self,
        request: &PlanRequest,
        environment: &ProcessEnvironment,
    ) -> eyre::Result<ShardPlan> {
        let planned = PhaseTimer::time_work("planned the shards", || {
            request.plan_shards()
        });
        planned.map_err(|error| {
            self.blame_error_on_tag(error)
                .map_or_else(eyre::Report::new, |refused| {
                    environment.draw_located(&refused)
                })
        })
    }

    /// Turns a plan error that refuses a tag into an error with the tag's
    /// place, or returns the error unchanged.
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

    /// Finds the best place for the tag, preferring the package's `turbo.json`
    /// over the root's.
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

    /// Finds the tag literals in one directory's `turbo.json` and ranks how
    /// well each fits.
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
                let scope = TurboJsonScope::from_directory(dir);
                Self::find_tag_spans(&text, scope, refused)
                    .map(|(fit, at)| (fit, (source.clone(), at)))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Finds the spans of the tag among the `tags` of the file's tasks, ranked
    /// by fit.
    fn find_tag_spans<'t>(
        text: &str,
        scope: TurboJsonScope,
        refused: &'t TagRefusal,
    ) -> impl Iterator<Item = (TagLiteralRank, SourceSpan)> + 't {
        let own = [refused.task.task.0.clone(), refused.task.to_string()];
        TaskTagLiteral::list_in_tasks(text, scope)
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
mod tag_sites_tests;
