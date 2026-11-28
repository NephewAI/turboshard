//! Logging: a stderr formatter, annotations on GitHub, and span traces.

mod annotations;
mod ansi;
mod defused;
mod defusing;
mod error;
mod field_name;
mod fields;
mod versions;

use std::io::{self, Write};

use color_eyre::config::HookBuilder;
use tracing::Subscriber;
use tracing_error::ErrorLayer;
use tracing_subscriber::Layer;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt as format_layer;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

pub use self::annotations::Annotations;
use self::ansi::{Ansi, Terminal};
pub use self::defused::Defused;
pub use self::defusing::Defusing;
pub use self::error::LoggingError;
pub use self::versions::{Hasher, TurboVersion, TurboshardVersion, Versions};
use crate::environment::{Environment, Host, LogLevel};

/// The target of events that annotate without printing: the exit report.
pub(crate) const ANNOTATION_TARGET: &str = "turboshard::annotation";

/// The target of events that show at info or above, and are notices on GitHub.
pub(crate) const NOTICE_TARGET: &str = "turboshard::notice";

/// The crates whose own warnings and errors become annotations.
const OWN_TARGETS: [&str; 2] = ["turboshard", "turboshard_plan"];

/// Something run once logging is installed.
type Hook = fn();

/// How turboshard logs, from what the environment says.
#[derive(Debug, Clone)]
pub struct Logging {
    /// The level of the stderr formatter.
    level: LogLevel,
    /// Whether warnings and errors also become annotations.
    host: Host,
    /// Whether the formatter writes colour.
    ansi: Ansi,
    /// Run once the subscriber is set: turbo's task-output sinks go here.
    hooks: Vec<Hook>,
}

impl LogLevel {
    /// The tracing filter for this level.
    #[must_use]
    pub const fn filter(self) -> LevelFilter {
        match self {
            Self::Error => LevelFilter::ERROR,
            Self::Warn => LevelFilter::WARN,
            Self::Info => LevelFilter::INFO,
            Self::Debug => LevelFilter::DEBUG,
            Self::Trace => LevelFilter::TRACE,
        }
    }
}

impl Logging {
    /// The level, host and colour the environment names.
    #[must_use]
    pub fn new(environment: &Environment) -> Self {
        Self {
            ansi: Ansi::of(environment.no_color, environment.run.host),
            ..Self::with(environment.log, environment.run.host)
        }
    }

    /// A logging setup at a level on a host, without colour.
    #[must_use]
    pub const fn with(level: LogLevel, host: Host) -> Self {
        Self {
            level,
            host,
            ansi: Ansi::Never,
            hooks: Vec::new(),
        }
    }

    /// Runs `hook` once the subscriber is installed, such as turbo's sinks.
    #[must_use]
    pub fn with_hook(mut self, hook: Hook) -> Self {
        self.hooks.push(hook);
        self
    }

    /// The subscriber: the formatter on `stderr`, annotations on GitHub.
    pub fn subscriber<E, A>(
        &self,
        stderr: E,
        annotations: A,
    ) -> impl Subscriber + Send + Sync
    where
        E: for<'a> MakeWriter<'a> + Send + Sync + 'static,
        A: Write + Send + 'static,
    {
        let shown = Targets::new()
            .with_default(self.level.filter())
            .with_target(ANNOTATION_TARGET, LevelFilter::OFF)
            .with_target(
                NOTICE_TARGET,
                self.level.filter().max(LevelFilter::INFO),
            );
        let formatter = format_layer::layer()
            .with_writer(Defusing(stderr))
            .with_ansi(self.ansi == Ansi::Always)
            .without_time()
            .with_target(false)
            .with_filter(shown);
        let own = OWN_TARGETS.iter().fold(Targets::new(), |targets, name| {
            targets.with_target(*name, LevelFilter::WARN)
        });
        let own = own.with_target(NOTICE_TARGET, LevelFilter::INFO);
        let on_github =
            (self.host == Host::Github).then(|| Annotations::new(annotations));
        let annotated = on_github.map(|layer| layer.with_filter(own));
        tracing_subscriber::registry()
            .with(formatter)
            .with(annotated)
            .with(ErrorLayer::default())
    }

    /// Installs reports and the subscriber, then runs the hooks, once, in main.
    pub fn install(self) -> Result<(), LoggingError> {
        let logging = Self {
            ansi: self.ansi.settled(Terminal::of_stderr()),
            ..self
        };
        let theme = logging.ansi.theme();
        let (_, reports) = HookBuilder::default().theme(theme).into_hooks();
        reports.install()?;
        logging.subscriber(io::stderr, io::stdout()).try_init()?;
        logging.hooks.iter().for_each(|hook| hook());
        Ok(())
    }
}

#[cfg(test)]
mod tests;
