//! The properties of profile selection, what it hands to the planner and tag names.

use bolero::{TypeGenerator, check};
use miette::Diagnostic as _;
use turboshard_plan::ProfileName;

use super::helpers::config_cases::CaseError;
use crate::{LoadedConfig, RawConfig};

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
                    let help = error.help().ok_or(CaseError::Missing)?;
                    assert!(help.to_string().contains("Profiles: "));
                    assert!(error.labels().is_none());
                }
            }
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

/// The kind of definition that a tag names.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum TagKind {
    Capability,
    Pool,
    Overlay,
}

impl TagKind {
    /// Returns the tag text that names `name` as this kind of definition.
    fn as_tag(self, name: &str) -> String {
        match self {
            Self::Capability => format!("needs:{name}"),
            Self::Pool => format!("pool:{name}"),
            Self::Overlay => format!("env:{name}"),
        }
    }
}

#[test]
fn a_tag_rule_loads_exactly_when_it_names_a_defined_capability_pool_or_overlay()
{
    check!()
        .with_type::<(TagKind, bool)>()
        .exhaustive()
        .for_each(|(kind, defined)| {
            let name = if *defined { "known" } else { "other" };
            let text = format!(
                "tasks: [build]\n\
                 capabilities:\n  known: {{ host: true }}\n\
                 pools:\n  known: {{ runs-on: x }}\n\
                 overlays:\n  known: {{}}\n\
                 tags:\n  - {{ task: test, add: [\"{}\"] }}\n",
                kind.as_tag(name)
            );
            let loaded =
                LoadedConfig::parse_config_text("turboshard.yml", &text);
            assert_eq!(loaded.is_ok(), *defined, "{text}");
            Ok::<(), CaseError>(())
        });
}
