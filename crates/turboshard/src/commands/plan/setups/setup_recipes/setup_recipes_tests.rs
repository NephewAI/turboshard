//! Scenarios of the conversion from config steps to the job steps that the
//! runner executes.

use rstest::rstest;
use turboshard_config::SetupStep;

use super::read_job_step;

#[rstest]
#[case::local_action("uses: ./a", true)]
#[case::dollar_local_action("uses: $/a", true)]
#[case::background("run: x\nbackground: true", true)]
#[case::tolerant_control("wait: a\ncontinue-on-error: true", true)]
#[case::wait_list("wait: [a, b]", true)]
#[case::wait_all_bare("wait-all:", true)]
#[case::cancel("cancel: a", true)]
#[case::group(
    "parallel:\n- uses: $/a\n  continue-on-error: true\n- run: x",
    true
)]
#[case::group_with_a_bad_scalar(
    "parallel:\n- run: x\n  continue-on-error: ${{ 1 +",
    false
)]
#[case::background_text("run: x\nbackground: maybe", false)]
fn a_config_step_becomes_a_job_step_exactly_when_the_models_accept_it(
    #[case] yaml: &str,
    #[case] accepted: bool,
) {
    let step: SetupStep = serde_saphyr::from_str(yaml).unwrap();
    assert_eq!(read_job_step(&step).is_ok(), accepted, "{yaml}");
}
