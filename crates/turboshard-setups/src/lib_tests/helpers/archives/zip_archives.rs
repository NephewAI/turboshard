//! This module builds zip archives as GitHub serves them.

use std::io::{self, Write};

use crate::RepoZipball;

/// A file of a repository: its path, its bytes and its Unix mode.
pub(crate) type ModedFile<'a> = (&'a str, &'a [u8], u32);

/// Builds the archive of `files` under the top directory `root`, with
/// directories too.
pub(crate) fn build_archive(root: &str, files: &[ModedFile]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    let plain = zip::write::SimpleFileOptions::default();
    writer.add_directory(format!("{root}/"), plain).ok();
    for (path, bytes, mode) in files {
        for (end, _) in path.rmatch_indices('/') {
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

/// Builds the archive of a repository that holds these files, all of mode
/// 0o644.
pub(crate) fn build_zipball(files: &[(&str, &str)]) -> RepoZipball {
    let moded: Vec<ModedFile> = files
        .iter()
        .map(|(path, text)| (*path, text.as_bytes(), 0o644))
        .collect();
    RepoZipball(bytes::Bytes::from(build_archive("o-r-abc", &moded)))
}
