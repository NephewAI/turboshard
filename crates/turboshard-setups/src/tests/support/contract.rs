//! The contract fixture actions, run end to end.

use std::collections::BTreeSet;
use std::io;

use super::pick::Pick;
use super::repo::Repo;
use super::scene::Scene;
use super::tree::Tree;
use crate::SecretValue;
use crate::{PostResult, SetupRecipe, ShardStatus};

/// The job token the run step was given.
const TOKEN: &str = "contract-token";

/// The contract fixture actions with one `who`.
pub(in super::super) struct Contract {
    /// The input written into every effect.
    who: String,
}

impl Contract {
    /// A contract run for number `n`.
    pub(in super::super) fn new(n: u8) -> Self {
        Self {
            who: format!("who{n}"),
        }
    }

    /// The setups: both actions, and a report that reads what they left.
    fn setups(&self) -> io::Result<Vec<SetupRecipe>> {
        let who = [("who", self.who.as_str())];
        let report = concat!(
            "- shell: bash\n  run: |\n",
            "    echo \"CONTRACT output.composite=",
            "${{ steps.composite.outputs.result }}\"\n",
            "    echo \"CONTRACT output.js=${{ steps.js.outputs.result }}\"\n",
            "    echo \"CONTRACT path.composite=$(contract-composite)\"\n",
            "    echo \"CONTRACT path.js=$(contract-js)\"\n",
            "    echo \"CONTRACT env.composite=$CONTRACT_COMPOSITE_ENV\"\n",
            "    echo \"CONTRACT env.js=$CONTRACT_JS_ENV\"\n",
            "    echo \"CONTRACT token=${{ github.token }}\"\n"
        );
        Ok(vec![
            SetupRecipe::action(
                "composite",
                ".github/actions/contract/composite",
                &who,
            )?,
            SetupRecipe::action("js", ".github/actions/contract/js", &who)?,
            SetupRecipe::steps("report", report),
        ])
    }

    /// The `CONTRACT` lines of some output.
    fn lines(text: &str) -> BTreeSet<String> {
        let marked = text.lines().filter(|l| l.starts_with("CONTRACT "));
        marked.map(str::to_owned).collect()
    }

    /// What the main steps print, as the runner documents.
    fn main_lines(&self) -> BTreeSet<String> {
        let who = &self.who;
        [
            format!("CONTRACT main.composite who={who}"),
            format!("CONTRACT main.js who={who}"),
            "CONTRACT action.js id=js".to_owned(),
            format!("CONTRACT token={TOKEN}"),
            format!("CONTRACT output.composite={who}-composite"),
            format!("CONTRACT output.js={who}-js"),
            "CONTRACT path.composite=composite-tool".to_owned(),
            "CONTRACT path.js=js-tool".to_owned(),
            format!("CONTRACT env.composite={who}"),
            format!("CONTRACT env.js={who}"),
        ]
        .into()
    }

    /// What the post steps print.
    fn post_lines(&self) -> BTreeSet<String> {
        let who = &self.who;
        [
            format!("CONTRACT post.composite env={who}"),
            format!("CONTRACT post.js state={who} env={who} path=true"),
        ]
        .into()
    }

    /// Runs the setups and checks every effect, then the post steps.
    pub(in super::super) async fn run(&self) -> io::Result<()> {
        let repo = Repo::new()?;
        Tree::copy_actions(&repo, "contract")?;
        let scene =
            Scene::of(&repo).with_token(SecretValue::from(TOKEN.to_owned()));
        let running =
            repo.start_with(self.setups()?, &["report"], scene.contexts()?)?;
        let needs = Pick::caps(&["composite", "js", "report"]);
        let exports =
            running.wait_for(&needs).await.map_err(io::Error::other)?;
        let main = Self::lines(&repo.printed());
        assert_eq!(main, self.main_lines());
        assert_eq!(
            Pick::env_of(&exports, "CONTRACT_COMPOSITE_ENV"),
            Some(self.who.clone())
        );
        assert_eq!(
            Pick::env_of(&exports, "CONTRACT_JS_ENV"),
            Some(self.who.clone())
        );
        assert_eq!(exports.path.len(), 2);
        let outcomes = running.finish_posts(ShardStatus::Success).await;
        assert!(outcomes.iter().all(|o| o.result == PostResult::Succeeded));
        let all = Self::lines(&repo.printed());
        assert_eq!(
            all.difference(&main).cloned().collect::<BTreeSet<_>>(),
            self.post_lines()
        );
        Ok(())
    }
}
