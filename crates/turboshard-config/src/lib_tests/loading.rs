//! The properties of loading a config from disk, whether the file is present or
//! missing, and from text.

use std::path::Path;

use bolero::check;
use miette::Diagnostic as _;

use super::helpers::config_cases::RepoConfig;
use crate::{ConfigError, LoadedConfig};

#[test]
fn every_config_in_the_repository_loads_with_its_text() {
    check!()
        .with_type::<RepoConfig>()
        .exhaustive()
        .for_each(|config| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            let name = config.file_path().to_owned();
            let loaded = LoadedConfig::read_in(root, &name)?;
            let text = std::fs::read_to_string(root.join(&name))
                .map_err(|source| ConfigError::Read { path: name, source })?;
            assert_eq!(loaded.source.file_text(), text);
            assert_eq!(
                loaded.source.to_named_source().name(),
                config.file_path()
            );
            Ok::<(), ConfigError>(())
        });
}

#[test]
fn reading_a_file_that_is_not_there_fails_without_advice_or_a_place() {
    check!().with_type::<String>().for_each(|name| {
        let path = format!("/no/such/directory/{name}");
        let error = LoadedConfig::read_in(Path::new(""), &path).err();
        assert!(error.as_ref().is_some_and(|e| e.help().is_none()));
        assert!(error.is_some_and(|e| e.labels().is_none()));
    });
}
