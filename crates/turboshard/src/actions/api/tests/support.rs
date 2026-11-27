//! One mock GitHub and one client for the whole test process.

use std::future::Future;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use httpmock::{Method, Mock, MockServer, Then, When};
use serde_json::Value;

use crate::actions::api::{
    ApiUrl, BackoffStart, GitHub, GitHubError, Owner, RepoName, RepoSlug, Token,
};

/// GitHub's example for listing an organization's runner groups.
pub(in crate::actions::api) const RUNNER_GROUPS: &str =
    include_str!("../fixtures/runner-groups.json");

/// GitHub's example for listing the runners of a runner group.
pub(in crate::actions::api) const RUNNERS_IN_GROUP: &str =
    include_str!("../fixtures/runners-in-group.json");

/// GitHub's example for listing an organization's runners.
pub(in crate::actions::api) const RUNNERS_FOR_ORG: &str =
    include_str!("../fixtures/runners-for-org.json");

/// GitHub's example for listing a repository's runners.
pub(in crate::actions::api) const RUNNERS_FOR_REPO: &str =
    include_str!("../fixtures/runners-for-repo.json");

/// GitHub's example for listing a repository's workflow runs.
pub(in crate::actions::api) const WORKFLOW_RUNS: &str =
    include_str!("../fixtures/workflow-runs.json");

/// GitHub's example for getting one workflow run.
pub(in crate::actions::api) const WORKFLOW_RUN: &str =
    include_str!("../fixtures/workflow-run.json");

/// A run of a pull request from a fork's `main`, made from the example.
pub(in crate::actions::api) const FORK_RUN: &str =
    include_str!("../fixtures/fork-run.json");

/// The token a case's client signs in with unless a test says otherwise.
pub(in crate::actions::api) const TOKEN: &str = "run-token";

/// The server every case of the process shares.
static SERVER: LazyLock<MockServer> = LazyLock::new(MockServer::start);

/// The client every case of the process shares, for the mock server.
static CLIENT: LazyLock<Result<GitHub, String>> =
    LazyLock::new(|| Client::at(&SERVER.base_url()));

/// How many cases have opened, which names the next owner.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// Builds the process's clients.
struct Client;

