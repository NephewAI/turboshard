//! The action's binary, which takes no arguments.

use std::process::ExitCode;

use turboshard::Entry;

fn main() -> ExitCode {
    Entry::main()
}
