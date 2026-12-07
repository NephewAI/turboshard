//! Properties of the options that a graph load takes.

use std::path::PathBuf;

use bolero::check;

use crate::graph::{GraphWalk, LoadOptions, PackageManagerCheck};
use crate::settings::TurboSettings;

#[test]
fn the_other_walk_changes_the_walk_and_nothing_else() {
    check!()
        .with_type::<(GraphWalk, Vec<String>, Option<String>, String)>()
        .for_each(|(walk, tasks, base, staging)| {
            let options = LoadOptions {
                tasks: tasks.clone(),
                walk: *walk,
                affected_base: base.clone(),
                settings: TurboSettings::default(),
                package_manager: PackageManagerCheck::Skipped,
                staging: PathBuf::from(staging),
            };
            let other = options.with_other_walk();
            assert_eq!(other.walk, walk.other_walk());
            assert_eq!(&other.tasks, tasks);
            assert_eq!(&other.affected_base, base);
            assert_eq!(other.staging, PathBuf::from(staging));
            assert_eq!(other.package_manager, PackageManagerCheck::Skipped);
        });
}
