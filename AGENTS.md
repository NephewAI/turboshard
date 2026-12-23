# AGENTS.md

Guidance for coding agents working in turboshard. CI enforces most of it,
so `nix flake check` has the final word. When a check fails, fix the code
instead of silencing the check.

## First steps in a fresh clone

turborepo's crates come by path from `.enter-the-dev-shell/turborepo-patched`,
a link to the tag that the `turborepo` flake input pins, with the fork's
patches applied by Nix. Nothing
upstream lives in the repository tree.

1. `nix develop` links the patched crates and turborepo into
   `.enter-the-dev-shell/`.
2. Every cargo command runs inside the shell: `nix develop -c cargo ...`.
   The shell points every checkout and worktree at one shared build
   directory with fine-grained locking, so parallel builds need no target
   directory of their own.
3. Run `git add` on every new file before any `nix` command, because the flake
   only sees files that git tracks.

## Changing turbo

The `turborepo` input in `flake.nix` names the turbo tag. The source and its
hash come from the input and `flake.lock`; the version, the Rust toolchain and
the fork's repository are read from the input too, so nothing about turbo is
written down per version.

The patches in `patches/turborepo/` are the source of truth. To change them:

1. `nix run .#edit-turbo` prints the path of a throwaway checkout of the tag
   with the patches applied as commits.
2. Edit and commit there, one commit per patch.
3. `nix run .#export-turbo-patches -- <path>` writes the commits above the tag
   back to `patches/turborepo/`. Commit the result here, then re-enter
   `nix develop` to relink the patched tree.

To move to another turbo version:

1. Change the tag in the `turborepo` input's URL in `flake.nix`, then run
   `nix flake update turborepo`. When a patch no longer applies, the next
   command fails: port the patches with `edit-turbo` and `git am --3way`, and
   export them.
2. `nix run .#bump-turbo` restarts `Cargo.lock` from turbo's own so its
   dependencies keep turbo's versions, moves the kitchen-sink fixture to the
   tag and regenerates `Cargo.nix`.

`nix run .#follow-turbo` does both steps for turbo's latest release in CI.

## Nix builds

Nix builds every crate as its own derivation with crate2nix, from the committed
`Cargo.nix`. Touching one workspace crate rebuilds only it and its dependents,
and a lock bump rebuilds only the crates that changed. After you change a
`Cargo.toml`, `Cargo.lock` or a turbo patch, run `nix run
.#regenerate-cargo-nix`, because `nix flake check` fails on a stale
`Cargo.nix`. The check hashes the lock, the manifests, the patches and the
turbo input, so a new turbo tag makes it fail too.

## Workflow

Iterate with cargo, which keeps its incremental build; a Nix check rebuilds
only the crates it touches. Run these in order and fix each one before the next:

1. `cargo clippy --all-targets --no-deps -- -D warnings`
2. `cargo nextest run --workspace`
3. `cargo test --doc`
4. `nix fmt`, which runs rustfmt, nixfmt, deadnix, statix, nixf-diagnose,
   shellcheck, shfmt, toml-sort, oxfmt, ast-grep, Vale and the
   rust-code-analysis limits
5. `nix flake check`, which adds the coverage gates, the rule tests, the rule
   scoping test, cargo-deny, rustdoc, and the workspace-dependency
   check

CI does not run cargo-mutants. Run it by hand, on a diff with
`cargo mutants --in-diff` or on whole crates.

Cargo's `dev` and `test` builds compile turboshard's own crates with Cranelift
and every dependency with LLVM, as `codegen-backend` in the root `Cargo.toml`
sets. An edit then rebuilds fast while dependencies stay cached. Cranelift cannot
instrument coverage, so run it through the `coverage` profile, which uses LLVM
everywhere, and the Nix coverage gate does the same. Leave kache out: it
restores objects built from another checkout's paths, which corrupts the
report.

    RUSTC_WRAPPER= cargo llvm-cov --profile coverage -p <crate> --doctests ...

The release build stays on LLVM with fat LTO and one codegen unit.

Other commands that exist:

