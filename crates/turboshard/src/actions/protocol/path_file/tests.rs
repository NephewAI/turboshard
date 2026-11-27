//! Properties of reading a path file against a port of the runner's.

mod support;

use bolero::check;

use self::support::PathRunner;
use super::PathFile;
use crate::actions::protocol::text::Message;

#[test]
fn the_path_reader_agrees_with_a_port_of_read_all_lines_and_prepend() {
    check!().with_type::<Message>().for_each(|text| {
        let ours = PathFile::from(text.as_ref());
        let directories: Vec<String> = ours
            .directories()
            .iter()
            .map(|d| d.to_string_lossy().into_owned())
            .collect();
        assert_eq!(directories, PathRunner::directories(text.as_ref()));
    });
}
