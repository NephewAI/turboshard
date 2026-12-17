//! Property tests for the stored trace format.

use bolero::check;

use super::*;

#[test]
fn an_index_past_the_table_finds_no_path() {
    check!()
        .with_type::<(Trace, PathIndex)>()
        .for_each(|(trace, index)| {
            let inside =
                index.to_position().is_some_and(|at| at < trace.paths.len());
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
