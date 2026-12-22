//! The config loading, profile choice and turbo load options of the plan.

use std::path::PathBuf;

use eyre::ensure;
use itertools::Itertools;
use turboshard_plan::SelectRun;

use super::github::EventFile;
use super::setups::LocatedCheckErrors;
use crate::commands::{CheckoutWorkspace, PlanInputs};
use crate::environment::ProcessEnvironment;
use turboshard_config::{LoadedConfig, SelectedProfile};
use turboshard_setups::SetupPlan;
use turboshard_turbo::TurboSettings;
use turboshard_turbo::{GraphWalk, LoadOptions};

/// Picks the base commit for `affected`: `TURBO_SCM_BASE`, else the config's
/// `select.base`, else the event's base commit.
pub(super) fn pick_affected_base(
    settings: &TurboSettings,
    config: Option<String>,
    event: Option<String>,
) -> Option<String> {
    let from_env = settings.scm_base().map(str::to_owned);
    from_env.or(config).or(event)
}

/// The config file and the checked steps of its plan hooks.
pub(super) struct ReadConfig {
    /// The config, with its source text.
    pub(super) loaded: LoadedConfig,
    /// The plan hooks' steps, checked against the checkout.
    pub(super) hooks: SetupPlan,
}

/// Reads the config file and fails early on problems that need no hashing to
/// see, such as unset variables.
pub(super) fn read_config(
    inputs: &PlanInputs,
    workspace: &CheckoutWorkspace,
    environment: &ProcessEnvironment,
) -> eyre::Result<ReadConfig> {
    let name = inputs.config.clone();
    let loaded = LoadedConfig::read_in(&workspace.root, &name)
        .map_err(|error| environment.draw_located(&error))?;
    let wanted = loaded.config.user_variables().into_iter();
    let names: Vec<_> = wanted
        .filter(|name| !inputs.vars.0.contains_key(name))
        .collect();
    ensure!(
        names.is_empty(),
        "the config's templates read {}, which `vars` doesn't set; add a \
         `name=value` line for each",
        names.iter().join(", ")
    );
    LocatedCheckErrors::check_against_checkout(&loaded)
        .map_err(|error| environment.draw_located(&error))?;
    let hooks = LocatedCheckErrors::check_hooks_against_checkout(&loaded)
        .map_err(|error| environment.draw_located(&error))?;
    Ok(ReadConfig { loaded, hooks })
}

/// Selects the profile named by the inputs; an unknown profile fails with the
/// names the config has.
pub(super) fn pick_profile<'a>(
    inputs: &PlanInputs,
    loaded: &'a LoadedConfig,
    environment: &ProcessEnvironment,
) -> eyre::Result<SelectedProfile<'a>> {
    let picked = loaded
        .config
        .select_profile(&inputs.profile, inputs.max)
        .map_err(|error| environment.draw_located(&error))?;
    let chosen = inputs.runner_groups.iter();
    chosen
        .clone()
        .flat_map(|groups| picked.list_unknown_groups(groups))
        .for_each(|name| {
            tracing::warn!(
                "runner group `{name}` is in no pool of the profile"
            );
        });
    Ok(chosen.fold(picked, SelectedProfile::with_runner_groups))
}

/// Builds the options for loading the graph, with an affected base only when
/// the run scope is `affected`.
pub(super) fn load_options(
    loaded: &LoadedConfig,
    event: &EventFile,
    environment: &ProcessEnvironment,
    run: SelectRun,
    staging: PathBuf,
) -> LoadOptions {
    let settings = environment.turbo_settings();
    let base = match run {
        SelectRun::Affected => pick_affected_base(
            &settings,
            loaded.config.select.base.clone(),
            event.base_commit(),
        ),
        SelectRun::Misses | SelectRun::All => None,
    };
    let tasks = loaded.config.tasks.iter();
    let connections = environment.open_cache_connections(&staging).ok();
    LoadOptions {
        tasks: tasks.cloned().collect(),
        walk: GraphWalk::Shared,
        affected_base: base,
        settings,
        staging,
        connections,
    }
}
