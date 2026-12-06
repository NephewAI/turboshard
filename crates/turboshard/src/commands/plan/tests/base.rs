//! The affected base: `TURBO_SCM_BASE`, then the config's, then the event's.

use bolero::check;
use bolero_generator::TypeGenerator;

use crate::commands::plan::config_options::pick_affected_base;
use crate::environment::ProcessEnvironment;
use crate::tests::support::hosted_step_variables;

/// Where each base may come from; an empty `TURBO_SCM_BASE` is unset.
#[derive(Debug, Clone, TypeGenerator)]
struct BaseSources {
    /// The `TURBO_SCM_BASE` the step sets.
    env: Option<String>,
    /// The config's `select.base`.
    config: Option<String>,
    /// The event's base.
    event: Option<String>,
}

#[test]
fn the_affected_base_is_turbos_then_the_config_then_the_event() {
    check!().with_type::<BaseSources>().for_each(|sources| {
        let extra = sources
            .env
            .iter()
            .map(|value| (String::from("TURBO_SCM_BASE"), value.clone()));
        let pairs = hosted_step_variables(extra);
        let environment = ProcessEnvironment::from_pairs(pairs)?;
        let settings = environment.turbo_settings();
        let base = pick_affected_base(
            &settings,
            sources.config.clone(),
            sources.event.clone(),
        );
        let from_env = sources.env.clone().filter(|value| !value.is_empty());
        let expected = from_env
            .or_else(|| sources.config.clone())
            .or_else(|| sources.event.clone());
        assert_eq!(base, expected);
        Ok::<(), crate::environment::EnvironmentError>(())
    });
}
