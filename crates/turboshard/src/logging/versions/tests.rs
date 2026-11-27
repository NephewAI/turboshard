//! Properties of the version banner.

use bolero::check;

use super::{Hasher, Versions};

#[test]
fn the_banner_names_both_versions_and_the_hasher() {
    check!()
        .with_type::<Hasher>()
        .exhaustive()
        .for_each(|hasher| {
            let versions = Versions {
                hasher: *hasher,
                ..Versions::current()
            };
            let banner = versions.to_string();
            assert!(banner.starts_with(&format!(
                "turboshard {} (turbo ",
                versions.turboshard
            )));
            assert!(banner.ends_with(&format!(", {hasher})")));
        });
}
