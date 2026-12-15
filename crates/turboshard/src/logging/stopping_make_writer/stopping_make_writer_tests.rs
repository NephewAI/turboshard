//! Properties and cases of the writer that stops commands.

use std::io::{self, Write};

use bolero::check;
use rstest::rstest;
use tracing_subscriber::fmt::MakeWriter;

use super::StoppingMakeWriter;
use crate::lib_tests::helpers::CaptureBuffer;

/// A writer that refuses every write.
#[derive(Debug, Clone, Copy)]
struct RefusingWriter;

impl Write for RefusingWriter {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(io::ErrorKind::BrokenPipe.into())
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::ErrorKind::BrokenPipe.into())
    }
}

impl MakeWriter<'_> for RefusingWriter {
    type Writer = Self;

    fn make_writer(&self) -> Self {
        Self
    }
}

/// Writes `text` as one event and returns what reached the stream.
fn write_event(text: &str) -> String {
    let capture = CaptureBuffer::default();
    let mut writer = StoppingMakeWriter(capture.clone()).make_writer();
    assert_eq!(format!("{writer:?}"), "BufferedEvent { .. }");
    assert!(writer.write_all(text.as_bytes()).is_ok());
    assert!(writer.flush().is_ok());
    drop(writer);
    capture.written_text()
}

/// Tells whether a line of `text` starts with a command form after leading
/// whitespace.
fn has_command_line(text: &str) -> bool {
    text.split(['\r', '\n']).any(|line| {
        let line = line.trim_start();
        line.starts_with("::") || line.starts_with("##[")
    })
}

#[test]
fn an_event_is_plain_or_wrapped_in_a_stop_and_its_resume() {
    check!().with_type::<String>().for_each(|text| {
        let written = write_event(text);
        if has_command_line(text) {
            let (opening, rest) = written.split_once('\n').unwrap_or_default();
            let token = opening.strip_prefix("::stop-commands::");
            let token = token.unwrap_or_default();
            assert!(!token.is_empty() && !text.contains(token));
            assert!(rest.starts_with(text.as_str()));
            assert!(rest.ends_with(&format!("::{token}::\n")));
        } else {
            assert_eq!(&written, text);
        }
    });
}

#[rstest]
#[case::plain_info_line("  INFO planned 3 shards\n", false)]
#[case::empty("", false)]
#[case::colon_inside_a_line("  INFO a::b\n", false)]
#[case::set_output_line("::set-output name=x::1\n", true)]
#[case::indented_command("  INFO\n \t::warning::x\n", true)]
#[case::second_line_starts_with_colons("  INFO first\n::error::second\n", true)]
#[case::carriage_return_ends_a_line("  INFO first\r::error::second\n", true)]
#[case::legacy_command_form("  INFO first\n##[error]second\n", true)]
fn only_an_event_with_a_command_line_is_wrapped(
    #[case] text: &str,
    #[case] wrapped: bool,
) {
    let written = write_event(text);
    assert_eq!(written.contains("::stop-commands::"), wrapped);
    assert_eq!(written.starts_with("::stop-commands::"), wrapped);
    assert!(written.contains(text));
    assert_eq!(written == text, !wrapped);
}

#[test]
fn a_writer_that_cannot_write_fails_to_flush() {
    check!().with_type::<Vec<u8>>().for_each(|bytes| {
        let mut writer = StoppingMakeWriter(RefusingWriter).make_writer();
        assert!(writer.write_all(bytes).is_ok());
        assert!(writer.flush().is_err());
    });
}
