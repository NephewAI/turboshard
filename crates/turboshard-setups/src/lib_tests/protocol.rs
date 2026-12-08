//! This module checks that what a step writes to its file commands reads back
//! unchanged and that every process sees the whole environment.

use rstest::rstest;

use super::helpers::{SceneBuilder, TestRepo, pick_caps, pick_env_of};
use crate::{BaseEnv, SetupRecipe};

/// Writes each value to the output and env files, and reads each back through
/// an expression and through the environment.
const ROUND_TRIP: &str = concat!(
    "- id: gen\n  shell: bash\n  run: |\n",
    "    for i in 0 1 2; do\n",
    "      d=\"ghadelimiter_$(cat /proc/sys/kernel/random/uuid)\"\n",
    "      { echo \"v$i<<$d\"; cat \"value$i.txt\"; echo; echo \"$d\"; }",
    " >> \"$GITHUB_OUTPUT\"\n",
    "      { echo \"V$i<<$d\"; cat \"value$i.txt\"; echo; echo \"$d\"; }",
    " >> \"$GITHUB_ENV\"\n",
    "    done\n",
    "- shell: bash\n  env:\n",
    "    X0: \"${{ steps.gen.outputs.v0 }}\"\n    Y0: \"${{ env.V0 }}\"\n",
    "    X1: \"${{ steps.gen.outputs.v1 }}\"\n    Y1: \"${{ env.V1 }}\"\n",
    "    X2: \"${{ steps.gen.outputs.v2 }}\"\n    Y2: \"${{ env.V2 }}\"\n",
    "  run: |\n",
    "    for i in 0 1 2; do eval \"printf '%s' \\\"\\$X$i\\\" ",
    "> got$i.txt\"; eval \"printf '%s' \\\"\\$Y$i\\\" ",
    "> env$i.txt\"; done\n",
    "- shell: env CUSTOM_SHELL=yes bash {0}\n",
    "  run: printf %s \"$CUSTOM_SHELL\" > shell.txt\n"
);

#[rstest]
#[case::plain(["alpha", "beta", "gamma"])]
#[case::empty_and_blank(["", " ", "\t"])]
#[case::edge_spaces([" lead", "trail ", "  both  "])]
#[case::multiline(["one\ntwo", "a\n\nb", "x\ny\nz\n"])]
#[case::trailing_newlines(["a\n", "b\n\n", "\n"])]
#[case::crlf(["a\r\nb", "\r", "c\r\n"])]
#[case::unicode(["héllo", "\u{1F980}", "日本語"])]
#[case::next_line(["a\u{85}b", "\u{85}", "x"])]
#[case::vertical_tab_and_form_feed(["a\u{b}b", "\u{c}", "x"])]
#[case::control_characters(["\u{1}\u{7f}", "\u{1b}[0m", "x"])]
#[case::looks_like_syntax(["a=b", "k<<EOF", "::add-mask::x"])]
#[case::shell_metacharacters(["$HOME `id`", "'single' \"double\"", "a;b|c&d"])]
#[case::delimiters(["ghadelimiter_1", "ghadelimiter_", "<<ghadelimiter"])]
#[tokio::test(flavor = "multi_thread")]
async fn values_written_to_file_commands_read_back_unchanged(
    #[case] values: [&str; 3],
) {
    let repo = TestRepo::new().unwrap();
    for (n, value) in values.iter().enumerate() {
        repo.write_file(&format!("value{n}.txt"), value).unwrap();
    }
    let setup = SetupRecipe::from_steps_yaml("gen", ROUND_TRIP);
    let running = repo.start_setups(vec![setup], &["gen"]);
    let exports = running.wait_for(&pick_caps(&["gen"])).await.unwrap();
    assert_eq!(repo.read_file("shell.txt"), "yes");
    for (n, value) in values.iter().enumerate() {
        assert_eq!(&repo.read_file(&format!("got{n}.txt")), value);
        assert_eq!(&repo.read_file(&format!("env{n}.txt")), value);
        let exported = pick_env_of(&exports, &format!("V{n}"));
        assert_eq!(exported.as_deref(), Some(*value));
    }
}

#[rstest]
#[case::line_separator("a\u{2028}b")]
#[case::paragraph_separator("a\u{2029}b")]
#[tokio::test(flavor = "multi_thread")]
async fn a_unicode_separator_in_an_output_breaks_the_expression_helper(
    #[case] separator: &str,
) {
    let repo = TestRepo::new().unwrap();
    for n in 0..3 {
        repo.write_file(&format!("value{n}.txt"), separator)
            .unwrap();
    }
    let setup = SetupRecipe::from_steps_yaml("gen", ROUND_TRIP);
    let running = repo.start_setups(vec![setup], &["gen"]);
    let failed = running.wait_for(&pick_caps(&["gen"])).await.unwrap_err();
    assert!(failed.reason.contains("Unterminated string in JSON"));
}

/// Parses the dump of an environment into entries.
fn parse_env_dump(dump: &str) -> BaseEnv {
    dump.split('\0')
        .filter_map(|entry| entry.split_once('='))
        .map(|(k, v)| (String::from(k), String::from(v)))
        .collect()
}

#[rstest]
#[case::runtime_token("secret-token", "o/r", &[])]
#[case::empty_values("", "", &[("T_EMPTY", "")])]
#[case::unicode("t\u{f6}ken", "\u{1F980}/r", &[("T_NAME", "v\u{e4}lue")])]
#[case::multiline_value("a\nb", "o/r", &[("T_MULTI", "one\ntwo\n")])]
#[case::equals_in_value("a=b", "o/r=x", &[("T_EQ", "k=v=w")])]
#[case::many_variables("t", "o/r", &[("T_A", "1"), ("T_B", "2"), ("T_C", "")])]
#[tokio::test(flavor = "multi_thread")]
async fn a_node_action_and_a_run_step_see_the_whole_environment_unchanged(
    #[case] token: &str,
    #[case] repository: &str,
    #[case] more: &[(&str, &str)],
) {
    let repo = TestRepo::new().unwrap();
    repo.write_file(
        ".github/actions/dump/action.yml",
        "name: dump\nruns:\n  using: node24\n  main: main.js\n",
    )
    .unwrap();
    repo.write_file(
        ".github/actions/dump/main.js",
        concat!(
            "const env = Object.entries(process.env)",
            ".map(([k, v]) => `${k}=${v}`).join('\\0');\n",
            "require('fs').writeFileSync('node.dump', env);\n"
        ),
    )
    .unwrap();
    let given = [
        ("ACTIONS_RUNTIME_TOKEN", token),
        ("GITHUB_REPOSITORY", repository),
    ];
    let env: BaseEnv = more
        .iter()
        .chain(&given)
        .map(|(k, v)| (String::from(*k), String::from(*v)))
        .collect();
    let setups = vec![
        SetupRecipe::from_steps_yaml(
            "run",
            "- shell: bash\n  run: env -0 > run.dump\n",
        ),
        SetupRecipe::from_local_action("node", ".github/actions/dump", &[])
            .unwrap(),
    ];
    let scene = SceneBuilder::from_repo(&repo).with_env(env.clone());
    let contexts = scene.build_contexts().unwrap();
    let running = repo.start_setups_with(setups, &["run", "node"], contexts);
    running
        .wait_for(&pick_caps(&["run", "node"]))
        .await
        .unwrap();
    for dump in ["run.dump", "node.dump"] {
        let seen = parse_env_dump(&repo.read_file(dump));
        for (k, v) in &env.0 {
            assert_eq!(seen.0.get(k), Some(v), "{dump}: {k}");
        }
    }
}
