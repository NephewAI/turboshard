//! Task definitions as turbo.json writes them, and what the graph reads.

mod kinds;
mod layout;

use crate::tests::support::Cases;
use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::{
    CachePolicy, ListingStatus, PackageName, ScriptPresence, TaskKey, TaskName,
};

use self::kinds::{Caching, Command, Defined};
use self::layout::Layout;
use crate::graph::{Graph, GraphWalk};
use crate::tests::support::{Block, Budget, Failure, Written};

/// How many workspaces the property writes.
static CASES: Budget = Budget::of(Cases::MANY);

/// The definition of the task `gen`, which `build` depends on.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct Definition {
    /// Whether it is cached.
    caching: Caching,
    /// Its command override.
    command: Command,
    /// Whether the package has a script by that name.
    defined: Defined,
}

impl Definition {
    /// The key of `task` in the case's one package.
    fn key(package: &str, task: &str) -> TaskKey {
        TaskKey {
            package: PackageName::from(package),
            task: TaskName::from(task),
        }
    }

    /// Loads the workspace and checks the fields the definition decides.
    async fn check(self) -> Result<(), Failure> {
        let written = Written::mock_only()?;
        let package = format!("d{}", written.case);
        Layout(&written.root()).write(self, &package)?;
        let mut options = written.options(GraphWalk::Shared);
        options.tasks = vec![String::from("build")];
        let loaded = Graph::load(written.turbo_root()?, options).await?;
        let tasks = &loaded.graph.tasks;
        let build = tasks.find_task(&Self::key(&package, "build"));
        let generated = tasks.find_task(&Self::key(&package, "gen"));
        let (Some(build), Some(generated)) = (build, generated) else {
            return Err(Failure::Command("a task is missing".to_owned()));
        };
        let directory = loaded
            .packages
            .package_dir(&Self::key(&package, "build").package);
        assert_eq!(directory.map(String::as_str), Some("packages/p"));
        assert_eq!(build.listing, ListingStatus::Listed);
        assert_eq!(generated.listing, ListingStatus::Unlisted);
        let cached = generated.cacheable == CachePolicy::Cached;
        assert_eq!(cached, self.caching == Caching::On);
        let scripted = self.command.scripted(self.defined);
        assert_eq!(generated.script == ScriptPresence::Present, scripted);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_graph_reads_caching_commands_and_listing_from_turbo_json() {
    check!().with_type::<Definition>().for_each(|definition| {
        if CASES.spend() {
            let outcome = Block::on(definition.check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}
