//! Post steps of every `post-if`, registered in a chain.

use std::io;

use super::pick::Pick;
use super::post::PostIf;
use super::repo::Repo;
use crate::actions::setups::{PostResult, Setup, ShardStatus};
use crate::readiness::Readiness;

/// Post steps of every `post-if`, registered in a chain.
pub(in super::super) struct PostChain {
    /// How the shard ends.
    status: ShardStatus,
}

impl PostChain {
    /// A chain ending in the status picked by `pick`.
    pub(in super::super) fn new(pick: u8) -> Self {
        let statuses = [
            ShardStatus::Success,
            ShardStatus::Failure,
            ShardStatus::Cancelled,
        ];
        let status = statuses.get(usize::from(pick)).copied();
        Self {
            status: status.unwrap_or(ShardStatus::Success),
        }
    }

    /// One post setup per kind, each after the one before.
    fn setups(repo: &Repo) -> io::Result<Vec<Setup>> {
        let mut setups: Vec<Setup> = Vec::new();
        for (n, kind) in PostIf::ALL.iter().enumerate() {
            kind.install(repo)?;
            let tag = format!("s{n}");
            let path = format!(".github/actions/post-{}", kind.name());
            let setup = Setup::action(&tag, &path, &[("tag", &tag)])?;
            let before = n.checked_sub(1).map(|m| format!("s{m}"));
            setups.push(match before {
                Some(before) => setup.after(&[&before]),
                None => setup,
            });
        }
        Ok(setups)
    }

    /// The `POST` lines the post steps should print, last registered first.
    fn expected(&self) -> Vec<String> {
        let kinds = PostIf::ALL.iter().enumerate().rev();
        let held = kinds.filter(|(_, kind)| kind.holds(self.status));
        held.map(|(n, _)| format!("POST s{n}")).collect()
    }

    /// Runs the chain, finishes with the status, checks the order and skips.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        let last = format!("s{}", PostIf::ALL.len().saturating_sub(1));
        let running = repo.start(Self::setups(&repo)?, &[&last])?;
        running
            .wait(&Pick::caps(&[&last]))
            .await
            .map_err(io::Error::other)?;
        let outcomes = running.finish(self.status).await;
        let printed = repo.printed();
        let ran: Vec<String> = printed
            .lines()
            .filter(|l| l.starts_with("POST "))
            .map(str::to_owned)
            .collect();
        assert_eq!(ran, self.expected());
        let skipped =
            outcomes.iter().filter(|o| o.result == PostResult::Skipped);
        assert_eq!(
            skipped.count(),
            PostIf::ALL.len().saturating_sub(ran.len())
        );
        Ok(())
    }
}
