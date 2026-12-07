//! This module builds zip archives as GitHub serves them.

use std::collections::BTreeMap;
use std::io::{self, Write};

use crate::RepoZipball;

/// The contents of numbered files.
pub(in super::super) type NumberedFile = (u8, Vec<u8>);

/// A file name paired with its bytes.
type NamedContents = (String, Vec<u8>);

/// The path of a file in the repository, with its bytes and its Unix mode.
pub(in super::super) type ModedFile = (String, Vec<u8>, u32);

/// Builds the archive of `files` under the top directory `root`, with
/// directories too.
pub(in super::super) fn build_archive(
    root: &str,
    files: &[ModedFile],
) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    let plain = zip::write::SimpleFileOptions::default();
    writer.add_directory(format!("{root}/"), plain).ok();
    for (path, bytes, mode) in files {
        let dirs = path.rmatch_indices('/').map(|(at, _)| at);
        for end in dirs {
            let dir = path.get(..end).unwrap_or_default();
            writer.add_directory(format!("{root}/{dir}/"), plain).ok();
        }
        let options = plain.external_attributes(mode << 16);
        writer.start_file(format!("{root}/{path}"), options).ok();
        writer.write_all(bytes).ok();
    }
    writer
        .finish()
        .map(io::Cursor::into_inner)
        .unwrap_or_default()
}

/// Builds the archive with one top directory that holds `f<n>`, where the last
/// write wins.
pub(in super::super) fn build_numbered_zipball(
    files: &[NumberedFile],
) -> RepoZipball {
    let moded: Vec<ModedFile> = list_expected_entries(files)
        .into_iter()
        .map(|(name, bytes)| (name, bytes, 0o644))
        .collect();
    RepoZipball(bytes::Bytes::from(build_archive("o-r-abc", &moded)))
}

/// Builds the archive of a repository that holds these text files, with
/// directories too.
pub(in super::super) fn build_tree(files: &[(&str, String)]) -> Vec<u8> {
    let moded: Vec<ModedFile> = files
        .iter()
        .map(|(path, text)| {
            ((*path).to_owned(), text.clone().into_bytes(), 0o644)
        })
        .collect();
    build_archive("top", &moded)
}

/// Lists what unpacking should leave, as names with bytes.
pub(in super::super) fn list_expected_entries(
    files: &[NumberedFile],
) -> Vec<NamedContents> {
    let last: BTreeMap<u8, Vec<u8>> = files.iter().cloned().collect();
    last.into_iter()
        .map(|(n, bytes)| (format!("f{n}"), bytes))
        .collect()
}
