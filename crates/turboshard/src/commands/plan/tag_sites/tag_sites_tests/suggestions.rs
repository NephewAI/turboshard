//! Properties of the name that a refused tag most likely meant.

use std::collections::BTreeMap;
use std::path::Path;

use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::{BeforeTagError, CapName, PlanError, PoolName};

use super::helpers::refused_tags::{TagSite, find_tag_problem};
use crate::commands::plan::tag_sites::TagSites;

/// A misspelling of a name that the config knows.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum TypoCase {
    /// `brwoser` for `browser`.
    Browser,
    /// `macoss` for `macos`.
    Macos,
    /// `postgress` for `postgres`.
    Postgres,
}

/// The kind of name that the typo is in.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum SuggestionTarget {
    /// A capability named in `needs:`.
    Capability,
    /// A capability named in `before:`.
    BeforeCapability,
    /// A pool named in `pool:`.
    Pool,
}

impl SuggestionTarget {
    /// Builds the error for `given`, when `meant` is a known name.
    fn build_error_for_typo(self, given: &str, meant: &str) -> PlanError {
        let names = || vec![String::from("zzz"), String::from(meant)];
        let task = TagSite::task_key();
        match self {
            Self::Pool => PlanError::UnknownPool {
                name: PoolName::from(given),
                task,
                pools: names().iter().map(|n| n.as_str().into()).collect(),
            },
            Self::Capability => PlanError::UnknownCapability {
                name: CapName::from(given),
                task,
                known: names().iter().map(|n| n.as_str().into()).collect(),
            },
            Self::BeforeCapability => {
                PlanError::BeforeTag(BeforeTagError::Unknown {
                    name: CapName::from(given),
                    task,
                    known: names().iter().map(|n| n.as_str().into()).collect(),
                })
            }
        }
    }
}

impl TypoCase {
    /// Gives the misspelling and the name that was meant.
    const fn to_name_pair(self) -> (&'static str, &'static str) {
        match self {
            Self::Browser => ("brwoser", "browser"),
            Self::Macos => ("macoss", "macos"),
            Self::Postgres => ("postgress", "postgres"),
        }
    }
}

#[test]
fn a_misspelt_name_is_met_with_the_one_meant() {
    check!()
        .exhaustive()
        .with_type::<(TypoCase, SuggestionTarget)>()
        .for_each(|(typo, which)| {
            let (given, meant) = typo.to_name_pair();
            let error = which.build_error_for_typo(given, meant);
            let dirs = BTreeMap::default();
            let failure =
                TagSites::new(Path::new(""), &dirs).blame_error_on_tag(error);
            let problem = find_tag_problem(failure);
            let hint = format!("did you mean `{meant}`?");
            let help = problem.and_then(|problem| problem.help);
            assert_eq!(help, Some(hint));
        });
}

#[test]
fn an_unknown_overlay_has_no_name_to_suggest() {
    check!().with_type::<TagSite>().for_each(|site| {
        let dirs = BTreeMap::default();
        let overlay = PlanError::UnknownOverlay {
            name: site.name.0.as_str().into(),
            task: TagSite::task_key(),
        };
        let failure =
            TagSites::new(Path::new(""), &dirs).blame_error_on_tag(overlay);
        assert_eq!(
            find_tag_problem(failure).map(|problem| problem.help),
            Some(None)
        );
    });
}
