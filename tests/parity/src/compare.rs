//! The stock walk and the shared walk, side by side.

use globwalk::TreeSnapshot;
use turbopath::AbsoluteSystemPathBuf;

use crate::{
    error::ParityError,
    key::InputKey,
    subject::WalkSubject,
    walk::{KeyWalker, SplitGlobs},
};

/// Where the shared walk's answer came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalkAgreement {
    /// The snapshot answered, and it matched the disk.
    Memory,
    /// The snapshot was not sure and walked the disk, as it should.
    Disk,
}

/// One repository's snapshot against its disk.
#[derive(Debug)]
pub struct SnapshotComparison<'a> {
    /// The repository.
    root: AbsoluteSystemPathBuf,
    /// Its snapshot.
    snapshot: &'a TreeSnapshot,
    /// The case's name.
    case: String,
}

impl<'a> SnapshotComparison<'a> {
    /// Compares walks of `root` taken from `snapshot`, in `case`'s name.
    #[must_use]
    pub fn new(
        root: AbsoluteSystemPathBuf,
        snapshot: &'a TreeSnapshot,
        case: String,
    ) -> Self {
        Self {
            root,
            snapshot,
            case,
        }
    }

    /// Walks `key` as the inputs of a task in `package`, both ways.
    pub fn walk_key(
        &self,
        package: &str,
        key: InputKey,
    ) -> Result<WalkAgreement, ParityError> {
        let walker = KeyWalker::new(
            &self.root,
            self.snapshot,
            SplitGlobs::resolve_key(package, key)?,
        );
        let subject = WalkSubject {
            root: &self.root,
            label: format!("{} / {package:?}", self.case),
            key,
        };
        match (
            walker.walk_disk(),
            walker.walk_snapshot(),
            walker.walk_full(),
        ) {
            (Ok(disk), Ok(answer), Ok(full)) => {
                subject.check_agreement(&disk, &full, answer)
            }
            (Err(a), Err(b), Err(c))
                if a.to_string() == b.to_string()
                    && a.to_string() == c.to_string() =>
            {
                Ok(WalkAgreement::Disk)
            }
            (Err(error), _, _) | (_, Err(error), _) | (_, _, Err(error)) => {
                Err(error.into())
            }
        }
    }

    /// Walks every key in every package, a thread each, counting memory.
    pub fn walk_packages(
        &self,
        packages: &[String],
        keys: &[InputKey],
    ) -> Result<usize, ParityError> {
        let counts = std::thread::scope(|scope| {
            let walks = packages
                .iter()
                .map(|package| scope.spawn(|| self.walk_package(package, keys)))
                .collect::<Vec<_>>();
            walks
                .into_iter()
                .map(|walk| {
                    walk.join().unwrap_or_else(|panic| {
                        std::panic::resume_unwind(panic)
                    })
                })
                .collect::<Result<Vec<_>, _>>()
        })?;
        Ok(counts.iter().sum())
    }

    /// Walks every key of `keys` in `package` and counts the memory answers.
    fn walk_package(
        &self,
        package: &str,
        keys: &[InputKey],
    ) -> Result<usize, ParityError> {
        keys.iter()
            .map(|key| self.walk_key(package, *key))
            .try_fold(0usize, |count, agreement| {
                let memory = agreement? == WalkAgreement::Memory;
                Ok(count.saturating_add(usize::from(memory)))
            })
    }
}
