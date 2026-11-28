//! What a client and a token print.

use bolero::check;

use super::support::{self, Block, Case, Failure};
use crate::actions::api::Token;

#[tokio::test(flavor = "multi_thread")]
async fn a_token_and_the_client_holding_one_print_without_it() {
    check!().with_type::<String>().for_each(|secret| {
        Block::on(async {
            assert_eq!(format!("{:?}", Token(secret.clone())), "Token(..)");
            let case = Case::open()?;
            let shown = format!("{:?}", case.github(support::TOKEN)?);
            assert!(shown.starts_with("GitHub { repo: "));
            assert!(shown.contains(&format!("{:?}", case.slug())));
            assert!(!shown.contains(support::TOKEN));
            Ok::<(), Failure>(())
        })
    });
}
