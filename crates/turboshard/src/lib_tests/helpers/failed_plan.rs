//! A plan that failed on a config, for the reports of its failure.

use turboshard_config::{ConfigError, LoadedConfig};

/// A plan failure caused by a config whose syntax error is at a known place.
pub(crate) fn fail_plan_at(lines: usize, pad: usize) -> ConfigError {
    let text = format!("{}k:{}@\n", "a: 1\n".repeat(lines), " ".repeat(pad));
    let loaded = LoadedConfig::parse_config_text("c.yml", &text);
    loaded.expect_err("a syntax error")
}
