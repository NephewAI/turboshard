//! This module holds the tests of the decoding of file text.

use bolero::{TypeGenerator, check};
use rstest::rstest;

use super::decode_file_text;

#[derive(Debug, TypeGenerator)]
enum ByteOrderMark {
    None,
    Utf8,
    Utf16Le,
    Utf16Be,
    Utf32Le,
    Utf32Be,
}

impl ByteOrderMark {
    /// Encodes `text` with this mark in front, or none.
    fn encode(&self, text: &str) -> Vec<u8> {
        [self.mark(), &self.encode_body(text)].concat()
    }

    /// Encodes `text` in the encoding this mark announces.
    fn encode_body(&self, text: &str) -> Vec<u8> {
        let utf16 = text.encode_utf16();
        let utf32 = text.chars().map(u32::from);
        match self {
            Self::None | Self::Utf8 => text.as_bytes().to_vec(),
            Self::Utf16Le => utf16.flat_map(u16::to_le_bytes).collect(),
            Self::Utf16Be => utf16.flat_map(u16::to_be_bytes).collect(),
            Self::Utf32Le => utf32.flat_map(u32::to_le_bytes).collect(),
            Self::Utf32Be => utf32.flat_map(u32::to_be_bytes).collect(),
        }
    }

    /// The bytes of this mark.
    fn mark(&self) -> &[u8] {
        match self {
            Self::None => &[],
            Self::Utf8 => &[0xEF, 0xBB, 0xBF],
            Self::Utf16Le => &[0xFF, 0xFE],
            Self::Utf16Be => &[0xFE, 0xFF],
            Self::Utf32Le => &[0xFF, 0xFE, 0, 0],
            Self::Utf32Be => &[0, 0, 0xFE, 0xFF],
        }
    }

    /// Tells whether the decoder reads the encoding of `text` as another one.
    fn is_ambiguous(&self, text: &str) -> bool {
        match self {
            Self::None => text.starts_with('\u{FEFF}'),
            Self::Utf16Le => text.starts_with('\0'),
            _ => false,
        }
    }
}

#[test]
fn any_text_decodes_back_under_every_byte_order_mark() {
    check!()
        .with_type::<(String, ByteOrderMark)>()
        .for_each(|(text, mark)| {
            if !mark.is_ambiguous(text) {
                assert_eq!(decode_file_text(&mark.encode(text)), *text);
            }
        });
}

#[rstest]
#[case::utf8_mark(b"\xEF\xBB\xBFname=value", "name=value")]
#[case::no_mark(b"name=value", "name=value")]
#[case::lone_continuation_byte(b"a\x80b", "a\u{FFFD}b")]
#[case::each_byte_of_an_invalid_start(b"\xFF\xFF", "\u{FFFD}\u{FFFD}")]
#[case::surrogate_is_three_replacements(
    b"\xED\xA0\x90",
    "\u{FFFD}\u{FFFD}\u{FFFD}"
)]
#[case::truncated_sequence_is_one_replacement(b"a\xE2\x82", "a\u{FFFD}")]
#[case::lone_utf16_surrogate(b"\xFF\xFE\x00\xD8a\x00", "\u{FFFD}a")]
#[case::odd_utf16_byte(b"\xFE\xFF\x00a\x00", "a\u{FFFD}")]
#[case::utf16_mark_then_nul_is_utf32(b"\xFF\xFE\x00\x00", "")]
#[case::utf32_invalid_scalar(b"\0\0\xFE\xFF\x00\x11\x00\x00", "\u{FFFD}")]
#[case::utf32_partial_word(b"\xFF\xFE\x00\x00a\x00\x00\x00b\x00", "a\u{FFFD}")]
fn the_text_decodes_as_dotnet_reads_it(
    #[case] bytes: &[u8],
    #[case] text: &str,
) {
    assert_eq!(decode_file_text(bytes), text);
}
