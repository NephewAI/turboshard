//! Property tests for the program tally.

use bolero::check;

use super::*;

#[test]
fn processes_that_announce_equal_the_programs_that_started_plus_one() {
    check!().with_type::<(u8, u8, u8)>().for_each(
        |(started, failed, announced)| {
            let kinds =
                std::iter::repeat_n(ShimKind::Exec, usize::from(*started))
                    .chain(std::iter::repeat_n(
                        ShimKind::ExecFailed,
                        usize::from(*failed),
                    ))
                    .chain(std::iter::repeat_n(
                        ShimKind::Announce,
                        usize::from(*announced),
                    ));
            let tally = kinds.fold(ProgramTally::default(), |tally, kind| {
                tally.count_line(&ShimLine {
                    kind,
                    path: String::new(),
                })
            });
            let needed = usize::from(*started)
                .saturating_sub(usize::from(*failed))
                .saturating_add(1);
            assert_eq!(
                tally.count_silent(),
                needed.saturating_sub(usize::from(*announced))
            );
        },
    );
}
