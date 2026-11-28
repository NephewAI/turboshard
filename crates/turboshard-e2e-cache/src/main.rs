//! The test cache server's binary, which takes one argument: the port.

use std::process::ExitCode;

use bpaf::{Parser, positional};
use turboshard_e2e_cache::{Port, Server};

#[tokio::main]
async fn main() -> ExitCode {
    Server::on(positional::<Port>("PORT").to_options().run())
        .main()
        .await
}
