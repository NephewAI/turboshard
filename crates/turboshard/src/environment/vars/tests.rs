//! Properties of the variables read from the environment.

use bolero::check;

use super::super::var::Var;
use crate::environment::tests::support::GITHUB;
use crate::environment::{Environment, EnvironmentError, VarName, VarValue};

/// Whether a variable's parser accepts some text.
type Accepts = fn(&str) -> bool;

#[test]
fn a_github_step_missing_variables_fails_naming_exactly_those() {
    check!().with_type::<[bool; 21]>().for_each(|removed| {
        let required: Vec<&str> =
            Var::REQUIRED_ON_GITHUB.iter().map(|var| var.0).collect();
        let gone: Vec<&str> = required
            .iter()
            .zip(removed)
            .filter(|(_, r)| **r)
            .map(|(n, _)| *n)
            .collect();
        let kept = GITHUB.iter().filter(|(name, _)| !gone.contains(name));
        let pairs = kept.map(|(n, v)| (VarName::from(*n), VarValue::from(*v)));
        match Environment::from_pairs(pairs) {
            Err(EnvironmentError::Missing { names }) => {
                let named: Vec<&str> =
                    names.0.iter().map(AsRef::as_ref).collect();
                assert_eq!(named, gone);
            }
            other => assert!(gone.is_empty() && other.is_ok(), "{other:?}"),
        }
    });
}

#[test]
fn a_value_that_does_not_parse_names_its_variable() {
    check!().with_type::<String>().for_each(|text| {
        let accepts: [(&str, Accepts); 5] = [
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
            let pairs = [(VarName::from(name), VarValue::from(text.as_str()))];
            match Environment::from_pairs(pairs) {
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
