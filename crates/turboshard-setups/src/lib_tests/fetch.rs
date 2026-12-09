//! This module checks that remote actions are fetched once from the in-memory
//! archives and then reused, and that one that cannot be had says why.

use std::sync::Arc;

use rstest::rstest;

use super::helpers::archives::ServedArchives;
use super::helpers::archives::build_zipball;
use super::helpers::{SceneBuilder, TestRepo, pick_caps};
use crate::{ConditionStatus, RepoZipball, SetupContexts, SetupRecipe};

/// How a case turns the archives and the repository into contexts.
type Contexts = fn(&TestRepo, &Arc<ServedArchives>) -> SetupContexts;

const OUTER: &str = "o/outer";
const INNER: &str = "o/inner";
const OUTER_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const INNER_SHA: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const UNSERVED_SHA: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// A composite action with an output, whose last step is a nested remote one.
const COMPOSITE: &str = concat!(
    "name: o\ninputs:\n  who:\n    default: nobody\noutputs:\n",
    "  said:\n    value: ${{ steps.say.outputs.r }}\n",
    "  silent:\n    description: no value\n",
    "runs:\n  using: composite\n  steps:\n",
    "    - id: say\n      shell: bash\n      working-directory: sub\n",
    "      run: echo \"r=$(cat mark.txt)-${{ inputs.who }}\" ",
    ">> \"$GITHUB_OUTPUT\"\n",
    "    - uses: o/inner/node@bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n",
    "      with:\n        who: ${{ steps.say.outputs.r }}\n",
    "    - shell: bash\n",
    "      run: echo \"REMOTE outer ${{ steps.say.outputs.r }} ",
    "$GITHUB_ACTION $GITHUB_ACTION_REPOSITORY@$GITHUB_ACTION_REF ",
    "ctx=${{ github.action_repository }}@${{ github.action_ref }}\"\n"
);

/// A node action with hooks that say where they run.
const INNER_ACTION: &str = concat!(
    "name: i\ninputs:\n  who:\n    default: nobody\nruns:\n",
    "  using: node24\n  pre: pre.js\n  pre-if: true\n  main: main.js\n",
    "  post: post.js\n  post-if: true\n"
);

fn say_script(phase: &str) -> String {
    format!(
        concat!(
            "const e = process.env;\n",
            "console.log('REMOTE inner {phase} ' + e.INPUT_WHO + ' ' + ",
            "e.GITHUB_ACTION + ' ' + e.GITHUB_ACTION_REPOSITORY + '@' + ",
            "e.GITHUB_ACTION_REF + ' ' + ",
            "e.GITHUB_ACTION_PATH.split('/').pop());\n"
        ),
        phase = phase
    )
}

fn zip_of_action(yaml: &str) -> RepoZipball {
    let files: [(&str, &str); 3] = [
        ("README", ""),
        ("act/action.yml", yaml),
        ("act/sub/keep", ""),
    ];
    build_zipball(&files)
}

fn serve(outer: Option<RepoZipball>, at: &str) -> Arc<ServedArchives> {
    let [pre, main, post] = ["pre", "main", "post"].map(say_script);
    let node: [(&str, &str); 4] = [
        ("node/action.yml", INNER_ACTION),
        ("node/pre.js", &pre),
        ("node/main.js", &main),
        ("node/post.js", &post),
    ];
    let inner = build_zipball(&node);
    let served =
        ServedArchives::default().with_zipball(INNER, INNER_SHA, inner.0);
    Arc::new(match outer {
        Some(zip) => served.with_zipball(OUTER, at, zip.0),
        None => served,
    })
}

fn zipballs_and_cache(
    repo: &TestRepo,
    served: &Arc<ServedArchives>,
) -> SetupContexts {
    let scene = SceneBuilder::from_repo(repo);
    scene
        .build_contexts()
        .unwrap()
        .with_zipballs(served.clone())
}

fn zipballs_without_cache(
    repo: &TestRepo,
    served: &Arc<ServedArchives>,
) -> SetupContexts {
    let scene =
        SceneBuilder::from_repo(repo).with_runner("Linux", "X64", false);
    scene
        .build_contexts()
        .unwrap()
        .with_zipballs(served.clone())
}

fn cache_without_zipballs(
    repo: &TestRepo,
    _: &Arc<ServedArchives>,
) -> SetupContexts {
    SceneBuilder::from_repo(repo).build_contexts().unwrap()
}

