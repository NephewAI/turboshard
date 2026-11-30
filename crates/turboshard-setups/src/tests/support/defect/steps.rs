//! The step YAML of the setup a defect makes bad.

use super::SetupDefect;

impl SetupDefect {
    /// The script of a `run` step that has this defect, if it is one.
    fn render_run_script(self) -> Option<&'static str> {
        match self {
            Self::BadSyntax => Some("echo ${{ 1 + }}"),
            Self::Unclosed => Some("echo ${{ github.sha"),
            Self::Secrets => Some("echo ${{ secrets.TOKEN }}"),
            Self::Vars => Some("echo ${{ vars.X }}"),
            Self::Needs => Some("echo ${{ needs.a.outputs.b }}"),
            Self::ActionInputs => Some("echo ${{ inputs.x }}"),
            Self::UnknownRead => Some("echo ${{ steps.ghost.outputs.x }}"),
            Self::UnknownAfter
            | Self::SetupCycle
            | Self::DuplicateCapability => Some("true"),
            _ => None,
        }
    }

    /// The action a `uses` step that has this defect names, if it is one.
    fn to_action_step(self) -> Option<&'static str> {
        match self {
            Self::MissingAction => Some("$/.github/actions/nope"),
            Self::DockerAction => Some("$/.github/actions/dockerized"),
            Self::BadRuntime => Some("$/.github/actions/python"),
            Self::OldNode => Some("$/.github/actions/old"),
            Self::UnpinnedRemote => Some("actions/cache@v4"),
            Self::DockerImage => Some("docker://alpine:3"),
            _ => None,
        }
    }

    /// The step YAML of a defect that is neither a script nor an action.
    fn render_unusual_step_yaml(self) -> Option<&'static str> {
        match self {
            Self::DuplicateId => {
                Some("- id: good1\n  shell: bash\n  run: true\n")
            }
            Self::Foreign => Some("- wait:\n    - good1\n"),
            Self::EnvExpression => Some(concat!(
                "- shell: bash\n  run: true\n",
                "  env: ${{ fromJSON('{}') }}\n"
            )),
            Self::SecretCondition => {
                Some("- if: secrets.TOKEN\n  shell: bash\n  run: true\n")
            }
            Self::Several => Some(concat!(
                "- shell: bash\n  run: echo ${{ secrets.A }}\n",
                "- shell: bash\n  run: echo ${{ vars.B }}\n"
            )),
            _ => None,
        }
    }

    /// The step YAML of the setup `bad`.
    pub(super) fn to_step_yaml(self) -> String {
        if let Some(script) = self.render_run_script() {
            return format!("- shell: bash\n  run: {script}\n");
        }
        if let Some(action) = self.to_action_step() {
            return format!("- uses: {action}\n");
        }
        if let Some(text) = self.render_unusual_step_yaml() {
            return text.to_owned();
        }
        format!(
            concat!(
                "- id: s1\n  shell: bash\n",
                "  if: success() && matrix.name != 'x'\n",
                "  run: echo ${{{{ github.sha }}}} ${{{{ env.X }}}} ",
                "${{{{ steps.good1.outputs.x }}}}\n",
                "- uses: $/.github/actions/good\n",
                "- uses: $/.github/actions/good\n",
                "- uses: actions/cache@{}\n"
            ),
            "a".repeat(40)
        )
    }
}
