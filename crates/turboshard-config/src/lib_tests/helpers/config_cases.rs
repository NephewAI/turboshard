//! The shared helpers, error type and base config that the config's property
//! tests use.

use bolero::TypeGenerator;
use miette::{Diagnostic, GraphicalReportHandler, GraphicalTheme};
use turboshard_plan::{CapabilityKind, CapabilitySet};

use crate::{ConfigError, ConfigSource, HookMoment, LoadedConfig, RawConfig};
use serde_json::{Value, json};

impl RawConfig {
    /// Returns whether every name that the config uses refers to something the
    /// config defines.
    pub(crate) fn names_all_resolve(&self) -> bool {
        let capabilities = CapabilitySet::from(self);
        let mut used = self
            .pools
            .values()
            .flat_map(|pool| pool.has.iter().chain(&pool.refuses));
        let setups = self.before_tasks.iter().all(|name| {
            matches!(
                capabilities.capability_kind(name),
                Some(CapabilityKind::Setup(_))
            )
        });
        used.all(|name| capabilities.capability_kind(name).is_some())
            && setups
            && self.profiles_name_pools()
            && self.token_hooks_exist()
    }

    /// Returns the `token-from` references of the pools.
    fn token_sources(&self) -> impl Iterator<Item = &crate::RunnerCapacity> {
        self.pools
            .values()
            .filter_map(|pool| pool.capacity.as_ref())
    }

    /// Returns whether every `token-from` names a defined hook that starts
    /// with the plan.
    fn token_hooks_exist(&self) -> bool {
        self.token_sources()
            .filter_map(|capacity| capacity.token_from.as_ref())
            .map(|from| self.plan_hooks.get(&from.hook))
            .all(|hook| {
                hook.is_some_and(|hook| hook.when == HookMoment::PlanStarts)
            })
    }

    /// Returns whether a pool's capacity has both `token-env` and
    /// `token-from`.
    pub(crate) fn has_two_token_sources(&self) -> bool {
        self.token_sources().any(|capacity| {
            capacity.token_env.is_some() && capacity.token_from.is_some()
        })
    }

    /// Returns whether every profile entry is a defined pool.
    fn profiles_name_pools(&self) -> bool {
        let mut listed = self.profiles.values().flat_map(|pools| pools.iter());
        listed.all(|pool| self.pools.contains_key(pool))
    }
}

/// # Repository Config File
///
/// A turboshard config file that the repository carries as an example or a test
/// fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RepoConfig {
    /// The config of the `examples/acme-ui` example.
    AcmeUi,
    /// The config of the `examples/nephew` example.
    Nephew,
    /// The config of the `examples/orbit` example.
    Orbit,
    /// The config of the `examples/reference` example.
    Reference,
    /// The config of the `tests/fixtures/contract` fixture.
    Contract,
    /// The config of the `tests/fixtures/kitchen-sink` fixture.
    KitchenSink,
}

impl RepoConfig {
    /// Returns the path of the file relative to the crate's directory.
    pub(crate) const fn file_path(self) -> &'static str {
        match self {
            Self::AcmeUi => "../../examples/acme-ui/.github/turboshard.yml",
            Self::Nephew => "../../examples/nephew/.github/turboshard.yml",
            Self::Orbit => "../../examples/orbit/.github/turboshard.yml",
            Self::Reference => {
                "../../examples/reference/.github/turboshard.yml"
            }
            Self::Contract => {
                "../../tests/fixtures/contract/.github/turboshard.yml"
            }
            Self::KitchenSink => {
                "../../tests/fixtures/kitchen-sink/.github/turboshard.yml"
            }
        }
    }
}

mod sample_bodies;

pub use sample_bodies::SampleCase;

/// The `tasks` line that begins every sample.
const HEAD: &str = "tasks: [build]\n";

/// A valid pool that a sample uses when it does not define pools itself.
pub(crate) const VALID_POOL: &str = "pools:\n  a: { runs-on: x }\n";

impl SampleCase {
    /// Returns the full config text of the sample, with the head and a valid
    /// pool added when needed.
    pub(crate) fn config_yaml(self) -> String {
        let head = match self {
            Self::NoTasks => HEAD.replace("[build]", "[]"),
            Self::MissingTasks => String::new(),
            _ => HEAD.to_owned(),
        };
        let body = self.sample_body();
        let pool = if body.contains("pools:") {
            ""
        } else {
            VALID_POOL
        };
        format!("{head}{body}{pool}")
    }

    /// Renders the error report that the user reads as plain text without
    /// color.
    pub(crate) fn render_report(self) -> Result<String, CaseError> {
        let loaded = LoadedConfig::parse_config_text(
            ".github/turboshard.yml",
            &self.config_yaml(),
        );
        let error = loaded.err().ok_or(CaseError::Missing)?;
        let diagnostic: &dyn Diagnostic = &error;
        let mut report = String::new();
        GraphicalReportHandler::new_themed(GraphicalTheme::unicode_nocolor())
            .with_width(100)
            .render_report(&mut report, diagnostic)?;
        Ok(report)
    }
}

/// # Test Case Error
///
/// The failures that a property test can hit apart from a failed assertion.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// YAML failed to deserialize.
    #[error(transparent)]
    Yaml(#[from] serde_saphyr::Error),
    /// YAML failed to serialize.
    #[error(transparent)]
    YamlWrite(#[from] serde_saphyr::SerializeError),
    /// JSON failed to serialize or deserialize.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A config failed to load.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// A template failed to render.
    #[error(transparent)]
    Template(#[from] turboshard_plan::PlanError),
    /// An error report failed to render.
    #[error(transparent)]
    Render(#[from] std::fmt::Error),
    /// Something that the test case expected is missing.
    #[error("the case expected something that isn't there")]
    Missing,
}

/// Builds a valid config as JSON. It has a pool with a capacity, a profile,
/// and two capabilities, one with a `uses` step and one with a `run` step.
pub(crate) fn build_base_config() -> Value {
    json!({
        "tasks": ["build"],
        "pools": {
            "a": { "runs-on": "x", "capacity": { "runner-group": "g" } }
        },
        "profiles": { "p": ["a"] },
        "batch": {},
        "plan-hooks": { "h": { "steps": [{ "run": "x" }] } },
        "capabilities": {
            "c": { "steps": [{ "uses": "$/x" }] },
            "s": { "steps": [{ "run": "echo" }] }
        }
    })
}

impl RawConfig {
    /// Serializes the config to YAML and indexes where its keys and values sit.
    pub(crate) fn index_case(&self) -> Result<ConfigSource, CaseError> {
        let yaml = serde_saphyr::to_string(self)?;
        Ok(ConfigSource::index_yaml("c.yml", &yaml)?)
    }

    /// Serializes the config to YAML and loads it, returning `None` when its
    /// names do not resolve.
    pub(crate) fn load_case(&self) -> Result<Option<LoadedConfig>, CaseError> {
        let yaml = serde_saphyr::to_string(self)?;
        Ok(LoadedConfig::parse_config_text("c.yml", &yaml).ok())
    }
}
