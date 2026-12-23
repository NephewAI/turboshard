//! Scenarios that load fixture workspaces and run shards in clones of them:
//! walks, the cache, forced runs and persistent builds.

use std::sync::Arc;

use rstest::rstest;
use turboshard_plan::{CacheForce, EnvVar, Rendered, TaskKey};

use self::helpers::{
    GitClone, NoSetups, PASSING, PackageSpec, SCRIPTLESS, WrittenWorkspace,
    build_chain, build_fan_in, build_hashed_entry, build_quiet_signals,
    commit_all, run_quietly,
};
use crate::cache::CacheLookup;
use crate::graph::GraphWalk;
use crate::shard::{ShardExit, ShardOptions};

mod batching;
mod before_tasks;
mod first_failure;
mod hash_causes;
pub(crate) mod helpers;
mod judged_runs;
mod pooling;
mod shard_outcomes;
mod sparse_checkout;
mod task_memory;
mod trace_runs;

/// A `turbo.json` whose `build` task never ends.
const PERSISTENT_BUILDS: &str = r#"{
  "tasks": {
    "build": { "persistent": true, "cache": false },
    "test": { "inputs": ["src/**", "package.json"], "outputs": ["out/**"] }
  }
}
"#;

/// Reads what a clone's run of `task` left in its package's `out` file.
fn read_task_output(clone: &GitClone, task: &TaskKey) -> Option<String> {
    let name = task.package.to_string();
    let package = name.rsplit('-').next().unwrap();
    let file = format!("packages/{package}/out/{}.txt", task.task);
    std::fs::read_to_string(clone.root_path().join(file)).ok()
}

#[rstest]
#[case::single(vec![PASSING])]
#[case::chain(build_chain())]
#[case::fan_in(build_fan_in())]
#[case::tagged(
    vec![PASSING.with_tags(&["plain"]), PASSING.with_tags(&["needs:first"])]
)]
#[case::partly_scripted(vec![SCRIPTLESS, PASSING.with_dependencies(&[0])])]
#[case::no_scripts(vec![SCRIPTLESS])]
#[tokio::test(flavor = "multi_thread")]
async fn the_stock_and_shared_walks_give_the_same_hashes(
    #[case] packages: Vec<PackageSpec>,
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let root = written.root_dir();
    let shared = written.load_graph(&root, GraphWalk::Shared).await.unwrap();
    let stock = written.load_graph(&root, GraphWalk::Stock).await.unwrap();
    assert_eq!(shared.graph, stock.graph);
    let hashes: Vec<_> = shared.graph.task_hashes().collect();
    let scripted = shared.graph.collect_scripted_hashes();
    assert!(scripted.iter().all(|hash| hashes.contains(&hash)));
}

#[rstest]
#[case::single(vec![PASSING])]
#[case::chain(build_chain())]
#[case::fan_in(build_fan_in())]
#[tokio::test(flavor = "multi_thread")]
async fn shards_in_clones_make_the_next_load_hit_every_scripted_task(
    #[case] packages: Vec<PackageSpec>,
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let loaded = written.load_shared_graph().await;
    let hashes = loaded.graph.task_hashes().cloned().collect::<Vec<_>>();
    let before = loaded.cache.lookup_hashes(&hashes).await;
    assert!(before.values().all(|lookup| *lookup == CacheLookup::Miss));
    for entry in written.plan_package_entries(&loaded.graph) {
        let signals = build_quiet_signals();
        let ran = written.run_in_clone(&entry, &signals).await.unwrap();
        assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
    }
    let fresh = GitClone::clone_repository(&written.root_dir());
    let again = written
        .load_graph(&fresh.root_path(), GraphWalk::Shared)
        .await
        .unwrap();
    let scripted = loaded.graph.collect_scripted_hashes();
    let after = again.cache.lookup_hashes(&scripted).await;
    assert!(after.values().all(|l| matches!(l, CacheLookup::Hit(_))));
}

