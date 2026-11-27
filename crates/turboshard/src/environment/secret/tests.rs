//! Properties of the secrets the environment hands out.

use bolero::check;

use crate::environment::{Environment, EnvironmentError, VarName, VarValue};

#[test]
fn a_named_secret_reads_back_and_the_environment_never_prints_it() {
    check!()
        .with_type::<(Vec<(VarName, u32)>, VarName)>()
        .for_each(|(pairs, other)| {
            let value = |n: &u32| VarValue::from(format!("s3cret-{n}-value"));
            let pairs: Vec<(VarName, VarValue)> = pairs
                .iter()
                .map(|(name, n)| (name.clone(), value(n)))
                .collect();
            let environment = Environment::from_pairs(pairs.clone())?;
            let printed = format!("{environment:?}");
            for (name, secret) in &pairs {
                assert!(!printed.contains(secret.as_ref()));
                let last =
                    pairs.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v);
                let read = environment.secret(name);
                assert_eq!(
                    read.as_ref().map(AsRef::as_ref),
                    last.map(AsRef::as_ref)
                );
                assert_eq!(format!("{read:?}"), "Some(Secret(..))");
            }
            assert_eq!(
                environment.secret(other).is_some(),
                pairs.iter().any(|(n, _)| n == other)
            );
            Ok::<(), EnvironmentError>(())
        });
}

#[test]
fn the_github_token_is_the_input_of_that_name() {
    check!().with_type::<Option<String>>().for_each(|token| {
        let pairs = token.iter().map(|t| {
            (
                VarName::from("INPUT_GITHUB-TOKEN"),
                VarValue::from(t.as_str()),
            )
        });
        let environment = Environment::from_pairs(pairs)?;
        let read = environment.github_token();
        assert_eq!(read.as_ref().map(AsRef::as_ref), token.as_deref());
        Ok::<(), EnvironmentError>(())
    });
}
