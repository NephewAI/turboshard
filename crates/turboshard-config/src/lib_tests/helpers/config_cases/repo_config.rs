//! The list of config files that the repository carries as examples and
//! fixtures.

use bolero::TypeGenerator;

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
