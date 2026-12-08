//! This module runs the contract fixture actions end to end.

use std::collections::BTreeSet;
use std::io;

use crate::lib_tests::helpers::SceneBuilder;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::{
    pick_caps, pick_env_of,
};
use crate::lib_tests::helpers::repository::copy_actions::copy_actions;
use crate::{ConditionStatus, PostResult, SetupRecipe};
use secrecy::SecretString;

/// The job token that the run step was given.
const TOKEN: &str = "contract-token";

/// The contract fixture actions run with one `who` input.
pub(crate) struct ContractCase {
    /// The input that every effect writes.
    who: String,
}

impl ContractCase {
    /// Creates the contract run for number `n`.
    pub(crate) fn new(n: u8) -> Self {
        Self {
            who: format!("who{n}"),
        }
    }

    /// Builds the setups: both actions and a report that reads what they left.
    fn build_contract_setups(&self) -> io::Result<Vec<SetupRecipe>> {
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
            SetupRecipe::from_local_action(
                "composite",
                ".github/actions/contract/composite",
                &who,
            )?,
            SetupRecipe::from_local_action(
                "js",
                ".github/actions/contract/js",
                &who,
            )?,
            SetupRecipe::from_steps_yaml("report", report),
        ])
    }

    /// Parses the `CONTRACT` lines out of some output.
    fn parse_contract_lines(text: &str) -> BTreeSet<String> {
        let marked = text.lines().filter(|l| l.starts_with("CONTRACT "));
        marked.map(str::to_owned).collect()
    }

    /// Returns what the main steps print, as the runner documents it.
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

    /// Returns what the post steps print.
    fn post_lines(&self) -> BTreeSet<String> {
        let who = &self.who;
        [
            format!("CONTRACT post.composite env={who}"),
            format!("CONTRACT post.js state={who} env={who} path=true"),
        ]
        .into()
    }

    /// Runs the setups, checks every effect and then checks the post steps.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        copy_actions(&repo, "contract")?;
        let contexts = SceneBuilder::from_repo(&repo)
            .with_token(SecretString::from(TOKEN))
            .build_contexts()?;
        let setups = self.build_contract_setups()?;
        let running = repo.start_setups_with(setups, &["report"], contexts)?;
        let needs = pick_caps(&["composite", "js", "report"]);
        let exports =
            running.wait_for(&needs).await.map_err(io::Error::other)?;
        let main = Self::parse_contract_lines(&repo.printed_output());
        assert_eq!(main, self.main_lines());
        assert_eq!(
            ["CONTRACT_COMPOSITE_ENV", "CONTRACT_JS_ENV"]
                .map(|name| pick_env_of(&exports, name)),
            [Some(self.who.clone()), Some(self.who.clone())]
        );
        assert_eq!(exports.path.len(), 2);
        let outcomes = running.finish_posts(ConditionStatus::Success).await;
        assert!(outcomes.iter().all(|o| o.result == PostResult::Succeeded));
        let all = Self::parse_contract_lines(&repo.printed_output());
        assert_eq!(
            all.difference(&main).cloned().collect::<BTreeSet<_>>(),
            self.post_lines()
        );
        Ok(())
    }
}
