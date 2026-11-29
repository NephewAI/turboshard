//! The places refused tags are found at.

use bolero::check;

use super::kinds::Home;
use super::support::{Site, problem, write_site};
use crate::commands::plan::PlanFailure;
use crate::commands::plan::tag_site::TagSites;
use turboshard_turbo::graph::PackageDirs;

#[test]
fn a_refused_tag_is_reported_at_its_literal() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let at = write_site(site, dir.path())?;
        let dirs = Site::dirs();
        let failure = TagSites::new(dir.path(), &dirs).blame(site.error());
        let found = problem(failure);
        let placed = found.as_ref().and_then(|found| found.at.clone());
        assert_eq!(placed, Some(at.clone()), "{site:?}");
        let tail = format!(", at {at}");
        let shown = found.map(|found| found.to_string());
        assert!(shown.is_some_and(|shown| shown.ends_with(&tail)));
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_tag_no_file_writes_has_no_place() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let dirs = Site::dirs();
        let failure = TagSites::new(dir.path(), &dirs).blame(site.error());
        let found = problem(failure);
        assert_eq!(found.as_ref().and_then(|found| found.at.clone()), None);
        let shown =
            found.map(|found| (found.to_string(), found.error.to_string()));
        assert!(shown.is_some_and(|(shown, said)| shown == said));
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_package_the_graph_lacks_has_no_place() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        write_site(site, dir.path())?;
        let dirs = PackageDirs::default();
        let failure = TagSites::new(dir.path(), &dirs).blame(site.error());
        assert_eq!(problem(failure).and_then(|found| found.at), None);
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_package_at_the_root_reads_the_root_file_alone() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let at = write_site(site, dir.path())?;
        let rooted: PackageDirs =
            [(Site::package(), String::new())].into_iter().collect();
        let failure = TagSites::new(dir.path(), &rooted).blame(site.error());
        let expected = (site.home == Home::Root).then_some(at);
        let placed = problem(failure).and_then(|found| found.at);
        assert_eq!(placed, expected, "{site:?}");
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn an_error_that_refuses_no_tag_is_left_alone() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let dirs = Site::dirs();
        let failure = TagSites::new(dir.path(), &dirs).blame(site.untagged());
        assert!(matches!(failure, PlanFailure::Plan(_)), "{failure:?}");
        Ok::<(), std::io::Error>(())
    });
}
