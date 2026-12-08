//! Properties of the exit that a shard verdict asks for.

use bolero::check;

use super::ShardVerdict;

#[test]
fn only_a_passed_shard_concludes_without_an_error() {
    check!()
        .exhaustive()
        .with_type::<ShardVerdict>()
        .for_each(|verdict| {
            assert_eq!(
                verdict.conclude_shard().is_ok(),
                *verdict == ShardVerdict::Passed
            );
        });
}
