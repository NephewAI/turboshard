//! Property tests for notes.

use bolero::check;

use super::*;

#[test]
fn a_note_says_which_group_and_pool_it_is_about() {
    check!().with_type::<PlanNote>().for_each(|note| {
        let text = note.to_string();
        match note {
            PlanNote::MatrixFull { group, .. } => {
                assert!(text.contains(&format!("`{group}`")));
            }
            PlanNote::Queued { pool, group } => {
                assert!(text.contains(&format!("`{group}`")));
                assert!(text.contains(&format!("`{pool}`")));
            }
            PlanNote::OfflineSkipped { pool } => {
                assert!(text.contains(&format!("`{pool}`")));
                assert!(text.contains("no runner online"));
            }
            PlanNote::OfflineQueued { group, pools } => {
                assert!(text.contains(&format!("`{group}`")));
                for pool in pools {
                    assert!(text.contains(&format!("`{pool}`")));
                }
            }
        }
    });
}
