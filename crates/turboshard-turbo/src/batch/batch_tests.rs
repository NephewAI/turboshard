//! Properties of the batch logic that needs no process: attributing files to
//! members, reading reports, splitting them and deciding to fall back.

use std::path::{Path, PathBuf};

use bolero::check;
use bolero_generator::TypeGenerator;
use turborepo_repository::package_manager::PackageManager;
use turboshard_plan::{BatchFailOn, BatchFormat, TaskKey};

use super::ScriptPath;
use super::judge::{BatchJudge, BatchVerdict};
use super::report::{
    ReportEntry, ReportError, ReportSeverity, select_report_reader,
};
use super::split::MemberDirs;

/// The directories of the split properties' members, in member order.
const DIRS: [&str; 3] = ["libs/a", "libs/a/nested", "libs/b"];

/// Where a finding of the split properties is.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum FindingSpot {
    /// A file in the first member's directory.
    InFirst,
    /// A file in the directory nested in the first member's.
    InNested,
    /// A file in the last member's directory.
    InLast,
    /// A file in a directory whose name starts like the first member's.
    Lookalike,
    /// A file in no member's directory.
    Elsewhere,
}

impl FindingSpot {
    /// Gives the file's path.
    const fn path(self) -> &'static str {
        match self {
            Self::InFirst => "libs/a/x.ts",
            Self::InNested => "libs/a/nested/y.ts",
            Self::InLast => "libs/b/z.ts",
            Self::Lookalike => "libs/ab/w.ts",
            Self::Elsewhere => "other/q.ts",
        }
    }

    /// Gives the index in `DIRS` of the member that owns the file.
    const fn owner(self) -> Option<usize> {
        match self {
            Self::InFirst => Some(0),
            Self::InNested => Some(1),
            Self::InLast => Some(2),
            Self::Lookalike | Self::Elsewhere => None,
        }
    }
}

/// Makes the task of the member at `at`.
fn key_member(at: usize) -> TaskKey {
    format!("p{at}#lint").parse().unwrap()
}

/// Builds the members of `DIRS` under the root `/repo`.
fn build_members() -> MemberDirs {
    let dirs = DIRS.iter().enumerate();
    let dirs = dirs.map(|(at, dir)| (key_member(at), (*dir).to_owned()));
    MemberDirs::new("/repo".to_owned(), dirs.collect())
}

