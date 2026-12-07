//! Properties of job results and job counts.

use bolero::check;

use super::{JobCount, JobResult};

#[test]
fn a_job_result_reads_as_it_prints() {
    check!().with_type::<JobResult>().for_each(|result| {
        let json = serde_json::to_string(result);
        assert_eq!(
            json.map(|text| text.trim_matches('"').to_owned()).ok(),
            Some(result.to_string())
        );
    });
}

#[test]
fn a_job_count_says_one_job_or_n_jobs() {
    check!()
        .with_generator(0..4usize)
        .exhaustive()
        .for_each(|count| {
            let said = JobCount(*count).to_string();
            let noun = if *count == 1 { "job" } else { "jobs" };
            assert_eq!(said, format!("{count} {noun}"));
        });
}
