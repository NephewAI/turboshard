//! This module checks the metadata file of an action, valid or not.

use bolero::check;

use super::helpers::scratch_repository::ActionMetadata;

#[test]
fn an_actions_metadata_is_unreadable_invalid_or_read() {
    check!()
        .with_type::<(Vec<u8>, bool)>()
        .for_each(|(bytes, yaml)| {
            ActionMetadata(bytes).check_action_directory(*yaml)
        });
}
