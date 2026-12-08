//! The crate-level properties of the config: round trips and name resolution on
//! generated configs.

mod arbitrary_text;
pub(crate) mod helpers;
mod loading;
mod overlay_rendering;
mod overlays;
mod schema_agreement;
mod schema_shapes;
mod selecting;
mod tag_names;

use bolero::check;

use self::helpers::config_cases::CaseError;
use super::{ConfigError, LoadedConfig, RawConfig};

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
fn a_file_loads_exactly_when_its_names_resolve() {
    check!().with_type::<RawConfig>().for_each(|raw| {
        let text = serde_yaml_ng::to_string(raw)?;
        match LoadedConfig::parse_config_text("turboshard.yml", &text) {
            Ok(_) => assert!(raw.names_all_resolve(), "{text}"),
            Err(ConfigError::Unresolved { problems }) => {
                assert!(!problems.is_empty() && !raw.names_all_resolve());
            }
            Err(other) => return Err(CaseError::Config(other)),
        }
        Ok::<(), CaseError>(())
    });
}
