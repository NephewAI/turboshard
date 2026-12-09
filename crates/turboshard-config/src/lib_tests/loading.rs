//! The properties of loading a config from disk, text and arbitrary bytes.

use bolero::check;
use miette::{Diagnostic, GraphicalReportHandler, GraphicalTheme};
use std::path::Path;

use super::helpers::config_cases::{CaseError, RepoConfig};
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

#[test]
fn any_bytes_load_or_fail_with_an_error_that_renders_inside_the_text() {
    check!().for_each(|bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes);
        LoadedConfig::parse_config_text("c.yml", &text)
            .err()
            .map(|error| {
                let diagnostic: &dyn Diagnostic = &error;
                let mut report = String::new();
                GraphicalReportHandler::new_themed(
                    GraphicalTheme::unicode_nocolor(),
                )
                .render_report(&mut report, diagnostic)?;
                let inside =
                    diagnostic.labels().into_iter().flatten().all(|label| {
                        let end = label.offset().saturating_add(label.len());
                        text.get(label.offset()..end).is_some()
                    });
                assert!(inside, "{text:?}");
                Ok::<(), CaseError>(())
            })
            .transpose()
            .map(drop)
    });
}