/// Runs the remote action `o/outer/act` twice over one tool cache.
async fn run_remote_twice(
    repo: &TestRepo,
    served: &Arc<ServedArchives>,
    contexts: Contexts,
) -> Vec<Option<String>> {
    let mut reasons = Vec::new();
    for _ in 0..2 {
        let contexts = contexts(repo, served);
        let uses = format!("{OUTER}/act@{OUTER_SHA}");
        let report = concat!(
            "- shell: bash\n",
            "  run: echo \"REMOTE report ${{ steps.tool.outputs.said }}\"\n"
        );
        let setups = vec![
            SetupRecipe::from_remote_action("tool", &uses, &[("who", "w")])
                .unwrap(),
            SetupRecipe::from_steps_yaml("report", report),
        ];
        let running =
            TestRepo::start_setups_with(setups, &["report"], contexts);
        let waited = running.wait_for(&pick_caps(&["report"])).await;
        running.finish_posts(ConditionStatus::Success).await;
        reasons.push(waited.err().map(|failed| failed.reason));
    }
    reasons
}

#[tokio::test(flavor = "multi_thread")]
async fn a_composite_remote_action_runs_its_nested_remote_action_once() {
    let repo = TestRepo::new().unwrap();
    repo.write_file("sub/mark.txt", "m").unwrap();
    let served = serve(Some(zip_of_action(COMPOSITE)), OUTER_SHA);
    let reasons = run_remote_twice(&repo, &served, zipballs_and_cache).await;
    assert_eq!(reasons, [None, None]);
    let mut lines = repo.printed_lines("REMOTE ");
    lines.sort();
    lines.dedup();
    insta::assert_snapshot!("remote_composite_lines", lines.join("\n"));
    assert_eq!(served.fetch_count(OUTER, OUTER_SHA), 1);
    assert_eq!(served.fetch_count(INNER, INNER_SHA), 1);
}

#[rstest]
#[case::docker(
    "name: x\nruns:\n  using: docker\n  image: x\n",
    zipballs_and_cache,
    "is a Docker action",
    1
)]
#[case::python(
    "name: x\nruns:\n  using: python\n  main: x\n",
    zipballs_and_cache,
    "'using: python' is not supported",
    1
)]
#[case::escaping(
    "name: x\nruns:\n  using: composite\n  steps:\n    - uses: o/r/../out@v1\n",
    zipballs_and_cache,
    "leaves the repository",
    1
)]
#[case::climbing_local(
    "name: x\nruns:\n  using: composite\n  steps:\n    - uses: ./../out\n",
    zipballs_and_cache,
    "has no action.yml",
    1
)]
#[case::garbled("runs: [", zipballs_and_cache, "isn't a valid action", 1)]
#[case::no_metadata("", zipballs_and_cache, "has no action.yml", 1)]
#[case::no_client(COMPOSITE, cache_without_zipballs, "has no GitHub client", 0)]
#[case::no_tool_cache(
    COMPOSITE,
    zipballs_without_cache,
    "RUNNER_TOOL_CACHE",
    0
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_remote_action_that_cannot_be_had_says_why(
    #[case] action: &str,
    #[case] contexts: Contexts,
    #[case] failure: &str,
    #[case] fetches: usize,
) {
    let repo = TestRepo::new().unwrap();
    let zip = if action.is_empty() {
        build_zipball(&[("README", "")])
    } else {
        zip_of_action(action)
    };
    let served = serve(Some(zip), OUTER_SHA);
    let reasons = run_remote_twice(&repo, &served, contexts).await;
    for reason in reasons {
        assert!(reason.is_some_and(|said| said.contains(failure)));
    }
    assert!(repo.printed_lines("REMOTE ").is_empty());
    assert_eq!(served.fetch_count(OUTER, OUTER_SHA), fetches);
    assert_eq!(served.fetch_count(INNER, INNER_SHA), 0);
}

#[rstest]
#[case::not_found(None, UNSERVED_SHA, "couldn't download", 0)]
#[case::not_a_zip(
    Some(RepoZipball(bytes::Bytes::from_static(b"not a zip"))),
    OUTER_SHA,
    "couldn't unpack",
    2
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_remote_archive_that_cannot_be_fetched_or_unpacked_says_why(
    #[case] body: Option<RepoZipball>,
    #[case] at: &str,
    #[case] failure: &str,
    #[case] fetches: usize,
) {
    let repo = TestRepo::new().unwrap();
    let served = serve(body, at);
    let reasons = run_remote_twice(&repo, &served, zipballs_and_cache).await;
    for reason in reasons {
        assert!(reason.is_some_and(|said| said.contains(failure)));
    }
    assert_eq!(served.fetch_count(OUTER, at), fetches);
}
