//! The static checks reject exactly the bad cases.

use bolero::check;

use super::support::{Defect, Repo};
use crate::{CheckError, SetupPlan};

#[test]
fn the_checks_reject_exactly_the_defects_and_name_the_setup() {
    check!()
        .with_generator(0..Defect::ALL.len())
        .exhaustive()
        .for_each(|index| {
            let defect =
                Defect::ALL.get(*index).copied().unwrap_or(Defect::Valid);
            defect.verify()
        });
}

#[test]
fn a_secret_read_suggests_passing_it_through_env() {
    check!()
        .with_generator(3_usize..6)
        .exhaustive()
        .for_each(|index| {
            let defect =
                Defect::ALL.get(*index).copied().unwrap_or(Defect::Secrets);
            let repo = Repo::new()?;
            let errors =
                SetupPlan::check_setups(defect.setups(&repo)?, &repo.work())
                    .err();
            let first = errors
                .and_then(|e| e.0.first().and_then(CheckError::suggestion));
            assert!(first.is_some_and(|s| s.clone().contains("env")));
            Ok::<_, std::io::Error>(())
        });
}
