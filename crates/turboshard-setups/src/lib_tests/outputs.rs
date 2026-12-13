//! This module checks the outputs that a setup's top-level steps leave.

use rstest::rstest;

use super::helpers::{TestRepo, pick_caps};
use crate::SetupRecipe;
use crate::protocol::EntryName;

#[rstest]
#[case::one_step(
    "- shell: bash\n  run: echo a=1 >> \"$GITHUB_OUTPUT\"\n",
    &[("a", "1")]
)]
#[case::steps_unite(
    concat!(
        "- shell: bash\n  run: echo a=1 >> \"$GITHUB_OUTPUT\"\n",
        "- shell: bash\n  run: echo b=2 >> \"$GITHUB_OUTPUT\"\n",
    ),
    &[("a", "1"), ("b", "2")]
)]
#[case::a_later_step_wins(
    concat!(
        "- shell: bash\n  run: echo a=1 >> \"$GITHUB_OUTPUT\"\n",
        "- shell: bash\n  run: echo a=2 >> \"$GITHUB_OUTPUT\"\n",
    ),
    &[("a", "2")]
)]
#[case::a_skipped_step_leaves_none(
    "- if: false\n  shell: bash\n  run: echo a=1 >> \"$GITHUB_OUTPUT\"\n",
    &[]
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_setups_outputs_are_the_union_of_its_steps_later_winning(
    #[case] steps: &str,
    #[case] outputs: &[(&str, &str)],
) {
    let repo = TestRepo::new().unwrap();
    let setup = SetupRecipe::from_steps_yaml("hook", steps);
    let running = repo.start_setups(vec![setup], &["hook"]);
    let waited = running
        .wait_for_outputs(&pick_caps(&["hook"]))
        .await
        .unwrap();
    let expected = outputs
        .iter()
        .map(|(name, value)| (EntryName::from(*name), (*value).to_owned()))
        .collect();
    assert_eq!(waited, expected);
}
