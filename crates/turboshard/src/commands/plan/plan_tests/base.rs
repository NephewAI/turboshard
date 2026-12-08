//! Properties of the affected base, taken from `TURBO_SCM_BASE`, then the
//! config, then the event.

use bolero::check;
use bolero_generator::TypeGenerator;

use crate::commands::plan::options::pick_affected_base;
use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::shared_mocks::hosted_step_variables;

/// The places each base may come from; an empty `TURBO_SCM_BASE` counts as
/// unset.
#[derive(Debug, Clone, TypeGenerator)]
struct BaseSources {
    /// The `TURBO_SCM_BASE` value that the step sets.
    env: Option<String>,
    /// The `select.base` value of the config.
    config: Option<String>,
    /// The base commit of the event.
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
