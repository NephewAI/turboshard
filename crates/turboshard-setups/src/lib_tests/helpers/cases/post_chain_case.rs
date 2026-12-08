//! This module holds post steps of every `post-if` kind, registered in a chain.

use std::io;

use super::post_if::PostIf;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::pick_caps;
use crate::{ConditionStatus, PostResult, SetupRecipe};

/// Post steps of every `post-if` kind, registered in a chain.
pub(crate) struct PostChainCase {
    /// The status in which the shard ends.
    status: ConditionStatus,
}

impl PostChainCase {
    /// Creates a chain that ends in the status that `pick` picks.
    pub(crate) fn new(pick: u8) -> Self {
        let statuses = [
            ConditionStatus::Success,
            ConditionStatus::Failure,
            ConditionStatus::Cancelled,
        ];
        let status = statuses.get(usize::from(pick)).copied();
        Self {
            status: status.unwrap_or(ConditionStatus::Success),
        }
    }

    /// Builds one post setup per kind, each after the one before.
    fn build_chain_setups(repo: &TestRepo) -> io::Result<Vec<SetupRecipe>> {
        let mut setups: Vec<SetupRecipe> = Vec::new();
        for (n, kind) in PostIf::ALL.iter().enumerate() {
            kind.write_post_action(repo)?;
            let tag = format!("s{n}");
            let path = format!(".github/actions/post-{}", kind.safe_dir_name());
            let setup =
                SetupRecipe::from_local_action(&tag, &path, &[("tag", &tag)])?;
            let before = n.checked_sub(1).map(|m| format!("s{m}"));
            setups.push(match before {
                Some(before) => setup.with_waits_after(&[&before]),
                None => setup,
            });
        }
        Ok(setups)
    }

    /// Returns the `POST` lines that the post steps should print, with the last
    /// registered first.
    fn build_expected_post_lines(&self) -> Vec<String> {
        let kinds = PostIf::ALL.iter().enumerate().rev();
        let held =
            kinds.filter(|(_, kind)| kind.runs_when_shard_ends(self.status));
        held.map(|(n, _)| format!("POST s{n}")).collect()
    }

    /// Runs the chain, finishes with the status and checks the order and the
    /// skips.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let last = format!("s{}", PostIf::ALL.len().saturating_sub(1));
        let running =
            repo.start_setups(Self::build_chain_setups(&repo)?, &[&last])?;
        running
            .wait_for(&pick_caps(&[&last]))
            .await
            .map_err(io::Error::other)?;
        let outcomes = running.finish_posts(self.status).await;
        let printed = repo.printed_output();
        let ran: Vec<String> = printed
            .lines()
            .filter(|l| l.starts_with("POST "))
            .map(str::to_owned)
            .collect();
        assert_eq!(ran, self.build_expected_post_lines());
        let skipped =
            outcomes.iter().filter(|o| o.result == PostResult::Skipped);
        assert_eq!(
            skipped.count(),
            PostIf::ALL.len().saturating_sub(ran.len())
        );
        Ok(())
    }
}
