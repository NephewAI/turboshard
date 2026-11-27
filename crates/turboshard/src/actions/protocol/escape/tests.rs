//! Properties of command text escapes.

use bolero::check;

use super::Escaped;

#[test]
fn escaped_text_reads_back_whole_in_both_places() {
    check!().with_type::<String>().for_each(|text| {
        for escaped in [Escaped::data(text), Escaped::property(text)] {
            assert_eq!(Escaped::unescape(&escaped.to_string()), *text);
        }
        assert!(
            !Escaped::property(text)
                .to_string()
                .contains([':', ',', '\n', '\r'])
        );
    });
}
