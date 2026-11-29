//! Properties of the jobs' results.

use bolero::check;

use super::{JobCount, JobResult};

#[test]
fn a_count_says_one_job_or_n_jobs() {
    check!()
        .with_generator(0..4_usize)
        .exhaustive()
        .for_each(|count| {
            let wanted = match count {
                1 => "1 job".to_owned(),
                _ => format!("{count} jobs"),
            };
            assert_eq!(JobCount(*count).to_string(), wanted);
        });
}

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
