//! This module holds the properties of where remote actions land and how they
//! unpack.

mod helpers;

use std::path::{Component, Path};

use bolero::check;

use self::helpers::fetch_archives::{cache_dir, generate_slug};

#[test]
fn a_cache_directory_lies_strictly_inside_the_tool_cache_and_is_unique() {
    let cache = Path::new("/cache");
    check!()
        .with_generator((
            (generate_slug(), generate_slug(), generate_slug()),
            (generate_slug(), generate_slug(), generate_slug()),
        ))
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
