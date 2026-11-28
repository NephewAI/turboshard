//! A release server on localhost.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, OnceLock};

use super::recorded::Recorded;
use super::routes::Routes;
use super::tools::{binary, key, pipe, sha256};

/// The turbo versions the fake release has builds for, oldest first.
pub const TURBOS: [&str; 2] = ["2.11.12", "2.11.13"];

/// The targets the fake release has builds for.
pub const TARGETS: [&str; 2] = ["linux-x64-musl", "linux-arm64-musl"];

/// What a case's release gets wrong, if anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tamper {
    /// Nothing: the release is as recorded.
    Nothing,
    /// The archive served isn't the one recorded.
    Archive,
    /// The archive is as recorded but holds a binary that isn't.
    Binary,
}

/// A release server on localhost, shared by every case of a test process.
pub struct Server {
    /// The port it listens on.
    pub port: u16,
    /// What it serves.
    routes: Routes,
}

impl Server {
    /// The server, started on first use.
    pub fn shared() -> Option<Arc<Self>> {
        static SERVER: OnceLock<Option<Arc<Server>>> = OnceLock::new();
        SERVER
            .get_or_init(|| {
                let listener = TcpListener::bind("127.0.0.1:0").ok()?;
                let server = Arc::new(Self {
                    port: listener.local_addr().ok()?.port(),
                    routes: Routes::default(),
                });
                let serving = Arc::clone(&server);
                std::thread::spawn(move || {
                    for stream in listener.incoming().flatten() {
                        serving.respond(stream);
                    }
                });
                Some(server)
            })
            .clone()
    }

    /// Answers one request from the registered routes, or 404.
    fn respond(&self, mut stream: TcpStream) {
        let mut head = String::new();
        let mut reader = BufReader::new(&stream);
        reader.read_line(&mut head).ok();
        let mut line = String::new();
        while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
            line.clear();
        }
        let path = head.split_whitespace().nth(1).unwrap_or_default();
        let (status, body) = self.routes.answer(path);
        let header = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\
             Connection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).ok();
        stream.write_all(&body).ok();
    }

    /// Serves a case's builds; returns its checksums.json, with unserved ones.
    pub fn publish(
        &self,
        id: usize,
        code: u8,
        tamper: Tamper,
    ) -> Option<String> {
        let mut entries = vec![];
        for (turbo, target) in TURBOS
            .iter()
            .flat_map(|t| TARGETS.iter().map(move |g| (t, g)))
        {
            let key = key(turbo, target);
            let raw = binary(&key, code);
            let body = pipe("gzip", &["-n", "-c"], &raw);
            let gz = sha256(&body)?;
            let recorded = if tamper == Tamper::Binary {
                sha256(b"another binary")?
            } else {
                sha256(&raw)?
            };
            let line = Recorded {
                key: &key,
                gz: &gz,
                bin: &recorded,
            };
            entries.push(line.to_string());
            let offered = if tamper == Tamper::Archive {
                pipe("gzip", &["-n", "-c"], b"tampered")
            } else {
                body
            };
            self.routes.add(id, &key, offered);
        }
        entries.extend(Recorded::unserved()?);
        Some(format!("{{\n{}\n}}\n", entries.join(",\n")))
    }

    /// How many times a case's build was requested.
    pub fn hits(&self, id: usize, key: &str) -> usize {
        self.routes.hits(id, key)
    }
}
