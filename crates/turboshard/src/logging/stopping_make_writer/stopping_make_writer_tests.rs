//! Properties of the writer that stops commands.

use std::io::{self, Write};

use bolero::check;
use tracing_subscriber::fmt::MakeWriter;

use super::StoppingMakeWriter;
use crate::lib_tests::helpers::shared_mocks::CaptureBuffer;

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

#[test]
fn an_event_is_written_between_a_stop_and_its_resume() {
    check!().with_type::<String>().for_each(|text| {
        let capture = CaptureBuffer::default();
        let mut writer = StoppingMakeWriter(capture.clone()).make_writer();
        assert_eq!(format!("{writer:?}"), "StoppedEvent { .. }");
        assert!(writer.write_all(text.as_bytes()).is_ok());
        assert!(writer.flush().is_ok());
        drop(writer);
        let written = capture.written_text();
        let (opening, rest) = written.split_once('\n').unwrap_or_default();
        let token = opening.strip_prefix("::stop-commands::");
        let token = token.unwrap_or_default();
        assert!(!token.is_empty() && !text.contains(token));
        assert!(rest.starts_with(text.as_str()));
        assert!(rest.ends_with(&format!("::{token}::\n")));
    });
}

#[test]
fn a_writer_that_cannot_stop_commands_writes_nothing() {
    check!().with_type::<Vec<u8>>().for_each(|bytes| {
        let mut writer = StoppingMakeWriter(RefusingWriter).make_writer();
        assert!(writer.write(bytes).is_err());
        assert!(writer.flush().is_err());
    });
}
