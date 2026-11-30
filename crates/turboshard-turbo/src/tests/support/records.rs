use crate::cache::FailedRecord;
use crate::shard::ShardOutcome;

impl ShardOutcome {
    /// Each record carries its failed task's exit code and error text.
    pub(crate) fn assert_records_say_why(&self, records: &[FailedRecord]) {
        self.failed.iter().zip(records).for_each(|(task, record)| {
            let run = task.execution.as_ref();
            let error = run.and_then(|run| run.error.clone());
            assert_eq!(record.error, error.unwrap_or_default());
            assert!(record.exit.is_some());
            assert_eq!(record.exit, run.and_then(|run| run.exit_code));
        });
    }
}
