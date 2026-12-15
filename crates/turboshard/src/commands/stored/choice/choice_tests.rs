//! The properties of the plan store choice.

use bolero::check;
use turboshard_plan::PlanStore;

use super::{AvailableStores, NoPlanStore};

#[test]
fn the_choice_prefers_turbo_and_never_picks_an_unavailable_store() {
    check!()
        .with_type::<AvailableStores>()
        .exhaustive()
        .for_each(|available| {
            let picked = available.pick_plan_store();
            match (available.turbo, available.actions) {
                (true, _) => assert_eq!(picked, Ok(PlanStore::Turbo)),
                (false, true) => assert_eq!(picked, Ok(PlanStore::Actions)),
                (false, false) => assert_eq!(picked, Err(NoPlanStore)),
            }
        });
}
