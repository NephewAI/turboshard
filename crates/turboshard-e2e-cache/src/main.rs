//! The test cache server's binary, which takes one argument: the port.

use std::process::ExitCode;

use turboshard_e2e_cache::Server;

fn main() -> ExitCode {
    Server::main()
}
