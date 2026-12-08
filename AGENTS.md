# AGENTS.md

Guidance for coding agents working in turboshard. CI enforces most of it,
so `nix flake check` has the final word. When a check fails, fix the code
instead of silencing the check.

## First steps in a fresh clone

turborepo's crates come by path from `.enter-the-dev-shell/turborepo-patched`,
a link to the pinned tag with the fork's patches applied by Nix. Nothing
upstream lives in the repository tree.

1. `nix develop` links the patched crates and turborepo into
   `.enter-the-dev-shell/`.
2. Every cargo command runs inside the shell: `nix develop -c cargo ...`.
   Use your own target directory when agents share a checkout, for example
   `CARGO_TARGET_DIR=target/<name>`.
3. Run `git add` on every new file before any `nix` command, because the flake
   only sees files that git tracks.

## Changing turbo

The patches in `patches/turborepo/<version>/` are the source of truth. To
change them:

1. `nix run .#edit-turbo [version]` prints the path of a throwaway checkout of
   the pin's tag with the patches applied as commits.
2. Edit and commit there, one commit per patch.
3. `nix run .#export-turbo-patches -- <path>` writes the commits above the tag
   back to `patches/turborepo/<version>/`. Commit the result here, then
   re-enter `nix develop` to relink the patched tree.

`nix run .#pin-turbo -- <x.y.z>` adds a turbo version. It needs a clean tree and
carries the previous patches over with `git am`, and it moves the kitchen-sink
fixture to the new tag. It fails before it writes `pins/<x.y.z>` when a patch no
longer applies. The newest pin's `Cargo.lock` is a link to the root lock; an
older pin keeps its own copy.

## Nix builds

Nix builds every crate as its own derivation with crate2nix, from the committed
`Cargo.nix`. Touching one workspace crate rebuilds only it and its dependents,
and a lock bump rebuilds only the crates that changed. After you change a
`Cargo.toml`, `Cargo.lock` or a turbo patch, run `nix run
.#regenerate-cargo-nix`, because `nix flake check` fails on a stale
`Cargo.nix`. An older pin keeps its own `Cargo.nix` in `pins/<version>/`, and
`pin-turbo` writes it.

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
   scoping test, cargo-deny, rustdoc, and the workspace-dependency and pin
   checks

`.github/workflows/mutants.yml` runs cargo-mutants on each pull request's diff,
so a missed mutant fails CI. Run it by hand to mutate the full crates.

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
  static musl builds of the newest turbo pin in `bin/linux-<arch>/turboshard`,
  for Linux x64 and arm64: there is no download, checksum or tool cache. A
  repository pinning another turbo version is refused by the version guard.
- **octocrab** is the GitHub client. There is no generated client and no
  client-regeneration check. Only the binary crate names it.
- **turboshard runs setups as regular actions, unchanged.** A workflow's
  `uses:` lines are static, so `run` runs each shard's setup actions itself,
  alongside its tasks, and holds back only the tasks that need a setup. Main
  steps set up and post steps tear down. Every action and script inherits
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
  not tied to a pull request or a release, such as the full mutation run or
  turbo-follow, runs by hand through `workflow_dispatch`.
- **The release need not rebuild bit for bit.** Wild links every build.

## Writing Rust

- **No silencing.** No `#[allow]`, `#[expect]`, `rustfmt::skip`,
  `coverage(off)` or ast-grep-ignore comment. Lint levels live in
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
  functions stay allowed, and the complexity limits bound them.
- **Pipelines.** Write control flow as chains, in tests too:
  - iterator adapters, not `for`, `while` or `loop`;
  - `?`, `map`, `and_then`, `ok_or_else` and `map_err`, not nested `match`
    or early returns;
  - a builder or `with_*` chain, not a value assembled in steps.

  Keep a loop only where a chain reads worse, such as a work-list walk or
  awaits in sequence. Do not `collect` between stages without need.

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
- **Docs.** Every item, field and module has a doc comment. A public type or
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

- **Properties first.** Write the property from the design and watch it fail
  before you write the code.
- **bolero for every test.** Each `#[test]` calls `check!()`. A single example
  is a doc test. A small input space gets a bounded type and `.exhaustive()`.
- **Derive generators.** Derive `TypeGenerator`, and never write a generator
  or a mirror type by hand.
- **Placement.** `tests.rs` beside the module, shared code in `support.rs`.
  Every crate needs at least one test.
- **No process state.** Tests never read or change the environment or the
  working directory.
- **One mock server per process**, each case under its own path prefix,
  playing recorded responses.
- **Coverage.** Each crate's own tests and doc tests run every line. An
  uncovered branch that cannot happen is a type to fix, not a test to add.
- **Break it.** Before you call a property done, change the code it covers
  and see it fail.

## Final audit

Before you report back, start one review per question:

- Can a property get simpler: smaller generated types, fewer branches, or a
  merge with another?
- Can the code get simpler: less indirection, fewer layers, an existing
  helper?
- Does the diff copy or allocate without need?
- Do the types check real invariants at construction?
- Can a branch move to construction time instead of a fallback later?
- Read each new name cold: does it say what the thing is or does?
- Does each function name start with a verb, and is any function or type
  named in one word?

Apply the findings that hold up, then run the workflow again from step 1.
