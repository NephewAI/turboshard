//! The in-memory head view.

use super::*;

#[test]
fn the_memory_view_lists_names_like_the_index_does() {
    let head = MemoryHead::default()
        .with_file("a.txt", "x")
        .with_file("src/b.ts", "y")
        .with_file("src/deep/c.ts", "z");
    assert_eq!(head.list_names("src").unwrap().len(), 2);
    assert_eq!(head.list_names("").unwrap().len(), 2);
    assert_eq!(head.list_names("nope"), None);
    assert_eq!(head.read_text("a.txt"), Some("x".to_owned()));
    assert_eq!(head.read_text("nope"), None);
    assert_eq!(head.find_blob("nope"), None);
}
