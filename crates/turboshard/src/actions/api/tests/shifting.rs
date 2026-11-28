//! A list that shifts while it is read.

use crate::tests::support::{Budget, Cases};
use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::paging::Paging;
use super::support::{self, Block, Case, Example, Failure};
use httpmock::Method;

/// A list that shifts while it is read: pages repeat items, totals move.
#[derive(Debug, TypeGenerator)]
struct Shifting {
    /// How many distinct runners the pages hold between them.
    #[generator(1..=300)]
    distinct: u16,
    /// How many items each page repeats from the page before.
    #[generator(0..=20)]
    repeats: u8,
    /// How far each page's total strays from the distinct count.
    strays: [i8; 10],
}

impl Shifting {
    /// The runner numbers page `page`, from 1, lists.
    fn page(&self, page: usize) -> Vec<usize> {
        let step = 100_usize.saturating_sub(usize::from(self.repeats));
        let first = page.saturating_sub(1).saturating_mul(step);
        let last = first.saturating_add(100).min(usize::from(self.distinct));
        (first..last).collect()
    }

    /// The total page `page`, from 1, reports.
    fn total(&self, page: usize) -> usize {
        let stray = self.strays.get(page.saturating_sub(1)).copied();
        usize::from(self.distinct)
            .saturating_add_signed(isize::from(stray.unwrap_or(0)))
    }

    /// What a read should return: each runner once, until a total is met.
    fn expected(&self) -> Vec<usize> {
        let mut held: Vec<usize> = Vec::new();
        for page in 1..=10 {
            let listed = self.page(page);
            let fresh = listed.iter().filter(|number| !held.contains(number));
            held.extend(fresh.copied().collect::<BTreeSet<_>>());
            if listed.is_empty() || held.len() >= self.total(page) {
                break;
            }
        }
        held
    }

    /// Serves all ten pages, each with its own total.
    async fn serve(&self, case: &Case) {
        for page in 1..=10 {
            let runners: Vec<_> =
                self.page(page).into_iter().map(Paging::runner).collect();
            let body = Example::list("runners", &runners, self.total(page));
            let path = case.repo("/actions/runners");
            case.route(Method::GET, &path, |when, then| {
                when.query_param("page", page.to_string());
                then.status(200).body(body);
            })
            .await;
        }
    }

    /// Reads the list and checks it against the model.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open()?;
        self.serve(&case).await;
        let runners = case.github(support::TOKEN)?.repo_runners().await?;
        case.close().await;
        let names: Vec<_> =
            runners.into_iter().map(|runner| runner.name.0).collect();
        let expected: Vec<_> = self
            .expected()
            .into_iter()
            .map(|number| format!("runner-{number}"))
            .collect();
        assert_eq!(names, expected);
        Ok(())
    }
}

/// How many cases the property below runs.
static SHIFTING: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn a_runner_listed_twice_counts_once_whatever_the_totals_say() {
    check!().with_type::<Shifting>().for_each(|shifting| {
        if !SHIFTING.spend() {
            return Ok(());
        }
        Block::on(shifting.check())
    });
}
