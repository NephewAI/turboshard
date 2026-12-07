//! A test of an archive download whose redirect names another host.

use httpmock::Method;
use turboshard_setups::ZipballSource;

use super::{ApiCase, Failure, TOKEN};
use turboshard_setups::RepoZipball;

/// Downloads `archive` through the redirect and checks that the token stays
/// with the original host.
pub(crate) async fn download_through_redirect(
    archive: &[u8],
) -> Result<(), Failure> {
    let case = ApiCase::open_case()?;
    let bearer = format!("Bearer {TOKEN}");
    let port = ApiCase::mock_port();
    let target = case.other_path("/archive");
    let elsewhere = format!("http://localhost:{port}{target}");
    let redirect = case
        .add_route(
            Method::GET,
            &case.repo_path("/zipball/abc"),
            |when, then| {
                when.header("authorization", bearer);
                then.status(302).header("location", elsewhere);
            },
        )
        .await;
    let served = case
        .add_route(Method::GET, &target, |when, then| {
            when.header_missing("authorization");
            then.status(200).body(archive);
        })
        .await;
    let github = case.github_client(TOKEN)?;
    let slug = case.repo_slug();
    let got = ZipballSource::fetch_zipball(&github, &slug, "abc");
    assert_eq!(got.await.ok(), Some(RepoZipball(archive.to_vec().into())));
    assert_eq!(redirect.calls_async().await, 1);
    assert_eq!(served.calls_async().await, 1);
    Ok(())
}
