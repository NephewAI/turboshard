//! What a client prints, and where the token goes on a redirect.

use super::support::{
    self, ApiCase, Failure, block_on_case, download_through_redirect,
};
use crate::actions::api::ApiToken;
use crate::tests::support::CaseBudget;
use bolero::check;

#[tokio::test(flavor = "multi_thread")]
async fn a_token_and_the_client_holding_one_print_without_it() {
    check!().with_type::<String>().for_each(|secret| {
        block_on_case(async {
            assert_eq!(
                format!("{:?}", ApiToken(secret.clone())),
                "ApiToken(..)"
            );
            let case = ApiCase::open_case()?;
            let shown = format!("{:?}", case.github_client(support::TOKEN)?);
            assert!(shown.starts_with("GitHub { repo: "));
            assert!(shown.contains(&format!("{:?}", case.repo_slug())));
            assert!(!shown.contains(support::TOKEN));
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
