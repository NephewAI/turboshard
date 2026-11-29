//! Where turboshard runs, and whether colour is wanted.

use bolero_generator::TypeGenerator;

use super::var::Var;
use super::vars::Vars;

/// Where turboshard runs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, TypeGenerator)]
pub enum Host {
    /// A GitHub Actions runner, where `GITHUB_ACTIONS` is `true`.
    Github,
    /// Anywhere else, such as a developer's machine.
    #[default]
    Local,
}

/// Whether `NO_COLOR` asks for plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum NoColor {
    /// `NO_COLOR` is set and not empty.
    Requested,
    /// Anything else.
    Unset,
}

impl Host {
    /// The host `GITHUB_ACTIONS` names: `true` is GitHub.
    pub(super) fn of(value: Option<&str>) -> Self {
        if value.is_some_and(|text| text.parse() == Ok(true)) {
            Self::Github
        } else {
            Self::Local
        }
    }

    /// Where this is running, from `GITHUB_ACTIONS`.
    pub(super) fn read(vars: &Vars) -> Self {
        Self::of(vars.get(Var::ACTIONS).map(AsRef::as_ref))
    }
}

impl NoColor {
    /// Whether `NO_COLOR` asks for plain text: set, and not empty.
    pub(super) fn read(vars: &Vars) -> Self {
        let set = vars
            .get(Var::NO_COLOR)
            .is_some_and(|v| !v.as_str().is_empty());
        if set { Self::Requested } else { Self::Unset }
    }
}

#[cfg(test)]
mod tests;
