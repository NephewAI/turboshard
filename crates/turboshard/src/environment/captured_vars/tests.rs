//! Properties of the variables read from the environment.

use bolero::check;

use super::super::known_var::KnownVar;
use super::CapturedVars;
use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::tests::support::{GITHUB, hosted_step_variables};

/// Whether a variable's parser accepts some text.
type TextAcceptor = fn(&str) -> bool;

#[test]
fn a_github_step_missing_variables_fails_naming_exactly_those() {
    check!().with_type::<[bool; 21]>().for_each(|removed| {
        let required: Vec<&str> = KnownVar::REQUIRED_ON_GITHUB
            .iter()
            .map(|var| var.0)
            .collect();
        let gone: Vec<&str> = required
            .iter()
            .zip(removed)
            .filter(|(_, r)| **r)
            .map(|(n, _)| *n)
            .collect();
        let kept = GITHUB.iter().filter(|(name, _)| !gone.contains(name));
        let pairs = kept.map(|(n, v)| (String::from(*n), String::from(*v)));
        match ProcessEnvironment::from_pairs(pairs) {
            Err(EnvironmentError::Missing { names }) => {
                let named: Vec<&str> =
                    names.iter().map(AsRef::as_ref).collect();
                assert_eq!(named, gone);
                let message = EnvironmentError::Missing { names }.to_string();
                assert!(message.starts_with(&gone.join(", ")));
            }
            other => assert!(gone.is_empty() && other.is_ok(), "{other:?}"),
        }
    });
}

#[test]
fn a_value_that_does_not_parse_names_its_variable() {
    check!().with_type::<String>().for_each(|text| {
        let accepts: [(&str, TextAcceptor); 5] = [
            ("GITHUB_RUN_ID", |t| t.parse::<u64>().is_ok()),
            ("GITHUB_RUN_ATTEMPT", |t| t.parse::<u32>().is_ok()),
            ("RUNNER_OS", |t| ["Linux", "Windows", "macOS"].contains(&t)),
            ("RUNNER_ARCH", |t| {
                ["X86", "X64", "ARM", "ARM64"].contains(&t)
            }),
            ("TURBOSHARD_LOG", |t| {
                ["error", "warn", "info", "debug", "trace"]
                    .contains(&t.to_lowercase().as_str())
            }),
        ];
        for (name, valid) in accepts {
            let pairs = [(String::from(name), String::from(text.as_str()))];
            match ProcessEnvironment::from_pairs(hosted_step_variables(pairs)) {
                Err(EnvironmentError::Invalid {
                    name: found, value, ..
                }) => {
                    assert!(!valid(text));
                    assert_eq!(
                        (found.as_ref(), value.as_ref()),
                        (name, text.as_str())
                    );
                }
                other => assert!(valid(text) && other.is_ok(), "{other:?}"),
            }
        }
    });
}

#[test]
fn captured_variables_print_only_their_count() {
    check!()
        .with_type::<Vec<(String, String)>>()
        .for_each(|pairs| {
            let vars: CapturedVars = pairs.iter().cloned().collect();
            let count = vars.0.len();
            assert_eq!(
                format!("{vars:?}"),
                format!("CapturedVars {{ count: {count}, .. }}")
            );
        });
}
