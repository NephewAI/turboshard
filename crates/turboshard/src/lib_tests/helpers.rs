//! The helpers that every module's tests in this crate share.

pub(crate) mod step_variables;

use bolero::{ValueGenerator, one_value_of};
use httpmock::MockServer;
use std::future::Future;
use std::io::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
pub(crate) use step_variables::GITHUB;
use tokio::runtime::Runtime;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::MakeWriter;
use turboshard_config::{ConfigError, LoadedConfig};

/// An in-memory writer whose clones all share one buffer.
#[derive(Debug, Clone, Default)]
pub(crate) struct CaptureBuffer(Arc<Mutex<Vec<u8>>>);

impl Write for CaptureBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for CaptureBuffer {
    type Writer = Self;

    fn make_writer(&'a self) -> Self {
        self.clone()
    }
}

impl CaptureBuffer {
    /// Returns everything that was written so far, as text.
    pub(crate) fn written_text(&self) -> String {
        let buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&buffer).into_owned()
    }
}

/// How many cases have opened in this process.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// # Open Case Number
///
/// Returns a number that no other case of this process has had, which keeps
/// the names and path prefixes of concurrent cases apart.
pub(crate) fn open_case_number() -> usize {
    OPENED.fetch_add(1, Ordering::Relaxed)
}

/// The runtime that every case of this process runs on, built on first use.
static SHARED_RUNTIME: LazyLock<io::Result<Runtime>> =
    LazyLock::new(Runtime::new);

/// # Run Case On Runtime
///
/// Drives an async case to completion from a synchronous test on a runtime
/// that all the cases of the process share.
pub(crate) fn run_case_on_runtime<Case: Future>(
    case: Case,
) -> io::Result<Case::Output> {
    SHARED_RUNTIME
        .as_ref()
        .map(|runtime| runtime.block_on(case))
        .map_err(|error| io::Error::new(error.kind(), error.to_string()))
}

/// A plan failure caused by a config whose syntax error is at a known place.
pub(crate) fn fail_plan_at(lines: usize, pad: usize) -> ConfigError {
    let text = format!("{}k:{}@\n", "a: 1\n".repeat(lines), " ".repeat(pad));
    let loaded = LoadedConfig::parse_config_text("c.yml", &text);
    loaded.expect_err("a syntax error")
}

/// The mock server that the whole process shares, where each case runs under an
/// owner of its own.
pub(crate) static MOCK_SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// The variables of a GitHub step, where any entry of `more` replaces the
/// variable of the same name.
pub(crate) fn hosted_step_variables(
    more: impl IntoIterator<Item = (String, String)>,
) -> Vec<(String, String)> {
    let base = GITHUB
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    base.chain(more).collect()
}

/// GitHub's documented example answer for listing an organization's runner
/// groups.
pub(crate) const RUNNER_GROUPS: &str =
    include_str!("../github/fixtures/runner-groups.json");

/// GitHub's documented example answer for listing the runners of a group or a
/// repository.
pub(crate) const RUNNERS: &str =
    include_str!("../github/fixtures/runners.json");

/// GitHub's documented example answer for listing a repository's workflow runs.
pub(crate) const WORKFLOW_RUNS: &str =
    include_str!("../github/fixtures/workflow-runs.json");

/// GitHub's documented example answer for getting one workflow run.
pub(crate) const WORKFLOW_RUN: &str =
    include_str!("../github/fixtures/workflow-run.json");

/// The token that the run of a case carries unless a test says otherwise.
pub(crate) const RUN_TOKEN: &str = "run-token";

/// A generator of the five levels that a stderr formatter can show.
pub(crate) fn generate_log_levels() -> impl ValueGenerator<Output = LevelFilter>
{
    one_value_of([
        LevelFilter::ERROR,
        LevelFilter::WARN,
        LevelFilter::INFO,
        LevelFilter::DEBUG,
        LevelFilter::TRACE,
    ])
}

/// Output that is split into the lines inside stopped blocks and the lines
/// outside them.
#[derive(Debug, Default)]
pub(crate) struct StoppedBlocks<'a> {
    /// The lines outside any `stop-commands` block, without the markers.
    pub(crate) outside: Vec<&'a str>,
    /// The lines inside a block, without the markers.
    pub(crate) inside: Vec<&'a str>,
    /// The token of the block that is still open, or `None` when every block is
    /// closed.
    pub(crate) open: Option<&'a str>,
}

impl<'a> StoppedBlocks<'a> {
    /// Splits text at its `::stop-commands::TOKEN` and `::TOKEN::` marker
    /// lines.
    pub(crate) fn split_stop_blocks(text: &'a str) -> Self {
        text.lines().fold(Self::default(), |mut split, line| {
            let named = line.strip_prefix("::");
            let closes = split.open.is_some_and(|token| {
                named.and_then(|name| name.strip_suffix("::")) == Some(token)
            });
            match (split.open, line.strip_prefix("::stop-commands::")) {
                (None, Some(token)) => split.open = Some(token),
                (Some(_), _) if closes => split.open = None,
                (Some(_), _) => split.inside.push(line),
                (None, None) => split.outside.push(line),
            }
            split
        })
    }
}

impl<'a> StoppedBlocks<'a> {
    /// Joins lines into text, each ending in a newline.
    pub(crate) fn join_lines(lines: &[&str]) -> String {
        lines.iter().flat_map(|line| [*line, "\n"]).collect()
    }

    /// Returns the lines outside any stopped block as text, each ending in a
    /// newline.
    pub(crate) fn collect_outside_text(text: &'a str) -> String {
        Self::join_lines(&Self::split_stop_blocks(text).outside)
    }
}

/// The error that a property's setup returns when it goes wrong.
pub type CaseError = bolero::bolero_engine::Error;
