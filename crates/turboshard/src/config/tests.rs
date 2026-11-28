use std::sync::LazyLock;

mod selecting;
pub(crate) mod support;

use bolero::check;
use schemars::schema_for;

use self::support::{Broken, CaseError, RepoConfig, Rule};
use super::{ConfigError, Loaded, RawConfig, SourceText, SpanIndex};

#[test]
fn every_config_in_the_repository_loads() {
    check!()
        .with_type::<RepoConfig>()
        .exhaustive()
        .for_each(|file| {
            file.load()?;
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
fn every_config_validates_against_the_json_schema() {
    static VALIDATOR: LazyLock<Option<jsonschema::Validator>> =
        LazyLock::new(|| {
            let schema = serde_json::to_value(schema_for!(RawConfig)).ok()?;
            jsonschema::validator_for(&schema).ok()
        });
    check!().with_type::<RawConfig>().for_each(|raw| {
        let validator = VALIDATOR.as_ref().ok_or(CaseError::Missing)?;
        let instance = serde_json::to_value(raw)?;
        let errors: Vec<String> = validator
            .iter_errors(&instance)
            .map(|error| format!("{error} at {}", error.instance_path))
            .collect();
        assert!(errors.is_empty(), "{errors:?} in {instance}");
        Ok::<(), CaseError>(())
    });
}

#[test]
fn every_file_loads_or_fails_at_the_rule_it_breaks() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let source = SourceText::from(serde_yaml_ng::to_string(raw)?);
        let file = "turboshard.yml".into();
        let spans = SpanIndex::from_yaml(&file, &source)?;
        let mut found: Vec<_> = match Loaded::parse(&file, source.clone()) {
            Ok(_) => Vec::new(),
            Err(ConfigError::Unresolved(problems)) => problems
                .0
                .iter()
                .map(|error| {
                    let at = &error.at().0;
                    (Rule::of(error), at.line.0, at.column.0)
                })
                .collect(),
            Err(other) => return Err(CaseError::Config(other)),
        };
        let mut want = Vec::new();
        for broken in Broken::all(raw) {
            let span = spans.get(&broken.path).ok_or(CaseError::Missing)?;
            let at = source.location(&file, span.value.start);
            want.push((broken.rule, at.line.0, at.column.0));
        }
        found.sort();
        want.sort();
        assert_eq!(found, want);
        Ok::<(), CaseError>(())
    });
}