- `nix develop -c ast-grep scan` and `ast-grep test` run the rules and their
  tests. `ast-grep test -U` updates the snapshots after a rule change.
- `nix build .#default` builds the release binary and `.#action` the files of
  the action, binaries included.
- `cargo deny check advisories` needs the network, so CI runs it outside the
  sandbox.

## Decisions that override the design document

- **ghactions** provides the action. A `#[derive(Actions)]` struct holds every
  input and output, and its `generate` feature writes `action/action.yml`.
  The struct's fields are the one list of inputs: `environment/reading.rs`
  reads each as `INPUT_<NAME>` from the captured variables, for the binary and
  the tests alike.
- **The action is the only entry point.** There is no CLI and no local mode:
  the binary takes no arguments and refuses to start unless `GITHUB_ACTIONS`
  is `true`. Benchmarks and tests fake the runner's environment instead.
- **A node24 launcher starts the binary.** Only a JavaScript action's process
  gets the runtime variables, such as `ACTIONS_RUNTIME_TOKEN`, that
  `actions/cache` needs. A composite step gets only the OIDC pair. So the
  action is a short `action/index.ts`, which Node strips of types and runs,
  that execs the binary with the whole environment. The action carries the
  static musl builds for Linux x64 and arm64, and a macOS arm64 build that
  links only system libraries, in `bin/<os>-<arch>/turboshard.br`, brotli-compressed and unpacked by the launcher into `RUNNER_TEMP`, all linking the
  turbo the flake input pins: there is no download, checksum or tool cache.
- **A preload shim records what tasks read.** Each Linux build carries
  `bin/<os>-<arch>/trace-shim.so`, a C library from
  `crates/turboshard-turbo/shim`, built by Nix against glibc 2.34 symbols. The
  launcher passes its path in `TURBOSHARD_TRACE_SHIM`, and the recorder starts
  each traced task with it in `LD_PRELOAD`. macOS has none, so its tasks go
  unrecorded. The task's first process forks: the child installs a seccomp
  filter, which every program it starts inherits, and the parent listens. The
  filter pauses every call that names a file, whoever makes it, until the
  listener has logged the path. A pause is slow, so the shim's wrappers log the
  most common calls themselves and mark them in the spare sixth register, and
  the filter lets a marked call through. A wrapper whose line was not written
  sets no mark. The listener ends the log with a line that says it saw all of
  the task. It leaves that line out when a process outlives the task, when the
  log has a gap, or when a program changes its root, mounts something or is of
  another architecture. A trace without the line never allows a skip.
  A manifest that `pnpm run` opens for itself gets a line of its own, because
  pnpm uses no dependency list of the root `package.json` to start a script. The
  checker compares that read without the lists, and any other read of the file
  in full.
  A package can load one it does not declare, through the directory where pnpm
  hoists everything. `HoistedLinks` works out from the lockfile which instance
  pnpm links there, and the trace names that instance. The recorder first
  compares every hoisted link on the runner with that answer. When one differs,
  the trace depends on the whole lockfile instead.
  A name there that leads to a package of the workspace depends on the
  directory of that package.
  esbuild lists every directory above a file that it resolves, only to look up
  names. It opens each directory it looks for, so the log has those names, and
  the trace keeps only the names of the files. An import by pattern reads a
  whole listing and enters every directory in it. So `BundlerListings` takes a
  listing for a lookup only when the bundler left a directory in it unopened. The rule rests on
  the source of esbuild 0.28.2, so check it again when esbuild changes how it
  resolves a path.
- **octocrab** is the GitHub client. There is no generated client and no
  client-regeneration check. Only the binary crate names it.
- **turboshard runs setups as regular actions, unchanged.** A workflow's
  `uses:` lines are static, so `run` runs each shard's setup actions itself,
  alongside its tasks, and holds back only the tasks that need a setup. Main
  steps set up and post steps tear down. The goal is a runner that stays busy:
  network-bound setups overlap CPU-bound tasks, and the planner estimates
  shards that way. Every action and script inherits
  turboshard's whole environment; only each step's own `INPUT_*`, `STATE_*`
  and file-command paths are added.
