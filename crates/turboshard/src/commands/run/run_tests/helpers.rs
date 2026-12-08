//! The helpers that the tests of this module share.

mod run_case;

pub(crate) use run_case::{
    CancelAnswer, EditPlace, FAIL, NEEDS_BOOM, NEEDS_FINE, PASS, Package,
    RunCase, RunEvent,
};
