//! A listing is read only as far as the newest runs asked for.

use bolero::{check, one_value_of};
use httpmock::{Method, Mock};
use serde_json::Value;

use super::helpers::mock_github::{
    self, ApiCase, Failure, block_on_case, make_list_answer, make_run_example,
};
use super::{BUILD_FILE, BUILD_RUNS};
use crate::github::{NewestRuns, RunQuery};
use camino::Utf8PathBuf;

/// How many of the newest runs a read asks for, out of three pages of a hundred
/// runs.
struct NewestCase(u8);

impl NewestCase {
    /// Serves each of the three pages under its own mock.
    async fn serve_three_pages(case: &ApiCase) -> Vec<Mock<'static>> {
        let mut served = Vec::new();
        for page in 1..=3_u64 {
            let own = case.repo_slug().to_string();
            let first = page.saturating_mul(1000);
            let runs: Vec<Value> = (0..100_u64)
                .map(|n| make_run_example(first.saturating_add(n), &own))
                .collect();
            let body = make_list_answer("workflow_runs", &runs, 300);
            let path = case.repo_path(BUILD_RUNS);
            let mock = case
                .add_route(Method::GET, &path, |when, then| {
                    when.query_param("page", page.to_string());
                    then.status(200).body(body);
                })
                .await;
            served.push(mock);
        }
        served
    }

    /// Reads the listing and checks that only the pages needed were fetched.
    async fn read_listing(&self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        let served = Self::serve_three_pages(&case).await;
        let query = RunQuery {
            workflow: Utf8PathBuf::from(BUILD_FILE),
            newest: Some(NewestRuns(self.0)),
            ..RunQuery::default()
        };
        let runs = case
            .github_client(mock_github::TOKEN)?
            .workflow_runs(&query)
            .await?;
        let pages = usize::from(self.0).div_ceil(100);
        assert_eq!(runs.len(), pages.saturating_mul(100));
        for (index, mock) in served.iter().enumerate() {
            let called = usize::from(index < pages);
            assert_eq!(mock.calls_async().await, called);
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn paging_stops_once_the_newest_runs_asked_for_are_in_hand() {
    let wanted = one_value_of([1_u8, 99, 100, 101, 200, 201, 255]);
    check!()
        .with_generator(wanted)
        .exhaustive()
        .for_each(|wanted| block_on_case(NewestCase(*wanted).read_listing()));
}
