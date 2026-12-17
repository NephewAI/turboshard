//! A batch whose members have all settled: its command runs once and each
//! connected member's stand-in gets its answer.

use std::path::Path;

use super::forming::{BatchSeat, FormingGroup, SeatState};
use crate::batch::judge::{BatchJudge, BatchVerdict};
use crate::batch::report::select_report_reader;
use crate::batch::split::MemberDirs;
use crate::batch::tool::run_tool_command;
use crate::batch::{AloneTally, ScriptPath};

/// A batch whose members have all settled, ready to run.
pub(super) struct BatchRun {
    /// The members and their definition.
    pub(super) group: FormingGroup,
    /// The repository root and the executable directories of the command.
    pub(super) script_path: ScriptPath,
    /// The environment that the command starts with.
    pub(super) base_env: Vec<(String, String)>,
}

impl BatchRun {
    /// Runs the batch's command and answers every connected member.
    pub(super) async fn run_and_answer(self) {
        let FormingGroup { definition, seats } = self.group;
        let connected = ConnectedSeats(
            seats
                .into_iter()
                .filter(|seat| seat.state == SeatState::Connected)
                .collect(),
        );
        if connected.0.is_empty() {
            return;
        }
        let root = self.script_path.root();
        let members = connected.to_member_dirs(root);
        let text = definition.run.fill_dirs(&members.list_dirs());
        let own = connected.0.iter().take(1).flat_map(|seat| seat.env.clone());
        let env = self.base_env.into_iter().chain(own).collect();
        let env = self.script_path.extend_environment(env);
        let ran = run_tool_command(&text, root, env).await;
        let reader = select_report_reader(definition.format);
        let judge = BatchJudge::new(&members, definition.fail_on, reader);
        let verdict = judge.judge_run(ran);
        verdict.find_reason().into_iter().for_each(|reason| {
            let tasks = connected.0.iter().map(|seat| &seat.task);
            tasks.collect::<AloneTally>().log_reason(reason);
        });
        connected.answer_all(&verdict);
    }
}

/// The seats of a batch whose stand-ins wait for its answer.
struct ConnectedSeats(Vec<BatchSeat>);

impl ConnectedSeats {
    /// Gives the directory of each seat's member under `root`.
    fn to_member_dirs(&self, root: &Path) -> MemberDirs {
        let dirs = self.0.iter();
        let dirs = dirs.map(|seat| (seat.task.clone(), seat.dir.clone()));
        MemberDirs::new(root.to_string_lossy().into_owned(), dirs.collect())
    }

    /// Answers every stand-in with its member's share of `verdict`.
    fn answer_all(&self, verdict: &BatchVerdict) {
        let answer = |seat: &BatchSeat| {
            let outcome = verdict.find_outcome(&seat.task);
            seat.folder
                .iter()
                .try_for_each(|folder| folder.answer_with(outcome))
        };
        self.0
            .iter()
            .map(answer)
            .filter_map(Result::err)
            .for_each(|error| tracing::warn!(%error, "a member got no answer"));
    }
}
