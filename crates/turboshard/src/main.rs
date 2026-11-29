//! The action's binary: it runs only as the GitHub action, with no arguments.

use turboshard::Entry;

fn main() -> color_eyre::Result<()> {
    Entry::main()
}
