//! Shared test code for the config's properties.

use bolero::TypeGenerator;

use crate::config::{
    ActionRefError, ConfigError, ItemIndex, KeyPath, Loaded, RawConfig,
    ResolveError, SourceText,
};
use crate::environment::{EnvironmentError, InputError};

/// What can go wrong in a property, besides its assertions.
#[derive(Debug, thiserror::Error)]
pub enum CaseError {
    /// YAML in or out.
    #[error(transparent)]
    Yaml(#[from] serde_yaml_ng::Error),
    /// JSON in or out.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    /// A config that doesn't load.
    #[error(transparent)]
    Config(#[from] ConfigError),
    /// An input that doesn't parse.
    #[error(transparent)]
    Input(#[from] InputError),
    /// An environment that doesn't build.
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    /// An action that doesn't parse.
    #[error(transparent)]
    Action(#[from] ActionRefError),
    /// Something the case expected is missing.
    #[error("the case expected something that isn't there")]
    Missing,
}

/// A config file that lives in the repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum RepoConfig {
    /// `examples/acme-ui`.
    AcmeUi,
    /// `examples/nephew`.
    Nephew,
    /// `examples/orbit`.
    Orbit,
    /// `examples/reference`.
    Reference,
    /// `tests/fixtures/contract`.
    Contract,
    /// `tests/fixtures/kitchen-sink`.
    KitchenSink,
    /// The GitHub test's sandbox.
    Sandbox,
}

/// The directory the repository's example and fixture configs sit under.
macro_rules! repo_file {
    ($path:literal) => {
        include_str!(concat!(
            "../../../../../",
            $path,
            "/.github/turboshard.yml"
        ))
    };
}

impl RepoConfig {
    /// The file's text.
    pub(crate) fn text(self) -> &'static str {
        match self {
            Self::AcmeUi => repo_file!("examples/acme-ui"),
            Self::Nephew => repo_file!("examples/nephew"),
            Self::Orbit => repo_file!("examples/orbit"),
            Self::Reference => repo_file!("examples/reference"),
            Self::Contract => repo_file!("tests/fixtures/contract"),
            Self::KitchenSink => repo_file!("tests/fixtures/kitchen-sink"),
            Self::Sandbox => repo_file!("tests/e2e/github/sandbox"),
        }
    }

    /// The file, loaded.
    pub fn load(self) -> Result<Loaded, ConfigError> {
        let text = SourceText::from(self.text().to_owned());
        Loaded::parse(&"turboshard.yml".into(), text)
    }
}

/// The rule a resolve error enforces, without its details.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    /// A pool's list names no capability.
    UnknownCapability,
    /// A profile names no pool.
    UnknownPool,
    /// A profile lists nothing.
    EmptyProfile,
    /// No pools, or no tasks.
    Missing,
}

impl Rule {
    /// The rule an error enforces.
    pub fn of(error: &ResolveError) -> Self {
        match error {
            ResolveError::UnknownCapability { .. } => Self::UnknownCapability,
            ResolveError::UnknownPool { .. } => Self::UnknownPool,
            ResolveError::EmptyProfile { .. } => Self::EmptyProfile,
            ResolveError::NoPools { .. } | ResolveError::NoTasks { .. } => {
                Self::Missing
            }
        }
    }
}

/// A rule a config breaks, and the path of the key it breaks it at.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Broken {
    /// The rule.
    pub rule: Rule,
    /// Where, as a path.
    pub path: KeyPath,
}

impl Broken {
    /// Every rule the names in a config break, worked out from the config alone.
    pub fn all(raw: &RawConfig) -> Vec<Self> {
        let mut broken = Self::capabilities(raw);
        broken.extend(Self::profiles(raw));
        broken.sort();
        broken
    }

    /// Whether a name is a capability the config can use.
    fn known(raw: &RawConfig, name: &turboshard_plan::CapName) -> bool {
        let builtin = turboshard_plan::BuiltinHost::ALL
            .iter()
            .any(|host| host.name() == *name);
        builtin || raw.capabilities.contains_key(name)
    }

    /// The names in `has` and `refuses` that name nothing.
    fn capabilities(raw: &RawConfig) -> Vec<Self> {
        let root = KeyPath::root();
        let mut broken = Vec::new();
        for (pool, config) in &raw.pools {
            let base = root.key("pools").key(pool.0.clone());
            let lists = [("has", &config.has), ("refuses", &config.refuses)];
            for (list, names) in lists {
                let unknown = names
                    .iter()
                    .enumerate()
                    .filter(|(_, name)| !Self::known(raw, name));
                broken.extend(unknown.map(|(index, _)| Self {
                    rule: Rule::UnknownCapability,
                    path: base.key(list).item(ItemIndex(index)),
                }));
            }
        }
        broken
    }

    /// The profiles that are empty or name no pool.
    fn profiles(raw: &RawConfig) -> Vec<Self> {
        let root = KeyPath::root();
        let mut broken = Vec::new();
        for (profile, pools) in &raw.profiles {
            let base = root.key("profiles").key(profile.0.clone());
            if pools.is_empty() {
                broken.push(Self {
                    rule: Rule::EmptyProfile,
                    path: base.clone(),
                });
            }
            let unknown = pools
                .iter()
                .enumerate()
                .filter(|(_, name)| !raw.pools.contains_key(*name));
            broken.extend(unknown.map(|(index, _)| Self {
                rule: Rule::UnknownPool,
                path: base.item(ItemIndex(index)),
            }));
        }
        broken
    }
}

