//! Properties of where remote actions land and how they unpack.

mod limits;
mod support;

use crate::tests::support::{Budget, Cases};
use std::path::{Component, Path};

use bolero::check;
use bolero_generator::TypeGenerator;

use self::support::{Chars, cache_dir, zipball};
use super::Remote;

#[test]
fn a_cache_directory_lies_strictly_inside_the_tool_cache_and_is_unique() {
    let cache = Path::new("/cache");
    check!()
        .with_type::<((Chars, Chars, Chars), (Chars, Chars, Chars))>()
        .for_each(|(one, other)| {
            let dirs = (cache_dir(cache, one), cache_dir(cache, other));
            for dir in [&dirs.0, &dirs.1].into_iter().flatten() {
                let below = dir.strip_prefix(cache).ok();
                let below = below.map(|rest| rest.components());
                assert!(below.is_some_and(|mut parts| {
                    parts.all(|part| matches!(part, Component::Normal(_)))
                }));
            }
            if let (Some(a), Some(b)) = dirs {
                let same = one == other;
                assert_eq!(a == b, same);
            }
        });
}

/// The files of an archive, and how many threads unpack it.
#[derive(Debug, TypeGenerator)]
struct Unpack {
    /// The files, each with its bytes.
    files: Vec<Vec<u8>>,
    /// How many threads unpack at once, modulo 8.
    threads: u8,
}

impl Unpack {
    /// Unpacks on every thread; all succeed and leave one intact tree.
    fn race(&self) -> std::io::Result<()> {
        let files: Vec<_> = self
            .files
            .iter()
            .map(|bytes| (bytes.clone(), 0o644))
            .collect();
        let zip = zipball(&files)?;
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("a").join("b");
        let results: Vec<_> = std::thread::scope(|scope| {
            let spawned: Vec<_> = (0..=(self.threads % 8))
                .map(|_| scope.spawn(|| Remote::unpack(&zip, &target)))
                .collect();
            spawned
                .into_iter()
                .map(std::thread::ScopedJoinHandle::join)
                .collect()
        });
        assert!(results.iter().all(|done| matches!(done, Ok(Ok(())))));
        for (index, (bytes, _)) in files.iter().enumerate() {
            assert_eq!(
                &std::fs::read(target.join(format!("f{index}")))?,
                bytes
            );
        }
        let beside = target.parent().map(std::fs::read_dir).transpose()?;
        assert_eq!(beside.map(Iterator::count), Some(1));
        Ok(())
    }
}

/// How many cases the property below runs.
static UNPACKS: Budget = Budget::of(Cases::MANY);

#[test]
fn concurrent_unpacks_of_one_archive_all_succeed_and_leave_one_intact_tree() {
    check!().with_type::<Unpack>().for_each(|unpack| {
        if !UNPACKS.spend() {
            return Ok(());
        }
        unpack.race()
    });
}
