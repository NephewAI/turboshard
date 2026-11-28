//! The stock walk and the shared walk, side by side.

use globwalk::TreeSnapshot;
use turbopath::AbsoluteSystemPathBuf;

use crate::{
    error::ParityError,
    key::InputKey,
    subject::Subject,
    walk::{Globs, Walker},
};

/// Where the shared walk's answer came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Agreement {
    /// The snapshot answered, and it matched the disk.
    Memory,
    /// The snapshot was not sure and walked the disk, as it should.
    Disk,
}

/// One repository's snapshot against its disk.
#[derive(Debug)]
pub struct Comparison<'a> {
    /// The repository.
    root: AbsoluteSystemPathBuf,
    /// Its snapshot.
    snapshot: &'a TreeSnapshot,
    /// The case's name.
    case: String,
}

impl<'a> Comparison<'a> {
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
    pub fn key(
        &self,
        package: &str,
        key: InputKey,
    ) -> Result<Agreement, ParityError> {
        let walker = Walker::new(
            &self.root,
            self.snapshot,
            Globs::resolve(package, key)?,
        );
        let subject = Subject {
            root: &self.root,
            label: format!("{} / {package:?}", self.case),
            key,
        };
        match (walker.disk(), walker.answer(), walker.full()) {
            (Ok(disk), Ok(answer), Ok(full)) => {
                subject.agree(&disk, &full, answer)
            }
            (Err(a), Err(b), Err(c))
                if a.to_string() == b.to_string()
                    && a.to_string() == c.to_string() =>
            {
                Ok(Agreement::Disk)
            }
            (Err(error), _, _) | (_, Err(error), _) | (_, _, Err(error)) => {
                Err(error.into())
            }
        }
    }

    /// Walks every key in every package, a thread each, counting memory.
    pub fn packages(
        &self,
        packages: &[String],
        keys: &[InputKey],
    ) -> Result<usize, ParityError> {
        let counts = std::thread::scope(|scope| {
            let walks = packages
                .iter()
                .map(|package| scope.spawn(|| self.package(package, keys)))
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
    fn package(
        &self,
        package: &str,
        keys: &[InputKey],
    ) -> Result<usize, ParityError> {
        keys.iter().map(|key| self.key(package, *key)).try_fold(
            0usize,
            |count, agreement| {
                let memory = agreement? == Agreement::Memory;
                Ok(count.saturating_add(usize::from(memory)))
            },
        )
    }
}
