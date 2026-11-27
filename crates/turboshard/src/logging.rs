//! Logging: a stderr formatter, annotations on GitHub, and span traces.

mod defused;

use std::fmt::{self, Debug, Display};
use std::io::{self, IsTerminal, Write};
use std::str::FromStr;
use std::sync::Mutex;

use bolero_generator::TypeGenerator;
use color_eyre::config::{HookBuilder, Theme};
use tracing::field::{Field, Visit};
use tracing::{Event, Level as TracingLevel, Subscriber};
use tracing_error::ErrorLayer;
use tracing_subscriber::filter::{LevelFilter, Targets};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, fmt as format_layer};

pub use self::defused::{Defused, Defusing};
use crate::actions::protocol::{
    Annotation, Column, Level, Line, Message, SourcePath, Title,
    WorkflowCommand,
};
use crate::environment::{Environment, Host, LogLevel, NoColor};
use crate::exit::{Classified, Exit};

text_type!(
    /// The turbo version this build links.
    TurboVersion
);

text_type!(
    /// The turboshard version of this build.
    TurboshardVersion
);

/// The target of events that become annotations without printing: the exit report.
pub(crate) const ANNOTATION_TARGET: &str = "turboshard::annotation";

/// The target of events that show at info or above whatever the level, and are `::notice::` on GitHub.
pub(crate) const NOTICE_TARGET: &str = "turboshard::notice";

/// The crates whose own warnings and errors become annotations.
const OWN_TARGETS: [&str; 2] = ["turboshard", "turboshard_plan"];

/// Whether the stderr formatter writes ANSI colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ansi {
    /// Always: GitHub's log renders it.
    Always,
    /// Never: `NO_COLOR` asked for plain text.
    Never,
    /// When stderr is a terminal.
    IfTerminal,
}

/// How the plan's hashes are computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub enum Hasher {
    /// The fork's shared walk.
    SharedWalk,
    /// Turbo's own walk.
    Stock,
}

/// The versions in the first line of every log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    /// turboshard's version.
    pub turboshard: TurboshardVersion,
    /// The turbo this build links, from `build.rs`.
    pub turbo: TurboVersion,
    /// How hashes are computed.
    pub hasher: Hasher,
}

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

/// Writes each warning and error event as a workflow command on GitHub.
#[derive(Debug)]
pub struct Annotations<W> {
    /// Where the commands go: stdout, which the runner reads.
    out: Mutex<W>,
}

/// An event's fields that annotations use.
#[derive(Debug, Default)]
struct Fields {
    /// The event's message.
    message: Option<Message>,
    /// A heading.
    title: Option<Title>,
    /// The file the event is about.
    file: Option<SourcePath>,
    /// Its line.
    line: Option<Line>,
    /// Its column.
    col: Option<Column>,
    /// Its last line.
    end_line: Option<Line>,
}

/// An event field turboshard reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FieldName {
    /// `message`.
    Message,
    /// `title`.
    Title,
    /// `file`.
    File,
    /// `line`.
    Line,
    /// `col`.
    Col,
    /// `end_line`.
    EndLine,
}

impl FromStr for FieldName {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        match name {
            "message" => Ok(Self::Message),
            "title" => Ok(Self::Title),
            "file" => Ok(Self::File),
            "line" => Ok(Self::Line),
            "col" => Ok(Self::Col),
            "end_line" => Ok(Self::EndLine),
            _ => Err(()),
        }
    }
}

impl Ansi {
    /// `NO_COLOR` wins, GitHub's log renders colour, anywhere else asks the terminal.
    const fn of(no_color: NoColor, host: Host) -> Self {
        match (no_color, host) {
            (NoColor::Requested, _) => Self::Never,
            (NoColor::Unset, Host::Github) => Self::Always,
            (NoColor::Unset, Host::Local) => Self::IfTerminal,
        }
    }
}

impl Display for Hasher {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SharedWalk => "shared-walk",
            Self::Stock => "stock-walk",
        })
    }
}

impl Versions {
    /// The versions compiled into this binary.
    #[must_use]
    pub fn current() -> Self {
        Self {
            turboshard: TurboshardVersion::from(env!("CARGO_PKG_VERSION")),
            turbo: TurboVersion::from(env!("TURBOSHARD_TURBO_VERSION")),
            hasher: Hasher::SharedWalk,
        }
    }
}

