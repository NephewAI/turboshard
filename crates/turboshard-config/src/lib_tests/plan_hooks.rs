//! The properties of `plan-hooks` and `token-from`: a hook needs steps, and a
//! fleet's token comes from one defined hook, or from `token-env`, not both.

use bolero::{TypeGenerator, check};
use serde_json::{Value, json};
use std::time::Duration;

use super::helpers::config_cases::{CaseError, build_base_config};
use crate::error::NameKind;
use crate::{ConfigError, HookOutput, LoadedConfig};

/// What a generated pool's capacity says about its token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Source {
    /// Neither key.
    Neither,
    /// `token-env` alone.
    Env,
    /// `token-from` naming the hook the config defines.
    DefinedHook,
    /// `token-from` naming a hook that nothing defines.
    MissingHook,
    /// `token-env` and `token-from` naming the defined hook.
    Both,
}

impl Source {
    /// Whether the config refuses the capacity.
    const fn is_refused(self) -> bool {
        matches!(self, Self::MissingHook | Self::Both)
    }

    /// Writes the token keys of the source into a capacity; the base config
    /// defines the hook `h`.
    fn write_keys(self, capacity: &mut Value) {
        let env = matches!(self, Self::Env | Self::Both);
        let from = match self {
            Self::DefinedHook | Self::Both => Some("h.token"),
            Self::MissingHook => Some("nope.token"),
            Self::Neither | Self::Env => None,
        };
        if env {
            capacity["token-env"] = json!("T");
        }
        if let Some(from) = from {
            capacity["token-from"] = json!(from);
        }
    }
}

#[test]
fn a_token_comes_from_one_defined_hook_or_from_the_environment() {
    check!()
        .with_type::<Source>()
        .exhaustive()
        .for_each(|source| {
            let mut config = build_base_config();
            source.write_keys(&mut config["pools"]["a"]["capacity"]);
            let text = serde_json::to_string(&config)?;
            match LoadedConfig::parse_config_text("c.yml", &text) {
                Ok(_) => assert!(!(*source).is_refused(), "{text}"),
                Err(ConfigError::Unresolved { problems }) => {
                    assert_eq!(*source, Source::MissingHook, "{text}");
                    assert!(problems.iter().all(|p| p.kind == NameKind::Hook));
                }
                Err(ConfigError::Syntax { message, .. }) => {
                    assert_eq!(*source, Source::Both, "{text}");
                    assert!(message.contains("`token-env` and `token-from`"));
                }
                Err(other) => return Err(CaseError::Config(other)),
            }
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_hook_loads_exactly_when_it_has_steps() {
    check!()
        .with_generator(0usize..=2)
        .exhaustive()
        .for_each(|count| {
            let steps = vec![json!({ "run": "x" }); *count];
            let mut config = build_base_config();
            config["plan-hooks"] = json!({ "h": { "steps": steps } });
            let text = serde_json::to_string(&config)?;
            let loaded = LoadedConfig::parse_config_text("c.yml", &text);
            assert_eq!(loaded.is_ok(), *count > 0, "{text}");
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_hook_output_reference_prints_as_it_was_written() {
    check!().with_type::<HookOutput>().for_each(|reference| {
        let again: Result<HookOutput, _> = reference.to_string().parse();
        assert_eq!(again.as_ref(), Ok(reference));
    });
}

#[test]
fn text_without_a_hook_and_an_output_is_no_hook_output_reference() {
    check!().with_type::<String>().for_each(|text| {
        let parsed = text.parse::<HookOutput>();
        let split = text.split_once('.');
        let named = split.is_some_and(|(h, o)| !h.is_empty() && !o.is_empty());
        assert_eq!(parsed.is_ok(), named, "{text:?}");
    });
}

#[test]
fn the_wait_for_a_deferred_plan_is_the_seconds_written_or_zero() {
    check!().with_type::<Option<u16>>().for_each(|seconds| {
        let mut config = build_base_config();
        if let Some(written) = seconds {
            config["defer-wait-seconds"] = json!(written);
        }
        let text = serde_json::to_string(&config)?;
        let loaded = LoadedConfig::parse_config_text("c.yml", &text)?;
        let expected = Duration::from_secs(seconds.map_or(0, u64::from));
        assert_eq!(loaded.config.defer_wait_seconds, expected, "{text}");
        Ok::<(), CaseError>(())
    });
}
