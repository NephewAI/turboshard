//! This module holds the properties of reading a path file, checked against a
//! port of the runner's reader.

mod path_file_parsing;

use bolero::check;

use self::path_file_parsing::parse_directories;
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
        assert_eq!(directories, parse_directories(text.as_ref()));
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
        assert_eq!(directories, parse_directories(&names.join("\n")));
    });
}
