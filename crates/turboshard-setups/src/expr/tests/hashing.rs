//! `hashFiles`, checked against GitHub's algorithm written out in support.

use bolero::check;
use sha2::{Digest, Sha256};

use super::support::{HashWorkspace, WrittenFile};
use crate::tests::support::{BlockingRuntime, CaseBudget, CaseCount};

/// How many cases the property below runs.
static HASHES: CaseBudget = CaseBudget::from_cases(CaseCount::FEW);

#[tokio::test(flavor = "multi_thread")]
async fn hash_files_hashes_matches_in_order_and_skips_negated_and_outside() {
    check!()
        .with_type::<Vec<WrittenFile>>()
        .for_each(|written| {
            if !HASHES.try_spend_case() {
                return Ok(());
            }
            let work = HashWorkspace::write_files(written)?;
            let cx = work.workspace_context();
            let hash = |args: &str| {
                let call = format!("hashFiles({args})");
                BlockingRuntime::block_on_future(
                    cx.evaluate_value::<String>(&call),
                )
                .ok()
            };
            let all = Some(work.expected_hash());
            assert_eq!(hash("'**/*.txt'"), all);
            assert_eq!(hash("'*.txt', './*.txt'"), all);
            let nothing = Some(String::new());
            assert_eq!(hash("'**/*.nothing'"), nothing);
            assert_eq!(hash("'**/*.txt', '!**/*.txt'"), nothing);
            assert_eq!(hash("'../outside.txt'"), None);
            Ok::<_, std::io::Error>(())
        });
}

#[tokio::test(flavor = "multi_thread")]
async fn hash_files_includes_dotfiles() {
    check!().with_type::<Vec<u8>>().for_each(|bytes| {
        if !HASHES.try_spend_case() {
            return Ok(());
        }
        let work = HashWorkspace::write_files(&[])?;
        std::fs::write(work.root.path().join("work/.dot"), bytes)?;
        let value = BlockingRuntime::block_on_future(
            work.workspace_context()
                .evaluate_value::<String>("hashFiles('.dot')"),
        )
        .ok();
        let expected = format!("{:x}", Sha256::digest(Sha256::digest(bytes)));
        assert_eq!(value, Some(expected));
        Ok::<_, std::io::Error>(())
    });
}
