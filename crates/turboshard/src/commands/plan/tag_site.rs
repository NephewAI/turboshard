//! Finds a refused tag in a package's turbo.json, or the root's.

mod cursor;
mod literal;
mod refused;

use std::fs;
use std::path::Path;

use turboshard_plan::PlanError;

use self::literal::{Key, Literal, Literals};
use self::refused::Refused;
use super::error::{PlanFailure, TagProblem};
use crate::actions::protocol::SourcePath;
use crate::actions::protocol::SourcePlace;
use crate::turbo::graph::PackageDirs;

/// The turbo.json names turbo reads, in the order it prefers.
const FILES: [&str; 2] = ["turbo.json", "turbo.jsonc"];

/// Where tags are written: the checkout and where its packages live.
pub(super) struct TagSites<'a> {
    /// The checkout.
    workspace: &'a Path,
    /// The packages' directories.
    dirs: &'a PackageDirs,
}

/// How well a literal sits in the definition it should be in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    /// In the task's own `tags`.
    Task,
    /// In some other `tags` array.
    Tags,
}

impl<'a> TagSites<'a> {
    /// Sites in `workspace`, for packages in `dirs`.
    pub(super) const fn new(
        workspace: &'a Path,
        dirs: &'a PackageDirs,
    ) -> Self {
        Self { workspace, dirs }
    }

    /// The failure for `error`, with its tag's place when it refuses a tag.
    pub(super) fn blame(&self, error: PlanError) -> PlanFailure {
        match Refused::of(&error) {
            Some(refused) => PlanFailure::Tagged(TagProblem {
                at: self.locate(&refused),
                near: refused.near,
                error,
            }),
            None => PlanFailure::Plan(error),
        }
    }

    /// The best place for the tag: the package's file, then the root's.
    fn locate(&self, refused: &Refused) -> Option<SourcePlace> {
        let package = self.dirs.of(&refused.task.package)?;
        let own: &str = package.as_ref();
        let dirs = if own.is_empty() {
            vec![""]
        } else {
            vec![own, ""]
        };
        let found = dirs.into_iter().enumerate().flat_map(|(order, dir)| {
            self.in_directory(dir, refused)
                .into_iter()
                .map(move |(fit, location)| ((fit, order), location))
        });
        found
            .min_by_key(|(rank, _)| *rank)
            .map(|(_, location)| location)
    }

    /// Where the tag sits in one directory's turbo.json, and how well.
    fn in_directory(
        &self,
        dir: &str,
        refused: &Refused,
    ) -> Vec<(Fit, SourcePlace)> {
        let read = FILES.iter().find_map(|name| {
            let relative = if dir.is_empty() {
                (*name).to_owned()
            } else {
                format!("{dir}/{name}")
            };
            let text = fs::read_to_string(self.workspace.join(&relative));
            Some((SourcePath::from(relative), text.ok()?))
        });
        let Some((file, text)) = read else {
            return Vec::new();
        };
        Literals::of(&text)
            .iter()
            .filter(|literal| literal.quoted == refused.literal)
            .filter_map(|literal| {
                let fit = Self::fit(literal, refused)?;
                let location = SourcePlace {
                    file: file.clone(),
                    line: literal.spot.line,
                    column: literal.spot.column,
                };
                Some((fit, location))
            })
            .collect()
    }

    /// How well a literal sits among the keys of the task's definition.
    fn fit(literal: &Literal<'_>, refused: &Refused) -> Option<Fit> {
        let task = &refused.task;
        let bare = task.task.0.as_str();
        let full = task.to_string();
        match literal.keys.as_slice() {
            [Key::Tasks, Key::Other(name), Key::Tags]
                if *name == bare || *name == full =>
            {
                Some(Fit::Task)
            }
            [.., Key::Tags] => Some(Fit::Tags),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
