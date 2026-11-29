//! Zip archives as GitHub serves them.

use std::collections::BTreeMap;
use std::io::{self, Write};

use crate::actions::api::Zipball;

/// Numbered files' contents.
pub(in super::super) type Numbered = (u8, Vec<u8>);

/// A file name and its bytes.
type Named = (String, Vec<u8>);

/// A file's path in the repository, its bytes and its Unix mode.
pub(in super::super) type Moded = (String, Vec<u8>, u32);

/// Zip archives as GitHub serves them.
pub(in super::super) struct Zips;

impl Zips {
    /// The archive of `files` under the top directory `root`, directories too.
    pub(in super::super) fn archive(root: &str, files: &[Moded]) -> Vec<u8> {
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
    pub(in super::super) fn of(files: &[Numbered]) -> Zipball {
        let named = Self::expected(files);
        let moded: Vec<Moded> = named
            .into_iter()
            .map(|(name, bytes)| (name, bytes, 0o644))
            .collect();
        Zipball(bytes::Bytes::from(Self::archive("o-r-abc", &moded)))
    }

    /// The archive of a repository holding these text files, directories too.
    pub(in super::super) fn tree(files: &[(&str, String)]) -> Vec<u8> {
        let moded: Vec<Moded> = files
            .iter()
            .map(|(path, text)| {
                ((*path).to_owned(), text.clone().into_bytes(), 0o644)
            })
            .collect();
        Self::archive("top", &moded)
    }

    /// What unpacking should leave: name and bytes.
    pub(in super::super) fn expected(files: &[Numbered]) -> Vec<Named> {
        let last: BTreeMap<u8, Vec<u8>> = files.iter().cloned().collect();
        last.into_iter()
            .map(|(n, bytes)| (format!("f{n}"), bytes))
            .collect()
    }
}
