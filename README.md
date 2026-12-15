# turboshard

Shards Turborepo tasks across GitHub Actions runners by cache misses, task
tags and live runner capacity. This repository holds the source and, on each
release tag, the action itself. Run `nix build .#action` to make the action
files; users read `action/README.md`.

## Layout

- `crates/turboshard-plan` is the pure planner.
- `crates/turboshard-config` reads the config file.
- `crates/turboshard-turbo` is the only crate that names turbo's crates.
- `crates/turboshard-setups` runs each shard's setup actions beside its tasks.
- `crates/turboshard` is the binary: commands and the GitHub client.
- `tests/parity` compares the shared input walk with turbo's own.
- `tests/fixtures`, `tests/e2e` and `examples` hold the fixtures, the end-to-end
  scripts and the worked workflows.
- `action` holds the launcher, the expression helper and the user
  documentation. The
  build writes `action.yml` from the `Actions` derive.
- `nix` holds the build, checks and lint modules; `.ast-grep` holds
  the code rules and their tests.
- `patches/turborepo` holds the fork's patches to turbo.

## Start order

A run stops at its first failed task, so a runner wastes the least time when
the tasks likely to fail start first. A task's cost per failure is its expected
duration divided by its failure probability. Among the ready tasks, the ones
whose cost per failure is under `failure-threshold` start first, and the rest
follow; each group starts by critical-path rank, as before.

```yaml
failure-rates:
  check:migration-fork: 0.188 # a task name, in any package
  "@nephew/web#test:web:demo": 0.085 # one package#task id, which beats a name
  default: 0.001 # every other task
failure-threshold: 600 # seconds; 0 turns the ordering off
```

- `failure-rates` maps task names and `package#task` ids to a probability
  strictly between 0 and 1. `default` is the probability of every other task
  and is 0.001 when left out.
- `failure-threshold` is whole seconds, 0 when left out. It is a constant for
  the whole run, so tune it once from your history, for example at the 25th
  percentile of your tasks' duration over failure probability.
- A threshold of 0 promotes nothing, so the order is rank first whatever the
  rates. With a threshold set, a task with the default probability is promoted
  too when it is cheap enough. The plan's
  matrix lists each shard's tasks in start order, and `promotion: true` marks
  those that start first.

## Sparse checkouts

With `sparse-checkout` in the config, each shard has a sparse set of
newline-joined patterns, kept in the plan that the plan job stores in the cache
(the remote cache, or the Actions cache). The matrix carries only what routes the job, so GitHub's 1 MiB limit on
all of a job's outputs never comes near. A shard job reads its set with
`command: checkout-set` before the checkout, and passes it to
`actions/checkout`, so it checks out only what its tasks read:

```yaml
- id: set
  uses: nephewai/turboshard@v1
  with: { command: checkout-set, shard: "${{ toJSON(matrix) }}" }
- uses: actions/checkout@v4
  with:
    sparse-checkout: ${{ steps.set.outputs.sparse }}
    sparse-checkout-cone-mode: false
```

- A shard's set holds the config's `base`, the directory of each task's
  package, and the directory of each workspace dependency. It also holds the
  files that its tasks' `inputs` name outside the package, and the `extra`
  patterns. Package directories that fill a parent directory collapse into the
  parent's pattern.
- An empty set means a full checkout. A pool with `checkout: full`, a shard
  with a root-package task, a shard that reaches more than `max-share` percent
  of the packages (50 by default), and a config without the key give one.

## Develop

```sh
nix develop                 # links the patched crates and turbo
nix develop -c cargo nextest run --workspace
nix fmt
nix flake check
```

`AGENTS.md` has the full workflow and the code rules.

## How the turbo patches work

turbo's crates are path dependencies on `.enter-the-dev-shell/turborepo-patched`:
Nix takes the tag from the `turborepo` flake input and applies the patches in
`patches/turborepo/` to it, and the dev shell links the result.
`nix run .#edit-turbo` prints a throwaway checkout with the patches as commits,
`nix run .#export-turbo-patches -- <path>` saves its commits back as patches,
and `nix run .#bump-turbo` finishes a move of the `turborepo` input to a new tag.
Nothing upstream lives in the repository tree.

## Releases

A tag runs the release workflow. It builds the static binary for
x64 and arm64 and commits it into the action with the files from
`nix build .#action`. The action's git SHA pins the binaries, so there is no
download and no checksum.
