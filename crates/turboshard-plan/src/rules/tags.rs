//! The config's `tags` rules, which attach tags to tasks by name beside the
//! tags in `turbo.json`.

use std::collections::BTreeSet;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::no_strays::NoStrays;
use crate::rules::matcher::RuleMatcher;
use crate::tasks::input::{TaskKey, TaskList, TurboTask};
use crate::tasks::tag::TaskTag;

/// # Tag Rule
///
/// One entry of the config's `tags` rules. It adds tags to every task that its
/// matcher picks.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub struct TagRule {
    /// The tasks that the rule tags.
    #[serde(flatten)]
    pub matcher: RuleMatcher,
    /// The tags that the matched tasks receive. Empty adds none.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub add: Vec<TaskTag>,
    /// Rejects any other key, so a typo in the config is an error.
    #[serde(flatten, skip_serializing)]
    #[schemars(skip)]
    strays: NoStrays,
}

/// # Tag Rules
///
/// The config's `tags` rules, which are the only source of tags added to a task
/// beyond those in `turbo.json`.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{TagRules, TaskKey, TaskTag};
///
/// let rules: TagRules = serde_json::from_str(
///     r#"[{"task": "test", "add": ["needs:postgres"]}]"#,
/// ).unwrap();
/// let id: TaskKey = "web#test".parse().unwrap();
/// let added = rules.find_added_tags(&id, [].iter());
/// let added: Vec<_> = added.into_iter().collect();
/// assert_eq!(added, ["needs:postgres".parse::<TaskTag>().unwrap()]);
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct TagRules(
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))] pub Vec<TagRule>,
);

impl TagRules {
    /// # Added Tags
    ///
    /// Returns the tags that the rules add to a task that already holds `held`,
    /// without repeats.
    pub fn find_added_tags<'a>(
        &self,
        id: &TaskKey,
        held: impl Iterator<Item = &'a TaskTag>,
    ) -> BTreeSet<TaskTag> {
        let held: BTreeSet<&TaskTag> = held.collect();
        let picked = self
            .0
            .iter()
            .filter(|rule| rule.matcher.matches_tags(id, held.iter().copied()));
        picked
            .flat_map(|rule| &rule.add)
            .filter(|tag| !held.contains(tag))
            .cloned()
            .collect()
    }

    /// # Tag Tasks
    ///
    /// Returns the tasks, each with the tags that the rules add to its own.
    #[must_use]
    pub fn tag_tasks(&self, tasks: TaskList) -> TaskList {
        tasks.map_tasks(|id, task| {
            let added = self.find_added_tags(id, task.all_tags());
            TurboTask {
                tags: task.tags.into_iter().chain(added).collect(),
                ..task
            }
        })
    }
}

#[cfg(test)]
mod tags_tests;
