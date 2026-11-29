//! Remote actions served from memory: fetched once, then reused.

use std::collections::BTreeSet;
use std::io;
use std::sync::Arc;

use super::pick::Pick;
use super::remote_files::Remote;
use super::repo::Repo;
use super::scene::Scene;
use super::served::Served;
use super::zips::Zips;
use crate::{RunnerArch, RunnerOs};
use crate::{SetupRecipe, ShardStatus};

/// A remote action scenario, under an owner name of its own.
pub(in super::super) struct Fetched {
    /// What the action is.
    remote: Remote,
    /// What its failure says, when it fails.
    failure: Option<&'static str>,
    /// The owner every archive of the case is served under.
    owner: String,
}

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
    fn setups(&self) -> io::Result<Vec<SetupRecipe>> {
        let uses = format!("{}/outer/act@{}", self.owner, "a".repeat(40));
        let report = concat!(
            "- shell: bash\n",
            "  run: echo \"REMOTE report ${{ steps.tool.outputs.said }}\"\n"
        );
        Ok(vec![
            SetupRecipe::remote("tool", &uses, &[("who", "w")])?,
            SetupRecipe::steps("report", report),
        ])
    }

    /// Serves the archives of the outer and the inner repository.
    fn serve(&self) -> Served {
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
        let second = Zips::tree(&Remote::inner_files());
        Served::default()
            .with_zipball(&format!("{owner}/outer"), &at, body)
            .with_zipball(&format!("{owner}/inner"), &inner, second)
    }

    /// One start of the setups over the repository's tool cache.
    async fn once(&self, repo: &Repo, served: &Arc<Served>) -> io::Result<()> {
        let tools = self.remote != Remote::NoCache;
        let scene = Scene::of(repo).on(RunnerOs::Linux, RunnerArch::X64, tools);
        let mut contexts = scene.contexts()?;
        if self.remote != Remote::NoClient {
            contexts = contexts.with_zipballs(served.clone());
        }
        let running = repo.start_with(self.setups()?, &["report"], contexts)?;
        let waited = running.wait_for(&Pick::caps(&["report"])).await;
        running.finish_posts(ShardStatus::Success).await;
        let reason = waited.err().map(|failed| failed.reason.clone());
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
        let served = Arc::new(self.serve());
        self.once(&repo, &served).await?;
        self.once(&repo, &served).await?;
        self.verify(&repo, &served);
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
    fn verify(&self, repo: &Repo, served: &Served) {
        let owner = &self.owner;
        let outer = served.fetches(&format!("{owner}/outer"), &"a".repeat(40));
        let inner = served.fetches(&format!("{owner}/inner"), &"b".repeat(40));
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
