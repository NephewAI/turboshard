//! Properties of the version banner.

use bolero::check;

use super::Versions;

#[test]
fn the_banner_names_both_versions_and_the_hasher() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(shard, turbo)| {
            let versions = Versions {
                turboshard: shard.as_str().into(),
                turbo: turbo.as_str().into(),
            };
            assert_eq!(
                versions.to_string(),
                format!("turboshard {shard} (turbo {turbo}, shared-walk)")
            );
        });
}
