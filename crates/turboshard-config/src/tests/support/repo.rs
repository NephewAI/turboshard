//! The config files that live in the repository.

use bolero::TypeGenerator;

use crate::{ConfigError, LoadedConfig, SourceText};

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
    pub(crate) fn file_text(self) -> &'static str {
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

    /// The file's path from the crate's directory.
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
            Self::Sandbox => {
                "../../tests/e2e/github/sandbox/.github/turboshard.yml"
            }
        }
    }

    /// The file, loaded.
    pub fn load_file(self) -> Result<LoadedConfig, ConfigError> {
        let text = SourceText::from(self.file_text().to_owned());
        LoadedConfig::parse_config_text(&"turboshard.yml".into(), text)
    }
}
