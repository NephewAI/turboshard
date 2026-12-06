//! The theme reports are drawn in.

use bolero::check;
use color_eyre::config::Theme;
use tracing_subscriber::filter::LevelFilter;

use crate::environment::NoColor;
use crate::logging::LoggingSetup;

#[test]
fn reports_are_dark_unless_no_color_asks_for_plain_text() {
    check!()
        .with_type::<NoColor>()
        .exhaustive()
        .for_each(|no_color| {
            let logging = LoggingSetup {
                no_color: *no_color,
                ..LoggingSetup::with_level(LevelFilter::INFO)
            };
            let want = match no_color {
                NoColor::Unset => Theme::dark(),
                NoColor::Requested => Theme::new(),
            };
            assert_eq!(
                format!("{:?}", logging.report_theme()),
                format!("{want:?}")
            );
        });
}
