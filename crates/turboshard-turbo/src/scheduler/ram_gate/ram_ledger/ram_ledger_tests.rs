//! Properties of the account of a runner's memory.

use bolero::{TypeGenerator, check};
use bolero_generator::produce;

use turboshard_plan::{RunnerRam, TaskRam};

use super::*;

/// What happens to a runner's tasks.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum RunnerEvent {
    /// A task becomes ready with this priority.
    Ready(i8),
    /// The engine asks for a task while it has this many free slots.
    Ask(#[generator(produce::<u8>().with().bounds(0..4))] u8),
    /// A slot takes the first task that waits for one.
    Start,
    /// The first task that holds memory finishes.
    Finish,
}

/// Names the task at `at`; every other one is a `build`.
fn name_task(at: usize) -> TaskKey {
    let task = if at.is_multiple_of(2) {
        "build"
    } else {
        "test"
    };
    format!("p{at}#{task}").parse().unwrap()
}

/// A ready task that a property follows.
struct WatchedTask {
    /// The task's priority, lowest first.
    priority: f64,
    /// Resolves when the task may start.
    wait: oneshot::Receiver<()>,
}

/// A runner's ledger and the tasks that became ready.
struct LedgerRun {
    /// The ledger.
    ledger: RamLedger,
    /// Every task that became ready, in order.
    waits: Vec<WatchedTask>,
}

impl LedgerRun {
    /// Applies `events` to the ledger of a runner with `room` gigabytes.
    fn apply_events(events: &[RunnerEvent], needs: &TaskRam, room: u8) -> Self {
        let mut run = Self {
            ledger: RamLedger::new(RamAccount::new(
                needs.clone(),
                RunnerRam(room.into()),
            )),
            waits: Vec::new(),
        };
        for event in events {
            run.apply_event(*event);
            let taken = run.ledger.account.taken.values().map(|taken| taken.0);
            let alone = run.ledger.account.taken.len() <= 1;
            assert!(alone || taken.sum::<u32>() <= room.into());
        }
        run
    }

    /// Applies one event.
    fn apply_event(&mut self, event: RunnerEvent) {
        match event {
            RunnerEvent::Ready(priority) => self.hold_next(priority.into()),
            RunnerEvent::Ask(free) => {
                let idle = self.ledger.count_idle(free.into());
                self.ledger.open_next(idle);
            }
            RunnerEvent::Start => {
                if let Some(task) = self.ledger.unstarted.first().cloned() {
                    self.ledger.note_started(&task);
                }
            }
            RunnerEvent::Finish => {
                if let Some(task) =
                    self.ledger.account.taken.keys().next().cloned()
                {
                    self.ledger.note_finished(&task);
                }
            }
        }
    }

    /// Makes the next task wait with this priority.
    fn hold_next(&mut self, priority: f64) {
        let task = name_task(self.waits.len());
        let (open, wait) = oneshot::channel();
        self.waits.push(WatchedTask { priority, wait });
        self.ledger.held.push(HeldTask {
            task,
            priority,
            open,
        });
    }

    /// Takes the priorities of the tasks whose gates opened since the last
    /// call.
    fn take_opened(&mut self) -> Vec<f64> {
        let opened = self.waits.iter_mut();
        opened
            .filter_map(|task| {
                task.wait.try_recv().is_ok().then_some(task.priority)
            })
            .collect()
    }
}

#[test]
fn only_the_best_waiting_task_starts_once_it_fits_an_idle_slot() {
    check!()
        .with_type::<(Vec<RunnerEvent>, TaskRam, u8, bool)>()
        .for_each(|(events, needs, room, idle)| {
            let mut run = LedgerRun::apply_events(events, needs, *room);
            run.take_opened();
            let held = run.ledger.held.iter();
            let best = held
                .min_by(|a, b| a.priority.total_cmp(&b.priority))
                .filter(|held| {
                    *idle && run.ledger.account.has_room_for(&held.task)
                })
                .map(|held| held.priority);
            run.ledger.open_next(usize::from(*idle));
            assert_eq!(run.take_opened(), Vec::from_iter(best));
        });
}

#[test]
fn every_task_starts_once_the_ones_before_it_finish() {
    check!()
        .with_type::<(Vec<RunnerEvent>, TaskRam, u8)>()
        .for_each(|(events, needs, room)| {
            let mut run = LedgerRun::apply_events(events, needs, *room);
            for _ in events {
                run.apply_event(RunnerEvent::Finish);
                run.apply_event(RunnerEvent::Ask(1));
            }
            assert!(run.ledger.held.is_empty());
        });
}

#[test]
fn an_admitted_task_takes_a_free_slot_until_it_starts() {
    check!()
        .with_type::<(Vec<RunnerEvent>, TaskRam, u8, u8)>()
        .for_each(|(events, needs, room, free)| {
            let mut run = LedgerRun::apply_events(events, needs, *room);
            let free = usize::from(*free);
            let unstarted = run.ledger.unstarted.len();
            assert_eq!(
                run.ledger.count_idle(free),
                free.saturating_sub(unstarted)
            );
            (0..unstarted).for_each(|_| run.apply_event(RunnerEvent::Start));
            assert_eq!(run.ledger.count_idle(free), free);
        });
}
