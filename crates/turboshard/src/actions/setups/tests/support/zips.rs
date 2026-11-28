//! Zip archives as GitHub serves them.

use std::collections::BTreeMap;
use std::io;

use crate::actions::api::Zipball;

/// Numbered files' contents.
pub(in super::super) type Numbered = (u8, Vec<u8>);

/// A file name and its bytes.
type Named = (String, Vec<u8>);

/// Zip archives as GitHub serves them.
pub(in super::super) struct Zips;

impl Zips {
    /// The archive: one top directory holding `f<n>`, the last write winning.
    pub(in super::super) fn of(files: &[Numbered]) -> io::Result<Zipball> {
        use std::io::Write;
        let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        writer
            .start_file("o-r-abc/", options)
            .map_err(io::Error::other)
            .ok();
        for (name, bytes) in Self::expected(files) {
            writer
                .start_file(format!("o-r-abc/{name}"), options)
                .map_err(io::Error::other)?;
            writer.write_all(&bytes)?;
        }
        let done = writer.finish().map_err(io::Error::other)?;
        Ok(Zipball(bytes::Bytes::from(done.into_inner())))
    }

    /// What unpacking should leave: name and bytes.
    pub(in super::super) fn expected(files: &[Numbered]) -> Vec<Named> {
        let last: BTreeMap<u8, Vec<u8>> = files.iter().cloned().collect();
        last.into_iter()
            .map(|(n, bytes)| (format!("f{n}"), bytes))
            .collect()
    }
}

impl Zips {
    /// The archive of a repository holding these text files, directories too.
    pub(in super::super) fn tree(files: &[(&str, String)]) -> Vec<u8> {
        use std::io::Write;
        let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        for (path, text) in files {
            let dirs = path.rmatch_indices('/').map(|(at, _)| at);
            for end in dirs {
                let dir = path.get(..end).unwrap_or_default();
                writer.add_directory(format!("top/{dir}/"), options).ok();
            }
            writer.start_file(format!("top/{path}"), options).ok();
            writer.write_all(text.as_bytes()).ok();
        }
        writer
            .finish()
            .map(io::Cursor::into_inner)
            .unwrap_or_default()
    }
}
