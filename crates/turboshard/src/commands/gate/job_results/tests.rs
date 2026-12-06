//! Properties of the jobs' results.

use bolero::check;

use super::JobResult;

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
