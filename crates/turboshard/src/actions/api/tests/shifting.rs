//! A list that shifts while it is read.

use crate::tests::support::CaseBudget;
use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::paging::PagingCase;
use super::support::{self, ApiCase, Failure, block_on_case, make_list_answer};
use httpmock::Method;

/// A list that shifts while it is read: pages repeat items, totals move.
#[derive(Debug, TypeGenerator)]
struct ShiftingPages {
    /// How many distinct runners the pages hold between them.
    #[generator(1..=300)]
    distinct: u16,
    /// How many items each page repeats from the page before.
    #[generator(0..=20)]
    repeats: u8,
    /// How far each page's total strays from the distinct count.
    strays: [i8; 10],
}

impl ShiftingPages {
    /// The runner numbers page `page`, from 1, lists.
    fn runner_numbers_on(&self, page: usize) -> Vec<usize> {
        let step = 100_usize.saturating_sub(usize::from(self.repeats));
        let first = page.saturating_sub(1).saturating_mul(step);
        let last = first.saturating_add(100).min(usize::from(self.distinct));
        (first..last).collect()
    }

    /// The total page `page`, from 1, reports.
    fn total_on(&self, page: usize) -> usize {
        let stray = self.strays.get(page.saturating_sub(1)).copied();
        usize::from(self.distinct)
            .saturating_add_signed(isize::from(stray.unwrap_or(0)))
    }

    /// What a read should return: each runner once, until a total is met.
    fn expected_runners(&self) -> Vec<usize> {
        let mut held: Vec<usize> = Vec::new();
        for page in 1..=10 {
            let listed = self.runner_numbers_on(page);
            let fresh = listed.iter().filter(|number| !held.contains(number));
            held.extend(fresh.copied().collect::<BTreeSet<_>>());
            if listed.is_empty() || held.len() >= self.total_on(page) {
                break;
            }
        }
        held
    }

    /// Serves all ten pages, each with its own total.
    async fn serve_ten_pages(&self, case: &ApiCase) {
        for page in 1..=10 {
            let runners: Vec<_> = self
                .runner_numbers_on(page)
                .into_iter()
                .map(PagingCase::example_runner)
                .collect();
            let body =
                make_list_answer("runners", &runners, self.total_on(page));
            let path = case.repo_path("/actions/runners");
            case.add_route(Method::GET, &path, |when, then| {
                when.query_param("page", page.to_string());
                then.status(200).body(body);
            })
            .await;
        }
    }

    /// Reads the list and checks it against the model.
    async fn check_against_model(&self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        self.serve_ten_pages(&case).await;
        let runners =
            case.github_client(support::TOKEN)?.repo_runners().await?;
        case.close_case().await;
        let names: Vec<_> =
            runners.into_iter().map(|runner| runner.name).collect();
        let expected: Vec<_> = self
            .expected_runners()
            .into_iter()
            .map(|number| format!("runner-{number}"))
            .collect();
        assert_eq!(names, expected);
        Ok(())
    }
}

/// How many cases the property below runs.
static SHIFTING: CaseBudget = CaseBudget::with_many_cases();

#[tokio::test(flavor = "multi_thread")]
async fn a_runner_listed_twice_counts_once_whatever_the_totals_say() {
    check!().with_type::<ShiftingPages>().for_each(|shifting| {
        if !SHIFTING.spend_case() {
            return Ok(());
        }
        block_on_case(shifting.check_against_model())
    });
}
