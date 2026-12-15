//! Properties of the secrets the environment hands out.

use bolero::check;
use rstest::rstest;
use secrecy::ExposeSecret;

use crate::environment::{EnvironmentError, ProcessEnvironment};
use crate::lib_tests::helpers::hosted_step_variables;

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

#[rstest]
#[case::the_v1_service(
    &[("ACTIONS_CACHE_URL", "https://cache"), ("ACTIONS_RUNTIME_TOKEN", "t")],
    Some("https://cache")
)]
#[case::the_v2_service_uses_the_results_url(
    &[
        ("ACTIONS_CACHE_SERVICE_V2", "True"),
        ("ACTIONS_CACHE_URL", "https://cache"),
        ("ACTIONS_RESULTS_URL", "https://results"),
        ("ACTIONS_RUNTIME_TOKEN", "t"),
    ],
    Some("https://results")
)]
#[case::the_v2_service_without_a_results_url(
    &[
        ("ACTIONS_CACHE_SERVICE_V2", "True"),
        ("ACTIONS_CACHE_URL", "https://cache"),
        ("ACTIONS_RUNTIME_TOKEN", "t"),
    ],
    None
)]
#[case::no_token(&[("ACTIONS_CACHE_URL", "https://cache")], None)]
#[case::an_empty_token(
    &[("ACTIONS_CACHE_URL", "https://cache"), ("ACTIONS_RUNTIME_TOKEN", "")],
    None
)]
#[case::a_composite_step(&[], None)]
fn the_cache_service_is_the_one_the_runner_gives_a_javascript_step(
    #[case] variables: &[(&str, &str)],
    #[case] endpoint: Option<&str>,
) {
    let pairs = variables
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
    let environment =
        ProcessEnvironment::from_pairs(hosted_step_variables(pairs)).unwrap();
    let read = environment.read_actions_cache_credentials();
    assert_eq!(read.as_ref().map(|each| each.endpoint.as_str()), endpoint);
    let token = read.map(|each| each.token.expose_secret().to_owned());
    assert_eq!(token.is_some(), endpoint.is_some());
}
