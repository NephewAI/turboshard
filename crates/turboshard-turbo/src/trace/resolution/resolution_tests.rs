//! A package reads the same from its key in the lockfile and from pnpm's store.

use bolero::check;

use super::*;

/// Gives the name of a package as the lockfile and as the store write it, and
/// its folders inside the store's directory.
fn name_package(
    scoped: bool,
) -> (&'static str, &'static str, Vec<&'static str>) {
    if scoped {
        ("@types/7zip", "@types+7zip", vec!["@types", "7zip"])
    } else {
        ("react", "react", vec!["react"])
    }
}

#[test]
fn a_package_reads_the_same_from_the_lockfile_and_the_store() {
    check!().with_type::<(bool, Option<u128>, bool)>().for_each(
        |(scoped, patch, has_peer)| {
            let hash = patch.map(|patch| format!("{patch:032x}"));
            let patched = hash.iter().map(|hash| format!("patch_hash={hash}"));
            let peer = has_peer.then(|| "vue@3.5.0".to_owned());
            let suffixes: Vec<String> = patched.chain(peer).collect();
            let (name, stored, folders) = name_package(*scoped);

            let key: String = suffixes
                .iter()
                .map(|suffix| format!("({suffix})"))
                .collect();
            let locked =
                PackageResolution::from_lock_key(&format!("{name}@1.0.0{key}"));
            let id = suffixes
                .iter()
                .fold(format!("{stored}@1.0.0"), |id, s| format!("{id}_{s}"));
            let mut below = vec![PNPM_STORE, id.as_str(), MODULES_DIRECTORY];
            below.extend(folders);

            let version = hash.map_or("1.0.0".to_owned(), |hash| {
                format!("1.0.0_patch_hash={}", &hash[..PATCH_LENGTH])
            });
            let wanted = PackageResolution {
                name: name.to_owned(),
                version: PackageVersion(version),
            };
            assert_eq!(locked.as_ref(), Some(&wanted));
            assert_eq!(
                PackageResolution::read_below_modules(&below),
                Some(wanted)
            );
        },
    );
}

#[test]
fn a_version_alone_is_no_key_of_a_package() {
    let versions = [
        "1.0.0",
        "1.0.0(vue@3.5.0)",
        "react@",
        "https://codeload.github.com/some/tool/tar.gz/1f2e3d",
    ];
    for version in versions {
        assert_eq!(PackageResolution::from_lock_key(version), None);
    }
}
