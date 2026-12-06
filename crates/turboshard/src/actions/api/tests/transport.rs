//! What a client prints, and where the token goes on a redirect.

use super::support::{
    ApiCase, Failure, block_on_case, download_through_redirect,
};
use crate::tests::support::CaseBudget;
use bolero::check;

#[tokio::test(flavor = "multi_thread")]
async fn the_client_holding_a_token_prints_without_it() {
    check!().with_type::<u128>().for_each(|seed| {
        let token = format!("secret-{seed:x}-token");
        block_on_case(async {
            let case = ApiCase::open_case()?;
            let shown = format!("{:?}", case.github_client(&token)?);
            assert!(shown.starts_with("GitHub { repo: "));
            assert!(shown.contains(&format!("{:?}", case.repo_slug())));
            assert!(!shown.contains(&token));
            Ok::<(), Failure>(())
        })
    });
}

/// How many cases the property below runs.
static REDIRECTS: CaseBudget = CaseBudget::with_many_cases();

#[tokio::test(flavor = "multi_thread")]
async fn the_token_never_follows_a_redirect_to_another_host() {
    check!().with_type::<Vec<u8>>().for_each(|archive| {
        if !REDIRECTS.spend_case() {
            return Ok(());
        }
        block_on_case(download_through_redirect(archive))
    });
}
