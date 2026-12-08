//! This module checks that the static checks reject exactly the bad setups and
//! say what is wrong with each.

use rstest::rstest;

use super::helpers::TestRepo;
use crate::{SetupPlan, SetupRecipe};

/// Builds the setups of a case from the step YAML of its setup `bad`.
type Arrange = fn(&str) -> Vec<SetupRecipe>;

const GOOD_STEP: &str = "- id: good1\n  shell: bash\n  run: true\n";

const GOOD_ACTION: &str = concat!(
    "name: good\ninputs:\n  x:\n    default: ${{ github.sha }}\n",
    "runs:\n  using: composite\n  steps:\n    - shell: bash\n",
    "      run: echo ${{ inputs.x }}\n",
    "    - uses: actions/cache@v4\n"
);

const RUNTIME_ACTIONS: [(&str, &str); 3] = [
    ("dockerized", "docker\n  image: Dockerfile"),
    ("python", "python\n  main: x.py"),
    ("old", "node16\n  main: x.js"),
];

fn good_setup() -> SetupRecipe {
    SetupRecipe::from_steps_yaml("good", GOOD_STEP)
}

fn bad_setup(yaml: &str) -> SetupRecipe {
    SetupRecipe::from_steps_yaml("bad", yaml)
}

fn alongside_good(yaml: &str) -> Vec<SetupRecipe> {
    vec![good_setup(), bad_setup(yaml)]
}

fn after_a_setup_that_is_missing(yaml: &str) -> Vec<SetupRecipe> {
    vec![good_setup(), bad_setup(yaml).with_waits_after(&["ghost"])]
}

fn in_a_cycle_with_good(yaml: &str) -> Vec<SetupRecipe> {
    vec![
        good_setup().with_waits_after(&["bad"]),
        bad_setup(yaml).with_waits_after(&["good"]),
    ]
}

fn with_the_capability_of_good(yaml: &str) -> Vec<SetupRecipe> {
    vec![good_setup(), SetupRecipe::from_steps_yaml("good", yaml)]
}

fn written_repo() -> TestRepo {
    let repo = TestRepo::new().unwrap();
    repo.write_file(".github/actions/good/action.yml", GOOD_ACTION)
        .unwrap();
    for (dir, using) in RUNTIME_ACTIONS {
        let yaml = format!("name: x\nruns:\n  using: {using}\n");
        let path = format!(".github/actions/{dir}/action.yml");
        repo.write_file(&path, &yaml).unwrap();
    }
    repo
}

const VALID_STEPS: &str = concat!(
    "- id: s1\n  shell: bash\n",
    "  if: success() && matrix.name != 'x'\n",
    "  run: echo ${{ github.sha }} ${{ env.X }} ",
    "${{ steps.good1.outputs.x }}\n",
    "- uses: $/.github/actions/good\n",
    "- uses: $/.github/actions/good\n",
    "- uses: actions/cache@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n"
);

#[test]
fn a_valid_setup_passes_the_checks() {
    let repo = written_repo();
    let setups = alongside_good(VALID_STEPS);
    SetupPlan::check_setups(setups, &repo.work_dir()).unwrap();
}

#[rstest]
#[case::bad_syntax("bad_syntax", "- run: echo ${{ 1 + }}\n", alongside_good)]
#[case::unclosed("unclosed", "- run: echo ${{ github.sha\n", alongside_good)]
#[case::secrets(
    "secrets",
    "- run: echo ${{ secrets.TOKEN }}\n",
    alongside_good
)]
#[case::vars("vars", "- run: echo ${{ vars.X }}\n", alongside_good)]
#[case::needs(
    "needs",
    "- run: echo ${{ needs.a.outputs.b }}\n",
    alongside_good
)]
#[case::inputs_outside_an_action(
    "inputs",
    "- run: echo ${{ inputs.x }}\n",
    alongside_good
)]
#[case::unknown_step_read(
    "unknown_read",
    "- run: echo ${{ steps.ghost.outputs.x }}\n",
    alongside_good
)]
#[case::duplicate_step_id("duplicate_id", GOOD_STEP, alongside_good)]
#[case::missing_action(
    "missing_action",
    "- uses: $/.github/actions/nope\n",
    alongside_good
)]
#[case::docker_action(
    "docker_action",
    "- uses: $/.github/actions/dockerized\n",
    alongside_good
)]
#[case::python_action(
    "python_action",
    "- uses: $/.github/actions/python\n",
    alongside_good
)]
#[case::old_node("old_node", "- uses: $/.github/actions/old\n", alongside_good)]
#[case::unpinned_remote(
    "unpinned_remote",
    "- uses: actions/cache@v4\n",
    alongside_good
)]
#[case::docker_image(
    "docker_image",
    "- uses: docker://alpine:3\n",
    alongside_good
)]
#[case::foreign_step("foreign", "- wait:\n    - good1\n", alongside_good)]
#[case::env_expression(
    "env_expression",
    "- shell: bash\n  run: true\n  env: ${{ fromJSON('{}') }}\n",
    alongside_good
)]
#[case::secret_condition(
    "secret_condition",
    "- if: secrets.TOKEN\n  shell: bash\n  run: true\n",
    alongside_good
)]
#[case::several_problems(
    "several",
    concat!(
        "- shell: bash\n  run: echo ${{ secrets.A }}\n",
        "- shell: bash\n  run: echo ${{ vars.B }}\n"
    ),
    alongside_good
)]
#[case::unknown_after(
    "unknown_after",
    "- run: \"true\"\n",
    after_a_setup_that_is_missing
)]
#[case::setup_cycle("setup_cycle", "- run: \"true\"\n", in_a_cycle_with_good)]
#[case::duplicate_capability(
    "duplicate_capability",
    "- run: \"true\"\n",
    with_the_capability_of_good
)]
fn the_checks_reject_a_defect_and_name_the_setup(
    #[case] name: &str,
    #[case] bad_steps: &str,
    #[case] arrange: Arrange,
) {
    let repo = written_repo();
    let errors = SetupPlan::check_setups(arrange(bad_steps), &repo.work_dir())
        .unwrap_err();
    let lines: Vec<String> = errors.0.iter().map(ToString::to_string).collect();
    assert_eq!(errors.to_string(), lines.join("\n"));
    let work = repo.work_dir().display().to_string();
    insta::assert_snapshot!(name, errors.to_string().replace(&work, "<work>"));
}

#[rstest]
#[case::duplicate_post_id("x", true)]
#[case::other_post_id("y", false)]
fn a_post_step_id_is_checked_like_a_step_id(
    #[case] post_id: &str,
    #[case] rejected: bool,
) {
    let repo = TestRepo::new().unwrap();
    let post = format!("- id: {post_id}\n  run: \"true\"\n");
    let setup = SetupRecipe::from_steps_yaml("a", "- id: x\n  run: \"true\"\n")
        .with_post_yaml(&post);
    let checked = SetupPlan::check_setups(vec![setup], &repo.work_dir());
    assert_eq!(checked.is_err(), rejected);
}
