//! The action's binary: it runs only as the GitHub action, with no arguments.

use turboshard::ProcessEntry;

fn main() -> color_eyre::Result<()> {
    ProcessEntry::main()
}
