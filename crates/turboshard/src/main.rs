//! The action's binary: it runs only as the GitHub action, with no arguments.

use turboshard::ActionApplication;

fn main() -> eyre::Result<()> {
    ActionApplication::from_process()?.run_command()
}
