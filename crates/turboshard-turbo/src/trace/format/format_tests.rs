//! Property tests for the stored trace format.

use bolero::check;

use super::*;

#[test]
fn a_trace_decodes_to_the_trace_that_was_encoded() {
    check!().with_type::<Trace>().for_each(|trace| {
        let text = trace.encode_trace().unwrap();
        assert_eq!(&Trace::decode_trace(&text).unwrap(), trace);
    });
}

#[test]
fn an_unknown_format_version_is_refused() {
    check!().with_type::<Trace>().for_each(|trace| {
        let text = trace.encode_trace().unwrap();
        let future = text.replacen(r#""version":"1""#, r#""version":"2""#, 1);
        assert!(Trace::decode_trace(&future).is_err());
    });
}

#[test]
fn a_path_interned_twice_has_one_index_and_reads_back() {
    check!().with_type::<Vec<String>>().for_each(|paths| {
        let mut table = PathTable::default();
        let indexes: Vec<_> = paths.iter().map(|path| table.intern_path(path)).collect();
        let again: Vec<_> = paths.iter().map(|path| table.intern_path(path)).collect();
        assert_eq!(indexes, again);
        let held = table.into_paths();
        let trace_paths = indexes.iter().map(|index| {
            let at = usize::try_from(index.0).unwrap();
            held[at].clone()
        });
        assert!(trace_paths.eq(paths.iter().cloned()));
    });
}

#[test]
fn an_index_past_the_table_finds_no_path() {
    check!().with_type::<(Trace, PathIndex)>().for_each(|(trace, index)| {
        let inside = usize::try_from(index.0).is_ok_and(|at| at < trace.paths.len());
        assert_eq!(trace.find_path(*index).is_some(), inside);
    });
}

#[test]
fn the_accessors_list_exactly_the_entries_whose_paths_the_table_holds() {
    check!().with_type::<Trace>().for_each(|trace| {
        let held = |index: &PathIndex| trace.find_path(*index).is_some();
        assert_eq!(
            trace.read_files().count(),
            trace.reads.iter().filter(|read| held(&read.0)).count()
        );
        assert_eq!(
            trace.absent_paths().count(),
            trace.absent.iter().filter(|index| held(index)).count()
        );
        assert_eq!(
            trace.executed_programs().count(),
            trace.executables.iter().filter(|index| held(index)).count()
        );
        assert_eq!(
            trace.outside_paths().count(),
            trace.outside.iter().filter(|index| held(index)).count()
        );
        assert_eq!(
            trace.listed_directories().count(),
            trace.listings.iter().filter(|list| held(&list.0)).count()
        );
    });
}
