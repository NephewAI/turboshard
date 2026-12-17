//! The properties of the keys that steer packing: `time-factor` and
//! `wall-target-seconds` and `min-shard-seconds`.

use std::time::Duration;

use bolero::check;
use serde_json::{Value, json};
use turboshard_plan::{PoolName, ProfileName, TaskName};

use super::helpers::config_cases::{CaseError, build_base_config};
use crate::LoadedConfig;

/// Loads the base config with this JSON added at the top level and returns the
/// profile `p`'s selection, or `None` when the config is rejected.
fn load_with(top: Option<(&str, Value)>, pool: Value) -> Option<LoadedConfig> {
    let mut config = build_base_config();
    if let Some((key, value)) = top {
        config[key] = value;
    }
    config["pools"]["a"]["shard"] = pool;
    let text = serde_json::to_string(&config).ok()?;
    LoadedConfig::parse_config_text("c.yml", &text).ok()
}

#[test]
fn a_wall_target_loads_as_whole_seconds_and_reaches_the_selected_profile() {
    check!().with_type::<Option<i64>>().for_each(|seconds| {
        let top = seconds.map(|s| ("wall-target-seconds", json!(s)));
        let loaded = load_with(top, json!({}));
        let valid = seconds.is_none_or(|s| s >= 0);
        assert_eq!(loaded.is_some(), valid);
        let want = seconds
            .and_then(|s| u64::try_from(s).ok())
            .map(Duration::from_secs);
        let profile = ProfileName::from("p");
        let picked = loaded.as_ref().and_then(|loaded| {
            loaded.config.select_profile(&profile, None).ok()
        });
        assert_eq!(
            picked.map(|picked| picked.wall_target),
            loaded.map(|_| want)
        );
        Ok::<(), CaseError>(())
    });
}

#[test]
fn the_least_shard_work_loads_as_whole_seconds_defaulting_to_five_minutes() {
    check!().with_type::<Option<i64>>().for_each(|seconds| {
        let top = seconds.map(|s| ("min-shard-seconds", json!(s)));
        let loaded = load_with(top, json!({}));
        let valid = seconds.is_none_or(|s| s >= 0);
        assert_eq!(loaded.is_some(), valid);
        let want = seconds.map_or(Some(300), |s| u64::try_from(s).ok());
        let profile = ProfileName::from("p");
        let picked = loaded.as_ref().and_then(|loaded| {
            loaded.config.select_profile(&profile, None).ok()
        });
        assert_eq!(
            picked.map(|picked| picked.min_shard_work),
            loaded.and(want.map(Duration::from_secs))
        );
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_fractional_or_textual_least_shard_work_is_rejected() {
    check!()
        .with_type::<(f64, String)>()
        .for_each(|(half, text)| {
            let fractional = json!(half.abs().floor() + 0.5);
            let top = |value: Value| Some(("min-shard-seconds", value));
            assert!(load_with(top(fractional), json!({})).is_none());
            assert!(load_with(top(json!(text)), json!({})).is_none());
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_pools_time_factor_loads_from_a_tenth_to_ten_and_reaches_its_runner_pool() {
    check!().with_type::<f64>().for_each(|factor| {
        let loaded = load_with(None, json!({ "time-factor": factor }));
        assert_eq!(loaded.is_some(), (0.1..=10.0).contains(factor));
        let profile = ProfileName::from("p");
        let picked = loaded.as_ref().and_then(|loaded| {
            loaded.config.select_profile(&profile, None).ok()
        });
        let pool = picked.as_ref().and_then(|picked| {
            picked
                .pools
                .iter()
                .find(|pool| pool.name == PoolName::from("a"))
        });
        assert_eq!(
            pool.map(|pool| f64::from(pool.shard.time_factor)),
            loaded.map(|_| *factor)
        );
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_batch_entry_needs_its_dirs_and_format_and_defaults_its_size() {
    check!().with_type::<(Option<u16>, bool, bool)>().for_each(
        |(max, has_dirs, has_format)| {
            let run = if *has_dirs { "lint {dirs}" } else { "lint" };
            let mut entry = json!({ "run": run, "script": "lint all" });
            if *has_format {
                entry["format"] = json!("checkstyle");
            }
            if let Some(max) = max {
                entry["max-members"] = json!(max);
            }
            let batch = json!({ "lint": entry });
            let loaded = load_with(Some(("batch", batch)), json!({}));
            let sized = max.is_none_or(|max| (1..=256).contains(&max));
            assert_eq!(loaded.is_some(), *has_dirs && *has_format && sized);
            let definition = loaded.as_ref().and_then(|loaded| {
                loaded.config.batch.find_definition(&TaskName::from("lint"))
            });
            assert_eq!(
                definition.map(|batch| u16::from(batch.max_members)),
                loaded.and(Some(max.unwrap_or(16)))
            );
            Ok::<(), CaseError>(())
        },
    );
}
