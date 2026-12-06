//! A plan that failed on a config, for the reports of its failure.

use super::CaseError;
use crate::commands::PlanCommandError;
use turboshard_config::LoadedConfig;

/// A plan that failed on a config whose syntax error is at a known place.
pub(crate) fn fail_plan_at(
    lines: usize,
    pad: usize,
) -> Result<PlanCommandError, CaseError> {
    let text = format!("{}k:{}@\n", "a: 1\n".repeat(lines), " ".repeat(pad));
    let loaded = LoadedConfig::parse_config_text("c.yml", &text);
    let error = loaded.err().ok_or_else(|| CaseError::msg("no error"))?;
    Ok(PlanCommandError::Config(error))
}

/// Installs color-eyre's report handler once, which sections need.
pub(crate) fn install_report_hook() {
    static INSTALLED: std::sync::Once = std::sync::Once::new();
    INSTALLED.call_once(|| {
        color_eyre::config::HookBuilder::default()
            .into_hooks()
            .1
            .install()
            .ok();
    });
}
