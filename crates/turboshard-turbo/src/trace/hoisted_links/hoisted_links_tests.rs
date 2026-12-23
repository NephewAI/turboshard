//! Which of several instances pnpm hoists.

use rstest::rstest;

use super::super::lock_edges::LockEdges;

#[rstest]
#[case::the_only_one(
    "app: {dependencies: {d: {version: 1.0.0}}}",
    "d@1.0.0: {}",
    Some("d@1.0.0")
)]
#[case::the_target_of_an_alias(
    "app: {dependencies: {d: {version: e@1.0.0}}}",
    "e@1.0.0: {}",
    Some("e@1.0.0")
)]
#[case::the_one_nearest_to_an_importer(
    "app: {dependencies: {a: {version: 1.0.0}, z: {version: 1.0.0}}}",
    "a@1.0.0: {dependencies: {b: 1.0.0}}
  b@1.0.0: {dependencies: {d: 1.0.0}}
  z@1.0.0: {dependencies: {d: 2.0.0}}",
    Some("d@2.0.0")
)]
#[case::the_one_not_met_first_below_an_earlier_package(
    "app: {dependencies: {p: {version: 1.0.0}, q: {version: 1.0.0}}}",
    "p@1.0.0: {dependencies: {x: 1.0.0}}
  q@1.0.0: {dependencies: {z: 1.0.0}}
  x@1.0.0: {dependencies: {m: 1.0.0, o: 1.0.0}}
  z@1.0.0: {dependencies: {n: 1.0.0}}
  m@1.0.0: {dependencies: {n: 1.0.0}}
  n@1.0.0: {dependencies: {d: 1.0.0}}
  o@1.0.0: {dependencies: {d: 2.0.0}}",
    Some("d@2.0.0")
)]
#[case::the_one_whose_folder_sorts_first(
    "app: {dependencies: {t: {version: 1.0.0(b@1.0.0)}}}
  lib: {dependencies: {t: {version: 1.0.0-x}}}",
    "t@1.0.0(b@1.0.0): {dependencies: {d: 1.0.0}}
  t@1.0.0-x: {dependencies: {d: 2.0.0}}",
    Some("d@2.0.0")
)]
#[case::the_one_of_a_development_dependency(
    "app:
    dependencies: {a: {version: 1.0.0}}
    devDependencies: {z: {version: 1.0.0}}",
    "a@1.0.0: {dependencies: {m: 1.0.0}}
  z@1.0.0: {dependencies: {n: 1.0.0}}
  m@1.0.0: {dependencies: {k: 1.0.0, o: 1.0.0}}
  n@1.0.0: {dependencies: {j: 1.0.0}}
  j@1.0.0: {dependencies: {k: 1.0.0}}
  k@1.0.0: {dependencies: {d: 1.0.0}}
  o@1.0.0: {dependencies: {d: 2.0.0}}",
    Some("d@2.0.0")
)]
#[case::none_for_a_name_the_root_declares(
    ".: {dependencies: {D: {version: 1.0.0}}}
  app: {dependencies: {d: {version: 1.0.0}}}",
    "d@1.0.0: {}",
    None
)]
#[case::none_for_a_workspace_link(
    "app: {dependencies: {d: {version: link:../d}}}",
    "e@1.0.0: {}",
    None
)]
fn pnpm_hoists(
    #[case] importers: &str,
    #[case] snapshots: &str,
    #[case] wanted: Option<&str>,
) {
    let instances = "  d@1.0.0: {}\n  d@2.0.0: {}\n";
    let named = if snapshots.contains("d@1.0.0: {}") {
        ""
    } else {
        instances
    };
    let text = format!(
        "importers:\n  {importers}\nsnapshots:\n  {snapshots}\n{named}"
    );
    let edges = LockEdges::parse_edges(&text, |_| None).unwrap();
    assert_eq!(edges.hoisted.find_choice("d"), wanted);
}