- **Plain errors.** Errors are thiserror types that color-eyre prints, and
  every failure exits with 1. There is no exit-code table.
- **Crates over hand-written code.** actions-rs writes the workflow commands
  and ghactions reads the inputs. Before you write a parser, protocol or
  runner, check what an in-tree crate or GitHub itself already does.
- **Five crates.** `turboshard-plan`, `turboshard-config`, `turboshard-turbo`,
  `turboshard-setups` and `turboshard`, the binary. Only `turboshard-turbo`
  names turbo's crates and only the binary names octocrab.
- **Plain strings.** Strings and paths need no newtype. A text newtype exists
  only where building it checks something, such as a commit SHA's 40 hex
  digits.
- **No scheduled workflows.** Nothing runs on a `schedule:` trigger. A job
  not tied to a pull request or a release, such as turbo-follow, runs by
  hand through `workflow_dispatch`.
- **The release need not rebuild bit for bit.** Wild links every build.

## Writing Rust

- **No silencing.** No `#[allow]`, `#[expect]`, `rustfmt::skip`,
  `coverage(off)` or ast-grep-ignore comment. Code that ascent
  generates is the one exception: an `#[allow]` on the `ascent_programs` module.
  Lint levels live in
  `Cargo.toml` and thresholds in `clippy.toml`; ask before changing either.
- **Newtypes in public APIs.** No integer, float or web address in a `pub`
  signature or field, and no bool except as a return value. Strings and paths
  can be plain. `std::time::Duration` and jiff's time types (`Timestamp`,
  `SignedDuration`, `Span`, `Zoned`) carry their unit and are allowed. Use jiff
  for time and keep time newtypes out; where a `std` API or a serde format
  needs `Duration`, use that.
- **Banned constructs.** No `as` casts, `transmute`, `Any`, maps keyed by
  strings, matching on string literals, `pub` free functions, sleeps,
  `unwrap`, `expect`, `panic!` or indexing. `pub(crate)` and private free
  functions stay allowed, and the complexity limits bound them. Test code can
  use `unwrap`, `expect`, `panic!` and indexing, and `clippy.toml` allows them
  there.
- **Pipelines.** Write control flow as chains outside tests:
  - iterator adapters, not `for`, `while` or `loop`;
  - `?`, `map`, `and_then`, `ok_or_else` and `map_err`, not nested `match`
    or early returns;
  - a builder or `with_*` chain, not a value assembled in steps.

  Keep a loop only where a chain reads worse, such as a work-list walk or
  awaits in sequence. Do not `collect` between stages without need. Tests can
  use plain `for` loops, early returns and values built in steps.

- **Names.** A function or type name has two or more words and says what
  the item does or is: `RunnerTally`, not `Tally`. A function name starts
  with a verb, and these prefixes count as verbs: `as_`, `to_`, `into_`,
  `from_`, `with_`, `is_`, `has_` and `can_`. A getter can be a noun of two
  words, such as `pool_name`, and a bare `new` is fine. Trait methods,
  `main` and test names stay as they are.

- **Environment.** Only the binary's `ProcessEnvironment` reads the process
  environment and arguments. Everything else takes values as parameters.
- **Errors.** Library crates define `thiserror` types, and commands and main
  carry them up as eyre::Report, which color-eyre prints. Never use anyhow.
- **Docs.** Every item, field and module has a doc comment, except in test
  code. Clippy's `missing_docs_in_private_items` skips test code, so a test
  file keeps a one-line module doc, and a helper gets a doc only when its name
  does not say what it does. A public type or
  function opens with a `# Title` heading that names it more specifically than
  its identifier, then a plain description of what it is or does. The
  description can run several lines when it needs to, but every line must be
  coherent and describe only the code as it stands. Never mention its history,
  what it replaced, why it was kept, or the conversation that produced it.
  Write complete sentences a reader new to the code understands. State units,
  defaults, what `None` or empty means, and where a value comes from (a config
  key, GitHub, turbo) when the type does not already say it. A module doc says
  what the file holds. A doc example uses realistic input, such as the YAML a
  user writes, and shows one behaviour in at most 15 lines. Broken intra-doc
  links fail the rustdoc check.
