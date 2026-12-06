//! The config files that live in the repository.

use bolero::TypeGenerator;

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
}

impl RepoConfig {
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
        }
    }
}
