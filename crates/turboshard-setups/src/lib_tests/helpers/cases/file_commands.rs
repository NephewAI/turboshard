//! This module holds a round trip of three values through the file commands.

use std::io;

use crate::SetupRecipe;
use crate::lib_tests::helpers::TestRepo;
use crate::lib_tests::helpers::repository::capability_picks::{
    pick_caps, pick_env_of,
};

/// The script that writes each value to the output and env files.
const WRITE_VALUES: &str = concat!(
    "for i in 0 1 2; do\n",
    "  d=\"ghadelimiter_$(cat /proc/sys/kernel/random/uuid)\"\n",
    "  { echo \"v$i<<$d\"; cat \"value$i.txt\"; echo; echo \"$d\"; }",
    " >> \"$GITHUB_OUTPUT\"\n",
    "  { echo \"V$i<<$d\"; cat \"value$i.txt\"; echo; echo \"$d\"; }",
    " >> \"$GITHUB_ENV\"\n",
    "done\n"
);

/// The script that reads each value back through env and an expression.
const READ_VALUES: &str = concat!(
    "for i in 0 1 2; do eval \"printf '%s' \\\"\\$X$i\\\" ",
    "> got$i.txt\"; eval \"printf '%s' \\\"\\$Y$i\\\" ",
    "> env$i.txt\"; done\n"
);

/// A round trip of three values through the file commands.
pub(crate) struct FileCommands {
    /// The values, which hold no NUL.
    values: Vec<String>,
}

impl FileCommands {
    /// Creates the case from three values. A NUL cannot be in an environment,
    /// so the values hold none.
    pub(crate) fn new(values: &[String; 3]) -> Self {
        Self {
            values: values.iter().map(|v| v.replace('\0', "")).collect(),
        }
    }

    /// Indents text by four spaces, for a YAML block.
    fn indent_yaml_block(text: &str) -> String {
        let lines = text.lines();
        lines.fold(String::new(), |mut out, line| {
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
            out
        })
    }

    /// Builds the step that writes each value to output and env and then reads
    /// them back.
    fn build_round_trip_yaml() -> String {
        let env = (0..3).fold(String::new(), |mut out, n| {
            let line = format!(
                concat!(
                    "    X{n}: \"${{{{ steps.gen.outputs.v{n} }}}}\"\n",
                    "    Y{n}: \"${{{{ env.V{n} }}}}\"\n"
                ),
                n = n
            );
            out.push_str(&line);
            out
        });
        format!(
            concat!(
                "- id: gen\n  shell: bash\n  run: |\n{}",
                "- shell: bash\n  env:\n{}  run: |\n{}",
                "- shell: env CUSTOM_SHELL=yes bash {{0}}\n",
                "  run: printf %s \"$CUSTOM_SHELL\" > shell.txt\n"
            ),
            Self::indent_yaml_block(WRITE_VALUES),
            env,
            Self::indent_yaml_block(READ_VALUES)
        )
    }

    /// Writes the values, runs the steps and compares what came back.
    pub(crate) async fn run_case(&self) -> io::Result<()> {
        let repo = TestRepo::new()?;
        for (n, value) in self.values.iter().enumerate() {
            repo.write_file(&format!("value{n}.txt"), value)?;
        }
        let running = repo.start_setups(
            vec![SetupRecipe::from_steps_yaml(
                "gen",
                &Self::build_round_trip_yaml(),
            )],
            &["gen"],
        )?;
        let exports = running
            .wait_for(&pick_caps(&["gen"]))
            .await
            .map_err(io::Error::other)?;
        assert_eq!(repo.read_file("shell.txt"), "yes");
        for (n, value) in self.values.iter().enumerate() {
            assert_eq!(&repo.read_file(&format!("got{n}.txt")), value);
            assert_eq!(&repo.read_file(&format!("env{n}.txt")), value);
            assert_eq!(
                pick_env_of(&exports, &format!("V{n}")).as_ref(),
                Some(value)
            );
        }
        Ok(())
    }
}
