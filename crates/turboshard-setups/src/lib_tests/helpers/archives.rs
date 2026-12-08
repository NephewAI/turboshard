//! The archives that tests serve as remote actions and unpack.

pub(crate) mod remote_kind;
pub(crate) mod served_archives;
pub(crate) mod unpack_cases;
pub(crate) mod zip_archives;

pub(crate) use unpack_cases::{
    check_concurrent_unpacks, check_keeps_mode_bits, check_unpack_and_reuse,
    check_unpack_onto_file,
};
