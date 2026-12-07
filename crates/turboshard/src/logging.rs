//! Logging: a stderr formatter, annotations, and span traces.

mod annotation_layer;
mod event_fields;
mod field_name;
mod program_versions;
mod stopping_make_writer;

use std::io;

use color_eyre::config::{HookBuilder, Theme};
use eyre::WrapErr as _;
use tracing::Subscriber;
use tracing_error::ErrorLayer;
use tracing_subscriber::Layer;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt as format_layer;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub use self::annotation_layer::AnnotationLayer;
pub use self::program_versions::ProgramVersions;
pub use self::stopping_make_writer::StoppingMakeWriter;
use crate::environment::{NoColor, ProcessEnvironment};

/// The target of events that annotate without printing: the exit report.
pub(crate) const ANNOTATION_TARGET: &str = "turboshard::annotation";

/// The target of events that show at info or above, and are notices.
pub(crate) const NOTICE_TARGET: &str = "turboshard::notice";

/// The crates whose own warnings and errors become annotations.
const OWN_TARGETS: [&str; 3] =
    ["turboshard", "turboshard_plan", "turboshard_turbo"];

/// How turboshard logs, from what the environment says.
#[derive(Debug, Clone)]
pub struct LoggingSetup {
    /// The level of the stderr formatter.
    level: LevelFilter,
    /// Whether `NO_COLOR` asks for plain text.
    no_color: NoColor,
}

impl LoggingSetup {
    /// The level and colour the environment names.
    #[must_use]
    pub fn new(environment: &ProcessEnvironment) -> Self {
        Self {
            no_color: environment.no_color,
            ..Self::with_level(environment.log)
        }
    }

    /// A logging setup at a level, as plain text.
    #[must_use]
    pub const fn with_level(level: LevelFilter) -> Self {
        Self {
            level,
            no_color: NoColor::Requested,
        }
    }

    /// The subscriber: the formatter and annotations, on one ordered stream.
    pub fn build_subscriber<S>(
        &self,
        stream: S,
    ) -> impl Subscriber + Send + Sync
    where
        S: for<'a> MakeWriter<'a> + Clone + Send + Sync + 'static,
    {
        let shown = Targets::new()
            .with_default(self.level)
            .with_target(ANNOTATION_TARGET, LevelFilter::OFF)
            .with_target(NOTICE_TARGET, self.level.max(LevelFilter::INFO));
        let formatter = format_layer::layer()
            .with_writer(StoppingMakeWriter(stream.clone()))
            .with_ansi(self.no_color == NoColor::Unset)
            .without_time()
            .with_span_events(FmtSpan::CLOSE)
            .with_target(false)
            .with_filter(shown);
        let own = OWN_TARGETS.iter().fold(Targets::new(), |targets, name| {
            targets.with_target(*name, LevelFilter::WARN)
        });
        let own = own.with_target(NOTICE_TARGET, LevelFilter::INFO);
        let annotated = AnnotationLayer::new(stream).with_filter(own);
        tracing_subscriber::registry()
            .with(formatter)
            .with(annotated)
            .with(ErrorLayer::default())
    }

    /// Installs reports and the subscriber, once, in main.
    pub fn install_logging(self) -> eyre::Result<()> {
        let theme = self.report_theme();
        let (_, reports) = HookBuilder::default()
            .theme(theme)
            .display_location_section(false)
            .display_env_section(false)
            .into_hooks();
        reports
            .install()
            .wrap_err("an error report hook is already installed")?;
        self.build_subscriber(io::stderr)
            .try_init()
            .wrap_err("a tracing subscriber is already installed")?;
        Ok(())
    }

    /// The color-eyre theme: dark, unless `NO_COLOR` asks for plain text.
    fn report_theme(&self) -> Theme {
        match self.no_color {
            NoColor::Unset => Theme::dark(),
            NoColor::Requested => Theme::new(),
        }
    }
}

#[cfg(test)]
mod tests;
