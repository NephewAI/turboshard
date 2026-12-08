//! This module checks that the setups a pool provides are never resolved, even
//! when a needed setup waits on one.

use std::collections::BTreeSet;
use std::io;

use bolero::check;
use turboshard_plan::CapName;

use super::helpers::scratch_repository::TestRepo;
use crate::{SetupPlan, SetupRecipe};

#[test]
fn a_provided_setup_is_left_out_even_when_a_needed_setup_waits_for_it() {
    check!()
        .with_generator(0_u8..2)
        .exhaustive()
        .for_each(|pick| {
            let repo = TestRepo::new()?;
            let db = SetupRecipe::from_steps_yaml("db", "- run: \"true\"\n");
            let app = SetupRecipe::from_steps_yaml("app", "- run: \"true\"\n")
                .with_waits_after(&["db"]);
            let plan = SetupPlan::check_setups(vec![db, app], &repo.work_dir())
                .map_err(io::Error::other)?;
            let needs = BTreeSet::from([CapName::from("app")]);
            let db_name = BTreeSet::from([CapName::from("db")]);
            let (provided, expected) = match pick {
                1 => (db_name, BTreeSet::from([CapName::from("app")])),
                _ => (
                    BTreeSet::new(),
                    BTreeSet::from([CapName::from("app"), CapName::from("db")]),
                ),
            };
            assert_eq!(plan.resolve_needed_setups(&needs, &provided), expected);
            Ok::<(), io::Error>(())
        });
}
