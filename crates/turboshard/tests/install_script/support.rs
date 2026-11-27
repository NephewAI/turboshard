//! A fake release server, and the action's script set up to run against it.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// The script as it is committed, with the runner's expression still in it.
pub const SCRIPT: &str = include_str!("../../../../action/install.sh");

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

/// One file the fake server serves, and how often it was asked for.
struct Route {
    /// The request path.
    path: String,
    /// The response body.
    body: Vec<u8>,
    /// How many requests it got.
    hits: usize,
}

/// A release server on localhost, shared by every case of a test process.
pub struct Server {
    /// The port it listens on.
    port: u16,
    /// What it serves.
    routes: Mutex<Vec<Route>>,
}

/// One case's directories, script and checksums.
pub struct Case {
    /// The directory everything lives in.
    pub root: tempfile::TempDir,
    /// This case's prefix on the shared server.
    pub id: usize,
    /// The shared server.
    pub server: Arc<Server>,
}

/// The server, started on first use.
pub fn server() -> Option<Arc<Server>> {
    static SERVER: OnceLock<Option<Arc<Server>>> = OnceLock::new();
    SERVER
        .get_or_init(|| {
            let listener = TcpListener::bind("127.0.0.1:0").ok()?;
            let server = Arc::new(Server {
                port: listener.local_addr().ok()?.port(),
                routes: Mutex::default(),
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

impl Server {
    /// Answers one request from the registered routes, or 404.
    fn respond(&self, mut stream: std::net::TcpStream) {
        let mut head = String::new();
        let mut reader = BufReader::new(&stream);
        reader.read_line(&mut head).ok();
        let mut line = String::new();
        while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
            line.clear();
        }
        let path = head.split_whitespace().nth(1).unwrap_or_default();
        let mut routes = self
            .routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let found = routes.iter_mut().find(|route| route.path == path);
        let (status, body) = match found {
            Some(route) => {
                route.hits = route.hits.saturating_add(1);
                ("200 OK", route.body.clone())
            }
            None => ("404 Not Found", vec![]),
        };
        let header = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(header.as_bytes()).ok();
        stream.write_all(&body).ok();
    }

    /// Serves `body` for a build under a case's prefix.
    pub fn add(&self, id: usize, key: &str, body: Vec<u8>) {
        let path = format!("/{id}/v1.0.0/turboshard-{key}.gz");
        let mut routes = self
            .routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        routes.push(Route {
            path,
            body,
            hits: 0,
        });
    }

    /// Serves every build under a case's prefix and returns the checksums.json for them.
    fn publish(&self, id: usize, code: u8, tamper: Tamper) -> Option<String> {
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
            entries.push(format!(
                "  \"{key}\": {{ \"gz\": \"{gz}\", \"bin\": \"{recorded}\" }}"
            ));
            let offered = if tamper == Tamper::Archive {
                pipe("gzip", &["-n", "-c"], b"tampered")
            } else {
                body
            };
            self.add(id, &key, offered);
        }
        Some(format!("{{\n{}\n}}\n", entries.join(",\n")))
    }

    /// How many times a case's build was requested.
    pub fn hits(&self, id: usize, key: &str) -> usize {
        let path = format!("/{id}/v1.0.0/turboshard-{key}.gz");
        let routes = self
            .routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        routes
            .iter()
            .find(|route| route.path == path)
            .map_or(0, |route| route.hits)
    }
}

/// Pipes `input` through a command and returns its output.
pub fn pipe(program: &str, args: &[&str], input: &[u8]) -> Vec<u8> {
    let child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else { return vec![] };
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input).ok();
    }
    let mut out = vec![];
    if let Some(mut stdout) = child.stdout.take() {
        stdout.read_to_end(&mut out).ok();
    }
    child.wait().ok();
    out
}

/// The SHA-256 of some bytes, as hex.
pub fn sha256(bytes: &[u8]) -> Option<String> {
    let sum = pipe("sha256sum", &[], bytes);
    let sum = String::from_utf8_lossy(&sum);
    sum.split_whitespace().next().map(str::to_owned)
}

/// The fake binary for a build: it records what it saw, then exits with `code`.
pub fn binary(key: &str, code: u8) -> Vec<u8> {
    let script = "#!/bin/sh\nprintf '%s' \"${TURBOSHARD_NO_MATCHING_BUILD-unset}\" > \"$FAKE_OUT\"\n";
    format!("{script}exit {code}\n# {key}\n").into_bytes()
}

/// The build's key for a turbo version and target.
pub fn key(turbo: &str, target: &str) -> String {
    format!("1.0.0+turbo.{turbo}-{target}")
}

impl Case {
    /// Lays out the action directory, the checksums and the server's builds.
    pub fn new(code: u8, tamper: Tamper) -> Option<Self> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let server = server()?;
        let root = tempfile::tempdir().ok()?;
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        std::fs::create_dir_all(root.path().join("action")).ok()?;
        std::fs::create_dir_all(root.path().join("workspace")).ok()?;
        std::fs::write(root.path().join("action/install.sh"), SCRIPT).ok()?;
        let checksums = server.publish(id, code, tamper)?;
        std::fs::write(root.path().join("action/checksums.json"), checksums)
            .ok()?;
        Some(Self { root, id, server })
    }

    /// Writes the repository's package.json with a turbo dependency, if any.
    pub fn pin(&self, turbo: Option<&str>) -> std::io::Result<()> {
        let dep = turbo
            .map(|v| format!(", \"devDependencies\": {{ \"turbo\": \"{v}\" }}"))
            .unwrap_or_default();
        self.manifest(&format!("{{ \"name\": \"x\"{dep} }}\n"))
    }

    /// Writes the repository's package.json as given.
    pub fn manifest(&self, text: &str) -> std::io::Result<()> {
        std::fs::write(self.path("workspace/package.json"), text)
    }

    /// A path inside the case's directory.
    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    /// The tool cache directory of a build.
    pub fn installed(&self, key: &str) -> PathBuf {
        self.path(&format!("tool-cache/turboshard/{key}/turboshard"))
    }

    /// Runs the script as a runner would, with `extra` on top of the runner's variables.
    pub fn run(&self, os: &str, arch: &str, extra: &[(&str, &str)]) -> Output {
        let action = self.path("action");
        let releases =
            format!("http://127.0.0.1:{}/{}", self.server.port, self.id);
        let mut command = Command::new("bash");
        command
            .arg(action.join("install.sh"))
            .env_remove("TURBOSHARD_BIN")
            .env_remove("TURBOSHARD_NO_MATCHING_BUILD");
        command
            .env("RUNNER_OS", os)
            .env("RUNNER_ARCH", arch)
            .env("GITHUB_ACTION_PATH", &action);
        command
            .env("RUNNER_TOOL_CACHE", self.path("tool-cache"))
            .env("GITHUB_WORKSPACE", self.path("workspace"));
        command
            .env("TURBOSHARD_RELEASES", releases)
            .env("FAKE_OUT", self.path("seen"));
        command.envs(extra.iter().copied());
        command.output().unwrap_or_else(|e| Output {
            status: std::process::ExitStatus::default(),
            stdout: e.to_string().into_bytes(),
            stderr: vec![],
        })
    }

    /// How many files in a build's cache directory aren't the binary itself.
    pub fn strays(&self, key: &str) -> usize {
        let directory = self.path(&format!("tool-cache/turboshard/{key}"));
        let entries = std::fs::read_dir(directory);
        entries.map_or(0, |entries| {
            let names = entries.flatten().map(|entry| entry.file_name());
            names.filter(|name| name != "turboshard").count()
        })
    }

    /// Puts an executable that records `planted` at a build's cache path.
    pub fn plant(&self, key: &str) -> std::io::Result<()> {
        let path = self.installed(key);
        std::fs::create_dir_all(path.parent().unwrap_or(&path))?;
        let script = "#!/bin/sh\nprintf planted > \"$FAKE_OUT\"\n";
        std::fs::write(&path, script)?;
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(&path, mode)
    }

    /// What the fake binary recorded, if it ran.
    pub fn seen(&self) -> Option<String> {
        std::fs::read_to_string(self.path("seen")).ok()
    }
}

/// The item at an index, or an error saying the generator ran past the list.
pub fn pick<T: Copy>(items: &[T], index: usize) -> std::io::Result<T> {
    items
        .get(index)
        .copied()
        .ok_or_else(|| std::io::Error::other("index past the list"))
}

/// A case with a package.json pin, or an error when no server could start.
pub fn case(
    code: u8,
    tamper: Tamper,
    pin: Option<&str>,
) -> std::io::Result<Case> {
    let case =
        Case::new(code, tamper).ok_or(std::io::Error::other("no server"))?;
    case.pin(pin)?;
    Ok(case)
}
