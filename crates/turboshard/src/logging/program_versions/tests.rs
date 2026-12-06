//! Properties of the version banner.

use bolero::check;

use super::ProgramVersions;

#[test]
fn the_banner_names_both_versions_and_the_hasher() {
    check!()
        .with_type::<(String, u64, u64, u64)>()
        .for_each(|(shard, major, minor, patch)| {
            let turbo = semver::Version::new(*major, *minor, *patch);
            let versions = ProgramVersions {
                turboshard: shard.as_str().into(),
                turbo: turbo.clone(),
            };
            assert_eq!(
                versions.to_string(),
                format!("turboshard {shard} (turbo {turbo}, shared-walk)")
            );
        });
}
