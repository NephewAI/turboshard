//! Property tests for the trace keys.

use bolero::check;
use turboshard_plan::{RunAttempt, RunId};

use super::*;

/// Builds a task basis from two texts.
fn build_basis(command: &str, definition: &str) -> TaskBasis {
    TaskBasis {
        command: command.to_owned(),
        definition: definition.to_owned(),
    }
}

#[test]
fn a_weak_key_is_sixteen_hex_digits_and_repeats() {
    check!().with_type::<(String, String)>().for_each(
        |(command, definition)| {
            let basis = build_basis(command, definition);
            let key = WeakKey::derive_weak_key(&basis);
            assert_eq!(key, WeakKey::derive_weak_key(&basis));
            let text = key.to_string();
            assert_eq!(text.len(), 16);
            assert!(text.chars().all(|c| c.is_ascii_hexdigit()));
        },
    );
}

#[test]
fn a_weak_key_tells_apart_a_command_and_a_definition() {
    check!().with_type::<(String, String, String)>().for_each(
        |(command, definition, other)| {
            let base =
                WeakKey::derive_weak_key(&build_basis(command, definition));
            let moved = format!("{command}{other}x");
            let by_command =
                WeakKey::derive_weak_key(&build_basis(&moved, definition));
            let by_definition =
                WeakKey::derive_weak_key(&build_basis(command, &moved));
            assert_ne!(base, by_command);
            assert_ne!(base, by_definition);
        },
    );
}

#[test]
fn a_command_and_a_definition_do_not_blur_into_each_other() {
    check!()
        .with_type::<(String, String)>()
        .for_each(|(left, right)| {
            let split = WeakKey::derive_weak_key(&build_basis(left, right));
            let blurred = WeakKey::derive_weak_key(&build_basis(
                &format!("{left}{right}"),
                "",
            ));
            assert!(right.is_empty() || split != blurred);
        });
}

#[test]
fn a_trace_hash_tells_apart_every_part_of_the_key() {
    check!().with_type::<TraceKey>().for_each(|key| {
        let base = key.derive_trace_hash();
        assert_eq!(base, key.clone().derive_trace_hash());
        let other_run = TraceKey {
            run: RunId(key.run.0.wrapping_add(1)),
            ..key.clone()
        };
        let other_attempt = TraceKey {
            attempt: RunAttempt(key.attempt.0.wrapping_add(1)),
            ..key.clone()
        };
        let other_repo = TraceKey {
            repository: format!("{}x", key.repository),
            ..key.clone()
        };
        assert_ne!(base, other_run.derive_trace_hash());
        assert_ne!(base, other_attempt.derive_trace_hash());
        assert_ne!(base, other_repo.derive_trace_hash());
    });
}
