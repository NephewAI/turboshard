//! Reads the capabilities a task asks for through its tags, from turbo.json and
//! from the config's tag rules.

use std::collections::BTreeSet;

use turboshard_plan::{CapName, TagRules, TaskKey, TaskTag};

/// Collects the `needs:` tags of a task from its own tags, its package's tags
/// and then the tag rules.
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
mod tag_needs_tests;
