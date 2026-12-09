//! This module decodes the text of the files that the runner reads with .NET's
//! `File.ReadAllText`.

use encoding_rs::UTF_8;

/// The byte order mark of UTF-32 little endian.
const UTF32_LE_MARK: [u8; 4] = [0xFF, 0xFE, 0x00, 0x00];
/// The byte order mark of UTF-32 big endian.
const UTF32_BE_MARK: [u8; 4] = [0x00, 0x00, 0xFE, 0xFF];

/// Decodes the bytes of a file as `File.ReadAllText` does: a byte order mark
/// picks UTF-8, UTF-16 or UTF-32 and is dropped, no mark means UTF-8, and
/// invalid bytes become U+FFFD instead of failing.
pub(crate) fn decode_file_text(bytes: &[u8]) -> String {
    bytes
        .strip_prefix(&UTF32_LE_MARK)
        .map(|rest| decode_utf32(rest, u32::from_le_bytes))
        .or_else(|| {
            bytes
                .strip_prefix(&UTF32_BE_MARK)
                .map(|rest| decode_utf32(rest, u32::from_be_bytes))
        })
        .unwrap_or_else(|| UTF_8.decode(bytes).0.into_owned())
}

/// Decodes UTF-32 words, turning invalid scalars and a trailing partial word
/// into U+FFFD.
fn decode_utf32(bytes: &[u8], to_scalar: impl Fn([u8; 4]) -> u32) -> String {
    let (words, tail) = bytes.as_chunks::<4>();
    words
        .iter()
        .map(|word| {
            char::from_u32(to_scalar(*word))
                .unwrap_or(char::REPLACEMENT_CHARACTER)
        })
        .chain((!tail.is_empty()).then_some(char::REPLACEMENT_CHARACTER))
        .collect()
}

#[cfg(test)]
mod decoding_tests;
