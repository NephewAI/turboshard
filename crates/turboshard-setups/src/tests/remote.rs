//! Remote action references and the tool cache.

use crate::tests::support::{CaseBudget, CaseCount};
use bolero::check;
use std::fmt::Write as _;

use super::support::{
    block_on_future, check_concurrent_unpacks, check_keeps_mode_bits,
    check_unpack_and_reuse, check_unpack_onto_file,
};
use crate::setup_recipe::ActionTarget;
use turboshard_config::{ActionRef, ActionRefError};

#[test]
fn a_remote_action_is_pinned_exactly_when_its_ref_is_forty_hex_digits() {
    check!()
        .with_type::<(String, [u8; 20])>()
        .for_each(|(text, bytes)| {
            let hex = bytes.iter().fold(String::new(), |mut out, b| {
                write!(out, "{b:02x}").ok();
                out
            });
            let pinned: Result<ActionRef, _> = format!("o/r/dir@{hex}").parse();
            assert_eq!(
                pinned.map(|a| a.to_string()).ok(),
                Some(format!("o/r/dir@{hex}"))
            );
            let loose: Result<ActionRef, _> = format!("o/r@{text}").parse();
            let full =
                text.len() == 40 && text.chars().all(|c| c.is_ascii_hexdigit());
            assert_eq!(loose.is_ok(), full);
        });
}

/// How many cases the property below runs.
static ZIPBALLS: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[tokio::test(flavor = "multi_thread")]
async fn an_unpacked_zipball_drops_its_top_directory_and_is_reused() {
    check!()
        .with_type::<Vec<(u8, Vec<u8>)>>()
        .for_each(|files| {
            if !ZIPBALLS.try_spend_case() {
                return Ok(());
            }
            block_on_future(check_unpack_and_reuse(files))
        });
}

/// How many cases the property below runs.
static FILE_BLOCKS: CaseBudget = CaseBudget::from_cases(CaseCount::PLENTY);

#[test]
fn an_archive_is_never_unpacked_over_a_file() {
    check!()
        .with_type::<Vec<(u8, Vec<u8>)>>()
        .for_each(|files| {
            if !FILE_BLOCKS.try_spend_case() {
                return Ok(());
            }
            check_unpack_onto_file(files)
        });
}

#[test]
fn a_remote_ref_missing_its_owner_repository_or_ref_is_malformed() {
    check!().with_type::<String>().for_each(|text| {
        let part = text.replace(['/', '@'], "");
        let sha = "a".repeat(40);
        let refs = [
            format!("{part}@{sha}"),
            format!("/{part}@{sha}"),
            format!("{part}/@{sha}"),
            format!("{part}/{part}@"),
        ];
        for text in refs {
            let parsed = text.parse::<ActionTarget>();
            assert!(matches!(parsed, Err(ActionRefError::Shape { .. })));
        }
    });
}

#[test]
fn concurrent_unpacks_of_one_archive_all_succeed_and_leave_one_intact_tree() {
    check!()
        .with_type::<(Vec<Vec<u8>>, u8)>()
        .for_each(|(files, threads)| {
            if !FILE_BLOCKS.try_spend_case() {
                return Ok(());
            }
            check_concurrent_unpacks(files, *threads)
        });
}

#[test]
fn unpacked_files_keep_only_their_permission_bits() {
    check!()
        .with_type::<u16>()
        .for_each(|mode| check_keeps_mode_bits(*mode));
}
