//! The samples, each with the text of its config after the head.

use bolero::TypeGenerator;

use super::VALID_POOL;

/// Names the samples, each with the text of its config after the head.
macro_rules! samples {
    ($($(#[$doc:meta])* $name:ident => $text:expr,)*) => {
        /// A broken config whose message is a documented sample.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
        pub enum SampleCase {
            $($(#[$doc])* $name,)*
        }

        impl SampleCase {
            /// The config text, after its head.
            pub(super) fn sample_body(self) -> &'static str {
                match self {
                    $(Self::$name => $text,)*
                }
            }
        }
    };
}

/// A capability the pool misspells.
const MISSPELT_CAPABILITY: &str = concat!(
    "capabilities:\n  browser: { host: true }\n",
    "pools:\n  a:\n    runs-on: x\n    has: [linux, brwoser]\n",
);

/// A profile with a pool that isn't there.
const UNKNOWN_POOL: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "profiles:\n  default: [ubunto]\n",
);

/// A tag rule adding an overlay that isn't there.
const UNKNOWN_OVERLAY: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "overlays:\n  web: {}\n",
    "tags:\n  - { task: test, add: [\"env:wbe\"] }\n",
);

/// A profile with no pools.
const EMPTY_PROFILE: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "profiles:\n  quick: []\n",
);

/// A capability that is a host and has steps.
const HOST_AND_STEPS: &str = concat!(
    "capabilities:\n  db:\n    host: true\n",
    "    steps:\n      - run: echo\n",
);

/// A host with a setup time.
const HOST_WITH_SECONDS: &str =
    "capabilities:\n  kvm: { host: true, setup-seconds: 5 }\n";

/// A post step with no steps.
const POST_WITHOUT_STEPS: &str =
    "capabilities:\n  db: { post: [{ run: x }] }\n";

/// A capacity with two probes.
const TWO_PROBES: &str = concat!(
    "pools:\n  box:\n    runs-on: x\n",
    "    capacity: { runner-group: box, repo-runners: true }\n",
);

/// A capacity with no probe.
const NO_PROBE: &str = concat!(
    "pools:\n  box:\n    runs-on: x\n",
    "    capacity: { reserve: 1 }\n",
);

/// An action pinned to a tag.
const UNPINNED_ACTION: &str = concat!(
    "capabilities:\n  cache:\n    steps:\n",
    "      - uses: actions/cache@v4\n",
);

/// A step with neither `uses` nor `run`.
const EMPTY_STEP: &str =
    "capabilities:\n  x:\n    steps:\n      - name: nothing\n";

/// A step with both `uses` and `run`.
const BOTH_STEP: &str = concat!(
    "capabilities:\n  x:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        run: echo\n",
);

/// A `shell` on a `uses` step.
const SHELL_ON_USES: &str = concat!(
    "capabilities:\n  x:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        shell: bash\n",
);

/// A `with` on a `run` step, whose scalars are not all text.
const WITH_ON_RUN: &str = concat!(
    "capabilities:\n  x:\n    steps:\n      - run: echo\n",
    "        with: { flag: true, down: -1, up: 7, half: 1.5 }\n",
);

/// Two profiles that name pools that are not there.
const TWO_PROBLEMS: &str = concat!(
    "pools:\n  ubuntu: { runs-on: x }\n",
    "profiles:\n  default: [ubunto]\n  quick: [ubuntu, mac]\n",
);
/// A step with a key it doesn't have.
const STEP_BOGUS: &str = concat!(
    "capabilities:\n  db:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        bogus: 1\n",
);

/// A step input that is a list.
const STEP_LIST: &str = concat!(
    "capabilities:\n  db:\n    steps:\n",
    "      - uses: a/b@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    "        with: { flag: [1] }\n",
);

samples! {
    /// A misspelt capability in a pool's `has`.
    MisspeltCapability => MISSPELT_CAPABILITY,
    /// A profile naming a pool that isn't there.
    UnknownPool => UNKNOWN_POOL,
    /// A tag rule adding an overlay that isn't there.
    UnknownOverlay => UNKNOWN_OVERLAY,
    /// A profile with no pools.
    EmptyProfile => EMPTY_PROFILE,
    /// A capability with nothing in it.
    EmptyCapability => "capabilities:\n  shader-cache: {}\n",
    /// A capability that is a host and has steps.
    HostAndSteps => HOST_AND_STEPS,
    /// A host with a setup time.
    HostWithSeconds => HOST_WITH_SECONDS,
    /// A post step with no steps.
    PostWithoutSteps => POST_WITHOUT_STEPS,
    /// A capacity with two probes.
    TwoProbes => TWO_PROBES,
    /// A capacity with no probe.
    NoProbe => NO_PROBE,
    /// A misspelt key.
    MisspeltKey => "pools:\n  a:\n    runs-on: x\n    prioritty: 5\n",
    /// An action pinned to a tag.
    UnpinnedAction => UNPINNED_ACTION,
    /// A Docker action.
    DockerAction => "capabilities:\n  db:\n    steps:\n      - uses: docker://postgres:16\n",
    /// A max of zero.
    ZeroMax => "max: 0\n",
    /// An unclosed template.
    BadTemplate => "env:\n  WORKERS: \"{workers\"\n",
    /// A version other than 1.
    WrongVersion => VALID_POOL,
    /// No pools.
    NoPools => "pools: {}\n",
    /// A step with neither `uses` nor `run`.
    EmptyStep => EMPTY_STEP,
    /// A step with both `uses` and `run`.
    BothStep => BOTH_STEP,
    /// A `shell` on a `uses` step.
    ShellOnUses => SHELL_ON_USES,
    /// A `with` on a `run` step.
    WithOnRun => WITH_ON_RUN,
    /// A capability with an empty list of steps.
    EmptySteps => "capabilities:\n  x:\n    steps: []\n",
    /// A local action with a relative path.
    RelativeAction => "capabilities:\n  db:\n    steps:\n      - uses: ./db\n",
    /// A local action with no path.
    BareLocal => "capabilities:\n  db:\n    steps:\n      - uses: \"$/\"\n",
    /// A remote action with no repository.
    NoRepository => concat!(
        "capabilities:\n  db:\n    steps:\n",
        "      - uses: a@55cc8345863c7cc4c66a329aef4c66a329ae9f00\n",
    ),
    /// An action that is not text.
    NumberAction => "capabilities:\n  db:\n    steps:\n      - uses: 5\n",
    /// No tasks to run.
    NoTasks => VALID_POOL,
    /// Two unknown pools, reported together.
    TwoProblems => TWO_PROBLEMS,
    /// A config with no version.
    NoVersion => VALID_POOL,
    /// A step with a key it doesn't have.
    UnknownStepKey => STEP_BOGUS,
    /// A step input that is a list, not a scalar.
    ListInput => STEP_LIST,
}