/// A broken config whose message is a documented sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Sample {
    /// A misspelt capability in a pool's `has`.
    MisspeltCapability,
    /// A profile naming a pool that isn't there.
    UnknownPool,
    /// A profile with no pools.
    EmptyProfile,
    /// A capability with nothing in it.
    EmptyCapability,
    /// A capability with a setup and steps.
    SetupAndSteps,
    /// A host with a setup time.
    HostWithSeconds,
    /// A capacity with two probes.
    TwoProbes,
    /// A capacity with no probe.
    NoProbe,
    /// A misspelt key.
    MisspeltKey,
    /// An action pinned to a tag.
    UnpinnedAction,
    /// A Docker action.
    DockerAction,
    /// A max of zero.
    ZeroMax,
    /// An unclosed template.
    BadTemplate,
    /// A version other than 1.
    WrongVersion,
    /// No pools.
    NoPools,
    /// A step with neither `uses` nor `run`.
    EmptyStep,
}

/// The head of every sample: the version, the tasks and one pool.
const HEAD: &str = "version: 1\nturbo: { tasks: [build] }\n";

/// A pool that is fine.
const POOL: &str = "pools:\n  a: { runs-on: x }\n";

/// A capability the pool misspells.
const MISSPELT_CAPABILITY: &str = concat!(
    "capabilities:\n  browser: { host: true }\n",
    "pools:\n  a:\n    runs-on: x\n    has: [linux, brwoser]\n",
);

/// A profile with a pool that isn't there.
const UNKNOWN_POOL: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "profiles:\n  default: [ubunto]\n",
);

/// A profile with no pools.
const EMPTY_PROFILE: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "profiles:\n  quick: []\n",
);

/// A capability with nothing in it.
const EMPTY_CAPABILITY: &str = "capabilities:\n  shader-cache: {}\n";

/// A capability with a setup and steps.
const SETUP_AND_STEPS: &str = concat!(
    "capabilities:\n  db:\n    setup: $/.github/actions/db\n",
    "    steps:\n      - run: echo\n",
);

/// A host with a setup time.
const HOST_WITH_SECONDS: &str =
    "capabilities:\n  kvm: { host: true, setup-seconds: 5 }\n";

/// A capacity with two probes.
const TWO_PROBES: &str = concat!(
    "pools:\n  box:\n    runs-on: x\n",
    "    capacity: { runner-group: box, repo-runners: true }\n",
);

/// A capacity with no probe.
const NO_PROBE: &str = concat!(
    "pools:\n  box:\n    runs-on: x\n",
    "    capacity: { reserve: 1 }\n",
);

/// A key a pool doesn't have.
const MISSPELT_KEY: &str = "pools:\n  a:\n    runs-on: x\n    prioritty: 5\n";

/// An action pinned to a tag.
const UNPINNED_ACTION: &str = concat!(
    "capabilities:\n  cache:\n    steps:\n",
    "      - uses: actions/cache@v4\n",
);

/// A Docker action.
const DOCKER_ACTION: &str =
    "capabilities:\n  db:\n    setup: docker://postgres:16\n";

/// A template that never closes.
const BAD_TEMPLATE: &str = "env:\n  WORKERS: \"{workers\"\n";

/// A step with neither `uses` nor `run`.
const EMPTY_STEP: &str =
    "capabilities:\n  x:\n    steps:\n      - name: nothing\n";

impl Sample {
    /// The config text, after its head.
    fn body(self) -> String {
        let text = match self {
            Self::MisspeltCapability => MISSPELT_CAPABILITY,
            Self::UnknownPool => UNKNOWN_POOL,
            Self::EmptyProfile => EMPTY_PROFILE,
            Self::EmptyCapability => EMPTY_CAPABILITY,
            Self::SetupAndSteps => SETUP_AND_STEPS,
            Self::HostWithSeconds => HOST_WITH_SECONDS,
            Self::TwoProbes => TWO_PROBES,
            Self::NoProbe => NO_PROBE,
            Self::MisspeltKey => MISSPELT_KEY,
            Self::UnpinnedAction => UNPINNED_ACTION,
            Self::DockerAction => DOCKER_ACTION,
            Self::ZeroMax => "max: 0\n",
            Self::BadTemplate => BAD_TEMPLATE,
            Self::WrongVersion => POOL,
            Self::NoPools => "pools: {}\n",
            Self::EmptyStep => EMPTY_STEP,
        };
        text.to_owned()
    }

    /// The config text.
    pub(crate) fn yaml(self) -> String {
        let head = match self {
            Self::WrongVersion => HEAD.replace("version: 1", "version: 2"),
            _ => HEAD.to_owned(),
        };
        let body = self.body();
        let pool = if body.contains("pools:") { "" } else { POOL };
        format!("{head}{body}{pool}")
    }

    /// The report the user reads: the error, then its suggestion.
    pub(crate) fn report(self) -> Result<String, CaseError> {
        let text = SourceText::from(self.yaml());
        let loaded = Loaded::parse(&".github/turboshard.yml".into(), text);
        let error = loaded.err().ok_or(CaseError::Missing)?;
        let advice = error.suggestion().map_or_else(String::new, |advice| {
            format!("\n\nSuggestion: {advice}")
        });
        Ok(format!("{error}{advice}\n"))
    }
}

impl RawConfig {
    /// The config as written, and loaded; none when its names don't resolve.
    pub(crate) fn loaded(&self) -> Result<Option<Loaded>, CaseError> {
        let yaml = serde_yaml_ng::to_string(self)?;
        let text = SourceText::from(yaml);
        Ok(Loaded::parse(&"c.yml".into(), text).ok())
    }
}

impl SourceText {
    /// The text a span covers; empty when it lies outside the text.
    pub(crate) fn covered(&self, span: super::super::ByteSpan) -> &str {
        self.0.get(span.start.0..span.end.0).unwrap_or_default()
    }
}
