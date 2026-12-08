//! Task definitions as `turbo.json` writes them, and what the loaded graph
//! reads from them.

mod helpers;

use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::{
    CachePolicy, EnvVar, ListingStatus, PackageName, ScriptPresence, TaskKey,
    TaskName, TaskTag,
};

use self::helpers::kinds::{
    CachingChoice, CommandChoice, DefinedChoice, PassChoice, TagChoice,
};
use self::helpers::layout::DefinitionLayout;
use crate::graph::{GraphWalk, TaskGraph};
use crate::lib_tests::helpers::workspace_runs::{
    TestFailure, WrittenWorkspace, block_on_case,
};

/// The definition of the task `gen`, which the task `build` depends on.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct TaskDefinitionCase {
    /// Whether the task's outputs are cached.
    caching: CachingChoice,
    /// The task's `command` override in `turbo.json`.
    command: CommandChoice,
    /// Whether the package has a script by that name.
    defined: DefinedChoice,
    /// Whether the task lists a tag of its own.
    tags: TagChoice,
    /// Whether the task passes an environment variable through.
    pass: PassChoice,
}

impl TaskDefinitionCase {
    /// Returns the key of `task` in the case's one package.
    fn definition_key(package: &str, task: &str) -> TaskKey {
        TaskKey {
            package: PackageName::from(package),
            task: TaskName::from(task),
        }
    }

    /// Returns the tags that the definition lists.
    fn expected_tags(self) -> Vec<TaskTag> {
        let tagged = self.tags == TagChoice::Present;
        let tag = tagged.then(|| TaskTag::from(String::from("plain")));
        tag.into_iter().collect()
    }

    /// Returns the variables that the definition passes through.
    fn expected_passed(self) -> Vec<EnvVar> {
        let passed = self.pass == PassChoice::Present;
        let name = passed.then(|| EnvVar::from(String::from("PASSED_VAR")));
        name.into_iter().collect()
    }

    /// Loads the workspace and checks the graph fields that the definition
    /// decides.
    async fn check_definitions(self) -> Result<(), TestFailure> {
        let written = WrittenWorkspace::create_empty()?;
        let package = format!("d{}", written.case);
        DefinitionLayout(&written.root_dir())
            .write_definition_files(self, &package)?;
        let mut options = written.load_options(GraphWalk::Shared);
        options.tasks = vec![String::from("build")];
        let loaded =
            TaskGraph::load_graph(written.turbo_root()?, options).await?;
        let tasks = &loaded.graph.tasks;
        let build = tasks.find_task(&Self::definition_key(&package, "build"));
        let generated = tasks.find_task(&Self::definition_key(&package, "gen"));
        let (Some(build), Some(generated)) = (build, generated) else {
            return Err(TestFailure::Command("a task is missing".to_owned()));
        };
        let directory = loaded
            .packages
            .get(&Self::definition_key(&package, "build").package);
        assert_eq!(directory.map(String::as_str), Some("packages/p0"));
        assert_eq!(build.listing, ListingStatus::Listed);
        assert_eq!(generated.listing, ListingStatus::Unlisted);
        let cached = generated.cacheable == CachePolicy::Cached;
        assert_eq!(cached, self.caching == CachingChoice::On);
        let scripted = self.command.is_scripted_with(self.defined);
        assert_eq!(generated.script == ScriptPresence::Present, scripted);
        assert_eq!(generated.tags, self.expected_tags());
        assert_eq!(generated.pass_through_env, self.expected_passed());
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_graph_reads_caching_commands_and_listing_from_turbo_json() {
    check!()
        .with_type::<TaskDefinitionCase>()
        .with_iterations(24)
        .for_each(|definition| {
            let outcome = block_on_case(definition.check_definitions());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}