impl Client {
    /// A client for `address`, whose retries do not wait.
    fn at(address: &str) -> Result<GitHub, String> {
        let url = address
            .parse::<ApiUrl>()
            .map_err(|error| error.to_string())?;
        let repo = RepoSlug {
            owner: Owner("shared".to_owned()),
            name: RepoName("shared".to_owned()),
        };
        let token = Token(TOKEN.to_owned());
        GitHub::with_backoff(&url, repo, token, BackoffStart::NONE)
            .map_err(|error| error.to_string())
    }
}

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(in crate::actions::api) enum Failure {
    /// The client under test failed.
    #[error(transparent)]
    GitHub(#[from] GitHubError),
    /// The shared client could not be built.
    #[error("the shared client could not be built: {0}")]
    Setup(String),
}

/// Runs an async case inside a bolero property on a multi-thread test.
pub(in crate::actions::api) struct Block;

impl Block {
    /// Drives `case` to completion from the property's sync closure.
    pub(in crate::actions::api) fn on<Case: Future>(
        case: Case,
    ) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}

/// A case's slice of the shared server: the repositories of one owner.
pub(in crate::actions::api) struct Case {
    /// The owner every path of the case names.
    owner: String,
    /// The routes it has added to the server.
    routes: Mutex<Vec<usize>>,
}

impl Case {
    /// A case with an owner no other case uses.
    pub(in crate::actions::api) fn open() -> Self {
        Self::named("case")
    }

    /// A case whose owner starts with `name`, and which no other case shares.
    pub(in crate::actions::api) fn named(name: &str) -> Self {
        let number = OPENED.fetch_add(1, Ordering::Relaxed);
        Self {
            owner: format!("{name}-{number}"),
            routes: Mutex::new(Vec::new()),
        }
    }

    /// The case's repository, `owner/r`.
    pub(in crate::actions::api) fn slug(&self) -> RepoSlug {
        RepoSlug {
            owner: Owner(self.owner.clone()),
            name: RepoName("r".to_owned()),
        }
    }

    /// The path of the case's repository, then `tail`.
    pub(in crate::actions::api) fn repo(&self, tail: &str) -> String {
        format!("/repos/{}/r{tail}", self.owner)
    }

    /// The path of the case's organization, then `tail`.
    pub(in crate::actions::api) fn org(&self, tail: &str) -> String {
        format!("/orgs/{}{tail}", self.owner)
    }

    /// A path of the case that is neither a repository's nor an organization's.
    pub(in crate::actions::api) fn other(&self, tail: &str) -> String {
        format!("/{}{tail}", self.owner)
    }

    /// Takes the case's routes off the server, so later cases skip them.
    pub(in crate::actions::api) async fn close(&self) {
        let ids = self.routes.lock().map(|ids| ids.clone());
        for id in ids.unwrap_or_default() {
            Mock::new(id, &SERVER).delete_async().await;
        }
    }

    /// The shared client, for the case's repository and signed in with `token`.
    pub(in crate::actions::api) fn github(
        &self,
        token: &str,
    ) -> Result<GitHub, Failure> {
        let shared = CLIENT
            .as_ref()
            .map_err(|text| Failure::Setup(text.clone()))?;
        let github = shared.for_repo(self.slug());
        Ok(github.with_token(Token(token.to_owned()))?)
    }

    /// The host and port of the server, for redirects to another name.
    pub(in crate::actions::api) fn port() -> u16 {
        SERVER.port()
    }

    /// Answers `path`; `spec` adds the rest.
    pub(in crate::actions::api) async fn route(
        &self,
        method: Method,
        path: &str,
        spec: impl FnOnce(When, Then),
    ) -> Mock<'static> {
        let mock = SERVER
            .mock_async(|when, then| {
                spec(when.method(method).path(path), then);
            })
            .await;
        if let Ok(mut routes) = self.routes.lock() {
            routes.push(mock.id);
        }
        mock
    }

    /// Answers a GET of `path` with `body`, as JSON.
    pub(in crate::actions::api) async fn serve(
        &self,
        path: &str,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let body = body.into();
        self.route(Method::GET, path, |_, then| {
            then.status(200)
                .header("content-type", "application/json")
                .body(body);
        })
        .await
    }

    /// Answers a GET of `path` with `body`, to callers carrying `token` only.
    pub(in crate::actions::api) async fn serve_to(
        &self,
        path: &str,
        token: &str,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let (body, bearer) = (body.into(), format!("Bearer {token}"));
        self.route(Method::GET, path, |when, then| {
            when.header("authorization", bearer);
            then.status(200).body(body);
        })
        .await
    }

    /// Answers `path` with an empty body and `status`.
    pub(in crate::actions::api) async fn refuse(
        &self,
        method: Method,
        path: &str,
        status: u16,
    ) -> Mock<'static> {
        self.route(method, path, |_, then| {
            then.status(status);
        })
        .await
    }

    /// Answers `method` on `path` with `body` after `wait`.
    pub(in crate::actions::api) async fn serve_slowly(
        &self,
        method: Method,
        path: &str,
        wait: Duration,
        body: impl Into<String>,
    ) -> Mock<'static> {
        let body = body.into();
        self.route(method, path, |_, then| {
            then.status(200).body(body).delay(wait);
        })
        .await
    }
}

/// What a raw server was asked, one request at a time.
#[derive(Debug, Clone)]
pub(in crate::actions::api) struct Seen {
    /// The request target.
    pub(in crate::actions::api) path: String,
    /// The header names, lowercased, one per header sent.
    pub(in crate::actions::api) names: Vec<String>,
    /// The value of each `user-agent` header sent.
    pub(in crate::actions::api) agents: Vec<String>,
}

impl Seen {
    /// How many headers of this name the request carried.
    pub(in crate::actions::api) fn count(&self, name: &str) -> usize {
        self.names.iter().filter(|sent| *sent == name).count()
    }

