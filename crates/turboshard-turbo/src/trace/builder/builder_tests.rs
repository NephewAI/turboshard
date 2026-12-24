//! Property tests for the trace builder.

use bolero::check;

use super::*;

#[test]
fn a_path_interned_twice_has_one_index_and_reads_back() {
    check!().with_type::<Vec<String>>().for_each(|paths| {
        let mut table = PathTable::default();
        let indexes: Vec<_> =
            paths.iter().map(|path| table.intern_path(path)).collect();
        let again: Vec<_> =
            paths.iter().map(|path| table.intern_path(path)).collect();
        assert_eq!(indexes, again);
        let held = table.into_paths();
        let read_back = indexes.iter().map(|index| {
            let at = index.to_position().unwrap();
            held[at].clone()
        });
        assert!(read_back.eq(paths.iter().cloned()));
    });
}

/// The identity of some task.
fn build_identity() -> TraceIdentity {
    TraceIdentity {
        task: "a#b".parse().unwrap(),
        task_hash: None,
        weak_key: None,
        portable_key: None,
        run: turboshard_plan::RunId(1),
        attempt: turboshard_plan::RunAttempt(1),
        shard: "s".into(),
    }
}

#[test]
fn a_built_trace_holds_each_logged_path_once_and_finds_it() {
    check!().with_type::<(Vec<String>, Vec<String>)>().for_each(
        |(absent, programs)| {
            let log = AccessLog {
                absent: absent.iter().cloned().collect(),
                executables: programs.iter().cloned().collect(),
                ..AccessLog::default()
            };
            let trace = TraceBuilder::new(build_identity()).build_trace(
                &log,
                Vec::new(),
                &TraceExtras::default(),
            );
            let found: BTreeSet<_> =
                trace.absent_paths().map(str::to_owned).collect();
            assert_eq!(found, log.absent);
            let programs_found: BTreeSet<_> =
                trace.executed_programs().map(str::to_owned).collect();
            assert_eq!(programs_found, log.executables);
            let unique: BTreeSet<_> = trace.paths.iter().collect();
            assert_eq!(unique.len(), trace.paths.len());
        },
    );
}
