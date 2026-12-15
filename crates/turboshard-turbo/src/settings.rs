//! The `TURBO_*` settings that turbo's config resolves from, and the run setup
//! built on them.

use std::collections::HashMap;
use std::ffi::OsString;

mod setup;

pub(crate) use self::setup::{RunSetup, has_remote_store};

/// # Turbo Settings
///
/// The `TURBO_*` environment variables, as name and value pairs, that turbo's
/// config resolves its remote cache and affected base from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurboSettings(Vec<(String, String)>);

impl TurboSettings {
    /// The name of the variable that holds the affected base.
    const SCM_BASE: &'static str = "TURBO_SCM_BASE";

    /// The names of the `TURBO_*` variables that turbo's config reads and
    /// turboshard forwards.
    pub const FORWARDED_NAMES: &'static [&'static str] = &[
        "TURBO_API",
        "TURBO_TEAMID",
        "TURBO_TEAM",
        "TURBO_TOKEN",
        Self::SCM_BASE,
    ];

    /// # Affected Base
    ///
    /// Returns the git ref from `TURBO_SCM_BASE`, or `None` when the variable
    /// is unset or empty.
    #[must_use]
    pub fn scm_base(&self) -> Option<&str> {
        self.0
            .iter()
            .find(|(name, _)| name.as_str() == Self::SCM_BASE)
            .map(|(_, value)| value.as_str())
            .filter(|value| !value.is_empty())
    }

    /// Returns the variables with lowercased names, which is how turbo's config
    /// reads them.
    fn lowercase_keys(&self) -> HashMap<OsString, OsString> {
        let lower = |(name, value): &(String, String)| {
            let name = name.as_str().to_ascii_lowercase();
            (OsString::from(name), OsString::from(value.as_str()))
        };
        self.0.iter().map(lower).collect()
    }
}

impl FromIterator<(String, String)> for TurboSettings {
    fn from_iter<Pairs: IntoIterator<Item = (String, String)>>(
        pairs: Pairs,
    ) -> Self {
        Self(pairs.into_iter().collect())
    }
}

#[cfg(test)]
mod settings_tests;