#[rstest]
#[case::replayed_single(vec![PASSING], CacheForce::Off)]
#[case::forced_single(vec![PASSING], CacheForce::On)]
#[case::replayed_chain(build_chain(), CacheForce::Off)]
#[case::forced_chain(build_chain(), CacheForce::On)]
#[case::replayed_without_tasks(vec![SCRIPTLESS], CacheForce::Off)]
#[tokio::test(flavor = "multi_thread")]
async fn a_forced_shard_reruns_what_an_unforced_one_replays_from_the_cache(
    #[case] packages: Vec<PackageSpec>,
    #[case] force: CacheForce,
) {
    let written = WrittenWorkspace::write_packages(&packages);
    let (_, entry) = written.plan_all_tasks().await;
    let first = GitClone::clone_repository(&written.root_dir());
    let second = GitClone::clone_repository(&written.root_dir());
    let forcing = ShardOptions {
        force,
        ..written.shard_options()
    };
    let runs = [(&first, written.shard_options()), (&second, forcing)];
    for (clone, options) in runs {
        let setups = Arc::new(NoSetups);
        run_quietly(clone.turbo_root(), &entry, setups, options)
            .await
            .unwrap();
    }
    let replayed = written.list_tasks().iter().all(|key| {
        read_task_output(&first, key) == read_task_output(&second, key)
    });
    assert_eq!(replayed, force == CacheForce::Off);
}

#[rstest]
#[case::at_the_default_concurrency(10)]
#[case::above_the_default_concurrency(11)]
#[tokio::test(flavor = "multi_thread")]
async fn a_load_runs_nothing_so_persistent_tasks_never_exceed_the_concurrency(
    #[case] count: usize,
) {
    let packages = vec![PASSING; count];
    let written =
        WrittenWorkspace::write_packages_with(&packages, PERSISTENT_BUILDS);
    let root = written.root_dir();
    written.load_graph(&root, GraphWalk::Shared).await.unwrap();
}

/// A `turbo.json` whose `build` lets `LEVEL` and `MODE` through to the task.
const PASSING_ENV: &str = r#"{
  "tasks": {
    "build": {
      "inputs": ["src/**", "package.json"],
      "outputs": ["out/**"],
      "passThroughEnv": ["LEVEL", "MODE"]
    },
    "test": { "inputs": ["src/**", "package.json"] }
  }
}
"#;

#[rstest]
#[case::task_overlay(Some("strict"), None, "strict-unset")]
#[case::shard_env(None, Some("ci"), "unset-ci")]
#[case::both(Some("strict"), Some("ci"), "strict-ci")]
#[case::neither(None, None, "unset-unset")]
#[tokio::test(flavor = "multi_thread")]
async fn a_shard_gives_its_tasks_the_env_that_the_matrix_entry_holds(
    #[case] task_level: Option<&str>,
    #[case] shard_mode: Option<&str>,
    #[case] printed: &str,
) {
    let written =
        WrittenWorkspace::write_packages_with(&[PASSING], PASSING_ENV);
    let manifest = format!(
        concat!(
            r#"{{"name":"{}","version":"1.0.0","scripts":{{"build":"#,
            r#""mkdir -p out && echo ${{LEVEL:-unset}}-${{MODE:-unset}} "#,
            r#"> out/build.txt"}}}}"#,
        ),
        written.name_package(0),
    );
    let package = written.root_dir().join("packages/p0/package.json");
    tokio::fs::write(package, manifest).await.unwrap();
    commit_all(&written.root_dir());
    let loaded = written.load_shared_graph().await;
    let key = written.key_task(0, "build");
    let mut entry =
        build_hashed_entry(&loaded.graph, std::slice::from_ref(&key), 1);
    if let Some(level) = task_level {
        entry.tasks[0]
            .env
            .insert(EnvVar::from("LEVEL"), Rendered::from(level));
    }
    if let Some(mode) = shard_mode {
        entry.env.insert(EnvVar::from("MODE"), Rendered::from(mode));
    }
    let clone = GitClone::clone_repository(&written.root_dir());
    let setups = Arc::new(NoSetups);
    run_quietly(clone.turbo_root(), &entry, setups, written.shard_options())
        .await
        .unwrap();
    let output = read_task_output(&clone, &key).unwrap();
    assert_eq!(output.trim(), printed);
}
