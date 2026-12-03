mod loading;
mod overlay_rendering;
mod overlays;
mod schema_agreement;
mod schema_shapes;
mod selecting;
pub(crate) mod support;

use bolero::check;

use self::support::{CaseError, ExpectedUnknownName, RepoConfig};
use super::{ConfigError, LoadedConfig, RawConfig, SourceText, SpanIndex};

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
        let source = SourceText::from(serde_yaml_ng::to_string(raw)?);
        let file = String::from("turboshard.yml");
        let spans = SpanIndex::from_yaml(&file, &source)?;
        let mut found: Vec<_> =
            match LoadedConfig::parse_config_text(&file, source.clone()) {
                Ok(_) => Vec::new(),
                Err(ConfigError::Unresolved(problems)) => problems
                    .0
                    .iter()
                    .map(|error| {
                        let at = &error.at;
                        (error.kind, at.line.0, at.column.0)
                    })
                    .collect(),
                Err(other) => return Err(CaseError::Config(other)),
            };
        let mut want = Vec::new();
        for broken in ExpectedUnknownName::list_expected(raw) {
            let span =
                spans.find_span(&broken.path).ok_or(CaseError::Missing)?;
            let at = source.locate_offset(&file, span.value);
            want.push((broken.kind, at.line.0, at.column.0));
        }
        found.sort();
        want.sort();
        assert_eq!(found, want);
        Ok::<(), CaseError>(())
    });
}
