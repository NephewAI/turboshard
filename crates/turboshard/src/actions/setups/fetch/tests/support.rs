//! Archives and names for the fetch properties.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use bolero::TypeGenerator;

use super::super::Remote;
use crate::actions::api::{GitRef, Owner, RepoName, Zipball};

/// A character of a name, most of them a path's trouble.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Piece {
    /// A letter.
    Letter,
    /// A dot.
    Dot,
    /// A slash.
    Slash,
    /// A backslash.
    Backslash,
    /// A dash.
    Dash,
    /// An underscore.
    Under,
    /// A percent sign.
    Percent,
    /// A NUL.
    Nul,
}

/// Text made of pieces.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub(super) struct Chars(Vec<Piece>);

impl Chars {
    /// The text the pieces spell.
    pub(super) fn text(&self) -> String {
        let spell = |piece: &Piece| match piece {
            Piece::Letter => 'a',
            Piece::Dot => '.',
            Piece::Slash => '/',
            Piece::Backslash => '\\',
            Piece::Dash => '-',
            Piece::Under => '_',
            Piece::Percent => '%',
            Piece::Nul => '\0',
        };
        self.0.iter().map(spell).collect()
    }
}

/// A file's bytes and its Unix mode.
pub(super) type Moded = (Vec<u8>, u32);

/// An archive of `top/f<i>` for each file and its mode.
pub(super) fn zipball(files: &[Moded]) -> io::Result<Zipball> {
    let mut writer = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    for (index, (bytes, mode)) in files.iter().enumerate() {
        let options = zip::write::SimpleFileOptions::default()
            .external_attributes(*mode << 16);
        writer
            .start_file(format!("top/f{index}"), options)
            .map_err(io::Error::other)?;
        writer.write_all(bytes)?;
    }
    let done = writer.finish().map_err(io::Error::other)?;
    Ok(Zipball(bytes::Bytes::from(done.into_inner())))
}

/// The directory of owner, repo and ref text, when the names are valid.
pub(super) fn cache_dir(
    cache: &Path,
    key: &(Chars, Chars, Chars),
) -> Option<PathBuf> {
    let owner: Owner = key.0.text().parse().ok()?;
    let repo: RepoName = key.1.text().parse().ok()?;
    Some(Remote::cache_dir(
        cache,
        &owner,
        &repo,
        &GitRef(key.2.text()),
    ))
}
