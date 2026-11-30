//! What a plan reads from the config, and what it hands to turbo.

use turboshard_plan::{CommaList, SelectRun};

use super::error::PlanFailure;
use super::github::EventFile;
use super::setups::SetupProblems;
use crate::commands::{CheckoutWorkspace, PlanInputs};
use crate::environment::ProcessEnvironment;
use turboshard_config::LoadedConfig;
use turboshard_turbo::graph::{GraphWalk, LoadOptions, PackageManagerCheck};
use turboshard_turbo::version::VersionGuard;

/// Reads the config, and fails on what needs no hashing to see.
pub(super) fn read_config(
    inputs: &PlanInputs,
    workspace: &CheckoutWorkspace,
) -> Result<LoadedConfig, PlanFailure> {
    let name = inputs.config.clone();
    let loaded = LoadedConfig::read_in(&workspace.root, &name)?;
    let wanted = loaded.config.user_variables().into_iter();
    let missing: Vec<_> = wanted
        .filter(|name| !inputs.vars.0.contains_key(name))
        .collect();
    let names = CommaList(missing);
    let unset = (!names.0.is_empty()).then_some(names);
    unset.map_or(Ok(()), |names| Err(PlanFailure::MissingVars { names }))?;
    VersionGuard::check_linked_version(&workspace.turbo_root)?;
    SetupProblems::check_against_checkout(&loaded, &workspace.root)?;
    Ok(loaded)
}

/// What turbo builds for the config's tasks, diffed for the run's scope.
pub(super) fn load_options(
    loaded: &LoadedConfig,
    event: &EventFile,
    environment: &ProcessEnvironment,
    run: SelectRun,
) -> LoadOptions {
    let base = match run {
        SelectRun::Affected => {
            loaded.config.select.base.clone().or_else(|| event.base())
        }
        SelectRun::Misses | SelectRun::All => None,
    };
    let tasks = loaded.config.turbo.tasks.iter();
    LoadOptions {
        tasks: tasks.cloned().collect(),
        walk: GraphWalk::Shared,
        affected_base: base,
        settings: environment.turbo_settings(),
        package_manager: PackageManagerCheck::Required,
    }
}
