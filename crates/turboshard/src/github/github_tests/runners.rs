//! The runners of a repository and of runner groups, over pages that repeat
//! and shift.

use std::ops::Range;

use httpmock::Method;
use rstest::rstest;
use serde_json::Value;

use crate::lib_tests::helpers::mock_github::{
    self, MockGithub, list_labels, make_list_answer, make_runner_example,
    set_example_fields, take_first_example,
};

/// One page of runners: the numbers of the runners it lists and the total that
/// it claims.
type RunnerPage = (Range<usize>, usize);

/// Builds an entry of the organization's group listing.
fn example_group(id: u8, inherited: bool) -> Value {
    let group = take_first_example(mock_github::RUNNER_GROUPS, "runner_groups");
    let fields = [
        ("id", Value::from(id)),
        ("name", Value::from("shared")),
        ("inherited", Value::from(inherited)),
    ];
    set_example_fields(group, fields)
}

/// Builds the runner that is numbered `number`.
fn example_runner(number: usize) -> Value {
    make_runner_example(number, &format!("runner-{number}"))
}

#[rstest]
#[case::own_first(&[(10, false), (20, true)])]
#[case::inherited_first(&[(20, true), (10, false)])]
#[tokio::test(flavor = "multi_thread")]
async fn a_group_name_shared_with_an_enterprise_group_means_the_organizations(
    #[case] listing: &[(u8, bool)],
) {
    let case = MockGithub::open_case();
    let groups: Vec<_> = listing
        .iter()
        .map(|(id, inherited)| example_group(*id, *inherited))
        .collect();
    let listing = make_list_answer("runner_groups", &groups, 2);
    case.serve_body(&case.org_path("/actions/runner-groups"), listing)
        .await;
    for (id, name) in [(10, "own"), (20, "inherited")] {
        let runners =
            make_list_answer("runners", &[make_runner_example(1, name)], 1);
        let path =
            case.org_path(&format!("/actions/runner-groups/{id}/runners"));
        case.serve_body(&path, runners).await;
    }
    let github = case.github_client(mock_github::TOKEN);
    let org = case.repo_slug().owner;
    let found = github.runner_group_runners(&org, "shared").await.unwrap();
    assert_eq!(list_labels(found), ["own"]);
}

/// Serves ten pages of the repository's runners, where `pages` lists the
/// runner numbers and the claimed total of each page and the rest are empty.
async fn serve_runner_pages(case: MockGithub, pages: &[RunnerPage]) {
    let last_total = pages.last().map_or(0, |(_, total)| *total);
    for page in 1..=10_usize {
        let (numbers, total) = pages
            .get(page.saturating_sub(1))
            .cloned()
            .unwrap_or((0..0, last_total));
        let runners: Vec<_> = numbers.map(example_runner).collect();
        let body = make_list_answer("runners", &runners, total);
        let path = case.repo_path("/actions/runners");
        case.add_route(Method::GET, &path, |when, then| {
            when.query_param("per_page", "100")
                .query_param("page", page.to_string());
            then.status(200).body(body);
        })
        .await;
    }
}

/// Reads the repository's runners and returns their numbers.
async fn read_runner_numbers(case: MockGithub) -> Vec<String> {
    let github = case.github_client(mock_github::TOKEN);
    list_labels(github.repo_runners().await.unwrap())
}

/// Returns the names of the runners numbered below `count`.
fn first_runner_names(count: usize) -> Vec<String> {
    (0..count)
        .map(|number| format!("runner-{number}"))
        .collect()
}

#[rstest]
#[case::no_runners(&[0], 0, 0)]
#[case::one_partial_page(&[37], 37, 37)]
#[case::exactly_one_full_page(&[100], 100, 100)]
#[case::full_pages_and_a_spill(&[100, 100, 5], 205, 205)]
#[case::pages_shorter_than_asked(&[30, 30, 30], 90, 90)]
#[case::pages_of_one(&[1; 10], 10, 10)]
#[case::ten_full_pages(&[100; 10], 1000, 1000)]
#[case::a_total_beyond_the_ten_pages_read(&[100; 10], 1001, 1000)]
#[tokio::test(flavor = "multi_thread")]
async fn paging_returns_every_runner_once_at_any_page_size(
    #[case] sizes: &[usize],
    #[case] total: usize,
    #[case] expected: usize,
) {
    let case = MockGithub::open_case();
    let starts = sizes.iter().scan(0_usize, |next, size| {
        let numbers = *next..next.saturating_add(*size);
        *next = numbers.end;
        Some((numbers, total))
    });
    serve_runner_pages(case, &starts.collect::<Vec<_>>()).await;
    let names = read_runner_numbers(case).await;
    assert_eq!(names, first_runner_names(expected));
}

#[rstest]
#[case::pages_that_repeat_their_neighbours(
    &[(0..100, 250), (90..190, 250), (180..250, 250)], 250
)]
#[case::a_page_that_repeats_the_one_before(
    &[(0..100, 150), (0..100, 150), (100..150, 150)], 150
)]
#[case::a_total_that_strays_from_page_to_page(
    &[(0..100, 240), (100..200, 255), (200..250, 250)], 250
)]
#[case::a_total_too_high_reads_to_the_empty_page(
    &[(0..100, 999), (100..200, 999), (200..250, 999)], 250
)]
#[case::a_total_too_low_stops_early(
    &[(0..100, 90), (100..200, 250)], 100
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_runner_listed_twice_counts_once_whatever_the_totals_say(
    #[case] pages: &[RunnerPage],
    #[case] expected: usize,
) {
    let case = MockGithub::open_case();
    serve_runner_pages(case, pages).await;
    let names = read_runner_numbers(case).await;
    assert_eq!(names, first_runner_names(expected));
}
