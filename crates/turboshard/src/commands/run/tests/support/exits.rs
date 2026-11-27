//! Exit codes, compared.

use std::process::ExitCode;

use crate::exit::Exit;

/// Whether a code is the one an exit makes.
pub(crate) struct Exits;

impl Exits {
    /// Whether the code exits as `exit` does.
    pub(crate) fn is(code: ExitCode, exit: Exit) -> bool {
        format!("{code:?}") == format!("{:?}", exit.code())
    }
}
