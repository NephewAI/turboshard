//! This module holds a step that reads the identity of the run from the
//! `github` context.

use std::io;

use super::capability_picks::pick_caps;
use super::scene_builder::SceneBuilder;
use super::test_repo::TestRepo;
use crate::SetupRecipe;
use crate::{RunContext, RunNumber};
use secrecy::SecretString;

/// A step that prints the members that it reads from the `github` context.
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

/// The identity of the run, made of letters and digits so that one line holds
/// each member.
pub(in super::super) struct IdentityCase {
    /// The owner, actor, triggering actor, job, workflow, base ref and token.
    words: [String; 7],
    /// The number of the run.
    number: u64,
    /// Whether the run step had a `github-token`.
    token: bool,
}

impl IdentityCase {
    /// Creates an identity from any texts, keeping their letters and digits.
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

    /// Sets the identity that these words and this number describe.
    fn set_identity_on_run(&self, run: &mut RunContext) {
        let [owner, actor, trigger, job, workflow, base, _] = &self.words;
        run.repository_owner = Some(String::from(owner.as_str()));
        run.actor = Some(String::from(actor.as_str()));
        run.triggering_actor = Some(String::from(trigger.as_str()));
        run.job = Some(String::from(job.as_str()));
        run.workflow = Some(String::from(workflow.as_str()));
        run.base_ref = Some(String::from(base.as_str()));
        run.run_number = Some(RunNumber(self.number));
    }

    /// Runs a step that prints the identity members of the context.
    pub(in super::super) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        let mut scene = SceneBuilder::from_repo(&repo)
            .with_run(|run| self.set_identity_on_run(run));
        let [.., token] = &self.words;
        if self.token {
            scene = scene.with_token(SecretString::from(token.clone()));
        }
        let running = repo.start_setups_with(
            vec![SetupRecipe::from_steps_yaml("i", STEP)],
            &["i"],
            scene.build_contexts()?,
        )?;
        running
            .wait_for(&pick_caps(&["i"]))
            .await
            .map_err(io::Error::other)?;
        self.verify_printed_members(&repo.printed_output());
        Ok(())
    }

    /// Checks each printed member and that the token was masked first.
    fn verify_printed_members(&self, printed: &str) {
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
