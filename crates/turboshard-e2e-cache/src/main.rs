//! The test cache server's binary, which takes one argument: the port.

use std::process::ExitCode;

use bpaf::{Parser, positional};
use turboshard_e2e_cache::{CacheServer, ListenPort};

#[tokio::main]
async fn main() -> ExitCode {
    CacheServer::listen_on(positional::<ListenPort>("PORT").to_options().run())
        .main()
        .await
}
