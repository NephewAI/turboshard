//! Properties of the mock server: ports and the answers it gives.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::str::FromStr;
use std::sync::OnceLock;

use bolero::check;

use crate::{CacheServer, ListenPort};

/// The port of the one server this test process starts.
static LISTENING: OnceLock<ListenPort> = OnceLock::new();

impl ListenPort {
    /// A free port, from the mock crate.
    fn find_free() -> Self {
        Self(turborepo_vercel_api_mock::request_open_port().unwrap_or(0))
    }

    /// Starts the server on a thread and waits until it listens.
    fn start_mock_server() -> Self {
        *LISTENING.get_or_init(|| {
            let port = Self::find_free();
            let (ready, listening) = tokio::sync::oneshot::channel();
            std::thread::spawn(move || {
                let runtime = tokio::runtime::Runtime::new();
                runtime.map(|runtime| {
                    runtime.block_on(
                        CacheServer::listen_on(port)
                            .serve_until_stopped(Some(ready)),
                    )
                })
            });
            listening.blocking_recv().ok();
            port
        })
    }

    /// The first line of the answer to a request for `path`.
    fn request_first_line(self, path: &str, token: u8) -> String {
        let mut stream = TcpStream::connect(("127.0.0.1", self.0));
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: x\r\n\
             Authorization: Bearer t{token}\r\nConnection: close\r\n\r\n"
        );
        let mut text = String::new();
        if let Ok(stream) = stream.as_mut() {
            stream.write_all(request.as_bytes()).ok();
            stream.read_to_string(&mut text).ok();
        }
        text.lines().next().unwrap_or_default().to_owned()
    }
}

#[test]
fn a_port_parses_from_its_own_text() {
    check!().with_type::<u16>().for_each(|number| {
        let parsed = ListenPort::from_str(&number.to_string());
        assert_eq!(parsed, Ok(ListenPort(*number)));
    });
}

#[test]
fn the_mock_answers_any_token_with_the_user() {
    let port = ListenPort::start_mock_server();
    check!().with_type::<u8>().for_each(|token| {
        let line = port.request_first_line("/v2/user", *token);
        assert_eq!(line, "HTTP/1.1 200 OK");
    });
}
