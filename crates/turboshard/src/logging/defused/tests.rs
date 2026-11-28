//! Properties of the defused writer.

mod support;

use bolero::check;

use self::support::Output;
use super::*;
use crate::actions::protocol::Message;

#[test]
fn no_line_written_starts_a_command_however_the_text_is_cut_into_writes() {
    check!().with_type::<Vec<Message>>().for_each(|chunks| {
        assert_eq!(Output::commands(&Output::of(chunks)), 0);
    });
}

#[test]
fn defusing_only_adds_a_split_and_changes_nothing_else() {
    check!().with_type::<Vec<Message>>().for_each(|chunks| {
        let input: String = chunks.iter().map(ToString::to_string).collect();
        let output = Output::of(chunks);
        assert_eq!(output.replace(SPLIT, ""), input.replace(SPLIT, ""));
        if Output::commands(&input) == 0 {
            assert_eq!(output, input);
        }
    });
}

#[test]
fn the_cuts_between_writes_make_no_difference_to_the_output() {
    check!().with_type::<Vec<Message>>().for_each(|chunks| {
        let whole: String = chunks.iter().map(ToString::to_string).collect();
        let one = [Message::from(whole)];
        assert_eq!(Output::of(chunks), Output::of(&one));
    });
}

#[test]
fn text_cut_mid_line_by_a_flush_is_not_defused_when_it_resumes() {
    check!()
        .with_type::<(Message, Message)>()
        .for_each(|(head, tail)| {
            let head = head.to_string().replace(['\n', '\r'], "");
            let tail = tail.to_string().replace(['\n', '\r'], "");
            if head.trim().is_empty() {
                return;
            }
            let mut out = Vec::new();
            {
                let mut defused = Defused::new(&mut out);
                defused.write_all(head.as_bytes()).ok();
                defused.flush().ok();
                defused.write_all(format!("::{tail}\n").as_bytes()).ok();
            }
            let output = String::from_utf8_lossy(&out).into_owned();
            assert!(output.ends_with(&format!("::{tail}\n")), "{output}");
        });
}

#[test]
fn a_flush_in_the_middle_of_a_line_neither_loses_text_nor_opens_a_command() {
    check!()
        .with_type::<(Message, Message)>()
        .for_each(|(head, tail)| {
            let mut out = Vec::new();
            {
                let mut defused = Defused::new(&mut out);
                defused.write_all(format!("{head}\n  ").as_bytes()).ok();
                defused.flush().ok();
                defused.write_all(format!("::{tail}").as_bytes()).ok();
            }
            let output = String::from_utf8_lossy(&out).into_owned();
            let input = format!("{head}\n  ::{tail}");
            assert_eq!(output.replace(SPLIT, ""), input.replace(SPLIT, ""));
            assert_eq!(Output::commands(&output), 0);
        });
}
