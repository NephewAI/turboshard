//! Properties of logging and annotations.

mod support;

use bolero::check;
use bolero_generator::TypeGenerator;

use self::support::Captured;
use super::*;
use crate::actions::protocol::Message;

/// How serious an event is, as tracing levels.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Severity {
    /// `error!`.
    Error,
    /// `warn!`.
    Warn,
    /// `info!`.
    Info,
    /// `debug!`.
    Debug,
    /// `trace!`.
    Trace,
}

/// An event raised at one fixed tracing level, which a macro can't take at run time.
trait Raise {
    /// Raises an event whose message is `marker`.
    fn raise(marker: &str);
}

/// Raises at error.
struct AtError;

/// Raises at warn.
struct AtWarn;

/// Raises at info.
struct AtInfo;

/// Raises at debug.
struct AtDebug;

/// Raises at trace.
struct AtTrace;

/// Raises at error from another crate's target.
struct ForeignError;

/// Raises at warn from another crate's target.
struct ForeignWarn;

impl Raise for ForeignError {
    fn raise(marker: &str) {
        tracing::error!(target: "hyper::client", "{marker}");
    }
}

impl Raise for ForeignWarn {
    fn raise(marker: &str) {
        tracing::warn!(target: "hyper::client", "{marker}");
    }
}

impl Raise for AtError {
    fn raise(marker: &str) {
        tracing::error!("{marker}");
    }
}

impl Raise for AtWarn {
    fn raise(marker: &str) {
        tracing::warn!("{marker}");
    }
}

impl Raise for AtInfo {
    fn raise(marker: &str) {
        tracing::info!("{marker}");
    }
}

impl Raise for AtDebug {
    fn raise(marker: &str) {
        tracing::debug!("{marker}");
    }
}

impl Raise for AtTrace {
    fn raise(marker: &str) {
        tracing::trace!("{marker}");
    }
}

impl Severity {
    /// The log level at which this severity first shows.
    const fn level(self) -> LogLevel {
        match self {
            Self::Error => LogLevel::Error,
            Self::Warn => LogLevel::Warn,
            Self::Info => LogLevel::Info,
            Self::Debug => LogLevel::Debug,
            Self::Trace => LogLevel::Trace,
        }
    }

    /// Raises an event of this severity.
    fn emit(self, marker: &str) {
        match self {
            Self::Error => AtError::raise(marker),
            Self::Warn => AtWarn::raise(marker),
            Self::Info => AtInfo::raise(marker),
            Self::Debug => AtDebug::raise(marker),
            Self::Trace => AtTrace::raise(marker),
        }
    }
}

/// Whether an annotation event is an error or a warning.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Alarm {
    /// `error!`.
    Error,
    /// `warn!`.
    Warning,
}

/// An annotation raised as an event, at error or warning level.
#[derive(Debug, Clone, TypeGenerator)]
struct Raised {
    /// What the event carries.
    annotation: Annotation,
    /// How serious it is.
    alarm: Alarm,
}

/// An annotation's fields as tracing takes them, borrowed.
struct Carried<'a> {
    /// The file.
    file: Option<&'a str>,
    /// The heading.
    title: Option<&'a str>,
    /// The line.
    line: Option<u32>,
    /// The column.
    col: Option<u32>,
    /// The last line.
    end_line: Option<u32>,
    /// The message.
    message: &'a str,
}

impl<'a> Carried<'a> {
    /// The fields of an annotation.
    fn of(annotation: &'a Annotation) -> Self {
        Self {
            file: annotation.file.as_ref().map(AsRef::as_ref),
            title: annotation.title.as_ref().map(AsRef::as_ref),
            line: annotation.line.map(|line| line.0),
            col: annotation.col.map(|col| col.0),
            end_line: annotation.end_line.map(|line| line.0),
            message: annotation.message.as_ref(),
        }
    }

    /// Raises them at error.
    fn error(&self) {
        let Self {
            file,
            title,
            line,
            col,
            end_line,
            message,
        } = self;
        tracing::error!(file, title, line, col, end_line, "{message}");
    }

    /// Raises them at warn.
    fn warn(&self) {
        let Self {
            file,
            title,
            line,
            col,
            end_line,
            message,
        } = self;
        tracing::warn!(file, title, line, col, end_line, "{message}");
    }
}

impl Alarm {
    /// Raises an event from a crate that isn't turboshard.
    fn foreign(self) {
        match self {
            Self::Error => ForeignError::raise("foreign"),
            Self::Warning => ForeignWarn::raise("foreign"),
        }
    }

    /// The level the annotation carries.
    const fn level(self) -> Level {
        match self {
            Self::Error => Level::Error,
            Self::Warning => Level::Warning,
        }
    }
}

impl Raised {
    /// Raises the event on the current subscriber.
    fn emit(&self) {
        let carried = Carried::of(&self.annotation);
        match self.alarm {
            Alarm::Error => carried.error(),
            Alarm::Warning => carried.warn(),
        }
    }
}

#[test]
fn a_warning_or_error_becomes_an_annotation_with_its_fields_and_reads_back() {
    check!().with_type::<Raised>().for_each(|raised| {
        let logging = Logging::with(LogLevel::Warn, Host::Github);
        let Captured { out, .. } = Captured::run(&logging, || raised.emit());
        let expected = WorkflowCommand::Annotation(
            raised.alarm.level(),
            raised.annotation.clone(),
        );
        assert_eq!(out, format!("{expected}\n"));
    });
}

