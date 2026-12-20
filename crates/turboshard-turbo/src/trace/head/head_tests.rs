//! The git head view, against a real repository.

use std::process::Command;

use super::*;

/// Runs git in `dir`.
fn run_git(dir: &Path, args: &[&str]) {
    let status =
        Command::new("git").arg("-C").arg(dir).args(args).status().unwrap();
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
    assert_eq!(head.read_text("a.txt"), Some(b"hello\n".to_vec()));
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

#[test]
fn the_memory_view_lists_names_like_the_index_does() {
    let head = MemoryHead::default()
        .with_file("a.txt", b"x")
        .with_file("src/b.ts", b"y")
        .with_file("src/deep/c.ts", b"z");
    assert_eq!(head.list_names("src").unwrap().len(), 2);
    assert_eq!(head.list_names("").unwrap().len(), 2);
    assert_eq!(head.list_names("nope"), None);
    assert_eq!(head.read_text("a.txt"), Some(b"x".to_vec()));
}
