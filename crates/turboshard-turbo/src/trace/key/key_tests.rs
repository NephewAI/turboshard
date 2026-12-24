//! Property tests for the trace keys.

use bolero::check;
use std::collections::BTreeMap;
use turboshard_plan::{RunAttempt, RunId, ShardName, ShortHash};

use super::*;

/// Builds a task basis from a definition hash.
fn build_basis(definition: &str) -> TaskBasis {
    TaskBasis {
        definition: ShortHash::from(definition),
        global_inputs: ShortHash::from("g"),
        global: ShortHash::from("g"),
        external: None,
        env: BTreeMap::new(),
    }
}

#[test]
fn a_weak_key_is_sixteen_hex_digits_and_repeats() {
    check!().with_type::<String>().for_each(|definition| {
        let basis = build_basis(definition);
        let key = WeakKey::derive_weak_key(&basis);
        assert_eq!(key, WeakKey::derive_weak_key(&basis));
        let text = key.to_string();
        assert_eq!(text.len(), 16);
        assert!(text.chars().all(|c| c.is_ascii_hexdigit()));
    });
}

#[test]
fn a_weak_key_hashes_the_parts_that_stored_traces_were_keyed_by() {
    check!().with_type::<String>().for_each(|definition| {
        let key = WeakKey::derive_weak_key(&build_basis(definition));
        let stored = hash_parts(&[
            "trace-weak",
            definition,
            "g",
            env!("CARGO_PKG_VERSION"),
            "3",
            std::env::consts::OS,
            std::env::consts::ARCH,
        ]);
        assert_eq!(key.to_string(), stored);
    });
}

#[test]
fn a_weak_key_tells_apart_definitions() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(definition, other)| {
            let base = WeakKey::derive_weak_key(&build_basis(definition));
            let moved = format!("{definition}{other}x");
            assert_ne!(base, WeakKey::derive_weak_key(&build_basis(&moved)));
        });
}

#[test]
fn a_portable_key_tells_apart_the_installed_dependencies() {
    check!().with_type::<(String, String, String)>().for_each(
        |(root, package, other)| {
            let basis = TaskBasis {
                global: ShortHash::from(root.as_str()),
                external: Some(ShortHash::from(package.as_str())),
                ..build_basis("d")
            };
            let moved_package = TaskBasis {
                external: Some(ShortHash(format!("{package}{other}x"))),
                ..basis.clone()
            };
            let moved_root = TaskBasis {
                global: ShortHash(format!("{root}{other}x")),
                ..basis.clone()
            };
            let key = WeakKey::derive_portable_key(&basis);
            assert_ne!(key, WeakKey::derive_weak_key(&basis));
            assert_ne!(key, WeakKey::derive_portable_key(&moved_package));
            assert_ne!(key, WeakKey::derive_portable_key(&moved_root));
        },
    );
}

#[test]
fn a_bundle_hash_tells_apart_every_part_of_the_key() {
    check!().with_type::<BundleKey>().for_each(|key| {
        let base = key.derive_bundle_hash();
        assert_eq!(base, key.clone().derive_bundle_hash());
        let other_run = BundleKey {
            run: RunId(key.run.0.wrapping_add(1)),
            ..key.clone()
        };
        let other_attempt = BundleKey {
            attempt: RunAttempt(key.attempt.0.wrapping_add(1)),
            ..key.clone()
        };
        let other_shard = BundleKey {
            shard: ShardName::from(format!("{}x", key.shard)),
            ..key.clone()
        };
        let other_repo = BundleKey {
            repository: format!("{}x", key.repository),
            ..key.clone()
        };
        let other_part = BundleKey {
            part: BundlePart(key.part.0.wrapping_add(1)),
            ..key.clone()
        };
        assert_ne!(base, other_part.derive_bundle_hash());
        assert_ne!(base, other_run.derive_bundle_hash());
        assert_ne!(base, other_attempt.derive_bundle_hash());
        assert_ne!(base, other_repo.derive_bundle_hash());
        assert_ne!(base, other_shard.derive_bundle_hash());
    });
}

#[test]
fn a_part_number_is_followed_by_the_next_larger_one() {
    check!().with_type::<BundlePart>().for_each(|part| {
        assert_eq!(part.next_part().0, part.0.saturating_add(1));
    });
}
