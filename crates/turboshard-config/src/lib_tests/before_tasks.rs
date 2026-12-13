//! The properties of the `before-tasks` list: it loads exactly when every entry
//! is a defined setup capability.

use bolero::{TypeGenerator, check};
use serde_json::json;

use super::helpers::config_cases::{CaseError, build_base_config};
use crate::error::NameKind;
use crate::{ConfigError, LoadedConfig};

/// One entry of a generated `before-tasks` list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Entry {
    /// A setup capability the base config defines.
    Setup,
    /// Another setup capability the base config defines.
    OtherSetup,
    /// A host capability the base config defines.
    Host,
    /// A name that no capability has.
    Missing,
}

impl Entry {
    /// The name that the entry writes in the list.
    const fn written_name(self) -> &'static str {
        match self {
            Self::Setup => "c",
            Self::OtherSetup => "s",
            Self::Host => "h",
            Self::Missing => "nothing",
        }
    }

    /// Whether the config refuses the entry.
    const fn is_refused(self) -> bool {
        matches!(self, Self::Host | Self::Missing)
    }
}

#[test]
fn before_tasks_load_exactly_when_every_entry_is_a_setup() {
    check!().with_type::<Vec<Entry>>().for_each(|entries| {
        let mut config = build_base_config();
        config["capabilities"]["h"] = json!({ "host": true });
        config["before-tasks"] =
            entries.iter().map(|e| e.written_name()).collect();
        let text = serde_json::to_string(&config)?;
        let refused = entries.iter().filter(|e| e.is_refused()).count();
        match LoadedConfig::parse_config_text("c.yml", &text) {
            Ok(loaded) => {
                assert_eq!(refused, 0, "{text}");
                assert_eq!(loaded.config.before_tasks.len(), entries.len());
            }
            Err(ConfigError::Unresolved { problems }) => {
                assert_eq!(problems.len(), refused, "{text}");
                assert!(problems.iter().all(|problem| {
                    problem.kind == NameKind::Setup
                        && problem.used_in == "in `before-tasks`"
                }));
            }
            Err(other) => return Err(CaseError::Config(other)),
        }
        Ok::<(), CaseError>(())
    });
}
