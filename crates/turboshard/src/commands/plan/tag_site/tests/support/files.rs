//! Writing a site's files and reading the spot a literal sits at.

use std::fs;
use std::path::Path;

use super::super::layout::Layout;
use super::Site;
use turboshard_setups::protocol::SourcePlace;

/// The 1-based line and column's character.
pub(in super::super) fn char_at(
    text: &str,
    line: u32,
    column: u32,
) -> Option<char> {
    let line = usize::try_from(line.checked_sub(1)?).ok()?;
    let column = usize::try_from(column.checked_sub(1)?).ok()?;
    text.split('\n').nth(line)?.chars().nth(column)
}

/// Writes the site's files under `root`.
pub(in super::super) fn write_site(
    site: &Site,
    root: &Path,
) -> std::io::Result<SourcePlace> {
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
