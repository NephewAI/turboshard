//! The packages in the affected scope.

use std::collections::BTreeSet;

use turborepo_query_api::QueryRun;
use turborepo_run::Run;
use turboshard_plan::AffectedScope;

use crate::environment::GitRef;

/// The packages in the affected scope, when there is a base.
pub(super) struct Affectedness(Option<BTreeSet<String>>);

impl Affectedness {
    /// The packages affected since `base`, if there is one.
    pub(super) fn since(
        run: &Run,
        base: Option<&GitRef>,
    ) -> Result<Self, turborepo_query_api::Error> {
        let Some(base) = base else {
            return Ok(Self(None));
        };
        let base = Some(base.as_ref().to_owned());
        let packages = run.calculate_affected_packages(base, None)?;
        Ok(Self(Some(
            packages.keys().map(ToString::to_string).collect(),
        )))
    }

    /// Whether `package` is in the affected scope.
    pub(super) fn scope(&self, package: &str) -> AffectedScope {
        match &self.0 {
            Some(packages) if !packages.contains(package) => {
                AffectedScope::Unaffected
            }
            _ => AffectedScope::Affected,
        }
    }
}
