//! When entries were created, as the kernel tells it.

use super::*;

#[test]
fn an_entry_was_created_when_the_standard_library_says() {
    let dir = tempfile::tempdir().unwrap();
    let link = dir.path().join("link");
    std::os::unix::fs::symlink("missing", &link).unwrap();
    for path in [dir.path(), &link] {
        let born = std::fs::symlink_metadata(path).unwrap().created();
        assert_eq!(read_birth_time(path), Some(born.unwrap()));
    }
    assert_eq!(read_birth_time(&dir.path().join("missing")), None);
}
