//! The properties of `failure-rates` and `failure-threshold`: they load from
//! the file and reach the selected profile, and a chance outside (0, 1) does
//! not load.

use bolero::check;
use serde_json::json;
use turboshard_plan::{FailureRates, FailureThreshold, ProfileName};

use super::helpers::config_cases::{CaseError, build_base_config};
use crate::LoadedConfig;

#[test]
fn rates_and_the_threshold_reach_the_selected_profile_or_default_when_absent() {
    check!()
        .with_type::<Option<(FailureRates, FailureThreshold)>>()
        .for_each(|written| {
            let mut config = build_base_config();
            if let Some((rates, threshold)) = written {
                config["failure-rates"] = serde_json::to_value(rates)?;
                config["failure-threshold"] = serde_json::to_value(threshold)?;
            }
            let text = serde_json::to_string(&config)?;
            let loaded = LoadedConfig::parse_config_text("c.yml", &text)?;
            let default = ProfileName::from("default");
            let selected = loaded.config.select_profile(&default, None)?;
            let (rates, threshold) = written.clone().unwrap_or_default();
            assert_eq!(selected.failure_rates, &rates);
            assert_eq!(selected.failure_threshold, threshold);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_chance_loads_exactly_when_it_is_above_zero_and_below_one() {
    check!()
        .with_type::<(f64, bool)>()
        .for_each(|(chance, as_default)| {
            let key = if *as_default { "default" } else { "check:x" };
            for each in [*chance, chance.abs().fract(), 0.0, 1.0] {
                let mut config = build_base_config();
                config["failure-rates"] = json!({ key: each });
                let text = serde_json::to_string(&config)?;
                let loaded = LoadedConfig::parse_config_text("c.yml", &text);
                assert_eq!(loaded.is_ok(), each > 0.0 && each < 1.0, "{text}");
            }
            Ok::<(), CaseError>(())
        });
}
