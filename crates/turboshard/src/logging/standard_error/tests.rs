//! Properties of the stderr stream.

use std::io::Write;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::StandardError;
use tracing_subscriber::fmt::MakeWriter;

/// How an empty write reaches stderr.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum EmptyWrite {
    /// Through the stream itself.
    Direct,
    /// Through the writer it makes.
    Made,
}

#[test]
fn an_empty_write_to_stderr_writes_nothing_by_either_route() {
    check!()
        .with_type::<EmptyWrite>()
        .exhaustive()
        .for_each(|route| {
            let written = match route {
                EmptyWrite::Direct => StandardError.write(b""),
                EmptyWrite::Made => StandardError.make_writer().write(b""),
            };
            assert_eq!(written.ok(), Some(0));
            assert!(StandardError.flush().is_ok());
        });
}
