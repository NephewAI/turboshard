//! The property that a tag rule may add only names that the config defines.

use bolero::{TypeGenerator, check};

use super::helpers::config_cases::CaseError;
use crate::LoadedConfig;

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
