//! Task definitions as `turbo.json` writes them, and what the loaded graph
//! reads from them.

use rstest::rstest;
use turboshard_plan::{CachePolicy, ListingStatus, ScriptPresence};

use crate::graph::{GraphWalk, TaskGraph};
use crate::lib_tests::helpers::{SCRIPTLESS, WrittenWorkspace, commit_all};

/// The caching and script that the graph reads for the task `gen`.
type Read = (CachePolicy, ScriptPresence);

#[rstest]
#[case::cached(
    r#""cache":true"#,
    true,
    (CachePolicy::Cached, ScriptPresence::Present),
    &[],
    &[]
)]
#[case::uncached(
    r#""cache":false"#,
    true,
    (CachePolicy::Uncached, ScriptPresence::Present),
    &[],
    &[]
)]
#[case::package_script_missing(
    r#""cache":true"#,
    false,
    (CachePolicy::Cached, ScriptPresence::Absent),
    &[],
    &[]
)]
#[case::argv_replaces_a_missing_script(
    concat!(r#""cache":true,"#, r#""command":["echo","gen"]"#),
    false,
    (CachePolicy::Cached, ScriptPresence::Present),
    &[],
    &[]
)]
#[case::argv_beside_a_script(
    concat!(r#""cache":true,"#, r#""command":["echo","gen"]"#),
    true,
    (CachePolicy::Cached, ScriptPresence::Present),
    &[],
    &[]
)]
#[case::null_command_drops_the_script(
    r#""cache":true,"command":null"#,
    true,
    (CachePolicy::Cached, ScriptPresence::Absent),
    &[],
    &[]
)]
#[case::null_command_without_a_script(
    r#""cache":true,"command":null"#,
    false,
    (CachePolicy::Cached, ScriptPresence::Absent),
    &[],
    &[]
)]
#[case::tag(
    r#""cache":true,"tags":["plain"]"#,
    true,
    (CachePolicy::Cached, ScriptPresence::Present),
    &["plain"],
    &[]
)]
#[case::pass_through_variable(
    r#""cache":true,"passThroughEnv":["PASSED_VAR"]"#,
    true,
    (CachePolicy::Cached, ScriptPresence::Present),
    &[],
    &["PASSED_VAR"]
)]
#[case::everything_at_once(
    concat!(
        r#""cache":false,"command":["echo","gen"],"#,
        r#""tags":["plain"],"passThroughEnv":["PASSED_VAR"]"#
    ),
    false,
    (CachePolicy::Uncached, ScriptPresence::Present),
    &["plain"],
    &["PASSED_VAR"]
)]
#[tokio::test(flavor = "multi_thread")]
async fn the_graph_reads_caching_commands_and_listing_from_turbo_json(
    #[case] fields: &str,
    #[case] has_script: bool,
    #[case] read: Read,
    #[case] tags: &[&str],
    #[case] passed: &[&str],
) {
    let written = WrittenWorkspace::write_packages_with(&[SCRIPTLESS], "{}");
    let package = written.name_package(0);
    let flags = r#""futureFlags":{"experimentalTaskCommand":true}"#;
    let build = format!(r#""build":{{"dependsOn":["{package}#gen"]}}"#);
    let generated = format!(r#""{package}#gen":{{{fields}}}"#);
    let turbo_json = format!(r#"{{{flags},"tasks":{{{build},{generated}}}}}"#);
    tokio::fs::write(written.root_dir().join("turbo.json"), turbo_json)
        .await
        .unwrap();
    let gen_script = if has_script {
        r#","gen":"echo gen""#
    } else {
        ""
    };
    let scripts = format!(r#"{{"build":"echo build"{gen_script}}}"#);
    let manifest = format!(
        r#"{{"name":"{package}","version":"1.0.0","scripts":{scripts}}}"#
    );
    let package_json = written.root_dir().join("packages/p0/package.json");
    tokio::fs::write(package_json, manifest).await.unwrap();
    commit_all(&written.root_dir());
    let mut options = written.load_options(GraphWalk::Shared);
    options.tasks = vec![String::from("build")];
    let loaded = TaskGraph::load_graph(written.turbo_root(), options)
        .await
        .unwrap();
    let tasks = &loaded.graph.tasks;
    let build = tasks.find_task(&written.key_task(0, "build")).unwrap();
    let generated = tasks.find_task(&written.key_task(0, "gen")).unwrap();
    let directory = loaded.packages.dirs.get(&package.as_str().into());
    assert_eq!(directory.map(String::as_str), Some("packages/p0"));
    assert_eq!(build.listing, ListingStatus::Listed);
    assert_eq!(generated.listing, ListingStatus::Unlisted);
    assert_eq!((generated.cacheable, generated.script), read);
    let held: Vec<_> = generated.tags.iter().map(ToString::to_string).collect();
    assert_eq!(held, tags);
    let env: Vec<_> = generated
        .pass_through_env
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(env, passed);
}
