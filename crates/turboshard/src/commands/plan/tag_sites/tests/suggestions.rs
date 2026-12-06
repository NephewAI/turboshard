//! The name a refused tag likely meant.

use std::path::Path;

use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::{CapName, CommaList, PlanError, PoolName};

use super::support::{TagSite, find_tag_problem};
use crate::commands::plan::tag_sites::TagSites;
use turboshard_turbo::graph::PackageDirs;

/// A misspelling of a name the config knows.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum TypoCase {
    /// `brwoser` for `browser`.
    Browser,
    /// `macoss` for `macos`.
    Macos,
    /// `postgress` for `postgres`.
    Postgres,
}

/// Which name the typo is in.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum SuggestionTarget {
    /// A capability of `needs:`.
    Capability,
    /// A pool of `pool:`.
    Pool,
}

impl SuggestionTarget {
    /// The error for `given`, when `meant` is known.
    fn build_error_for_typo(self, given: &str, meant: &str) -> PlanError {
        let names = || vec![String::from("zzz"), String::from(meant)];
        let task = TagSite::task_key();
        match self {
            Self::Pool => PlanError::UnknownPool {
                name: PoolName::from(given),
                task,
                pools: CommaList(
                    names().iter().map(|n| n.as_str().into()).collect(),
                ),
            },
            Self::Capability => PlanError::UnknownCapability {
                name: CapName::from(given),
                task,
                known: CommaList(
                    names().iter().map(|n| n.as_str().into()).collect(),
                ),
            },
        }
    }
}

impl TypoCase {
    /// The misspelling and the name meant.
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
            let dirs = PackageDirs::default();
            let failure =
                TagSites::new(Path::new(""), &dirs).blame_error_on_tag(error);
            let problem = find_tag_problem(failure);
            let near =
                problem.as_ref().and_then(|problem| problem.near.as_ref());
            assert_eq!(near.map(AsRef::<str>::as_ref), Some(meant));
            let shown = problem.map(|problem| problem.to_string());
            let hint = format!("(did you mean `{meant}`?)");
            assert!(shown.is_some_and(|shown| shown.contains(&hint)));
        });
}

#[test]
fn an_unknown_overlay_has_no_name_to_suggest() {
    check!().with_type::<TagSite>().for_each(|site| {
        let dirs = PackageDirs::default();
        let overlay = PlanError::UnknownOverlay {
            name: site.name.0.as_str().into(),
            task: TagSite::task_key(),
        };
        let failure =
            TagSites::new(Path::new(""), &dirs).blame_error_on_tag(overlay);
        assert_eq!(
            find_tag_problem(failure).map(|problem| problem.near),
            Some(None)
        );
    });
}
