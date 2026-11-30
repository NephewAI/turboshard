//! Choosing a profile, rendering overlays and reading a missing file.

use std::path::Path;

use bolero::check;
use turboshard_plan::{
    ProfileName, RunContext, TemplateError, TemplateVars, VarValue,
};

use super::support::{CaseError, RepoConfig};
use crate::{ConfigError, LoadedConfig, RawConfig, SourceText};

#[test]
fn a_profile_selects_when_the_config_has_it_and_else_lists_the_known_ones() {
    check!()
        .with_type::<(RawConfig, ProfileName)>()
        .for_each(|(raw, name)| {
            let Some(loaded) = raw.load_case()? else {
                return Ok(());
            };
            match loaded.config.select_profile(name, None) {
                Ok(_) => assert!(raw.profiles.contains_key(name)),
                Err(error) => {
                    assert!(!raw.profiles.contains_key(name));
                    let advice =
                        error.suggested_fix().ok_or(CaseError::Missing)?;
                    assert!(advice.as_str().contains("Profiles: "));
                    assert!(error.source_place().is_none());
                }
            }
            Ok::<(), CaseError>(())
        });
}

#[test]
fn overlays_render_or_fail_on_a_word_that_is_no_task_id() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let Some(loaded) = raw.load_case()? else {
            return Ok(());
        };
        let Some(profile) = raw.profiles.keys().next() else {
            return Ok(());
        };
        let selected = loaded.config.select_profile(profile, None)?;
        let vars: TemplateVars = loaded
            .config
            .user_variables()
            .into_iter()
            .map(|name| (name, VarValue::from("a#b")))
            .collect();
        match selected.overlay_map(&vars, &RunContext::default()) {
            Ok(rendered) => assert_eq!(rendered.len(), raw.overlays.len()),
            Err(error) => {
                assert!(matches!(error, TemplateError::BadTaskId { .. }));
            }
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_file_that_is_there_loads_with_its_text() {
    check!().with_type::<RepoConfig>().for_each(|config| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let loaded =
            LoadedConfig::read_in(root, &config.file_path().to_owned())?;
        assert_eq!(loaded.source.as_ref(), config.file_text());
        Ok::<(), ConfigError>(())
    });
}

#[test]
fn reading_a_file_that_is_not_there_fails_without_advice_or_a_place() {
    check!().with_type::<String>().for_each(|name| {
        let path = format!("/no/such/directory/{name}");
        let error = LoadedConfig::read_config_file(&path).err();
        assert!(error.as_ref().is_some_and(|e| e.suggested_fix().is_none()));
        assert!(error.is_some_and(|e| e.source_place().is_none()));
    });
}

#[test]
fn an_empty_base_is_no_base() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let mut raw = raw.clone();
        raw.select.base = Some(String::new());
        let text = SourceText::from(serde_yaml_ng::to_string(&raw)?);
        let Ok(loaded) = LoadedConfig::parse_config_text(&"c.yml".into(), text)
        else {
            return Ok(());
        };
        assert_eq!(loaded.config.select.base, None);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn the_default_profile_hands_the_planner_its_selection_and_capabilities() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let Some(loaded) = raw.load_case()? else {
            return Ok(());
        };
        let picked = loaded
            .config
            .select_profile(&ProfileName::from("default"), None)?;
        assert_eq!(picked.selection.run, raw.select.run);
        assert_eq!(picked.selection.uncacheable, raw.select.uncacheable);
        let names = picked.capabilities.capability_names();
        assert!(raw.capabilities.keys().all(|name| names.contains(name)));
        Ok::<(), CaseError>(())
    });
}
