//! The step YAML of the setup a defect makes bad.

use super::Defect;

impl Defect {
    /// The script of a `run` step that has this defect, if it is one.
    fn script(self) -> Option<&'static str> {
        match self {
            Self::BadSyntax => Some("echo ${{ 1 + }}"),
            Self::Unclosed => Some("echo ${{ github.sha"),
            Self::Secrets => Some("echo ${{ secrets.TOKEN }}"),
            Self::Vars => Some("echo ${{ vars.X }}"),
            Self::Needs => Some("echo ${{ needs.a.outputs.b }}"),
            Self::Inputs => Some("echo ${{ inputs.x }}"),
            Self::UnknownRead => Some("echo ${{ steps.ghost.outputs.x }}"),
            Self::UnknownAfter | Self::Cycle => Some("true"),
            _ => None,
        }
    }

    /// The action a `uses` step that has this defect names, if it is one.
    fn action(self) -> Option<&'static str> {
        match self {
            Self::MissingAction => Some("$/.github/actions/nope"),
            Self::DockerAction => Some("$/.github/actions/dockerized"),
            Self::BadRuntime => Some("$/.github/actions/python"),
            Self::UnpinnedRemote => Some("actions/cache@v4"),
            Self::DockerImage => Some("docker://alpine:3"),
            _ => None,
        }
    }

    /// The step YAML of the setup `bad`.
    pub(super) fn step(self) -> String {
        if let Some(script) = self.script() {
            return format!("- shell: bash\n  run: {script}\n");
        }
        if let Some(action) = self.action() {
            return format!("- uses: {action}\n");
        }
        match self {
            Self::DuplicateId => {
                "- id: good1\n  shell: bash\n  run: true\n".to_owned()
            }
            _ => format!(
                concat!(
                    "- id: s1\n  shell: bash\n",
                    "  if: success() && matrix.name != 'x'\n",
                    "  run: echo ${{{{ github.sha }}}} ${{{{ env.X }}}} ",
                    "${{{{ steps.good1.outputs.x }}}}\n",
                    "- uses: $/.github/actions/good\n",
                    "- uses: actions/cache@{}\n"
                ),
                "a".repeat(40)
            ),
        }
    }
}
