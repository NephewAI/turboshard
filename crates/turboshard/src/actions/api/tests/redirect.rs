//! The token never follows a redirect to another host.

use crate::tests::support::{Budget, Cases};
use bolero::check;
use httpmock::Method;

use super::PATIENT;
use super::support::{self, Block, Case, Failure};
use crate::actions::api::{GitRef, Zipball};

/// A zipball whose redirect names another host.
struct Redirect;

impl Redirect {
    /// Downloads `archive` through the redirect, checking the token stays.
    async fn download(archive: &[u8]) -> Result<(), Failure> {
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
        let at = GitRef("abc".to_owned());
        let got = github.zipball(&case.slug(), &at, PATIENT).await?;
        assert_eq!(got, Zipball(archive.to_vec().into()));
        assert_eq!(redirect.calls_async().await, 1);
        assert_eq!(served.calls_async().await, 1);
        Ok(())
    }
}

/// How many cases the property below runs.
static REDIRECTS: Budget = Budget::of(Cases::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn the_token_never_follows_a_redirect_to_another_host() {
    check!().with_type::<Vec<u8>>().for_each(|archive| {
        if !REDIRECTS.spend() {
            return Ok(());
        }
        Block::on(Redirect::download(archive))
    });
}
