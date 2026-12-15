//! The helpers that the tests of this module share.

mod run_case;

pub(crate) use run_case::{
    CONFIG, CancelAnswer, EditPlace, FAIL, NEEDS_BOOM, NEEDS_FINE, NEEDS_PM,
    PASS, Package, RunCase, RunEvent, SLOW,
};
