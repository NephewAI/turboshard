//! What a client prints, and where the token goes on a redirect.

use bolero::check;
use httpmock::Method;
use turboshard_setups::ZipballSource;

use super::support::{self, Block, Case, Failure};
use crate::actions::api::{ApiToken, RepoZipball};
use crate::tests::support::{CaseBudget, CaseCount};

#[tokio::test(flavor = "multi_thread")]
async fn a_token_and_the_client_holding_one_print_without_it() {
    check!().with_type::<String>().for_each(|secret| {
        Block::on(async {
            assert_eq!(
                format!("{:?}", ApiToken(secret.clone())),
                "ApiToken(..)"
            );
            let case = Case::open()?;
            let shown = format!("{:?}", case.github(support::TOKEN)?);
            assert!(shown.starts_with("GitHub { repo: "));
            assert!(shown.contains(&format!("{:?}", case.slug())));
            assert!(!shown.contains(support::TOKEN));
            Ok::<(), Failure>(())
        })
    });
}

/// A zipball whose redirect names another host.
struct RedirectedZipball;

impl RedirectedZipball {
    /// Downloads `archive` through the redirect, checking the token stays.
    async fn download_through_redirect(archive: &[u8]) -> Result<(), Failure> {
        let case = Case::open()?;
        let bearer = format!("Bearer {}", support::TOKEN);
        let port = Case::port();
        let target = case.other("/archive");
        let elsewhere = format!("http://localhost:{port}{target}");
        let redirect = case
            .route(Method::GET, &case.repo("/zipball/abc"), |when, then| {
                when.header("authorization", bearer);
                then.status(302).header("location", elsewhere);
            })
            .await;
        let served = case
            .route(Method::GET, &target, |when, then| {
                when.header_missing("authorization");
                then.status(200).body(archive);
            })
            .await;
        let github = case.github(support::TOKEN)?;
        let at = "abc".to_owned();
        let slug = case.slug();
        let got = ZipballSource::fetch_zipball(&github, &slug, &at);
        assert_eq!(got.await.ok(), Some(RepoZipball(archive.to_vec().into())));
        assert_eq!(redirect.calls_async().await, 1);
        assert_eq!(served.calls_async().await, 1);
        Ok(())
    }
}

/// How many cases the property below runs.
static REDIRECTS: CaseBudget = CaseBudget::with_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn the_token_never_follows_a_redirect_to_another_host() {
    check!().with_type::<Vec<u8>>().for_each(|archive| {
        if !REDIRECTS.spend_case() {
            return Ok(());
        }
        Block::on(RedirectedZipball::download_through_redirect(archive))
    });
}
