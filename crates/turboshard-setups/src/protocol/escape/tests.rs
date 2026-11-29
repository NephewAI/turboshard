//! Properties of command text escapes.

use actions_rs::WorkflowCommand;
use bolero::{check, one_value_of};

use super::EscapeCodes;

#[test]
fn text_actions_rs_escapes_decodes_whole() {
    check!().with_type::<String>().for_each(|text| {
        let line = WorkflowCommand::new("x").message(text.as_str()).to_string();
        let data = line.strip_prefix("::x::").unwrap_or_default();
        assert_eq!(EscapeCodes::decode_escapes(data), *text);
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
            assert_eq!(EscapeCodes::decode_escapes(&text), text);
        });
}

#[test]
fn each_known_code_decodes_to_its_character() {
    let codes = one_value_of([
        ("%25", "%"),
        ("%0D", "\r"),
        ("%0A", "\n"),
        ("%3A", ":"),
        ("%2C", ","),
    ]);
    check!().with_generator(codes).exhaustive().for_each(
        |(escape, character)| {
            assert_eq!(EscapeCodes::decode_escapes(escape), *character);
        },
    );
}
