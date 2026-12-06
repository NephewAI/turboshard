//! Writing a site's files and reading the spot a literal sits at.

use std::fs;
use std::path::Path;

use super::super::layout::TagLayout;
use super::TagPlace;
use super::TagSite;

/// Writes the site's files under `root`.
pub(in super::super) fn write_site(
    site: &TagSite,
    root: &Path,
) -> std::io::Result<TagPlace> {
    let (files, at) = TagLayout(site).write_layout();
    for file in files {
        let path = root.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, file.text)?;
    }
    Ok(at)
}
