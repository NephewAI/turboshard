//! Choosing a profile, rendering overlays and reading a missing file.

use bolero::check;
use turboshard_plan::{
    ProfileName, RunContext, TemplateError, TemplateVars, VarValue,
};

use super::support::CaseError;
use crate::actions::protocol::SourcePath;
use crate::config::text::BaseRef;
use crate::config::{Loaded, RawConfig, SourceText};
use crate::exit::Classified;

#[test]
fn a_profile_selects_when_the_config_has_it_and_else_lists_the_known_ones() {
    check!()
        .with_type::<(RawConfig, ProfileName)>()
        .for_each(|(raw, name)| {
            let Some(loaded) = raw.loaded()? else {
                return Ok(());
            };
            match loaded.config.select(name, None) {
                Ok(_) => assert!(raw.profiles.contains_key(name)),
                Err(error) => {
                    assert!(!raw.profiles.contains_key(name));
                    let advice =
                        error.suggestion().ok_or(CaseError::Missing)?;
                    assert!(advice.as_ref().contains("Profiles: "));
                    assert!(error.location().is_none());
                }
            }
            Ok::<(), CaseError>(())
        });
}

#[test]
fn overlays_render_or_fail_on_a_word_that_is_no_task_id() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let Some(loaded) = raw.loaded()? else {
            return Ok(());
        };
        let Some(profile) = raw.profiles.keys().next() else {
            return Ok(());
        };
        let selected = loaded.config.select(profile, None)?;
        let vars: TemplateVars = loaded
            .config
            .user_variables()
            .into_iter()
            .map(|name| (name, VarValue::from("a#b")))
            .collect();
        match selected.overlays(&vars, &RunContext::default()) {
            Ok(rendered) => assert_eq!(rendered.len(), raw.overlays.len()),
            Err(error) => {
                assert!(matches!(error, TemplateError::BadTaskId { .. }));
            }
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn reading_a_file_that_is_not_there_fails_without_advice_or_a_place() {
    check!().with_type::<String>().for_each(|name| {
        let path = SourcePath::from(format!("/no/such/directory/{name}"));
        let error = Loaded::read(&path).err();
        assert!(error.as_ref().is_some_and(|e| e.suggestion().is_none()));
        assert!(error.is_some_and(|e| e.location().is_none()));
    });
}

#[test]
fn an_empty_base_is_no_base() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let mut raw = raw.clone();
        raw.select.base = Some(BaseRef::from(""));
        let text = SourceText::from(serde_yaml_ng::to_string(&raw)?);
        let Ok(loaded) = Loaded::parse(&"c.yml".into(), text) else {
            return Ok(());
        };
        assert_eq!(loaded.config.select.base, None);
        Ok::<(), CaseError>(())
    });
}