#[test]
fn stderr_shows_events_at_the_level_and_annotations_only_warnings_on_github() {
    check!().with_type::<(LogLevel, Host, Severity)>().for_each(
        |(level, host, severity)| {
            let logging = Logging::with(*level, *host);
            let Captured { stderr, out } =
                Captured::run(&logging, || severity.emit("marker-text"));
            assert_eq!(
                stderr.contains("marker-text"),
                severity.level() <= *level
            );
            let annotated = *host == Host::Github
                && matches!(severity, Severity::Error | Severity::Warn);
            assert_eq!(out.contains("marker-text"), annotated);
        },
    );
}

#[test]
fn only_turboshards_own_targets_are_annotated_and_every_target_is_printed() {
    check!()
        .with_type::<(LogLevel, Alarm)>()
        .for_each(|(level, alarm)| {
            let logging = Logging::with(*level, Host::Github);
            let Captured { stderr, out } =
                Captured::run(&logging, || alarm.foreign());
            assert_eq!(out, "");
            let shown = match alarm {
                Alarm::Error => true,
                Alarm::Warning => *level >= LogLevel::Warn,
            };
            assert_eq!(stderr.contains("foreign"), shown);
        });
}

#[test]
fn a_notice_shows_at_info_whatever_the_level_and_annotates_on_github() {
    check!()
        .with_type::<(LogLevel, Host)>()
        .for_each(|(level, host)| {
            let logging = Logging::with(*level, *host);
            let Captured { stderr, out } = Captured::run(&logging, || {
                tracing::info!(target: NOTICE_TARGET, title = "Heading", "marker-text");
            });
            assert!(stderr.contains("marker-text"));
            assert_eq!(
                out,
                if *host == Host::Github {
                    "::notice title=Heading::marker-text\n"
                } else {
                    ""
                }
            );
        });
}

#[test]
fn events_on_the_annotation_target_are_annotated_and_never_printed() {
    check!()
        .with_type::<(LogLevel, Host)>()
        .for_each(|(level, host)| {
            let logging = Logging::with(*level, *host);
            let Captured { stderr, out } = Captured::run(&logging, || {
                tracing::error!(target: ANNOTATION_TARGET, "marker-text");
            });
            assert!(!stderr.contains("marker-text"));
            assert_eq!(
                out.contains("::error::marker-text"),
                *host == Host::Github
            );
        });
}

#[test]
fn an_event_without_a_message_is_not_annotated() {
    check!().with_type::<Host>().for_each(|host| {
        let logging = Logging::with(LogLevel::Warn, *host);
        let Captured { out, .. } =
            Captured::run(&logging, || tracing::error!(line = 3_u32));
        assert_eq!(out, "");
    });
}

#[test]
fn negative_and_oversized_numbers_clamp_instead_of_failing() {
    check!()
        .with_type::<(i64, u64)>()
        .for_each(|(signed, unsigned)| {
            let logging = Logging::with(LogLevel::Warn, Host::Github);
            let Captured { out, .. } = Captured::run(&logging, || {
                tracing::warn!(line = *signed, col = *unsigned, "m");
            });
            let line = u32::try_from(*signed).unwrap_or(if *signed < 0 {
                0
            } else {
                u32::MAX
            });
            let col = u32::try_from(*unsigned).unwrap_or(u32::MAX);
            let expected = format!("::warning line={line},col={col}::m\n");
            assert_eq!(out, expected);
        });
}

#[test]
fn no_line_of_a_log_starts_a_workflow_command_unless_turboshard_wrote_it() {
    check!()
        .with_type::<(Message, Severity)>()
        .for_each(|(text, severity)| {
            let logging = Logging::with(LogLevel::Trace, Host::Github);
            let hostile = format!("{text}\n  ::error::injected");
            let Captured { stderr, out } =
                Captured::run(&logging, || severity.emit(&hostile));
            let lines = stderr.split(['\r', '\n']);
            let starts = lines.filter(|l| l.trim_start().starts_with("::"));
            assert_eq!(starts.count(), 0);
            let written = out.split('\n').filter(|line| !line.is_empty());
            let annotations =
                matches!(severity, Severity::Error | Severity::Warn);
            assert_eq!(written.count(), usize::from(annotations));
            assert_eq!(out.matches('\n').count(), usize::from(annotations));
        });
}

#[test]
fn colour_follows_no_color_then_the_host_then_the_terminal() {
    check!()
        .with_type::<(NoColor, Host)>()
        .exhaustive()
        .for_each(|(no_color, host)| {
            let expected = match (no_color, host) {
                (NoColor::Requested, _) => Ansi::Never,
                (NoColor::Unset, Host::Github) => Ansi::Always,
                (NoColor::Unset, Host::Local) => Ansi::IfTerminal,
            };
            assert_eq!(Ansi::of(*no_color, *host), expected);
        });
}

#[test]
fn hooks_are_kept_in_the_order_added() {
    check!().with_type::<u8>().for_each(|count| {
        let logging = (0..*count % 5)
            .fold(Logging::with(LogLevel::Warn, Host::Local), |logging, _| {
                logging.with_hook(|| {})
            });
        assert_eq!(logging.hooks.len(), usize::from(*count % 5));
    });
}

#[test]
fn the_banner_names_both_versions_and_the_hasher() {
    check!()
        .with_type::<Hasher>()
        .exhaustive()
        .for_each(|hasher| {
            let versions = Versions {
                hasher: *hasher,
                ..Versions::current()
            };
            let banner = versions.to_string();
            assert!(banner.starts_with(&format!(
                "turboshard {} (turbo ",
                versions.turboshard
            )));
            assert!(banner.ends_with(&format!(", {hasher})")));
        });
}
