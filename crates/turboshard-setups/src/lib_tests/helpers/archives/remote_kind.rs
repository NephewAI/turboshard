//! This module holds the files of the remote repositories that the fetch
//! scenarios serve.

/// What the remote action of a scenario is and what happens to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RemoteKind {
    /// A composite action that uses a node action of another repository.
    Composite,
    /// A Docker action.
    Docker,
    /// An action that runs python.
    Python,
    /// A composite step whose action leaves the repository.
    Escaping,
    /// An `action.yml` that is not YAML.
    Garbled,
    /// No `action.yml` at all.
    Absent,
    /// Nothing is served for the action.
    Unserved,
    /// The archive is not a zip.
    NotZip,
    /// The run has no GitHub client.
    NoClient,
    /// The runner has no tool cache.
    NoCache,
}

/// A scenario and what its failed setup says, if it fails.
pub(crate) type RemoteScenario = (RemoteKind, Option<&'static str>);

impl RemoteKind {
    /// Lists every scenario with the text that its failure holds.
    pub(crate) const ALL: [RemoteScenario; 10] = [
        (Self::Composite, None),
        (Self::Docker, Some("is a Docker action")),
        (Self::Python, Some("runs `python`")),
        (Self::Escaping, Some("leaves the repository")),
        (Self::Garbled, Some("isn't a valid action")),
        (Self::Absent, Some("has no action.yml")),
        (Self::Unserved, Some("couldn't download")),
        (Self::NotZip, Some("couldn't unpack")),
        (Self::NoClient, Some("has no GitHub client")),
        (Self::NoCache, Some("RUNNER_TOOL_CACHE")),
    ];

    /// Builds the text of the action's metadata, when it has any.
    fn build_metadata_yaml(self, owner: &str, sha: &str) -> Option<String> {
        let using = |runs: &str| format!("name: x\nruns:\n  using: {runs}\n");
        match self {
            Self::Composite => Some(Self::build_outer_action_yaml(owner, sha)),
            Self::Docker => Some(using("docker\n  image: x")),
            Self::Python => Some(using("python\n  main: x")),
            Self::Escaping => {
                Some(using("composite\n  steps:\n    - uses: ./../out"))
            }
            Self::Garbled => Some("runs: [".to_owned()),
            _ => None,
        }
    }

    /// Builds the outer action: a composite with an output and a nested remote
    /// action.
    fn build_outer_action_yaml(owner: &str, sha: &str) -> String {
        let say = concat!(
            "    - id: say\n      shell: bash\n      working-directory: sub\n",
            "      run: echo \"r=$(cat mark.txt)-${{ inputs.who }}\" ",
            ">> \"$GITHUB_OUTPUT\"\n"
        );
        let inner = format!(
            concat!(
                "    - uses: {owner}/inner/node@{sha}\n      with:\n",
                "        who: ${{{{ steps.say.outputs.r }}}}\n"
            ),
            owner = owner,
            sha = sha
        );
        let hello = concat!(
            "    - shell: bash\n",
            "      run: echo \"REMOTE outer ${{ steps.say.outputs.r }} ",
            "$GITHUB_ACTION ",
            "$GITHUB_ACTION_REPOSITORY@$GITHUB_ACTION_REF ",
            "ctx=${{ github.action_repository }}@${{ github.action_ref }}\"\n"
        );
        format!(
            concat!(
                "name: o\ninputs:\n  who:\n    default: nobody\noutputs:\n",
                "  said:\n    value: ${{{{ steps.say.outputs.r }}}}\n",
                "  silent:\n    description: no value\n",
                "runs:\n  using: composite\n  steps:\n{}{}{}"
            ),
            say, inner, hello
        )
    }

    /// Returns the files of the repository `owner/outer`.
    pub(crate) fn outer_files(
        self,
        owner: &str,
        sha: &str,
    ) -> Vec<(&'static str, String)> {
        let mut files = vec![("README", String::new())];
        let meta = self.build_metadata_yaml(owner, sha);
        files.extend(meta.map(|text| ("act/action.yml", text)));
        files.push(("act/sub/keep", String::new()));
        files
    }

    /// Returns the files of the repository `owner/inner`, which holds a node
    /// action with hooks.
    pub(crate) fn inner_files() -> Vec<(&'static str, String)> {
        let action = concat!(
            "name: i\ninputs:\n  who:\n    default: nobody\nruns:\n",
            "  using: node24\n  pre: pre.js\n  pre-if: true\n  main: main.js\n",
            "  post: post.js\n  post-if: true\n"
        );
        let say = |phase: &str| {
            let e = "process.env";
            format!(
                concat!(
                    "console.log('REMOTE inner {phase} ' + ",
                    "{e}.INPUT_WHO + ' ' + ",
                    "{e}.GITHUB_ACTION + ' ' + ",
                    "{e}.GITHUB_ACTION_REPOSITORY + '@' + ",
                    "{e}.GITHUB_ACTION_REF + ' ' + ",
                    "{e}.GITHUB_ACTION_PATH.split('/').pop());\n"
                ),
                phase = phase,
                e = e
            )
        };
        vec![
            ("node/action.yml", action.to_owned()),
            ("node/pre.js", say("pre")),
            ("node/main.js", say("main")),
            ("node/post.js", say("post")),
        ]
    }

    /// Returns how many archives a run of the scenario fetches.
    pub(crate) fn fetch_count(self) -> usize {
        match self {
            Self::NotZip => 2,
            Self::Unserved | Self::NoClient | Self::NoCache => 0,
            _ => 1,
        }
    }
}
