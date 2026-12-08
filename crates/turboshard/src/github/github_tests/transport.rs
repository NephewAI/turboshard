//! What a client prints, and where the token goes on a redirect.

use super::helpers::mock_github::{
    ApiCase, Failure, block_on_case, download_through_redirect,
};
use bolero::check;

#[tokio::test(flavor = "multi_thread")]
async fn the_client_holding_a_token_prints_without_it() {
    check!()
        .with_type::<u128>()
        .with_iterations(100)
        .for_each(|seed| {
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

#[tokio::test(flavor = "multi_thread")]
async fn the_token_never_follows_a_redirect_to_another_host() {
    check!()
        .with_type::<Vec<u8>>()
        .with_iterations(100)
        .for_each(|archive| block_on_case(download_through_redirect(archive)));
}
