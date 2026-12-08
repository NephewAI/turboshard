//! A list that shifts while it is read.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::helpers::mock_github::{
    self, ApiCase, Failure, block_on_case, list_labels, make_list_answer,
};
use super::paging::PagingCase;
use httpmock::Method;

/// A list that shifts while it is read, where pages repeat items and totals
/// move.
#[derive(Debug, TypeGenerator)]
struct ShiftingPages {
    /// How many distinct runners the pages hold between them.
    #[generator(1..=300)]
    distinct: u16,
    /// How many items each page repeats from the page before it.
    #[generator(0..=20)]
    repeats: u8,
    /// How far each page's total strays from the distinct count.
    strays: [i8; 10],
}

impl ShiftingPages {
    /// Returns the runner numbers that page `page`, counted from 1, lists.
    fn runner_numbers_on(&self, page: usize) -> Vec<usize> {
        let step = 100_usize.saturating_sub(usize::from(self.repeats));
        let first = page.saturating_sub(1).saturating_mul(step);
        let last = first.saturating_add(100).min(usize::from(self.distinct));
        (first..last).collect()
    }

    /// Returns the total that page `page`, counted from 1, reports.
    fn total_on(&self, page: usize) -> usize {
        let stray = self.strays.get(page.saturating_sub(1)).copied();
        usize::from(self.distinct)
            .saturating_add_signed(isize::from(stray.unwrap_or(0)))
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

    /// Reads the list and checks that each runner came back once and none was
    /// skipped.
    async fn check_no_repeats(&self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        self.serve_ten_pages(&case).await;
        let runners = case
            .github_client(mock_github::TOKEN)?
            .repo_runners()
            .await?;
        case.close_case().await;
        let names = list_labels(runners);
        let expected: Vec<_> = (0..names.len())
            .map(|number| format!("runner-{number}"))
            .collect();
        assert_eq!(names, expected);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_runner_listed_twice_counts_once_whatever_the_totals_say() {
    check!()
        .with_type::<ShiftingPages>()
        .with_iterations(100)
        .for_each(|shifting| block_on_case(shifting.check_no_repeats()));
}
