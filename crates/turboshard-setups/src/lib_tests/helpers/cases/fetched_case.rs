//! This module holds the remote actions that tests serve from memory, fetched
//! once and then reused.

use std::collections::BTreeSet;
use std::io;
use std::sync::Arc;

use crate::lib_tests::helpers::SceneBuilder;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::archives::remote_kind::RemoteKind;
use crate::lib_tests::helpers::archives::served_archives::ServedArchives;
use crate::lib_tests::helpers::archives::zip_archives::build_tree;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;
use crate::{ConditionStatus, RunnerArch, RunnerOs, SetupRecipe};

/// A remote action scenario, under an owner name of its own.
pub(crate) struct FetchedCase {
    /// What the action is.
    remote: RemoteKind,
    /// What its failure says, or `None` when the action does not fail.
    failure: Option<&'static str>,
    /// The owner under which every archive of the case is served.
    owner: String,
}

impl FetchedCase {
    /// Creates scenario `n`, wrapping around.
    pub(crate) fn new(n: usize) -> Self {
        let at = n.checked_rem(RemoteKind::ALL.len()).unwrap_or(0);
        let (remote, failure) = RemoteKind::ALL
            .get(at)
            .copied()
            .unwrap_or((RemoteKind::Composite, None));
        Self {
            remote,
            failure,
            owner: format!("fetched{at}"),
        }
    }

    /// Builds the setups: the remote action and one that reads its output.
    fn build_remote_setups(&self) -> io::Result<Vec<SetupRecipe>> {
        let uses = format!("{}/outer/act@{}", self.owner, "a".repeat(40));
        let report = concat!(
            "- shell: bash\n",
            "  run: echo \"REMOTE report ${{ steps.tool.outputs.said }}\"\n"
        );
        Ok(vec![
            SetupRecipe::from_remote_action("tool", &uses, &[("who", "w")])?,
            SetupRecipe::from_steps_yaml("report", report),
        ])
    }

    /// Builds the archives of the outer and the inner repository for serving.
    fn build_served_archives(&self) -> ServedArchives {
        let (outer, inner) = ("a".repeat(40), "b".repeat(40));
        let files = self.remote.outer_files(&self.owner, &inner);
        let body = match self.remote {
            RemoteKind::NotZip => b"not a zip".to_vec(),
            _ => build_tree(&files),
        };
        let at = match self.remote {
            RemoteKind::Unserved => "c".repeat(40),
            _ => outer,
        };
        let second = build_tree(&RemoteKind::inner_files());
        ServedArchives::default()
            .with_zipball(&format!("{}/outer", self.owner), &at, body)
            .with_zipball(&format!("{}/inner", self.owner), &inner, second)
    }

    /// Starts the setups once over the repository's tool cache.
    async fn run_setups_once(
        &self,
        repo: &TestRepo,
        served: &Arc<ServedArchives>,
    ) -> io::Result<()> {
        let tools = self.remote != RemoteKind::NoCache;
        let contexts = SceneBuilder::from_repo(repo)
            .with_runner(RunnerOs::Linux, RunnerArch::X64, tools)
            .build_contexts()?;
        let contexts = match self.remote {
            RemoteKind::NoClient => contexts,
            _ => contexts.with_zipballs(served.clone()),
        };
        let setups = self.build_remote_setups()?;
        let running = repo.start_setups_with(setups, &["report"], contexts)?;
        let waited = running.wait_for(&pick_caps(&["report"])).await;
        running.finish_posts(ConditionStatus::Success).await;
        let reason = waited.err().map(|failed| failed.reason);
        assert_eq!(self.failure.is_some(), reason.is_some());
        if let (Some(want), Some(got)) = (self.failure, reason) {
            assert!(got.contains(want), "{got}");
        }
        Ok(())
    }

    /// Runs the setups twice over one tool cache and checks what each run did.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        repo.write_file("sub/mark.txt", "m")?;
        let served = Arc::new(self.build_served_archives());
        self.run_setups_once(&repo, &served).await?;
        self.run_setups_once(&repo, &served).await?;
        self.check_run_and_fetches(&repo, &served);
        Ok(())
    }

    /// Builds the lines that the scenario prints, which name the actions as the
    /// runner does.
    fn build_expected_lines(&self) -> BTreeSet<String> {
        let owner = &self.owner;
        let inner = "b".repeat(40);
        let id = format!("__{owner}_inner_node {owner}/inner@{inner} node");
        let at = format!("{owner}/outer@{}", "a".repeat(40));
        [
            format!("REMOTE inner pre m-w {id}"),
            format!("REMOTE inner main m-w {id}"),
            format!("REMOTE inner post m-w {id}"),
            format!("REMOTE outer m-w tool {at} ctx={at}"),
            "REMOTE report m-w".to_owned(),
        ]
        .into_iter()
        .filter(|_| self.remote == RemoteKind::Composite)
        .collect()
    }

    /// Checks what was printed and how often each archive was fetched.
    fn check_run_and_fetches(&self, repo: &TestRepo, served: &ServedArchives) {
        let outer = served
            .fetch_count(&format!("{}/outer", self.owner), &"a".repeat(40));
        let inner = served
            .fetch_count(&format!("{}/inner", self.owner), &"b".repeat(40));
        let said: BTreeSet<String> = repo
            .printed_output()
            .lines()
            .filter(|l| l.starts_with("REMOTE "))
            .map(str::to_owned)
            .collect();
        assert_eq!(said, self.build_expected_lines());
        assert_eq!(outer, self.remote.fetch_count());
        assert_eq!(inner, usize::from(self.remote == RemoteKind::Composite));
    }
}