    /// Reads a request's head: its target and headers.
    fn parse(head: &str) -> Self {
        let mut lines = head.lines();
        let target = lines.next().and_then(|line| line.split(' ').nth(1));
        let headers: Vec<_> =
            lines.filter_map(|line| line.split_once(':')).collect();
        let lower = |name: &str| name.trim().to_ascii_lowercase();
        Self {
            path: target.unwrap_or_default().to_owned(),
            names: headers.iter().map(|(name, _)| lower(name)).collect(),
            agents: headers
                .iter()
                .filter(|(name, _)| lower(name) == "user-agent")
                .map(|(_, value)| value.trim().to_owned())
                .collect(),
        }
    }
}

/// A server that records request headers, and drops those for an owner `drop-*`.
pub(in crate::actions::api) struct Raw {
    /// The client for it.
    github: Result<GitHub, String>,
    /// Every request so far.
    seen: &'static Mutex<Vec<Seen>>,
}

/// Every request the raw server got.
static SEEN: Mutex<Vec<Seen>> = Mutex::new(Vec::new());

/// The raw server and its client, started on first use.
static RAW: LazyLock<Raw> = LazyLock::new(|| {
    let listener = TcpListener::bind("127.0.0.1:0");
    let port = listener.as_ref().map_or(0, |bound| {
        bound.local_addr().map_or(0, |address| address.port())
    });
    if let Ok(listener) = listener {
        std::thread::spawn(move || Raw::serve(&listener));
    }
    Raw {
        github: Client::at(&format!("http://127.0.0.1:{port}")),
        seen: &SEEN,
    }
});

impl Raw {
    /// The raw server's client, for the case's repository.
    pub(in crate::actions::api) fn github(
        case: &Case,
    ) -> Result<GitHub, Failure> {
        let shared = RAW
            .github
            .as_ref()
            .map_err(|text| Failure::Setup(text.clone()))?;
        Ok(shared.for_repo(case.slug()))
    }

    /// The requests that named the case's owner.
    pub(in crate::actions::api) fn seen(case: &Case) -> Vec<Seen> {
        let all = RAW.seen.lock().map(|seen| seen.clone());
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

/// Builds the JSON a case serves from GitHub's examples.
pub(in crate::actions::api) struct Example;

impl Example {
    /// An example parsed as JSON.
    pub(in crate::actions::api) fn json(text: &str) -> Value {
        serde_json::from_str(text).unwrap_or(Value::Null)
    }

    /// The first element of an example's array under `key`.
    pub(in crate::actions::api) fn first(text: &str, key: &str) -> Value {
        Self::json(text)
            .get(key)
            .and_then(|items| items.get(0))
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// `value` with each of `fields` set.
    pub(in crate::actions::api) fn with<const N: usize>(
        mut value: Value,
        fields: [(&str, Value); N],
    ) -> Value {
        if let Some(object) = value.as_object_mut() {
            let set = fields.into_iter();
            object.extend(set.map(|(key, field)| (key.to_owned(), field)));
        }
        value
    }

    /// A runner like the example's, with its own id and name.
    pub(in crate::actions::api) fn runner(number: usize, name: &str) -> Value {
        let runner = Self::first(RUNNERS_FOR_REPO, "runners");
        Self::with(
            runner,
            [("id", Value::from(number)), ("name", Value::from(name))],
        )
    }

    /// A list answer holding `items` under `key` out of `total`.
    pub(in crate::actions::api) fn list(
        key: &str,
        items: &[Value],
        total: usize,
    ) -> String {
        serde_json::json!({ "total_count": total, key: items }).to_string()
    }
}

impl Example {
    /// `run` as one whose code came from the repository `full_name`.
    pub(in crate::actions::api) fn headed_by(
        mut run: Value,
        full_name: &str,
    ) -> Value {
        let head = run
            .get_mut("head_repository")
            .and_then(Value::as_object_mut);
        if let Some(head) = head {
            head.insert("full_name".to_owned(), Value::from(full_name));
        }
        run
    }

    /// The example's first workflow run, numbered `id`, from `full_name`.
    pub(in crate::actions::api) fn run(id: u64, full_name: &str) -> Value {
        let run = Example::first(WORKFLOW_RUNS, "workflow_runs");
        let run = Example::with(run, [("id", Value::from(id))]);
        Self::headed_by(run, full_name)
    }
}
