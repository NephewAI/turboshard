//! The properties of `sparse-checkout` and a pool's `checkout`: they load from
//! the file and reach the selected profile, and a pattern must be one line.

use bolero::check;
use serde_json::json;
use turboshard_plan::{PoolCheckout, PoolName, ProfileName, SparseCheckout};

use super::helpers::config_cases::{CaseError, build_base_config};
use crate::LoadedConfig;

#[test]
fn the_rules_and_each_pools_checkout_reach_the_selected_profile() {
    check!()
        .with_type::<(Option<SparseCheckout>, PoolCheckout)>()
        .for_each(|(rules, checkout)| {
            let mut config = build_base_config();
            if let Some(rules) = rules {
                config["sparse-checkout"] = serde_json::to_value(rules)?;
            }
            config["pools"]["a"]["checkout"] = serde_json::to_value(checkout)?;
            let text = serde_json::to_string(&config)?;
            let loaded = LoadedConfig::parse_config_text("c.yml", &text)?;
            let profile = ProfileName::from("p");
            let selected = loaded.config.select_profile(&profile, None)?;
            assert_eq!(selected.sparse, rules.as_ref());
            let pool = selected
                .pools
                .iter()
                .find(|pool| pool.name == PoolName::from("a"))
                .unwrap();
            assert_eq!(&pool.checkout, checkout);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_pool_without_checkout_is_sparse_and_a_config_without_the_key_is_off() {
    check!().with_type::<bool>().for_each(|_| {
        let text = serde_json::to_string(&build_base_config())?;
        let loaded = LoadedConfig::parse_config_text("c.yml", &text)?;
        let profile = ProfileName::from("p");
        let selected = loaded.config.select_profile(&profile, None)?;
        assert_eq!(selected.sparse, None);
        let sparse = |pool: &turboshard_plan::RunnerPool| {
            pool.checkout == PoolCheckout::Sparse
        };
        assert!(selected.pools.iter().all(sparse));
        Ok::<(), CaseError>(())
    });
}

#[test]
fn a_pattern_loads_exactly_when_it_is_one_non_empty_line() {
    check!()
        .with_type::<(String, bool)>()
        .for_each(|(pattern, in_extra)| {
            let mut config = build_base_config();
            config["sparse-checkout"] = if *in_extra {
                json!({ "extra": { "packages": { "a": [pattern] } } })
            } else {
                json!({ "base": [pattern] })
            };
            let text = serde_json::to_string(&config)?;
            let loaded = LoadedConfig::parse_config_text("c.yml", &text);
            let one_line =
                !pattern.is_empty() && !pattern.contains(['\n', '\r']);
            assert_eq!(loaded.is_ok(), one_line, "{text}");
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_max_share_loads_exactly_from_one_to_a_hundred_percent() {
    check!().with_type::<u8>().exhaustive().for_each(|percent| {
        let mut config = build_base_config();
        config["sparse-checkout"] = json!({ "max-share": percent });
        let text = serde_json::to_string(&config)?;
        let loaded = LoadedConfig::parse_config_text("c.yml", &text);
        assert_eq!(loaded.is_ok(), (1..=100).contains(percent));
        if let Ok(loaded) = loaded {
            let profile = ProfileName::from("p");
            let selected = loaded.config.select_profile(&profile, None)?;
            let rules = selected.sparse.unwrap();
            assert_eq!(u8::from(rules.max_share), *percent);
        }
        Ok::<(), CaseError>(())
    });
}

#[test]
fn rules_without_a_max_share_allow_half_the_packages() {
    check!().with_type::<bool>().for_each(|_| {
        let mut config = build_base_config();
        config["sparse-checkout"] = json!({ "base": ["/a/"] });
        let text = serde_json::to_string(&config)?;
        let loaded = LoadedConfig::parse_config_text("c.yml", &text)?;
        let profile = ProfileName::from("p");
        let selected = loaded.config.select_profile(&profile, None)?;
        let rules = selected.sparse.unwrap();
        assert_eq!(u8::from(rules.max_share), 50);
        Ok::<(), CaseError>(())
    });
}

#[test]
fn an_unknown_key_in_the_rules_or_a_bad_checkout_value_is_refused() {
    check!().with_type::<String>().for_each(|word| {
        let mut config = build_base_config();
        config["sparse-checkout"] = json!({ word.as_str(): [] });
        let text = serde_json::to_string(&config)?;
        let known = ["base"].contains(&word.as_str());
        let loaded = LoadedConfig::parse_config_text("c.yml", &text);
        assert_eq!(loaded.is_ok(), known);
        let mut config = build_base_config();
        config["pools"]["a"]["checkout"] = json!(word);
        let text = serde_json::to_string(&config)?;
        let valid = ["sparse", "full"].contains(&word.as_str());
        let loaded = LoadedConfig::parse_config_text("c.yml", &text);
        assert_eq!(loaded.is_ok(), valid);
        Ok::<(), CaseError>(())
    });
}