/// Escapes text for an XML attribute.
fn escape_attribute(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Keeps only the printable ASCII of the entry's text, which XML holds.
fn make_printable(entry: &ReportEntry) -> ReportEntry {
    let keep = |text: &str| -> String {
        text.chars().filter(|c| (' '..='~').contains(c)).collect()
    };
    ReportEntry {
        path: keep(&entry.path),
        message: keep(&entry.message),
        rule: entry.rule.as_deref().map(keep),
        ..entry.clone()
    }
}

/// Writes one entry as a `file` element of Checkstyle XML.
fn write_file_element(entry: &ReportEntry) -> String {
    let source = entry.rule.as_deref().map_or(String::new(), |rule| {
        format!(r#" source="{}""#, escape_attribute(rule))
    });
    format!(
        concat!(
            r#"<file name="{}"><error line="{}" column="{}" "#,
            r#"severity="{}" message="{}"{source}/></file>"#
        ),
        escape_attribute(&entry.path),
        entry.line,
        entry.column,
        entry.severity,
        escape_attribute(&entry.message),
        source = source,
    )
}

/// Builds the entries of a split property: one per spot and severity.
fn build_entries(picks: &[(FindingSpot, ReportSeverity)]) -> Vec<ReportEntry> {
    let entry =
        |(spot, severity): &(FindingSpot, ReportSeverity)| ReportEntry {
            path: spot.path().to_owned(),
            line: 1,
            column: 2,
            severity: *severity,
            message: "m".to_owned(),
            rule: Some("r".to_owned()),
        };
    picks.iter().map(entry).collect()
}

/// Returns whether any pick is in no member's directory.
fn has_stray(picks: &[(FindingSpot, ReportSeverity)]) -> bool {
    picks.iter().any(|(spot, _)| spot.owner().is_none())
}

/// Lists the entries of the member at `at`.
fn list_entries_of(
    picks: &[(FindingSpot, ReportSeverity)],
    at: usize,
) -> Vec<ReportEntry> {
    let own: Vec<_> = picks
        .iter()
        .filter(|(spot, _)| spot.owner() == Some(at))
        .copied()
        .collect();
    build_entries(&own)
}

#[test]
fn a_file_belongs_to_the_member_with_the_longest_directory_prefix() {
    check!()
        .with_type::<(Vec<Vec<bool>>, Vec<bool>)>()
        .for_each(|(dirs, file)| {
            let dirs: Vec<String> =
                dirs.iter().take(4).map(|bits| name_dir(bits)).collect();
            let listed = dirs.iter().enumerate();
            let listed: Vec<(TaskKey, String)> = listed
                .map(|(at, dir)| (key_member(at), dir.clone()))
                .collect();
            let path = format!("{}/f.ts", name_dir(file));
            let found = MemberDirs::new("/repo".to_owned(), listed.clone())
                .attribute_path(&path)
                .cloned();
            let found_dir = found.and_then(|task| {
                listed.iter().find(|(key, _)| *key == task).map(|d| &d.1)
            });
            let deepest = dirs
                .iter()
                .filter(|dir| holds_path(dir, &path))
                .map(|dir| count_parts(dir))
                .max();
            assert_eq!(found_dir.map(|dir| count_parts(dir)), deepest);
        });
}

/// Names a directory from bits, each an `a` or a `b` part.
fn name_dir(bits: &[bool]) -> String {
    let part = |bit: &bool| if *bit { "a" } else { "b" };
    bits.iter().take(3).map(part).collect::<Vec<_>>().join("/")
}

/// Counts the parts of a directory.
fn count_parts(dir: &str) -> usize {
    dir.split('/').filter(|part| !part.is_empty()).count()
}

/// Returns whether `dir` holds the file at `path`.
fn holds_path(dir: &str, path: &str) -> bool {
    dir.is_empty() || path.starts_with(&format!("{dir}/"))
}

#[test]
fn an_absolute_path_under_the_root_belongs_like_its_relative_one() {
    check!().with_type::<FindingSpot>().for_each(|spot| {
        let members = build_members();
        let absolute = format!("/repo/{}", spot.path());
        assert_eq!(
            members.attribute_path(&absolute),
            members.attribute_path(spot.path())
        );
    });
}

#[test]
fn a_checkstyle_report_reads_back_as_the_entries_it_was_written_from() {
    check!().with_type::<Vec<ReportEntry>>().for_each(|entries| {
        let entries: Vec<ReportEntry> =
            entries.iter().map(make_printable).collect();
        let files = entries.iter().map(write_file_element);
        let text = format!(
            r#"<?xml version="1.0"?><checkstyle version="4.3">{}</checkstyle>"#,
            files.collect::<Vec<_>>().concat()
        );
        let reader = select_report_reader(BatchFormat::Checkstyle);
        assert_eq!(reader.read_entries(&text), Ok(entries));
    });
}

#[test]
fn text_that_is_not_a_checkstyle_report_is_refused() {
    check!().with_type::<String>().for_each(|text| {
        let reader = select_report_reader(BatchFormat::Checkstyle);
        if !text.contains("<checkstyle") {
            assert!(reader.read_entries(text).is_err());
        }
        let bare = reader.read_entries("<other/>");
        assert_eq!(bare, Err(ReportError::NotAReport));
        assert!(reader.read_entries("<checkstyle").is_err());
        let entity = concat!(
            r#"<checkstyle><file name="f">"#,
            r#"<error message="&bogus;"/></file></checkstyle>"#
        );
        assert!(matches!(
            reader.read_entries(entity),
            Err(ReportError::Malformed(_))
        ));
    });
}

#[test]
fn unknown_and_missing_severities_count_as_errors() {
    check!().with_type::<Option<String>>().for_each(|severity| {
        let attribute = severity.as_ref().map_or(String::new(), |text| {
            format!(r#" severity="{}""#, escape_attribute(text))
        });
        let text = format!(
            concat!(
                r#"<checkstyle><file name="f">"#,
                "<error{attribute}/></file></checkstyle>"
            ),
            attribute = attribute
        );
        let reader = select_report_reader(BatchFormat::Checkstyle);
        let found = reader.read_entries(&text).unwrap()[0].severity;
        let known = [
            ("warning", ReportSeverity::Warning),
            ("info", ReportSeverity::Info),
            ("ignore", ReportSeverity::Info),
        ];
        let named = known
            .iter()
            .find(|(name, _)| severity.as_deref() == Some(*name));
        assert_eq!(
            found,
            named.map_or(ReportSeverity::Error, |(_, kind)| *kind)
        );
    });
}

#[test]
fn grouping_gives_each_member_exactly_its_entries_or_nothing() {
    check!()
        .with_type::<Vec<(FindingSpot, ReportSeverity)>>()
        .for_each(|picks| {
            let entries = build_entries(picks);
            let grouped = build_members().group_entries(entries);
            assert_eq!(grouped.is_err(), has_stray(picks));
            for (at, grouped) in grouped.iter().flatten().enumerate() {
                let (task, own) = grouped;
                assert_eq!(*task, key_member(at));
                assert_eq!(*own, list_entries_of(picks, at));
            }
        });
}

#[test]
fn a_batch_splits_only_when_the_report_and_the_exit_agree() {
    check!()
        .with_type::<(
            Vec<(FindingSpot, ReportSeverity)>,
            Option<bool>,
            (bool, bool),
            BatchFailOn,
        )>()
        .for_each(|(picks, failed, (readable, strays), fail_on)| {
            let picks = &keep_picks(picks, *strays);
            let entries = build_entries(picks);
            let report = readable
                .then(|| entries.clone())
                .ok_or(ReportError::NotAReport);
            let members = build_members();
            let judge = make_judge(&members, *fail_on);
            let verdict = judge.decide_verdict(failed.map(i32::from), report);
            let any_fails =
                entries.iter().any(|e| fails_at(e.severity, *fail_on));
            let agrees = failed == &Some(any_fails);
            let trusted = *readable && !has_stray(picks) && agrees;
            assert_eq!(verdict.find_reason().is_none(), trusted);
            for (at, _) in DIRS.iter().enumerate() {
                assert_outcome(
                    &verdict,
                    &list_entries_of(picks, at),
                    at,
                    (trusted, *fail_on),
                );
            }
        });
}

/// Makes the judge of `members` for a Checkstyle report.
fn make_judge(members: &MemberDirs, fail_on: BatchFailOn) -> BatchJudge<'_> {
    let reader = select_report_reader(BatchFormat::Checkstyle);
    BatchJudge::new(members, fail_on, reader)
}

/// Keeps the picks, leaving out those in no member's directory unless
/// `strays` is set.
fn keep_picks(
    picks: &[(FindingSpot, ReportSeverity)],
    strays: bool,
) -> Vec<(FindingSpot, ReportSeverity)> {
    let owned = |(spot, _): &&(FindingSpot, ReportSeverity)| {
        strays || spot.owner().is_some()
    };
    picks.iter().filter(owned).copied().collect()
}

/// Says whether a finding of `severity` fails its member at level `fail_on`,
/// written out as a table.
fn fails_at(severity: ReportSeverity, fail_on: BatchFailOn) -> bool {
    matches!(
        (severity, fail_on),
        (ReportSeverity::Error, _)
            | (ReportSeverity::Warning, BatchFailOn::Warning)
    )
}

/// Asserts that the verdict gives the member at `at` exactly its entries'
/// failure and log when the batch is trusted, and nothing otherwise.
fn assert_outcome(
    verdict: &BatchVerdict,
    own: &[ReportEntry],
    at: usize,
    (trusted, fail_on): (bool, BatchFailOn),
) {
    let fails = own.iter().any(|e| fails_at(e.severity, fail_on));
    let log: String = own.iter().map(|e| e.to_string() + "\n").collect();
    let outcome = verdict.find_outcome(&key_member(at));
    assert_eq!(outcome.is_some(), trusted);
    let failed = outcome.map(|outcome| outcome.failed);
    assert_eq!(failed, trusted.then_some(fails));
    let printed = outcome.map(|outcome| outcome.log.clone());
    assert_eq!(printed, trusted.then_some(log));
}

/// The package managers that the script path tells apart.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum ManagerKind {
    /// Walks up every ancestor.
    Npm,
    /// Walks up every ancestor.
    Bun,
    /// Takes the package and the root.
    Pnpm,
    /// Takes the package and the root.
    Yarn,
    /// Is not known, so takes the package and the root.
    Unknown,
}

impl ManagerKind {
    /// Gives turbo's package manager of this kind, if there is one.
    fn make_manager(self) -> Option<PackageManager> {
        match self {
            Self::Npm => Some(PackageManager::Npm),
            Self::Bun => Some(PackageManager::Bun),
            Self::Pnpm => Some(PackageManager::Pnpm),
            Self::Yarn => Some(PackageManager::Yarn),
            Self::Unknown => None,
        }
    }

    /// Returns whether the manager walks up every ancestor.
    fn walks_up(self) -> bool {
        matches!(self, Self::Npm | Self::Bun)
    }
}

#[test]
fn a_script_sees_its_package_then_the_root_in_front_of_the_path() {
    check!().with_type::<(ManagerKind, Vec<bool>)>().for_each(
        |(kind, bits)| {
            let manager = kind.make_manager();
            let script = ScriptPath::new("/repo".into(), manager.as_ref());
            let dir = name_dir(bits);
            let found = script.list_bin_dirs(Some(&dir));
            let own = format!("/repo/{dir}/node_modules/.bin");
            let own = Path::new(&own).components().collect::<PathBuf>();
            let root = Path::new("/repo/node_modules/.bin");
            let parts = count_parts(&dir);
            let wanted = match (kind.walks_up(), parts) {
                (true, parts) => parts.saturating_add(1),
                (false, 0) => 1,
                (false, _) => 2,
            };
            assert_eq!(found.len(), wanted);
            assert_eq!(found.first(), Some(&own));
            assert_eq!(found.last().map(PathBuf::as_path), Some(root));
            assert_eq!(script.list_bin_dirs(None), [root]);
            let rendered =
                script.render_path(Some(&dir), Some("/usr/bin:/bin"));
            let rendered = rendered.unwrap();
            let rendered: Vec<_> = std::env::split_paths(&rendered).collect();
            let tail = [PathBuf::from("/usr/bin"), PathBuf::from("/bin")];
            let expected: Vec<_> = found.into_iter().chain(tail).collect();
            assert_eq!(rendered, expected);
        },
    );
}

#[test]
fn the_environment_gets_the_roots_bin_in_front_of_its_last_path() {
    check!().with_type::<Vec<Option<bool>>>().for_each(|paths| {
        let script = ScriptPath::new("/repo".into(), None);
        let named = |value: &Option<bool>| match value {
            Some(first) => {
                ("PATH".to_owned(), format!("/p{}", u8::from(*first)))
            }
            None => ("OTHER".to_owned(), "x".to_owned()),
        };
        let env: Vec<_> = paths.iter().map(named).collect();
        let last = env.iter().rev().find(|(name, _)| name == "PATH");
        let extended = script.extend_environment(env.clone());
        let (prefix, rest) = extended.split_at(env.len());
        assert_eq!(prefix, env);
        let wanted = last.map_or_else(
            || "/repo/node_modules/.bin".to_owned(),
            |(_, value)| format!("/repo/node_modules/.bin:{value}"),
        );
        let found = rest.first().map(|(name, value)| (name.as_str(), value));
        assert_eq!(found, Some(("PATH", &wanted)));
    });
}
