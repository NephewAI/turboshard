//! Property tests for the access log.

use bolero::check;

use super::*;

#[test]
fn recording_the_same_access_twice_changes_nothing_the_second_time() {
    check!()
        .with_type::<(PathClass, AccessKind, Probe)>()
        .for_each(|(class, kind, probe)| {
            let mut log = AccessLog::default();
            log.record_access(class.clone(), *kind, probe.clone());
            let once = log.clone();
            log.record_access(class.clone(), *kind, probe.clone());
            assert_eq!(log, once);
        });
}

#[test]
fn a_directory_has_all_its_names_once_it_is_listed_and_not_just_searched() {
    check!()
        .with_type::<(RepoPath, [bool; 3])>()
        .for_each(|(path, looks)| {
            let class = PathClass::Repository(path.clone());
            let all = ["a.txt".to_owned(), "sub".to_owned()];
            let mut log = AccessLog::default();
            for is_lookup in looks {
                let kind = if *is_lookup {
                    AccessKind::LookUp
                } else {
                    AccessKind::List
                };
                let lists = kind.is_listing() && log.wants_probe(&class, kind);
                let names = &all[..=usize::from(!is_lookup)];
                let probe = Probe::Directory(lists.then(|| names.to_vec()));
                log.record_access(class.clone(), kind, probe);
            }
            let only_searched = looks.iter().all(|is_lookup| *is_lookup);
            let wanted = &all[..=usize::from(!only_searched)];
            assert_eq!(log.listings.get(path).unwrap(), wanted);
            assert_eq!(log.searched.contains(path), only_searched);
        });
}

#[test]
fn a_dropped_path_leaves_no_trace() {
    check!()
        .with_type::<(AccessKind, Probe)>()
        .for_each(|(kind, probe)| {
            let mut log = AccessLog::default();
            log.record_access(PathClass::Dropped, *kind, probe.clone());
            assert_eq!(log, AccessLog::default());
        });
}

#[test]
fn a_write_records_only_the_written_path() {
    check!()
        .with_type::<(RepoPath, Probe)>()
        .for_each(|(path, probe)| {
            let mut log = AccessLog::default();
            let class = PathClass::Repository(path.clone());
            log.record_access(class, AccessKind::Write, probe.clone());
            let wanted = AccessLog {
                written: [path.0.clone()].into(),
                ..AccessLog::default()
            };
            assert_eq!(log, wanted);
        });
}

#[test]
fn an_access_that_wants_no_probe_records_the_same_without_one() {
    check!()
        .with_type::<(RepoPath, AccessKind, Probe)>()
        .for_each(|(path, kind, probe)| {
            let class = PathClass::Repository(path.clone());
            let mut unprobed = AccessLog::default();
            if !unprobed.wants_probe(&class, *kind) {
                let mut probed = unprobed.clone();
                probed.record_access(class.clone(), *kind, probe.clone());
                unprobed.record_access(class.clone(), *kind, Probe::Unknown);
                assert_eq!(probed, unprobed);
            }
        });
}

#[test]
fn a_repository_path_that_was_seen_needs_no_second_probe() {
    check!()
        .with_type::<(RepoPath, bool)>()
        .for_each(|(path, executes)| {
            let class = PathClass::Repository(path.clone());
            let kind = if *executes {
                AccessKind::Execute
            } else {
                AccessKind::Observe
            };
            let mut log = AccessLog::default();
            assert!(log.wants_probe(&class, kind));
            let stamp = FileStamp {
                size: 1,
                changed_seconds: 2,
                changed_nanos: 3,
            };
            log.record_access(class.clone(), kind, Probe::File(stamp));
            assert!(!log.wants_probe(&class, kind));
        });
}

#[test]
fn a_file_or_a_listing_outside_the_repository_counts_and_nothing_else_does() {
    check!()
        .with_type::<(String, AccessKind, Probe)>()
        .for_each(|(path, kind, probe)| {
            let mut log = AccessLog::default();
            let class = PathClass::Outside(path.clone());
            log.record_access(class, *kind, probe.clone());
            let listed =
                matches!(probe, Probe::Directory(_)) && kind.is_listing();
            let read =
                matches!(probe, Probe::File(_)) && *kind != AccessKind::Write;
            let keep = |kept: bool| kept.then(|| path.clone()).into_iter();
            let wanted = AccessLog {
                outside: OutsideAccess {
                    read: keep(listed || read).collect(),
                    written: keep(*kind == AccessKind::Write).collect(),
                },
                ..AccessLog::default()
            };
            assert_eq!(log, wanted);
        });
}

#[test]
fn only_a_listing_of_a_repository_directory_records_its_names() {
    check!()
        .with_type::<(RepoPath, Vec<String>, AccessKind)>()
        .for_each(|(path, names, kind)| {
            let mut log = AccessLog::default();
            let class = PathClass::Repository(path.clone());
            log.record_access(
                class,
                *kind,
                Probe::Directory(Some(names.clone())),
            );
            let listed = log.listings.get(path) == Some(names);
            assert_eq!(listed, kind.is_listing());
        });
}

#[test]
fn unseen_calls_are_counted() {
    check!()
        .with_type::<(u8, u8)>()
        .for_each(|(first, second)| {
            let mut log = AccessLog::default();
            log.note_unseen(usize::from(*first));
            log.note_unseen(usize::from(*second));
            assert_eq!(
                log.unseen,
                usize::from(*first).saturating_add(usize::from(*second))
            );
        });
}
