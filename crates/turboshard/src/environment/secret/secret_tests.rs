//! Properties of the secrets the environment hands out.

use bolero::check;
use secrecy::ExposeSecret;

use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;

#[test]
fn a_named_secret_reads_back_and_the_environment_never_prints_it() {
    check!()
        .with_type::<(Vec<(String, u32)>, String)>()
        .for_each(|(pairs, other)| {
            let value = |n: &u32| format!("s3cret-{n}-value");
            let pairs: Vec<(String, String)> = pairs
                .iter()
                .map(|(name, n)| (name.clone(), value(n)))
                .collect();
            let environment = ProcessEnvironment::from_pairs(
                hosted_step_variables(pairs.clone()),
            )?;
            let printed = format!("{environment:?}");
            for (name, secret) in &pairs {
                assert!(!printed.contains(secret.as_str()));
                let last =
                    pairs.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v);
                let read = environment.read_secret(name);
                assert_eq!(
                    read.as_ref().map(ExposeSecret::expose_secret),
                    last.map(String::as_str)
                );
            }
            assert_eq!(
                environment.read_secret(other).is_some(),
                pairs.iter().any(|(n, _)| n == other)
            );
            Ok::<(), EnvironmentError>(())
        });
}

#[test]
fn the_github_token_is_the_input_of_that_name() {
    check!().with_type::<Option<String>>().for_each(|token| {
        let pairs = token.iter().map(|t| {
            (String::from("INPUT_GITHUB-TOKEN"), String::from(t.as_str()))
        });
        let environment =
            ProcessEnvironment::from_pairs(hosted_step_variables(pairs))?;
        let read = environment.github_token();
        assert_eq!(
            read.as_ref().map(ExposeSecret::expose_secret),
            token.as_deref()
        );
        Ok::<(), EnvironmentError>(())
    });
}
