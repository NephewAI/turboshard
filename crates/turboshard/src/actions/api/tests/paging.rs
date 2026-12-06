//! `PagingCase`: every runner once at any page size.

use crate::tests::support::CaseBudget;
use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;
use serde_json::Value;

use super::support::{
    self, ApiCase, Failure, block_on_case, make_list_answer,
    make_runner_example,
};

/// A list of runners, and how many the server shows a page.
#[derive(Debug, TypeGenerator)]
pub(super) struct PagingCase {
    /// How many runners one page holds.
    #[generator(1..=100)]
    size: u8,
    /// How many full pages the list fills, 10 being the most read.
    #[generator(0..=10)]
    full: u8,
    /// How many runners spill onto one more page.
    spill: u8,
    /// Whether the list claims one runner past the ten pages read.
    unread: bool,
}

impl PagingCase {
    /// How many runners the list holds.
    fn total_runners(&self) -> usize {
        let size = usize::from(self.size);
        let spill = usize::from(self.spill.min(self.size.saturating_sub(1)));
        match self.full {
            10 => size.saturating_mul(10),
            full => {
                size.saturating_mul(usize::from(full)).saturating_add(spill)
            }
        }
    }

    /// The pages the server serves, each under its page number.
    async fn serve_pages(&self, case: &ApiCase) {
        let (size, total) = (usize::from(self.size), self.total_runners());
        let claimed =
            total.saturating_add(usize::from(self.unread && self.full == 10));
        for page in 1..=total.div_ceil(size).max(1) {
            let first = page.saturating_sub(1).saturating_mul(size);
            let last = first.saturating_add(size).min(total);
            let runners: Vec<_> =
                (first..last).map(Self::example_runner).collect();
            let body = make_list_answer("runners", &runners, claimed);
            let path = case.repo_path("/actions/runners");
            case.add_route(Method::GET, &path, |when, then| {
                when.query_param("per_page", "100")
                    .query_param("page", page.to_string());
                then.status(200).body(body);
            })
            .await;
        }
    }

    /// The example runner numbered `number`.
    pub(super) fn example_runner(number: usize) -> Value {
        make_runner_example(number, &format!("runner-{number}"))
    }

    /// Reads the list and checks every runner came once, in order.
    async fn check_every_runner(&self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        self.serve_pages(&case).await;
        let runners =
            case.github_client(support::TOKEN)?.repo_runners().await?;
        case.close_case().await;
        let names: Vec<_> =
            runners.into_iter().map(|runner| runner.name).collect();
        let expected: Vec<_> = (0..self.total_runners())
            .map(|number| format!("runner-{number}"))
            .collect();
        assert_eq!(names, expected);
        Ok(())
    }
}

/// How many cases the property below runs.
static PAGING: CaseBudget = CaseBudget::with_many_cases();

#[tokio::test(flavor = "multi_thread")]
async fn paging_returns_every_runner_once_at_any_page_size() {
    check!().with_type::<PagingCase>().for_each(|paging| {
        if !PAGING.spend_case() {
            return Ok(());
        }
        block_on_case(paging.check_every_runner())
    });
}
