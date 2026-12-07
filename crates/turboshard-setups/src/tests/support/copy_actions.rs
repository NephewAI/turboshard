//! This module copies this repository's own actions into a scratch checkout.

use std::io;
use std::path::Path;

use super::test_repo::TestRepo;

/// Copies one of this repository's `.github/actions` into the checkout.
pub(in super::super) fn copy_actions(
    repo: &TestRepo,
    name: &str,
) -> io::Result<()> {
    let from = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../.github/actions")
        .join(name);
    let to = repo.work_dir().join(".github/actions").join(name);
    copy_dir_tree(&from, &to)
}

/// Copies a directory tree.
fn copy_dir_tree(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}
