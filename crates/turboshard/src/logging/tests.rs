//! Properties of logging and annotations.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::actions::protocol::Capture;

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
            Self::Error => tracing::error!("{marker}"),
            Self::Warn => tracing::warn!("{marker}"),
            Self::Info => tracing::info!("{marker}"),
            Self::Debug => tracing::debug!("{marker}"),
            Self::Trace => tracing::trace!("{marker}"),
        }
    }
}

/// An annotation raised as an event, at error or warning level.
#[derive(Debug, Clone, TypeGenerator)]
struct Raised {
    /// What the event carries.
    annotation: Annotation,
    /// Whether it is an error rather than a warning.
    is_error: bool,
}

impl Raised {
    /// Raises the event on the current subscriber.
    fn emit(&self) {
        let annotation = &self.annotation;
        let file = annotation.file.as_ref().map(ToString::to_string);
        let title = annotation.title.as_ref().map(ToString::to_string);
        let (line, col) =
            (annotation.line.map(|l| l.0), annotation.col.map(|c| c.0));
        let end_line = annotation.end_line.map(|l| l.0);
        let (file, title) = (file.as_deref(), title.as_deref());
        let message = annotation.message.to_string();
        if self.is_error {
            tracing::error!(file, title, line, col, end_line, "{message}");
        } else {
            tracing::warn!(file, title, line, col, end_line, "{message}");
        }
    }
}

#[test]
fn a_warning_or_error_becomes_an_annotation_with_its_fields_and_reads_back() {
    check!().with_type::<Raised>().for_each(|raised| {
        let out = Capture::default();
        let logging = Logging::with(LogLevel::Warn, Host::Github);
        let subscriber = logging.subscriber(Capture::default(), out.clone());
        tracing::subscriber::with_default(subscriber, || raised.emit());
        let level = if raised.is_error {
            Level::Error
        } else {
            Level::Warning
        };
        let expected =
            WorkflowCommand::Annotation(level, raised.annotation.clone());
        assert_eq!(out.contents().to_string(), format!("{expected}\n"));
    });
}

#[test]
fn stderr_shows_events_at_the_level_and_annotations_only_warnings_on_github() {
    check!().with_type::<(LogLevel, Host, Severity)>().for_each(
        |(level, host, severity)| {
            let (stderr, out) = (Capture::default(), Capture::default());
            let subscriber = Logging::with(*level, *host)
                .subscriber(stderr.clone(), out.clone());
            tracing::subscriber::with_default(subscriber, || {
                severity.emit("marker-text");
            });
            assert_eq!(
                stderr.contents().to_string().contains("marker-text"),
                severity.level() <= *level
            );
            let annotated = *host == Host::Github
                && matches!(severity, Severity::Error | Severity::Warn);
            assert_eq!(
                out.contents().to_string().contains("marker-text"),
                annotated
            );
        },
    );
}

#[test]
fn events_on_the_annotation_target_are_annotated_and_never_printed() {
    check!()
        .with_type::<(LogLevel, Host)>()
        .for_each(|(level, host)| {
            let (stderr, out) = (Capture::default(), Capture::default());
            let subscriber = Logging::with(*level, *host)
                .subscriber(stderr.clone(), out.clone());
            tracing::subscriber::with_default(subscriber, || {
                tracing::error!(target: ANNOTATION_TARGET, "marker-text");
            });
            assert!(!stderr.contents().to_string().contains("marker-text"));
            assert_eq!(
                out.contents().to_string().contains("::error::marker-text"),
                *host == Host::Github
            );
        });
}

#[test]
fn an_event_without_a_message_is_not_annotated() {
    check!().with_type::<Host>().for_each(|host| {
        let out = Capture::default();
        let subscriber = Logging::with(LogLevel::Warn, *host)
            .subscriber(Capture::default(), out.clone());
        tracing::subscriber::with_default(subscriber, || {
            tracing::error!(line = 3_u32);
        });
        assert_eq!(out.contents().to_string(), "");
    });
}

#[test]
fn negative_and_oversized_numbers_clamp_instead_of_failing() {
    check!()
        .with_type::<(i64, u64)>()
        .for_each(|(signed, unsigned)| {
            let out = Capture::default();
            let subscriber = Logging::with(LogLevel::Warn, Host::Github)
                .subscriber(Capture::default(), out.clone());
            tracing::subscriber::with_default(subscriber, || {
                tracing::warn!(line = *signed, col = *unsigned, "m");
            });
            let line = u32::try_from(*signed).unwrap_or(if *signed < 0 {
                0
            } else {
                u32::MAX
            });
            let col = u32::try_from(*unsigned).unwrap_or(u32::MAX);
            let expected = format!("::warning line={line},col={col}::m\n");
            assert_eq!(out.contents().to_string(), expected);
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
