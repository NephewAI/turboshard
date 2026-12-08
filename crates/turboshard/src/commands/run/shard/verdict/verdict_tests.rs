//! The exit that a shard verdict asks for.

use rstest::rstest;

use super::ShardVerdict;

#[rstest]
#[case::passed(ShardVerdict::Passed, true)]
#[case::failed(ShardVerdict::Failed, false)]
fn only_a_passed_shard_concludes_without_an_error(
    #[case] verdict: ShardVerdict,
    #[case] concludes: bool,
) {
    assert_eq!(verdict.conclude_shard().is_ok(), concludes);
}