impl Display for Versions {
    /// Prints as `turboshard 1.0.0 (turbo 2.11.13, shared-walk)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "turboshard {} (turbo {}, {})",
            self.turboshard, self.turbo, self.hasher
        )
    }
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

impl Fields {
    /// Keeps a text field.
    fn text(&mut self, field: &Field, text: String) {
        match field.name().parse().ok() {
            Some(FieldName::Message) => {
                self.message = Some(Message::from(text));
            }
            Some(FieldName::Title) => self.title = Some(Title::from(text)),
            Some(FieldName::File) => self.file = Some(SourcePath::from(text)),
            _ => {}
        }
    }

    /// Keeps a number field.
    fn number(&mut self, field: &Field, number: u64) {
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        match field.name().parse().ok() {
            Some(FieldName::Line) => self.line = Some(Line(number)),
            Some(FieldName::Col) => self.col = Some(Column(number)),
            Some(FieldName::EndLine) => self.end_line = Some(Line(number)),
            _ => {}
        }
    }

    /// The annotation these fields make, if the event had a message.
    fn into_annotation(self) -> Option<Annotation> {
        Some(Annotation {
            title: self.title,
            message: self.message?,
            file: self.file,
            line: self.line,
            col: self.col,
            end_line: self.end_line,
        })
    }
}

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.text(field, format!("{value:?}"));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.text(field, value.to_owned());
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.number(field, value);
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.number(field, u64::try_from(value).unwrap_or_default());
    }
}

impl<W: Write> Annotations<W> {
    /// An annotation layer writing commands to `out`.
    pub const fn new(out: W) -> Self {
        Self {
            out: Mutex::new(out),
        }
    }
}

impl<S: Subscriber, W: Write + Send + 'static> Layer<S> for Annotations<W> {
    fn on_event(&self, event: &Event<'_>, _context: Context<'_, S>) {
        let level = match *event.metadata().level() {
            TracingLevel::ERROR => Level::Error,
            TracingLevel::WARN => Level::Warning,
            TracingLevel::INFO => Level::Notice,
            _ => return,
        };
        let mut fields = Fields::default();
        event.record(&mut fields);
        let Some(annotation) = fields.into_annotation() else {
            return;
        };
        let line =
            format!("{}\n", WorkflowCommand::Annotation(level, annotation));
        if let Ok(mut out) = self.out.lock() {
            out.write_all(line.as_bytes()).ok();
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

    /// Runs `hook` once the subscriber is installed, such as turbo's task-output sinks.
    #[must_use]
    pub fn with_hook(mut self, hook: Hook) -> Self {
        self.hooks.push(hook);
        self
    }

    /// The subscriber: the formatter on `stderr`, annotations on `annotations` on GitHub.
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

    /// Installs reports and the subscriber on stderr and stdout, then runs the hooks, once, in main.
    pub fn install(self) -> Result<(), LoggingError> {
        let ansi = match self.ansi {
            Ansi::IfTerminal if !io::stderr().is_terminal() => Ansi::Never,
            Ansi::IfTerminal => Ansi::Always,
            fixed => fixed,
        };
        let logging = Self { ansi, ..self };
        let theme = match logging.ansi {
            Ansi::Always => Theme::dark(),
            Ansi::Never | Ansi::IfTerminal => Theme::new(),
        };
        let (_, reports) = HookBuilder::default().theme(theme).into_hooks();
        reports.install()?;
        logging.subscriber(io::stderr, io::stdout()).try_init()?;
        logging.hooks.iter().for_each(|hook| hook());
        Ok(())
    }
}

/// Reports or logging couldn't be set up.
#[derive(Debug, thiserror::Error)]
pub enum LoggingError {
    /// A subscriber was already set.
    #[error("a tracing subscriber is already installed")]
    Subscriber(#[from] tracing_subscriber::util::TryInitError),
    /// The error report hook was already set.
    #[error("an error report hook is already installed")]
    Reports(#[from] eyre::InstallError),
}

impl Classified for LoggingError {
    fn exit(&self) -> Exit {
        Exit::Other
    }
}

#[cfg(test)]
mod tests;
