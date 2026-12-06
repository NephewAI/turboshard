mod loading;
mod overlay_rendering;
mod overlays;
mod schema_agreement;
mod schema_shapes;
mod selecting;
pub(crate) mod support;

use bolero::check;

use self::support::{CaseError, ExpectedUnknownName, RepoConfig};
use super::{ConfigError, ConfigSource, LoadedConfig, RawConfig};

#[test]
fn every_config_in_the_repository_loads() {
    check!()
        .with_type::<RepoConfig>()
        .exhaustive()
        .for_each(|file| {
            file.load_file()?;
            Ok::<(), ConfigError>(())
        });
}

#[test]
fn every_config_serializes_back_to_itself() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let yaml = serde_yaml_ng::to_string(raw)?;
        let back: RawConfig = serde_yaml_ng::from_str(&yaml)?;
        assert_eq!(&back, raw, "{yaml}");
        assert!(back.pools.keys().eq(raw.pools.keys()), "{yaml}");
        Ok::<(), CaseError>(())
    });
}

#[test]
fn every_file_loads_or_fails_at_the_rule_it_breaks() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let text = serde_yaml_ng::to_string(raw)?;
        let file = String::from("turboshard.yml");
        let source = ConfigSource::index_yaml(&file, &text)?;
        let mut found: Vec<_> =
            match LoadedConfig::parse_config_text(&file, &text) {
                Ok(_) => Vec::new(),
                Err(ConfigError::Unresolved { problems }) => problems
                    .iter()
                    .map(|error| (error.kind, error.at.offset()))
                    .collect(),
                Err(other) => return Err(CaseError::Config(other)),
            };
        let mut want: Vec<_> = ExpectedUnknownName::list_expected(raw)
            .into_iter()
            .map(|broken| {
                (broken.kind, source.value_span_at(&broken.path).offset())
            })
            .collect();
        found.sort();
        want.sort();
        assert_eq!(found, want);
        Ok::<(), CaseError>(())
    });
}
