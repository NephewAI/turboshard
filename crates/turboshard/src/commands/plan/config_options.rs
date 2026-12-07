//! What a plan reads from the config, and what it hands to turbo.

use std::path::PathBuf;

use eyre::ensure;
use itertools::Itertools;
use turboshard_plan::SelectRun;

use super::github::EventFile;
use super::setups::LocatedCheckErrors;
use crate::commands::{CheckoutWorkspace, PlanInputs};
use crate::environment::ProcessEnvironment;
use turboshard_config::{LoadedConfig, SelectedProfile};
use turboshard_turbo::graph::{GraphWalk, LoadOptions, PackageManagerCheck};
use turboshard_turbo::settings::TurboSettings;
use turboshard_turbo::version::PinnedVersion;

/// The affected base: `TURBO_SCM_BASE`, else the config's, else the event's.
pub(super) fn pick_affected_base(
    settings: &TurboSettings,
    config: Option<String>,
    event: Option<String>,
) -> Option<String> {
    let from_env = settings.scm_base().map(str::to_owned);
    from_env.or(config).or(event)
}

/// Reads the config, and fails on what needs no hashing to see.
pub(super) fn read_config(
    inputs: &PlanInputs,
    workspace: &CheckoutWorkspace,
    environment: &ProcessEnvironment,
) -> eyre::Result<LoadedConfig> {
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
    PinnedVersion::read_from_repository(&workspace.turbo_root)?
        .ensure_is_linked()?;
    LocatedCheckErrors::check_against_checkout(&loaded, &workspace.root)
        .map_err(|error| environment.draw_located(&error))?;
    Ok(loaded)
}

/// The profile the inputs pick; one the config lacks is drawn with its names.
pub(super) fn pick_profile<'a>(
    inputs: &PlanInputs,
    loaded: &'a LoadedConfig,
    environment: &ProcessEnvironment,
) -> eyre::Result<SelectedProfile<'a>> {
    let picked = loaded.config.select_profile(&inputs.profile, inputs.max);
    picked.map_err(|error| environment.draw_located(&error))
}

/// What turbo builds for the config's tasks, diffed for the run's scope.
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
    LoadOptions {
        tasks: tasks.cloned().collect(),
        walk: GraphWalk::Shared,
        affected_base: base,
        settings,
        package_manager: PackageManagerCheck::Required,
        staging,
    }
}
