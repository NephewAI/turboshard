//! The places refused tags are found at.

use bolero::check;
use bolero_generator::TypeGenerator;
use std::collections::BTreeMap;

use super::support::{TagHome, TagPlace, TagSite, find_tag_problem};
use crate::commands::plan::PlanCommandError;
use crate::commands::plan::tag_sites::TagSites;
use crate::diagnostic_report::DiagnosticReport;
use crate::environment::NoColor;

/// Why no file can place the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Gap {
    /// The checkout has no turbo.json.
    NoFiles,
    /// The graph lacks the package.
    NoPackage,
}

#[test]
fn a_refused_tag_is_reported_at_its_literal() {
    check!().with_type::<TagSite>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let at = site.write_site(dir.path())?;
        let dirs = TagSite::package_dirs();
        let failure = TagSites::new(dir.path(), &dirs)
            .blame_error_on_tag(site.plan_error());
        let found = find_tag_problem(failure);
        let placed = found.as_ref().and_then(TagPlace::of_problem);
        assert_eq!(placed, Some(at.clone()), "{site:?}");
        let drawn = found.map(|found| {
            DiagnosticReport(&found).render_report(NoColor::Requested)
        });
        assert!(drawn.is_some_and(|drawn| drawn.contains(&at.to_header())));
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_tag_nothing_places_has_no_place() {
    check!()
        .with_type::<(TagSite, Gap)>()
        .for_each(|(site, gap)| {
            let dir = tempfile::tempdir()?;
            let (dirs, written) = match gap {
                Gap::NoFiles => (TagSite::package_dirs(), false),
                Gap::NoPackage => (BTreeMap::default(), true),
            };
            written.then(|| site.write_site(dir.path())).transpose()?;
            let failure = TagSites::new(dir.path(), &dirs)
                .blame_error_on_tag(site.plan_error());
            let found = find_tag_problem(failure);
            assert!(found.as_ref().is_some_and(|found| {
                found.at.is_none() && found.src.is_none()
            }));
            let shown =
                found.map(|found| (found.to_string(), found.error.to_string()));
            assert!(shown.is_some_and(|(shown, said)| shown == said));
            Ok::<(), std::io::Error>(())
        });
}

#[test]
fn a_package_at_the_root_reads_the_root_file_alone() {
    check!().with_type::<TagSite>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let at = site.write_site(dir.path())?;
        let rooted: BTreeMap<_, _> = [(TagSite::package_name(), String::new())]
            .into_iter()
            .collect();
        let failure = TagSites::new(dir.path(), &rooted)
            .blame_error_on_tag(site.plan_error());
        let expected = (site.home == TagHome::Root).then_some(at);
        let placed = find_tag_problem(failure)
            .as_ref()
            .and_then(TagPlace::of_problem);
        assert_eq!(placed, expected, "{site:?}");
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn an_error_that_refuses_no_tag_is_left_alone() {
    check!().with_type::<TagSite>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let dirs = TagSite::package_dirs();
        let failure = TagSites::new(dir.path(), &dirs)
            .blame_error_on_tag(site.untagged_plan_error());
        assert!(matches!(failure, PlanCommandError::Plan(_)), "{failure:?}");
        Ok::<(), std::io::Error>(())
    });
}