- **Limits.** Meet a complexity or length limit with the type the code is
  missing, never with a helper split off to get under it.
- **The planner stays pure.** `turboshard-plan` has no I/O, clock or
  randomness, and names only the crates `nix/project.nix` lists for it. Every
  crate under `crates/` needs an entry there.
- **Crates.** Only `turboshard-turbo` names turbo's crates, except
  `turboshard-plan`'s `turborepo-task-id`, and only the binary names octocrab.
  Turbo names no sibling crate but the planner, and setups only config and
  the planner; the binary joins turbo and setups through the traits they
  define.

## Tests

- **Two kinds of test.** Pure logic with a real input space gets a bolero
  property. A scenario against mock GitHub, a git repository, a spawned turbo,
  node or bash, or the binary gets an `rstest` case table. Write the test from
  the design and watch it fail before you write the code.
- **bolero for pure logic.** The planner (`turboshard-plan`), config parsing
  and validation (`turboshard-config`), the protocol and text parsers,
  expression scanning and `FromStr` or `TryFrom` parsers check properties.
  In the planner and config crates, each `#[test]` calls `check!()`, and the
  `tests-use-bolero` rule enforces it. A single example is a doc test. A small
  input space gets a bounded type and `.exhaustive()`.
- **Fixed seed in Nix.** Nix runs property tests with `BOLERO_RANDOM_SEED`
  set, so builds and coverage repeat.
- **Derive generators.** Derive `TypeGenerator`, and never write a generator
  or a mirror type by hand.
- **rstest for scenarios.** One `#[rstest]` function holds the steps of a
  scenario. Each named `#[case::reason(...)]` row holds what varies, so the
  table lists the scenarios. Nextest runs, filters and retries each row as its
  own test. Share setup through plain helper functions. A row that arranges
  the scenario takes a closure, with its parameter types spelled out. Do not
  generate a scenario with bolero. Do not give a table an enum and a `match`
  when a row can state the value.
- **insta for large output.** Assert a plan report, matrix JSON, a log or an
  error with `insta::assert_snapshot!` when the text is the point. A
  comparison helper would only copy it. Pass a snapshot name when several
  cases share a function, because rstest cases share the function's name.
  Keep run-specific values, such as hashes and case numbers, out of the text.
  Assert small values directly in the case table.
- **Test code is plain.** Tests can use `unwrap`, `expect`, `for` loops and
  plain asserts. A helper can build and return a value anywhere.
- **Placement.** `foo_tests.rs` inside `foo/`, with its test modules in
  `foo/foo_tests/`; a crate root's are `lib_tests.rs` and `lib_tests/`.
  Test support shared by several test files lives in the `helpers.rs` of the
  tests it serves, and `lib_tests/helpers.rs` holds what the whole crate
  shares. A helper or scenario table gets a file of its own, named for what
  it provides (`foo_tests/helpers/<name>.rs`), only when it is big enough to
  stand alone, about 100 lines or more. Smaller helpers live in `helpers.rs`,
  and small scenario tables share a themed file. Every crate needs at least
  one test.
- **No process state.** Tests never read or change the environment or the
  working directory.
- **One mock server per process**, each case under its own path prefix,
  playing recorded responses.
- **Coverage.** Each crate's own tests and doc tests run every line. An
  uncovered branch that cannot happen is a type to fix, not a test to add.
- **Break it.** Before you call a test done, change the code it covers and see
  it fail. `cargo-mutants` does the same for a whole diff.

## Final audit

Before you report back, start one review per question:

- Can a test get simpler: smaller generated types, fewer branches, fewer
  rows, or a merge with another?
- Can the code get simpler: less indirection, fewer layers, an existing
  helper?
- Does the diff copy or allocate without need?
- Do the types check real invariants at construction?
- Can a branch move to construction time instead of a fallback later?
- Read each new name cold: does it say what the thing is or does?
- Does each function name start with a verb, and is any function or type
  named in one word?

Apply the findings that hold up, then run the workflow again from step 1.
