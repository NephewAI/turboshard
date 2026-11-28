//! The places refused tags are found at.

use std::fs;
use std::path::Path;

use bolero::check;

use super::kinds::Home;
use super::layout::Layout;
use super::support::{Site, problem};
use crate::commands::plan::PlanFailure;
use crate::commands::plan::tag_site::TagSites;
use crate::exit::{Classified, Exit, Location};
use crate::turbo::graph::PackageDirs;

/// Writes the site's files under `root`.
fn write(site: &Site, root: &Path) -> std::io::Result<Location> {
    let (files, at) = Layout(site).files();
    for file in files {
        let path = root.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, file.text)?;
    }
    Ok(at)
}

#[test]
fn a_refused_tag_is_reported_at_its_literal() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let at = write(site, dir.path())?;
        let dirs = Site::dirs();
        let failure = TagSites::new(dir.path(), &dirs).blame(site.error());
        assert_eq!(failure.exit(), Exit::Config);
        assert_eq!(failure.location(), Some(at.clone()), "{site:?}");
        let Location { file, line, column } = at;
        let tail = format!(", at {file}:{line}:{column}");
        let shown = problem(failure).map(|problem| problem.to_string());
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
        assert_eq!(failure.location(), None);
        let shown = problem(failure)
            .map(|problem| (problem.to_string(), problem.error.to_string()));
        assert!(shown.is_some_and(|(shown, said)| shown == said));
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_package_the_graph_lacks_has_no_place() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        write(site, dir.path())?;
        let dirs = PackageDirs::default();
        let failure = TagSites::new(dir.path(), &dirs).blame(site.error());
        assert_eq!(failure.location(), None);
        Ok::<(), std::io::Error>(())
    });
}

#[test]
fn a_package_at_the_root_reads_the_root_file_alone() {
    check!().with_type::<Site>().for_each(|site| {
        let dir = tempfile::tempdir()?;
        let at = write(site, dir.path())?;
        let rooted: PackageDirs =
            [(Site::package(), "".into())].into_iter().collect();
        let failure = TagSites::new(dir.path(), &rooted).blame(site.error());
        let expected = (site.home == Home::Root).then_some(at);
        assert_eq!(failure.location(), expected, "{site:?}");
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
