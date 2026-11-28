//! Remote actions served by the mock server: fetched once, then reused.

use std::collections::BTreeSet;
use std::io;

use httpmock::Mock;

use super::pick::Pick;
use super::remote_files::Remote;
use super::repo::Repo;
use super::scene::Scene;
use super::served::Served;
use super::zips::Zips;
use crate::actions::setups::{Setup, ShardStatus};
use crate::environment::{RunnerArch, RunnerOs};
use crate::readiness::Readiness;

/// A remote action scenario, under an owner name of its own.
pub(in super::super) struct Fetched {
    /// What the action is.
    remote: Remote,
    /// What its failure says, when it fails.
    failure: Option<&'static str>,
    /// The owner every archive of the case is served under.
    owner: String,
}

/// The archives of a case, as the mock server holds them.
type Archives = (Mock<'static>, Mock<'static>);

impl Fetched {
    /// Scenario `n`, wrapping.
    pub(in super::super) fn new(n: usize) -> Self {
        let at = n.checked_rem(Remote::ALL.len()).unwrap_or(0);
        let (remote, failure) = Remote::ALL
            .get(at)
            .copied()
            .unwrap_or((Remote::Composite, None));
        Self {
            remote,
            failure,
            owner: format!("fetched{at}"),
        }
    }

    /// The setups: the remote action, and one that reads its output.
    fn setups(&self) -> io::Result<Vec<Setup>> {
        let uses = format!("{}/outer/act@{}", self.owner, "a".repeat(40));
        let report = concat!(
            "- shell: bash\n",
            "  run: echo \"REMOTE report ${{ steps.tool.outputs.said }}\"\n"
        );
        Ok(vec![
            Setup::remote("tool", &uses, &[("who", "w")])?,
            Setup::steps("report", report),
        ])
    }

    /// Serves the archives of the outer and the inner repository.
    async fn serve(&self) -> Archives {
        let owner = &self.owner;
        let (outer, inner) = ("a".repeat(40), "b".repeat(40));
        let files = self.remote.outer_files(owner, &inner);
        let body = match self.remote {
            Remote::NotZip => b"not a zip".to_vec(),
            _ => Zips::tree(&files),
        };
        let at = match self.remote {
            Remote::Unserved => "c".repeat(40),
            _ => outer,
        };
        let first = Served::zipball(owner, "outer", &at, body).await;
        let second = Zips::tree(&Remote::inner_files());
        (first, Served::zipball(owner, "inner", &inner, second).await)
    }

    /// One start of the setups over the repository's tool cache.
    async fn once(&self, repo: &Repo) -> io::Result<()> {
        let tools = self.remote != Remote::NoCache;
        let scene = Scene::of(repo).on(RunnerOs::Linux, RunnerArch::X64, tools);
        let mut contexts = scene.contexts()?;
        if self.remote != Remote::NoClient {
            contexts = contexts.with_github(Served::client(&self.owner)?);
        }
        let running = repo.start_with(self.setups()?, &["report"], contexts)?;
        let waited = running.wait(&Pick::caps(&["report"])).await;
        running.finish(ShardStatus::Success).await;
        let reason = waited.err().map(|failed| failed.reason.to_string());
        assert_eq!(self.failure.is_some(), reason.is_some());
        if let (Some(want), Some(got)) = (self.failure, reason) {
            assert!(got.contains(want), "{got}");
        }
        Ok(())
    }

    /// Runs the setups twice over one tool cache, checking what each did.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        repo.write("sub/mark.txt", "m")?;
        let (outer, inner) = self.serve().await;
        self.once(&repo).await?;
        self.once(&repo).await?;
        self.verify(
            &repo,
            outer.calls_async().await,
            inner.calls_async().await,
        );
        Ok(())
    }

    /// What the scenario prints, which names the actions as the runner does.
    fn lines(&self) -> BTreeSet<String> {
        let owner = &self.owner;
        let (outer, inner) = ("a".repeat(40), "b".repeat(40));
        let id = format!("__{owner}_inner_node {owner}/inner@{inner} node");
        let at = format!("{owner}/outer@{outer}");
        let all = [
            format!("REMOTE inner pre m-w {id}"),
            format!("REMOTE inner main m-w {id}"),
            format!("REMOTE inner post m-w {id}"),
            format!("REMOTE outer m-w tool {at} ctx={at}"),
            "REMOTE report m-w".to_owned(),
        ];
        let composite = self.remote == Remote::Composite;
        all.into_iter().filter(|_| composite).collect()
    }

    /// Checks what was printed and how often each archive was fetched.
    fn verify(&self, repo: &Repo, outer: usize, inner: usize) {
        let printed = repo.printed();
        let said: BTreeSet<String> = printed
            .lines()
            .filter(|l| l.starts_with("REMOTE "))
            .map(str::to_owned)
            .collect();
        assert_eq!(said, self.lines());
        let fetched = match self.remote {
            Remote::Unserved | Remote::NoClient | Remote::NoCache => 0,
            Remote::NotZip => 2,
            _ => 1,
        };
        assert_eq!(outer, fetched);
        assert_eq!(inner, usize::from(self.remote == Remote::Composite));
    }
}
