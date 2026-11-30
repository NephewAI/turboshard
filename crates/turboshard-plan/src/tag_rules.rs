//! Tags the config attaches to tasks by name, beside the ones in turbo.json.

use std::collections::BTreeSet;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::matcher::{RuleError, RuleMatcher};
use crate::names::{PackageName, TaskName};
use crate::tag::TaskTag;
use crate::task::{TaskKey, TaskList, TurboTask};

/// Tags added to the tasks a matcher picks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
pub struct TagRule {
    /// Which tasks the rule tags.
    #[serde(flatten)]
    pub matcher: RuleMatcher,
    /// The tags they get.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub add: Vec<TaskTag>,
}

/// A tag rule as written: every matcher optional, to be checked.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct RawTagRule {
    /// The `id` matcher.
    id: Option<TaskKey>,
    /// The `task` matcher.
    task: Option<TaskName>,
    /// The `package` matcher.
    package: Option<PackageName>,
    /// The `tag` matcher.
    tag: Option<TaskTag>,
    /// The tags to add.
    add: Vec<TaskTag>,
}

impl TryFrom<RawTagRule> for TagRule {
    type Error = RuleError;

    fn try_from(raw: RawTagRule) -> Result<Self, Self::Error> {
        RuleMatcher::from_written(raw.id, raw.task, raw.package, raw.tag).map(
            |matcher| Self {
                matcher,
                add: raw.add,
            },
        )
    }
}

impl<'de> Deserialize<'de> for TagRule {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawTagRule::deserialize(de)?;
        Self::try_from(raw).map_err(serde::de::Error::custom)
    }
}

/// The config's `tags` rules, the one place a task's added tags come from.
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
    /// The tags the rules add to a task that already holds `held`.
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

    /// The tasks, each with the tags the rules add to its own.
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
mod tests;
