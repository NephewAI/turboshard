//! The static checks reject exactly the bad cases.

use bolero::check;

use super::support::{SetupDefect, TestRepo};
use crate::{CheckError, SetupPlan, SetupRecipe};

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

#[test]
fn a_secret_read_suggests_passing_it_through_env() {
    check!()
        .with_generator(3_usize..6)
        .exhaustive()
        .for_each(|index| {
            let defect = SetupDefect::ALL
                .get(*index)
                .copied()
                .unwrap_or(SetupDefect::Secrets);
            let repo = TestRepo::new()?;
            let errors = SetupPlan::check_setups(
                defect.write_setup_recipes(&repo)?,
                &repo.work_dir(),
            )
            .err();
            let first = errors.and_then(|e| {
                e.0.first().and_then(CheckError::suggested_change)
            });
            assert!(first.is_some_and(|s| s.clone().contains("env")));
            Ok::<_, std::io::Error>(())
        });
}
