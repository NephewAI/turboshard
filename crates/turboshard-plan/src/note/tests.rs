//! Properties of notes.

use bolero::check;

use super::*;

#[test]
fn a_note_says_which_group_and_pool_it_is_about() {
    check!().with_type::<PlanNote>().for_each(|note| {
        let text = note.to_string();
        match note {
            PlanNote::MatrixFull {
                group,
                wanted,
                planned,
            } => {
                assert!(text.contains(&format!("`{group}`")));
                assert!(text.contains(&wanted.0.to_string()));
                assert!(text.contains(&planned.0.to_string()));
            }
            PlanNote::Queued { pool, group } => {
                assert!(text.contains(&format!("`{group}`")));
                assert!(text.contains(&format!("`{pool}`")));
            }
        }
    });
}

#[test]
fn a_note_serializes_with_its_kind() {
    check!().with_type::<PlanNote>().for_each(|note| {
        let json = serde_json::to_value(note).unwrap_or_default();
        let kind = json.get("note").and_then(serde_json::Value::as_str);
        let known =
            kind.is_some_and(|kind| kind == "matrix-full" || kind == "queued");
        assert!(known);
    });
}
