//! Properties of the setup and cancel lines of the shard run log.

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use bolero::check;
use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use turboshard_plan::CapName;

use super::super::RunLog;
use crate::lib_tests::helpers::StoppedBlocks;
use turboshard_setups::{PostOutcome, PostResult, SetupTiming, SetupVerdict};

/// The times at which one setup started and ended, and whether it failed.
#[derive(Debug, Clone, TypeGenerator)]
struct GeneratedSetupTiming {
    /// The capability that the setup provides.
    setup: CapName,
    /// The time at which the setup started.
    #[generator((0..600_000u64).map_gen(Duration::from_millis))]
    began: Duration,
    /// The time at which the setup ended.
    #[generator((0..600_000u64).map_gen(Duration::from_millis))]
    done: Duration,
    /// Whether a step of the setup failed.
    failed: bool,
}

/// The setups that a shard turns on and how each ended.
#[derive(Debug, Clone, TypeGenerator)]
struct GeneratedSetups {
    /// The setups that the shard starts, which also have post steps.
    #[generator(produce::<BTreeSet<_>>().with().len(0usize..=3))]
    on: BTreeSet<CapName>,
    /// When each setup started and ended, and how.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    timed: Vec<GeneratedSetupTiming>,
}

/// The run that a failed shard cancels.
#[derive(Debug, Clone, TypeGenerator)]
struct CancelledRun {
    /// The number of the run.
    run: u64,
    /// The number of tasks that failed.
    #[generator(0u8..=2)]
    failed: u8,
}

impl GeneratedSetups {
    /// Builds the timings as the setups report them.
    fn setup_timings(&self) -> Vec<SetupTiming> {
        let timing = |each: &GeneratedSetupTiming| SetupTiming {
            capability: each.setup.clone(),
            started: each.began,
            ended: each.done,
            verdict: if each.failed {
                SetupVerdict::Failed
            } else {
                SetupVerdict::Ready
            },
        };
        self.timed.iter().map(timing).collect()
    }

    /// Builds a post step that passed for each setup.
    fn post_outcomes(&self) -> Vec<PostOutcome> {
        let post = |capability: &CapName| PostOutcome {
            capability: capability.clone(),
            action: String::from("post"),
            result: PostResult::Succeeded,
        };
        self.on.iter().map(post).collect()
    }

    /// Tells whether the lines show each setup that is ready and each one that
    /// failed.
    fn shows_endings(&self, lines: &[&str]) -> bool {
        let count = |label: &str| {
            lines.iter().filter(|line| line.contains(label)).count()
        };
        let failed = self.timed.iter().filter(|each| each.failed).count();
        let ready = self.timed.len().saturating_sub(failed);
        (count(" s  ready  "), count(" s  FAIL   ")) == (ready, failed)
    }

    /// Gives the lines that the setups write: started, each ended, and posts.
    fn count_setup_lines(&self) -> usize {
        let each = usize::from(!self.on.is_empty());
        [each, self.timed.len(), each].iter().sum()
    }

    /// Tells whether a line is a time stamp followed by `label` and the setups'
    /// names, if any.
    fn lists_names(&self, line: Option<&&str>, label: &str) -> bool {
        let names: Vec<String> =
            self.on.iter().map(ToString::to_string).collect();
        let wanted = format!("{label}{}", names.join(", "));
        let listed = line.filter(|_| !self.on.is_empty());
        let stamp = |text: &str| {
            let stamp = text.strip_suffix(&wanted)?.strip_suffix(" s")?;
            stamp.trim().parse::<f64>().ok()
        };
        listed.is_none_or(|text| stamp(text).is_some())
    }
}

#[test]
fn setup_and_cancel_lines_name_their_capabilities_and_the_run() {
    check!()
        .with_type::<(GeneratedSetups, CancelledRun)>()
        .for_each(|(setups, cancel)| {
            let cancelling = format!(" · cancelling run {} (e)", cancel.run);
            let mut out = Vec::new();
            let mut log = RunLog::new(&mut out, Instant::now());
            log.add_started_lines(&setups.on);
            log.add_ended_lines(&setups.setup_timings());
            log.add_post_lines(&setups.post_outcomes());
            let failures = usize::from(cancel.failed);
            log.write_finished_line(failures, Some(&cancelling));
            let text = String::from_utf8_lossy(&out);
            let inside = StoppedBlocks::split_stop_blocks(&text).lines;
            assert_eq!(
                inside.len(),
                setups.count_setup_lines().saturating_add(1)
            );
            assert!(setups.shows_endings(&inside));
            assert!(setups.lists_names(inside.first(), "  setup  "));
            let before_last = inside.get(inside.len().saturating_sub(2));
            assert!(setups.lists_names(before_last, "  post   "));
            let last = inside.last().copied().unwrap_or_default();
            let named = format!("cancelling run {} ", cancel.run);
            assert_eq!(last.contains(&named), cancel.failed > 0);
            assert_eq!(last.contains(" done at "), cancel.failed == 0);
            assert_eq!(last.contains(" failed at "), cancel.failed > 0);
        });
}
