//! The failure report as printed.

use bolero::check;

use super::cases::Loud;
use crate::exit::emission::Emission;
use crate::exit::{Failure, Logs};

#[test]
fn a_report_prints_as_debug_inside_a_stopped_block() {
    check!().with_type::<Loud>().for_each(|loud| {
        let failure = Failure::from(loud.clone());
        let mut out = vec![];
        Emission::new(&failure, Logs::Installed).print(&mut out);
        let printed = String::from_utf8_lossy(&out).into_owned();
        let plain = format!("{:?}\n", failure.report());
        let (opening, rest) = printed.split_once('\n').unwrap_or_default();
        let token = opening.strip_prefix("::stop-commands::");
        let token = token.unwrap_or_default();
        assert_eq!(rest, format!("{plain}::{token}::\n"));
        assert!(!token.is_empty() && !plain.contains(token));
    });
}
