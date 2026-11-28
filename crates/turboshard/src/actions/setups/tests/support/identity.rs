//! A step reading the run's identity from the `github` context.

use std::io;

use super::pick::Pick;
use super::repo::Repo;
use super::scene::Scene;
use crate::actions::setups::Setup;
use crate::environment::{
    Actor, BaseRef, JobId, RepoOwner, RunContext, RunNumber, Secret,
    WorkflowName,
};
use crate::readiness::Readiness;

/// A step that prints the members it reads from the `github` context.
const STEP: &str = concat!(
    "- shell: bash\n  env:\n",
    "    OWNER: ${{ github.repository_owner }}\n",
    "    ACTOR: ${{ github.actor }}\n",
    "    TRIGGER: ${{ github.triggering_actor }}\n",
    "    JOB: ${{ github.job }}\n",
    "    WORKFLOW: ${{ github.workflow }}\n",
    "    BASE: ${{ github.base_ref }}\n",
    "    TOKEN: ${{ github.token }}\n",
    "    NUMBER: ${{ github.run_number }}\n",
    "    ACTION: ${{ github.action }}\n",
    "  run: |\n",
    "    for name in OWNER ACTOR TRIGGER JOB WORKFLOW BASE TOKEN NUMBER ",
    "ACTION\n",
    "    do echo \"IDENT $name=${!name}\"; done\n"
);

/// The run's identity: made of letters and digits so one line holds each.
pub(in super::super) struct Identity {
    /// Owner, actor, triggering actor, job, workflow, base ref and token.
    words: [String; 7],
    /// The run's number.
    number: u64,
    /// Whether the run step had a `github-token`.
    token: bool,
}

impl Identity {
    /// An identity from any texts, keeping their letters and digits.
    pub(in super::super) fn new(
        words: &[String; 7],
        number: u64,
        token: bool,
    ) -> Self {
        let plain = |word: &String| {
            let kept = word.chars().filter(char::is_ascii_alphanumeric);
            format!("w{}", kept.collect::<String>())
        };
        Self {
            words: words.each_ref().map(plain),
            number,
            token,
        }
    }

    /// Sets the identity these words and number describe.
    fn set(&self, run: &mut RunContext) {
        let [owner, actor, trigger, job, workflow, base, _] = &self.words;
        run.repository_owner = Some(RepoOwner::from(owner.as_str()));
        run.actor = Some(Actor::from(actor.as_str()));
        run.triggering_actor = Some(Actor::from(trigger.as_str()));
        run.job = Some(JobId::from(job.as_str()));
        run.workflow = Some(WorkflowName::from(workflow.as_str()));
        run.base_ref = Some(BaseRef::from(base.as_str()));
        run.run_number = Some(RunNumber(self.number));
    }

    /// Runs a step that prints the context's identity members.
    pub(in super::super) async fn run_it(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        let mut scene = Scene::of(&repo).with_run(|run| self.set(run));
        let [.., token] = &self.words;
        if self.token {
            scene = scene.with_token(Secret::from(token.clone()));
        }
        let running = repo.start_with(
            vec![Setup::steps("i", STEP)],
            &["i"],
            scene.contexts()?,
        )?;
        running
            .wait(&Pick::caps(&["i"]))
            .await
            .map_err(io::Error::other)?;
        self.verify(&repo.printed());
        Ok(())
    }

    /// Checks each printed member, and that the token was masked first.
    fn verify(&self, printed: &str) {
        let [owner, actor, trigger, job, workflow, base, token] = &self.words;
        let shown = if self.token { token.as_str() } else { "" };
        let lines: Vec<&str> = printed.lines().collect();
        let want = [
            format!("IDENT OWNER={owner}"),
            format!("IDENT ACTOR={actor}"),
            format!("IDENT TRIGGER={trigger}"),
            format!("IDENT JOB={job}"),
            format!("IDENT WORKFLOW={workflow}"),
            format!("IDENT BASE={base}"),
            format!("IDENT TOKEN={shown}"),
            format!("IDENT NUMBER={}", self.number),
            "IDENT ACTION=".to_owned(),
        ];
        for line in &want {
            assert!(lines.contains(&line.as_str()), "{line}");
        }
        let mask = lines.iter().position(|l| {
            l.strip_prefix("::add-mask::").is_some_and(|t| t == token)
        });
        let echoed = lines.iter().position(|l| l.starts_with("IDENT TOKEN="));
        assert_eq!(mask.is_some(), self.token);
        if let (Some(mask), Some(echoed)) = (mask, echoed) {
            assert!(mask < echoed);
        }
    }
}
