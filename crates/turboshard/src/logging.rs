//! The logging setup, which builds the stderr formatter, the annotation layer
//! and the span-trace layer into one subscriber.

mod annotation_layer;
mod event_fields;
mod event_text;
mod field_name;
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
pub(crate) use self::stopping_make_writer::BufferedEvent;
pub use self::stopping_make_writer::StoppingMakeWriter;
use crate::environment::{NoColor, ProcessEnvironment};

/// The tracing target of events that become annotations on the run but never
/// print to the log, such as the exit report.
pub(crate) const ANNOTATION_TARGET: &str = "turboshard::annotation";

/// The tracing target of events that print at info level or above and also
/// become notice annotations.
pub(crate) const NOTICE_TARGET: &str = "turboshard::notice";

/// The tracing target of the plan phase timing lines and a shard's trace
/// report, which print at info level whatever the log level is and never
/// become annotations.
pub(crate) const PHASE_TARGET: &str = "turboshard::phase";

/// The tracing targets of turboshard's own crates, whose warnings and errors
/// become annotations.
const OWN_TARGETS: [&str; 3] =
    ["turboshard", "turboshard_plan", "turboshard_turbo"];

/// # Logging Setup
///
/// The logging choices that the environment makes: the level of the stderr
/// formatter and whether it prints color.
#[derive(Debug, Clone)]
pub struct LoggingSetup {
    /// The most verbose level that the stderr formatter prints.
    level: LevelFilter,
    /// Whether the `NO_COLOR` environment variable asks for plain text without
    /// color.
    no_color: NoColor,
}

impl LoggingSetup {
    /// # Logging Setup From Environment
    ///
    /// Takes the log level and the `NO_COLOR` choice from the process
    /// environment.
    #[must_use]
    pub fn new(environment: &ProcessEnvironment) -> Self {
        Self {
            no_color: environment.no_color,
            ..Self::with_level(environment.log)
        }
    }

    /// # Plain Logging Setup
    ///
    /// Builds a setup at the given level that prints plain text without color.
    #[must_use]
    pub const fn with_level(level: LevelFilter) -> Self {
        Self {
            level,
            no_color: NoColor::Requested,
        }
    }

    /// # Tracing Subscriber
    ///
    /// Builds the subscriber that prints events through the formatter and
    /// writes annotations as workflow commands, both on the one stream so that
    /// their output stays in order.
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
            .with_target(NOTICE_TARGET, self.level.max(LevelFilter::INFO))
            .with_target(PHASE_TARGET, self.level.max(LevelFilter::INFO));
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
        let own = own
            .with_target(NOTICE_TARGET, LevelFilter::INFO)
            .with_target(PHASE_TARGET, LevelFilter::OFF);
        let annotated = AnnotationLayer::new(stream).with_filter(own);
        tracing_subscriber::registry()
            .with(formatter)
            .with(annotated)
            .with(ErrorLayer::default())
    }

    /// # Install Logging
    ///
    /// Installs the color-eyre report hook and the global tracing subscriber on
    /// stderr. Fails when either one is already installed, so call it once at
    /// process start.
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

    /// Picks the color-eyre theme, which is dark unless `NO_COLOR` asks for
    /// plain text.
    fn report_theme(&self) -> Theme {
        match self.no_color {
            NoColor::Unset => Theme::dark(),
            NoColor::Requested => Theme::new(),
        }
    }
}

#[cfg(test)]
mod logging_tests;
