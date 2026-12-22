//! The git head view, against a real repository.

use std::process::Command;

use super::*;

/// Runs git in `dir`.
fn run_git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .unwrap();
    assert!(status.success());
}

/// Makes a repository with the files tracked.
fn track_files(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    for (path, text) in files {
        let target = dir.path().join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, text).unwrap();
    }
    run_git(dir.path(), &["add", "-A"]);
    dir
}

#[test]
fn the_index_gives_blobs_names_and_text() {
    let dir = track_files(&[
        ("a.txt", "hello\n"),
        ("src/b.ts", "x"),
        ("src/deep/c.ts", "y"),
    ]);
    let head = GitHead::read_index(dir.path()).unwrap();
    assert_eq!(
        head.find_blob("a.txt").unwrap().to_string(),
        "ce013625030ba8dba906f756967f9e9ca394464a"
    );
    assert_eq!(head.find_blob("missing"), None);
    let names = |directory: &str| {
        head.list_names(directory)
            .map(|names| names.into_iter().collect::<Vec<_>>())
    };
    assert_eq!(names(""), Some(vec!["a.txt".to_owned(), "src".to_owned()]));
    assert_eq!(
        names("src"),
        Some(vec!["b.ts".to_owned(), "deep".to_owned()])
    );
    assert_eq!(names("nothing"), None);
    assert_eq!(head.read_text("a.txt"), Some("hello\n".to_owned()));
    assert_eq!(head.read_text("missing"), None);
}

#[test]
fn an_untracked_file_is_not_in_the_view() {
    let dir = track_files(&[("a.txt", "x")]);
    std::fs::write(dir.path().join("loose.txt"), "y").unwrap();
    let head = GitHead::read_index(dir.path()).unwrap();
    assert_eq!(head.find_blob("loose.txt"), None);
}

#[test]
fn a_directory_that_is_no_repository_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    assert!(GitHead::read_index(dir.path()).is_err());
}

/// Removes the object of the blob `path` holds in the repository at `dir`.
fn remove_object(dir: &Path, head: &GitHead, path: &str) {
    let id = head.find_blob(path).unwrap().to_string();
    let (folder, file) = id.split_at(2);
    std::fs::remove_file(dir.join(".git/objects").join(folder).join(file))
        .unwrap();
}

#[test]
fn each_file_is_read_once_and_one_git_does_not_hold_has_no_text() {
    let dir = track_files(&[("a.txt", "one\n"), ("b.txt", "two\n")]);
    let head = GitHead::read_index(dir.path()).unwrap();
    assert_eq!(head.read_text("a.txt"), Some("one\n".to_owned()));
    remove_object(dir.path(), &head, "a.txt");
    remove_object(dir.path(), &head, "b.txt");
    assert_eq!(head.read_text("a.txt"), Some("one\n".to_owned()));
    assert_eq!(head.clone().read_text("a.txt"), Some("one\n".to_owned()));
    assert_eq!(head.read_text("b.txt"), None);
}

#[test]
fn a_file_that_is_not_text_has_no_text_and_later_reads_still_answer() {
    let dir = track_files(&[("a.txt", "x")]);
    std::fs::write(dir.path().join("b.bin"), [0xff, 0xfe]).unwrap();
    run_git(dir.path(), &["add", "-A"]);
    let head = GitHead::read_index(dir.path()).unwrap();
    assert_eq!(head.read_text("b.bin"), None);
    assert_eq!(head.read_text("a.txt"), Some("x".to_owned()));
}

#[test]
fn a_repository_that_vanishes_after_the_index_is_read_has_no_text() {
    let dir = track_files(&[("a.txt", "x")]);
    let head = GitHead::read_index(dir.path()).unwrap();
    drop(dir);
    assert_eq!(head.read_text("a.txt"), None);
}

/// The blob id of an empty file.
const EMPTY_BLOB: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

#[test]
fn a_submodule_and_an_unmerged_file_are_tracked_with_no_blob() {
    let dir = track_files(&[("a.txt", "x")]);
    let submodule = format!("160000,{EMPTY_BLOB},deps/module");
    run_git(
        dir.path(),
        &["update-index", "--add", "--cacheinfo", &submodule],
    );
    let conflict = format!("100644 {EMPTY_BLOB} 2\tfix/b.txt\n");
    let mut staging = Command::new("git")
        .arg("-C")
        .arg(dir.path())
        .args(["update-index", "--index-info"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(
        &mut staging.stdin.take().unwrap(),
        conflict.as_bytes(),
    )
    .unwrap();
    assert!(staging.wait().unwrap().success());
    let head = GitHead::read_index(dir.path()).unwrap();
    for path in ["deps/module", "fix/b.txt"] {
        assert!(head.tracks_file(path), "{path}");
        assert_eq!(head.find_blob(path), None);
    }
    for path in ["deps/module", "deps", "fix"] {
        assert!(head.holds_tracked(path), "{path}");
    }
    assert!(!head.holds_tracked("other"));
}
