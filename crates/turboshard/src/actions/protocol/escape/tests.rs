//! Properties of command text escapes.

use bolero::{check, one_value_of};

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

#[test]
fn a_percent_without_a_known_code_stays_as_written() {
    let digit = || one_value_of(['Z', '7']);
    check!()
        .with_generator((digit(), digit()))
        .exhaustive()
        .for_each(|(first, second)| {
            let text = format!("%{first}{second}");
            assert_eq!(Escaped::unescape(&text), text);
        });
}
