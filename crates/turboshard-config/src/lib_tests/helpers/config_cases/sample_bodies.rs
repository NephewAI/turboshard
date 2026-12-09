//! The broken config samples, each holding the config text that follows the
//! shared `tasks` head.

use bolero::TypeGenerator;

use super::VALID_POOL;

/// Declares each sample case together with the config text that follows the
/// shared head.
macro_rules! samples {
    ($($(#[$doc:meta])* $name:ident => $text:expr,)*) => {
        /// # Documented Config Sample
        ///
        /// A broken config whose error message is a documented sample.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
        pub enum SampleCase {
            $($(#[$doc])* $name,)*
        }

        impl SampleCase {
            /// Returns the config text of the sample, without the shared head.
            pub(crate) fn sample_body(self) -> &'static str {
                match self {
                    $(Self::$name => $text,)*
                }
            }
        }
    };
}

/// A config where a pool lists a misspelt capability name.
const MISSPELT_CAPABILITY: &str = concat!(
    "capabilities:\n  browser: { host: true }\n",
    "pools:\n  a:\n    runs-on: x\n    has: [linux, brwoser]\n",
);

/// A config with a local action that has no path after `$/`.
const BARE_LOCAL: &str =
    "capabilities:\n  db:\n    steps:\n      - uses: \"$/\"\n";

/// A config with a host capability that sets `setup-seconds`.
const HOST_WITH_SECONDS: &str =
    "capabilities:\n  kvm: { host: true, setup-seconds: 5 }\n";

/// A config with a `post` list but no `steps`.
const POST_WITHOUT_STEPS: &str =
    "capabilities:\n  db: { post: [{ run: x }] }\n";

/// A config with a `shell` key on a `uses` step.
const SHELL_ON_USES: &str = concat!(
    "capabilities:\n  x:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        shell: bash\n",
);

/// A config with a `with` key on a `run` step, whose scalars are not all text.
const WITH_ON_RUN: &str = concat!(
    "capabilities:\n  x:\n    steps:\n      - run: echo\n",
    "        with: { flag: true, down: -1, up: 7, half: 1.5 }\n",
);

/// A config whose tag rule adds an overlay that the config does not define.
const UNKNOWN_OVERLAY: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "overlays:\n  web: {}\n",
    "tags:\n  - { task: test, add: [\"env:wbe\"] }\n",
);

/// A config with a capability that is both a host and a list of steps.
const HOST_AND_STEPS: &str = concat!(
    "capabilities:\n  db:\n    host: true\n",
    "    steps:\n      - run: echo\n",
);

/// A config with a capacity that sets two probes.
const TWO_PROBES: &str = concat!(
    "pools:\n  box:\n    runs-on: x\n",
    "    capacity: { runner-group: box, repo-runners: true }\n",
);

/// A config with a capacity that sets no probe.
const NO_PROBE: &str = concat!(
    "pools:\n  box:\n    runs-on: x\n",
    "    capacity: { reserve: 1 }\n",
);

/// A config with an action pinned to a tag instead of a commit SHA.
const UNPINNED_ACTION: &str = concat!(
    "capabilities:\n  cache:\n    steps:\n",
    "      - uses: actions/cache@v4\n",
);

/// A config with a step that has neither `uses` nor `run`.
const EMPTY_STEP: &str =
    "capabilities:\n  x:\n    steps:\n      - name: nothing\n";

/// A config with a step that has both `uses` and `run`.
const BOTH_STEP: &str = concat!(
    "capabilities:\n  x:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        run: echo\n",
);

/// A config with two profiles that name pools that the config does not define.
const TWO_PROBLEMS: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "profiles:\n  default: [ubunto]\n  quick: [ubuntu, mac]\n",
);
/// A config with a step that has an unknown key.
const STEP_BOGUS: &str = concat!(
    "capabilities:\n  db:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        bogus: 1\n",
);

/// A config with a step input that is a list instead of a scalar.
const STEP_LIST: &str = concat!(
    "capabilities:\n  db:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        with: { flag: [1] }\n",
);

samples! {
    /// A config with a host capability that sets `setup-seconds`.
    HostWithSeconds => HOST_WITH_SECONDS,
    /// A config with a `post` list but no `steps`.
    PostWithoutSteps => POST_WITHOUT_STEPS,
    /// A config with a `shell` key on a `uses` step.
    ShellOnUses => SHELL_ON_USES,
    /// A config with a `with` key on a `run` step.
    WithOnRun => WITH_ON_RUN,
    /// A config with a local action that has no path after `$/`.
    BareLocal => BARE_LOCAL,
    /// A config with a character that YAML cannot read.
    BadCharacter => "k: @\n",
    /// A config with no `tasks` key.
    MissingTasks => "",
    /// A config with a misspelt capability in a pool's `has` list.
    MisspeltCapability => MISSPELT_CAPABILITY,
    /// A config whose tag rule adds an overlay that the config does not define.
    UnknownOverlay => UNKNOWN_OVERLAY,
    /// A config with a capability that is empty.
    EmptyCapability => "capabilities:\n  shader-cache: {}\n",
    /// A config with a capability that is both a host and a list of steps.
    HostAndSteps => HOST_AND_STEPS,
    /// A config with a capacity that sets two probes.
    TwoProbes => TWO_PROBES,
    /// A config with a capacity that sets no probe.
    NoProbe => NO_PROBE,
    /// A config with a misspelt pool key.
    MisspeltKey => "pools:\n  a:\n    runs-on: x\n    prioritty: 5\n",
    /// A config with an action pinned to a tag instead of a commit SHA.
    UnpinnedAction => UNPINNED_ACTION,
    /// A config with a Docker action.
    DockerAction => concat!(
        "capabilities:\n  db:\n    steps:\n",
        "      - uses: docker://postgres:16\n",
    ),
    /// A config with a `max` of zero.
    ZeroMax => "max: 0\n",
    /// A config with a template that is not closed.
    BadTemplate => "env:\n  WORKERS: \"{workers\"\n",
    /// A config with a step that has neither `uses` nor `run`.
    EmptyStep => EMPTY_STEP,
    /// A config with a step that has both `uses` and `run`.
    BothStep => BOTH_STEP,
    /// A config with a capability whose `steps` list is empty.
    EmptySteps => "capabilities:\n  x:\n    steps: []\n",
    /// A config with a local action written as a relative path.
    RelativeAction => "capabilities:\n  db:\n    steps:\n      - uses: ./db\n",
    /// A config whose `tasks` list is empty.
    NoTasks => VALID_POOL,
    /// A config with two unknown pool names, which the error reports together.
    TwoProblems => TWO_PROBLEMS,
    /// A config with a step that has an unknown key.
    UnknownStepKey => STEP_BOGUS,
    /// A config with a step input that is a list instead of a scalar.
    ListInput => STEP_LIST,
}
