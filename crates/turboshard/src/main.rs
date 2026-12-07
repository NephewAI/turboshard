//! The binary entry point, which builds the application from the process and
//! runs the action's command.

use turboshard::ActionApplication;

fn main() -> eyre::Result<()> {
    ActionApplication::from_process()?.run_command()
}
