//! Property tests for the gates that hold setups back.

use bolero::check;

use super::*;

#[test]
fn a_gate_opens_after_every_task_ends_well_and_closes_on_the_first_failure() {
    check!()
        .with_type::<(BTreeSet<TaskKey>, Vec<(TaskKey, bool)>)>()
        .for_each(|(tasks, ends)| {
            let mut state = HoldState::from_tasks(tasks);
            let mut waiting = tasks.clone();
            let mut closed = false;
            for (task, succeeded) in ends {
                state.note_end(task, TaskEnd::from(*succeeded));
                let held = waiting.remove(task);
                closed |= held && !*succeeded && !tasks.is_empty();
            }
            let want = if closed {
                HoldState::Closed
            } else if waiting.is_empty() {
                HoldState::Open
            } else {
                HoldState::Waiting(waiting)
            };
            assert_eq!(state, want);
        });
}

#[test]
fn closing_the_waiting_gates_leaves_the_open_ones_open() {
    check!().with_type::<BTreeSet<TaskKey>>().for_each(|tasks| {
        let mut state = HoldState::from_tasks(tasks);
        let waiting = state.close_if_waiting();
        assert_eq!(waiting, !tasks.is_empty());
        let want = if tasks.is_empty() {
            HoldState::Open
        } else {
            HoldState::Closed
        };
        assert_eq!(state, want);
    });
}
