//! The capabilities a task asks by its tags, turbo.json's and the config's.

use std::collections::BTreeSet;

use turboshard_plan::{CapName, TagRules, TaskKey, TaskTag};

/// The `needs:` tags of a task: its own and its package's, then the rules'.
pub(super) fn read_tag_needs(
    rules: &TagRules,
    id: &TaskKey,
    own: impl IntoIterator<Item = String>,
    package: impl IntoIterator<Item = String>,
) -> BTreeSet<CapName> {
    let held: Vec<TaskTag> =
        own.into_iter().chain(package).map(TaskTag::from).collect();
    let added = rules.find_added_tags(id, held.iter());
    held.iter()
        .chain(&added)
        .filter_map(|tag| match tag {
            TaskTag::Needs(cap) => Some(cap.clone()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
