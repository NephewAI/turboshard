//! Remote action references and the tool cache.

use bolero::check;
use std::fmt::Write as _;

use super::support::{Block, Unpacked};
use crate::actions::setups::ActionRef;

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
