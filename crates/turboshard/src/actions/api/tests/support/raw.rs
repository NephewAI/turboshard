//! A server that records request headers, and drops those for `drop-*`.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{LazyLock, Mutex};

use super::case::Case;
use super::client::Client;
use super::seen::Seen;
use super::{Failure, WORKFLOW_RUN};
use crate::actions::api::GitHub;

/// A server that records request headers, and drops owners `drop-*`.
pub(in crate::actions::api) struct Raw;

/// Every request the raw server got.
static SEEN: Mutex<Vec<Seen>> = Mutex::new(Vec::new());

/// The raw server's address, started on first use.
static ADDRESS: LazyLock<String> = LazyLock::new(|| {
    let listener = TcpListener::bind("127.0.0.1:0");
    let port = listener.as_ref().map_or(0, |bound| {
        bound.local_addr().map_or(0, |address| address.port())
    });
    if let Ok(listener) = listener {
        std::thread::spawn(move || Raw::serve(&listener));
    }
    format!("http://127.0.0.1:{port}")
});

impl Raw {
    /// A client of the case's runtime for the raw server and its repository.
    pub(in crate::actions::api) fn github(
        case: &Case,
    ) -> Result<GitHub, Failure> {
        let shared = Client::at(&ADDRESS).map_err(Failure::Setup)?;
        Ok(shared.for_repo(case.slug()))
    }

    /// The requests that named the case's owner.
    pub(in crate::actions::api) fn seen(case: &Case) -> Vec<Seen> {
        let all = SEEN.lock().map(|seen| seen.clone());
        let named = format!("/{}/", case.owner);
        all.unwrap_or_default()
            .into_iter()
            .filter(|seen| seen.path.contains(&named))
            .collect()
    }

    /// Accepts connections for good, a thread to each.
    fn serve(listener: &TcpListener) {
        for stream in listener.incoming().flatten() {
            std::thread::spawn(move || Self::answer(stream));
        }
    }

    /// Reads one request and answers it, or hangs up.
    fn answer(mut stream: std::net::TcpStream) {
        let mut head = Vec::new();
        let mut byte = [0_u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            match stream.read(&mut byte) {
                Ok(1) => head.extend_from_slice(&byte),
                _ => return,
            }
        }
        let seen = Seen::parse(&String::from_utf8_lossy(&head));
        let dropped = seen.path.contains("/drop-");
        if let Ok(mut all) = SEEN.lock() {
            all.push(seen);
        }
        if dropped {
            return;
        }
        let body = WORKFLOW_RUN;
        let reply = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
             content-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        drop(stream.write_all(reply.as_bytes()));
    }
}
