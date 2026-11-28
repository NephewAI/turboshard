//! Properties of the actions a config names.

mod support;

use bolero::check;

use self::support::commit;
use super::{ActionRef, Target};
use crate::actions::setups::ActionRefError;

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
enum CaseError {
    /// A text that is no action.
    #[error(transparent)]
    Action(#[from] ActionRefError),
    /// JSON in or out.
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[test]
fn a_remote_action_reads_back_as_written_through_text_json_and_its_target() {
    check!()
        .with_type::<(u8, u8, Option<u8>, [u8; 20])>()
        .for_each(|(owner, repo, dir, sha)| {
            let path = dir.map(|dir| format!("/d{dir}/x")).unwrap_or_default();
            let text = format!("o{owner}/r{repo}{path}@{}", commit(sha));
            let action = text.parse::<ActionRef>()?;
            assert_eq!(action.to_string(), text);
            let json = serde_json::to_string(&action)?;
            assert_eq!(serde_json::from_str::<ActionRef>(&json)?, action);
            assert_eq!(Target::from(&action), text.parse::<Target>()?);
            Ok::<(), CaseError>(())
        });
}

#[test]
fn a_local_action_reads_back_as_written_and_a_tag_is_not_a_pin() {
    check!().with_type::<(u8, u8)>().for_each(|(dir, tag)| {
        let text = format!("$/.github/actions/a{dir}");
        let action = text.parse::<ActionRef>()?;
        assert_eq!(action.to_string(), text);
        let json = serde_json::to_string(&action)?;
        assert_eq!(serde_json::from_str::<ActionRef>(&json)?, action);
        assert_eq!(Target::from(&action), text.parse::<Target>()?);
        assert!(format!("o/r@v{tag}").parse::<ActionRef>().is_err());
        Ok::<(), CaseError>(())
    });
}
