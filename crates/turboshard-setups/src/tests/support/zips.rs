//! Zip archives as GitHub serves them.

use std::collections::BTreeMap;
use std::io::{self, Write};

use crate::RepoZipball;

/// Numbered files' contents.
pub(in super::super) type NumberedFile = (u8, Vec<u8>);

/// A file name and its bytes.
type NamedContents = (String, Vec<u8>);

/// A file's path in the repository, its bytes and its Unix mode.
pub(in super::super) type ModedFile = (String, Vec<u8>, u32);

/// Zip archives as GitHub serves them.
pub(in super::super) struct ZipArchives;

impl ZipArchives {
    /// The archive of `files` under the top directory `root`, directories too.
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

    /// The archive: one top directory holding `f<n>`, the last write winning.
    pub(in super::super) fn from_numbered(
        files: &[NumberedFile],
    ) -> RepoZipball {
        let named = Self::to_expected_entries(files);
        let moded: Vec<ModedFile> = named
            .into_iter()
            .map(|(name, bytes)| (name, bytes, 0o644))
            .collect();
        RepoZipball(bytes::Bytes::from(Self::build_archive("o-r-abc", &moded)))
    }

    /// The archive of a repository holding these text files, directories too.
    pub(in super::super) fn build_tree(files: &[(&str, String)]) -> Vec<u8> {
        let moded: Vec<ModedFile> = files
            .iter()
            .map(|(path, text)| {
                ((*path).to_owned(), text.clone().into_bytes(), 0o644)
            })
            .collect();
        Self::build_archive("top", &moded)
    }

    /// What unpacking should leave: name and bytes.
    pub(in super::super) fn to_expected_entries(
        files: &[NumberedFile],
    ) -> Vec<NamedContents> {
        let last: BTreeMap<u8, Vec<u8>> = files.iter().cloned().collect();
        last.into_iter()
            .map(|(n, bytes)| (format!("f{n}"), bytes))
            .collect()
    }
}
