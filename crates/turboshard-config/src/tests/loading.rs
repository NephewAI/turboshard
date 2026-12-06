//! Reading a file, present or missing, and reading its text.

use std::path::Path;

use bolero::check;
use miette::Diagnostic as _;

use super::support::{CaseError, RepoConfig};
use crate::{ConfigError, LoadedConfig, RawConfig};

#[test]
fn a_file_that_is_there_loads_with_its_text() {
    check!().with_type::<RepoConfig>().for_each(|config| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let loaded =
            LoadedConfig::read_in(root, &config.file_path().to_owned())?;
        assert_eq!(loaded.source.file_text(), config.file_text());
        assert_eq!(loaded.source.to_named_source().name(), config.file_path());
        Ok::<(), ConfigError>(())
    });
}

#[test]
fn reading_a_file_that_is_not_there_fails_without_advice_or_a_place() {
    check!().with_type::<String>().for_each(|name| {
        let path = format!("/no/such/directory/{name}");
        let error = LoadedConfig::read_config_file(&path).err();
        assert!(error.as_ref().is_some_and(|e| e.help().is_none()));
        assert!(error.is_some_and(|e| e.labels().is_none()));
    });
}

#[test]
fn an_empty_base_is_no_base() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let mut raw = raw.clone();
        raw.select.base = Some(String::new());
        let text = serde_yaml_ng::to_string(&raw)?;
        let Ok(loaded) = LoadedConfig::parse_config_text("c.yml", &text) else {
            return Ok(());
        };
        assert_eq!(loaded.config.select.base, None);
        Ok::<(), CaseError>(())
    });
}
