//! This module checks that the static checks reject exactly the bad cases.

use bolero::check;

use super::helpers::scratch_repository::{SetupDefect, TestRepo};
use crate::{SetupPlan, SetupRecipe};

#[test]
fn the_checks_reject_exactly_the_defects_and_name_the_setup() {
    check!()
        .with_generator(0..SetupDefect::ALL.len())
        .exhaustive()
        .for_each(|index| {
            let defect = SetupDefect::ALL
                .get(*index)
                .copied()
                .unwrap_or(SetupDefect::Valid);
            defect.verify_defect_is_reported()
        });
}

#[test]
fn a_post_step_id_is_checked_like_a_step_id() {
    check!()
        .with_generator(0_usize..2)
        .exhaustive()
        .for_each(|index| {
            let repo = TestRepo::new()?;
            let post_id = ["x", "y"].get(*index).copied().unwrap_or("y");
            let post = format!("- id: {post_id}\n  run: \"true\"\n");
            let setup =
                SetupRecipe::from_steps_yaml("a", "- id: x\n  run: \"true\"\n")
                    .with_post_yaml(&post);
            let checked =
                SetupPlan::check_setups(vec![setup], &repo.work_dir());
            assert_eq!(checked.is_err(), *index == 0);
            Ok::<(), std::io::Error>(())
        });
}
