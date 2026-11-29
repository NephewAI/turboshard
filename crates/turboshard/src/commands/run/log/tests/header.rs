//! The header, the times and the capability lists of the run's log.

use std::time::Duration;

use bolero::check;
use turboshard_plan::{CapName, ShardName, TaskConcurrency, TaskKey};

use super::super::names::Names;
use super::super::{Elapsed, RunLog};
use crate::commands::run::tests::support::shard::OneShard;
use crate::tests::support::Stopped;

#[test]
fn the_header_names_the_shard_its_tasks_and_its_concurrency() {
    check!()
        .with_type::<(ShardName, TaskConcurrency, Vec<TaskKey>)>()
        .for_each(|(name, concurrency, tasks)| {
            let entry = OneShard::listing(name.clone(), *concurrency, tasks);
            let mut out = Vec::new();
            RunLog::new(&mut out).header(&entry);
            let (tasks, concurrency) =
                (entry.tasks.len(), concurrency.as_number());
            let wanted = format!(
                "turboshard run · {name} · {tasks} tasks, \
                 shortest first · concurrency {concurrency}"
            );
            let text = String::from_utf8_lossy(&out);
            assert_eq!(Stopped::of(&text).inside, [wanted.as_str()]);
        });
}

#[test]
fn a_time_reads_as_seconds_to_a_tenth_in_six_columns() {
    check!()
        .with_generator(0..5000_u32)
        .exhaustive()
        .for_each(|tenths| {
            let time =
                Elapsed(Duration::from_millis(100).saturating_mul(*tenths));
            let seconds = format!("{}.{}", tenths / 10, tenths % 10);
            assert_eq!(time.to_string(), format!("{seconds:>6} s"));
        });
}

#[test]
fn capabilities_are_listed_with_commas() {
    check!().with_type::<Vec<CapName>>().for_each(|names| {
        let each: Vec<String> = names.iter().map(ToString::to_string).collect();
        let shown = Names(names.iter().collect()).to_string();
        assert_eq!(shown, each.join(", "));
    });
}
