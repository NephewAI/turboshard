//! Remote action references and the tool cache.

use bolero::check;
use std::fmt::Write as _;

use super::support::{Block, Unpacked};
use crate::actions::setups::{ActionRef, ActionRefError};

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

#[tokio::test(flavor = "multi_thread")]
async fn an_unpacked_zipball_drops_its_top_directory_and_is_reused() {
    check!()
        .with_type::<Vec<(u8, Vec<u8>)>>()
        .for_each(|files| Block::on(Unpacked::run(files)));
}

#[test]
fn an_archive_is_never_unpacked_over_a_file() {
    check!()
        .with_type::<Vec<(u8, Vec<u8>)>>()
        .for_each(|files| Unpacked::onto_a_file(files));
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
            let parsed = text.parse::<ActionRef>();
            assert!(matches!(parsed, Err(ActionRefError::Malformed { .. })));
        }
    });
}
