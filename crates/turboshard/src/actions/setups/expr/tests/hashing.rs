//! `hashFiles`, checked against GitHub's algorithm written out in support.

use bolero::check;

use super::support::{Workspace, Written};
use crate::actions::setups::expr::client::Mode;
use crate::tests::support::{Block, Budget, Cases};

/// How many cases the property below runs.
static HASHES: Budget = Budget::of(Cases::FEW);

#[tokio::test(flavor = "multi_thread")]
async fn hash_files_hashes_matches_in_order_and_skips_negated_and_outside() {
    check!().with_type::<Vec<Written>>().for_each(|written| {
        if !HASHES.spend() {
            return Ok(());
        }
        let work = Workspace::write(written)?;
        let cx = work.context();
        let hash = |args: &str| {
            let call = format!("hashFiles({args})");
            Block::on(cx.ask::<String>(Mode::Evaluate, &call)).ok()
        };
        let all = Some(work.expected_hash());
        assert_eq!(hash("'**/*.txt'"), all);
        assert_eq!(hash("'*.txt', './*.txt'"), all);
        let nothing = Some(String::new());
        assert_eq!(hash("'**/*.nothing'"), nothing);
        assert_eq!(hash("'**/*.txt', '!**/*.txt'"), nothing);
        assert_eq!(hash("'../outside.txt'"), nothing);
        Ok::<_, std::io::Error>(())
    });
}
