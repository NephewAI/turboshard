//! Properties of reading a path file against a port of the runner's.

mod support;

use bolero::check;

use self::support::PathRunner;
use super::PathFile;

#[test]
fn the_path_reader_agrees_with_a_port_of_read_all_lines_and_prepend() {
    check!().with_type::<String>().for_each(|text| {
        let ours = PathFile::from(text.as_ref());
        let directories: Vec<String> = ours
            .directory_paths()
            .iter()
            .map(|d| d.to_string_lossy().into_owned())
            .collect();
        assert_eq!(directories, PathRunner::parse_directories(text.as_ref()));
    });
}

#[test]
fn a_repeated_directory_moves_to_the_end() {
    check!().with_type::<Vec<u8>>().for_each(|picks| {
        let names: Vec<String> =
            picks.iter().map(|pick| format!("/d{}", pick % 3)).collect();
        let ours = PathFile::from(names.join("\n").as_str());
        let directories: Vec<String> = ours
            .directory_paths()
            .iter()
            .map(|d| d.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            directories,
            PathRunner::parse_directories(&names.join("\n"))
        );
    });
}
