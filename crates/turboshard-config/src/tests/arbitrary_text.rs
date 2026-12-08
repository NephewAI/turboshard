//! The property that any bytes loaded as a config become a config or an error
//! that renders, with every label inside the text.

use bolero::check;
use miette::{Diagnostic, GraphicalReportHandler, GraphicalTheme};

use super::support::CaseError;
use crate::LoadedConfig;

#[test]
fn any_bytes_load_or_fail_with_an_error_that_renders_inside_the_text() {
    check!().for_each(|bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes);
        LoadedConfig::parse_config_text("c.yml", &text)
            .err()
            .map(|error| {
                let diagnostic: &dyn Diagnostic = &error;
                let mut report = String::new();
                GraphicalReportHandler::new_themed(
                    GraphicalTheme::unicode_nocolor(),
                )
                .render_report(&mut report, diagnostic)?;
                let inside =
                    diagnostic.labels().into_iter().flatten().all(|label| {
                        text.is_char_boundary(label.offset())
                            && text.is_char_boundary(
                                label.offset() + label.len(),
                            )
                            && label.offset() + label.len() <= text.len()
                    });
                assert!(inside, "{text:?}");
                Ok::<(), CaseError>(())
            })
            .transpose()
            .map(drop)
    });
}
