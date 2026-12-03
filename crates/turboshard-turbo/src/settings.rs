//! What turbo's config resolves, and the run builder's input.

use std::collections::HashMap;
use std::ffi::OsString;

mod run_setup;

pub(crate) use self::run_setup::RunSetup;

/// The `TURBO_*` values turbo's config resolves its remote cache from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurboSettings(Vec<(String, String)>);

impl TurboSettings {
    /// The variable that names the affected base.
    const SCM_BASE: &'static str = "TURBO_SCM_BASE";

    /// The `TURBO_*` variables turbo's config reads that turboshard passes on.
    pub const FORWARDED_NAMES: &'static [&'static str] = &[
        "TURBO_API",
        "TURBO_TEAMID",
        "TURBO_TEAM",
        "TURBO_TOKEN",
        Self::SCM_BASE,
    ];

    /// The affected base from `TURBO_SCM_BASE`, unless it is unset or empty.
    #[must_use]
    pub fn scm_base(&self) -> Option<&str> {
        self.0
            .iter()
            .find(|(name, _)| name.as_str() == Self::SCM_BASE)
            .map(|(_, value)| value.as_str())
            .filter(|value| !value.is_empty())
    }

    /// The variables with lowercased names, as turbo's config reads them.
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
mod tests;
