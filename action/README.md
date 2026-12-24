# turboshard

Shards Turborepo tasks across GitHub Actions runners by cache misses, task tags (from turbo.json) and live runner capacity. One action, five commands, chosen by the `command` input.

| Command        | Runs in                         | Does                                                                                                                                                         |
| -------------- | ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `plan`         | The plan job                    | Hashes the graph, asks the remote cache, probes capacity, plans, and writes the matrices                                                                     |
| `run`          | Each shard                      | Reads its tasks from the stored plan, runs its setups and tasks in one in-process turbo run, longest remaining chain first, and stores failures for the gate |
| `checkout-set` | Each shard, before the checkout | Reads the shard's sparse-checkout set from the stored plan and outputs it as `sparse`                                                                        |
| `gate`         | The gate job                    | Gives the required check its verdict from every job's result                                                                                                 |
| `install`      | Any job                         | Puts the binary on `PATH` and outputs its path as `bin`                                                                                                      |

## The smallest workflow

```yaml
jobs:
  plan:
    runs-on: ubuntu-latest
    outputs:
      matrices: ${{ steps.plan.outputs.matrices }}
      empty: ${{ steps.plan.outputs.empty }}
    steps:
      - uses: actions/checkout@v4
      - id: plan
        uses: nephewai/turboshard@v1
        with: { command: plan }
        env: { TURBO_TOKEN: "${{ secrets.TURBO_TOKEN }}", TURBO_TEAMID: "${{ vars.TURBO_TEAMID }}" }
  shard:
    needs: plan
    if: needs.plan.outputs.empty != 'true'
    strategy:
      fail-fast: false
      matrix:
        include: ${{ fromJSON(needs.plan.outputs.matrices).default }}
    runs-on: ${{ matrix.runs-on }}
    steps:
      - uses: actions/checkout@v4
      - uses: nephewai/turboshard@v1
        with: { command: run, shard: "${{ toJSON(matrix) }}" }
  check:
    needs: [plan, shard]
    if: ${{ always() }}
    runs-on: ubuntu-latest
    permissions: { actions: read }
    steps:
      - uses: nephewai/turboshard@v1
        with:
          command: gate
          results: ${{ toJSON(needs.*.result) }}
          plan-result: ${{ needs.plan.result }}
```

## Inputs and outputs

`command` picks the command. Each input below belongs to one command. An empty input is unset. `plan` reads `github-token`, which defaults to the job token.

### plan

| Input           | Does                                                                        |
| --------------- | --------------------------------------------------------------------------- |
| `config`        | Path of the YAML config file, `.github/turboshard.yml` by default           |
| `profile`       | Key of `profiles` that names the pools this run can use, `default` if unset |
| `runner-groups` | Runner groups this run can use; see below                                   |
| `max`           | Replaces the config's `max` for this run, 1-256                             |
| `scope`         | `all` or `affected`; see below                                              |
| `shards`        | Runners per job group; see below                                            |
| `vars`          | Template variables, one `key=value` per line                                |
| `force`         | `true` plans every task, past the remote cache                              |
| `defer-to`      | Run id of an in-flight run whose same tasks this run leaves out             |
| `explain`       | Task ids whose placement to explain in the log, space-separated             |

| Output     | Holds                                                                                                                                                                                                                                                 |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `matrices` | One array of routed shards per job group, as a JSON object: each has the shard's `name`, `group`, `index`, `pool`, `runs-on`, `needs`, `has`, `plan` (where the plan job stored the plan: its `attempt`, `step` and `store`) and `list`, and no tasks |
| `counts`   | Shards per job group, as a JSON object                                                                                                                                                                                                                |
| `empty`    | `true` when nothing needs to run                                                                                                                                                                                                                      |
| `tasks`    | The planned task count                                                                                                                                                                                                                                |
| `seconds`  | The planned seconds                                                                                                                                                                                                                                   |
| `left`     | With `defer-to`, the routed shards to run if the other run fails; each runs every task it holds, dependencies included                                                                                                                                |
| `skipped`  | With a plan hook's `skip`, the reason; the plan holds nothing                                                                                                                                                                                         |
| `deferred` | With a plan hook's `defer`, the reason; the plan holds nothing                                                                                                                                                                                        |

Keys that a plan hook writes besides its decisions are outputs too; see Plan hooks.

### run

| Input           | Does                                                               |
| --------------- | ------------------------------------------------------------------ |
| `shard`         | The shard's matrix entry, as `toJSON(matrix)`; required            |
| `config`        | Path of the config file, for its setups                            |
| `force`         | `true` when the plan was forced; shards pass `--force`             |
| `needs-context` | The `needs` context that hooks and setups read, as `toJSON(needs)` |
| `vars-context`  | The `vars` context that hooks and setups read, as `toJSON(vars)`   |

`run` outputs `failed`, the ids of the tasks that failed, space-separated, and the setup outputs described under Setups.

### gate

| Input         | Does                                                   |
| ------------- | ------------------------------------------------------ |
| `results`     | Every needed job's result, as `toJSON(needs.*.result)` |
| `plan-result` | The plan job result, as `needs.plan.result`            |
| `pass`        | Passes with this message, without judging the jobs     |
| `fail`        | Fails with this message; wins over `pass`              |

### install

No inputs. It outputs `bin`, the path of the binary.

## Configuration

The published JSON Schema and the Pkl package describe the config file, `.github/turboshard.yml` by default. The turboshard docs hold the config reference.

## Scope and shards

`scope` sets which tasks a `plan` keeps, and overrides the config's `select.run` for that run. `all` keeps every planned task, and `affected` keeps the tasks in the affected scope. The affected scope diffs against the config's `select.base`, or the event's base when that is unset. Empty keeps the config's choice, and any other value fails. `TURBO_SCM_BASE`, read as turbo reads it, overrides that base when it is set and not empty, so a script can pick the base in the step's `env`.

`shards` sets how many runners each job group starts. `auto`, the default, uses the planner's formula. A whole number from 1 to 256 fixes the count in each group, and `per-task` starts one runner per unit, which is one task unless tasks must share a shard. `max` still caps every count, and each class keeps at least one runner. Any other value fails.

`runner-groups` lists the runner groups that this run can use, each as `name` or `name@factor`. A pool whose `capacity` names another `runner-group` takes no shards, and a factor replaces the `time-factor` of the group's pools. Pools without a runner group stay. Pass a repository variable to switch a machine off without a commit:

When no pool that a shard can use has a free runner, the shard queues on the one that would start it soonest: the jobs that already wait there, over its online runners, times its `time-factor`. A pool with no runner online takes none while another has some. `on-full: fail` stops the plan instead.

```yaml
runner-groups: ${{ vars.SELF_HOSTED_GROUPS }} # such as: epyc trx@2.2 spark@1.75
```

## Start order

A run stops at its first failed task, so a runner wastes the least time when the tasks likely to fail start first. A task's cost per failure is its expected duration divided by its failure probability. Among the ready tasks, those whose cost per failure is under `failure-threshold` start first and the rest follow, each group by critical-path rank.

`failure-rates` maps task names and `package#task` ids, which beat names, to a probability strictly between 0 and 1; `default` is the probability of every other task and is 0.001 when left out. `failure-threshold` is whole seconds and is 0 when left out, which starts none first. A threshold of 0 promotes nothing, so the order is rank first whatever the rates; with a threshold set, a cheap task with the default probability starts first too. The matrix lists each shard's tasks in start order and marks those that start first with `promotion: true`.

```yaml
failure-rates:
  check:migration-fork: 0.188
  "@nephew/web#test:web:demo": 0.085
  default: 0.001
failure-threshold: 600
```

## Task memory

A runner starts as many tasks at once as its pool's `concurrency`, whatever memory they need. With `task-ram` in the config, a task also waits until its memory fits beside the running tasks, in the pool's `cpus` times `ram-per-cpu` gigabytes, less one that stays free for the system and for what the setups start. Small tasks then fill every place while large ones take their share.

`task-ram` maps task names and `package#task` ids, which beat names, to the whole gigabytes a task needs at its peak; `default` is the need of every other task and is 1 when left out. The most urgent ready task goes first, and no other task passes it while it waits. A task that needs more than the whole runner runs alone, and a batch needs what its most urgent member needs. The planner counts the memory too, so it gives a runner fewer large tasks.

```yaml
task-ram:
  build: 4
  "@nephew/web#test:web:demo": 4
  default: 2
```

## Sparse checkouts

A shard needs only the files its tasks read, and a full checkout of a large repository costs seconds on every shard. With `sparse-checkout` in the config, each shard has a sparse set. The matrix does not carry it: GitHub limits all of a job's outputs together to 1 MiB, so the matrix holds only what starts and routes the job. The set sits in the plan that the plan job stores (see below), and the `checkout-set` command reads it before the checkout:

```yaml
- id: set
  uses: nephewai/turboshard@v1
  env: { TURBO_TOKEN: "${{ secrets.TURBO_TOKEN }}", TURBO_TEAMID: "${{ vars.TURBO_TEAMID }}" }
  with: { command: checkout-set, shard: "${{ toJSON(matrix) }}" }
- uses: actions/checkout@v4
  with:
    sparse-checkout: ${{ steps.set.outputs.sparse }}
    sparse-checkout-cone-mode: false
```

The step needs the variables that reach the cache named in the matrix entry's `plan.store` (see below), and no repository files. It makes one read from the cache, with no hashing, and sets the `sparse` output. It fails, naming the cache, the run and the attempt, when the cache holds no plan for the run, or the plan has no such shard. `run` reads its tasks from the same plan. The plan job stores the plan before it sets its outputs, so no shard can start before it exists. A shard job that GitHub re-runs reads the plan of the attempt that planned it, which its matrix entry names in `plan.attempt`.

A shard's set holds these patterns, without repeats:

- The `base` patterns, for the files that every task can read, such as `/**/package.json`, `/package.json`, `/**/turbo.json`, the lockfile and `/.github/`. Every shard's `install` needs the manifests of all workspace packages, so keep them here.
- The directory of each task's package, written `/path/to/package/`, and of every workspace package it depends on. This covers the tasks of the shard and the tasks they wait for, because turbo hashes a task from the files of its dependencies too. When every package directory under a parent directory is in the set, and there are at least two, the parent's pattern replaces them, as `/packages/`, and the same holds up the tree. That checks out the parent's other files too, but never leaves out a package the shard needs.
- The files that a task's `inputs` name outside its package, such as `$TURBO_ROOT$/migrations/**`, as a directory pattern up to the first glob.
- The `extra` patterns of the tasks and packages in the shard, for tasks that read files they do not declare. `extra.tasks` has task names or `package#task` ids as keys, and `extra.packages` has package names.

```yaml
sparse-checkout:
  base: [/**/package.json, /package.json, /**/turbo.json, /pnpm-lock.yaml, /.github/]
  max-share: 50 # percent of the workspace's packages; the default
  extra:
    tasks: { "check:migration-fork": [/migrations/] }
    packages: { "@acme/web": [/fixtures/] }
pools:
  box: { runs-on: box, checkout: full } # persistent runners keep a full checkout
```

A shard with a root-package task, or with a package that turbo did not place, gets an empty `sparse` and checks out everything. So does a shard whose tasks reach more than `max-share` percent of the workspace's packages, from 1 to 100 and 50 by default, because a set that large saves little. A pool with `checkout: full` does the same, and so does every pool when the key is absent. Keep a full checkout on persistent runners, because a sparse checkout left behind makes the next job start over.

A shard's task hashes equal the plan's when the set holds every declared input. A shard whose hash differs fails with a hash mismatch. Add the files that a task reads without declaring them as `extra` patterns.

## Cost first, then speed

Runner sizes are fixed, so the lever is where the work runs. Self-hosted boxes cost nothing per minute. A hosted pool such as StarSling costs money. Mark a box pool `cost: 0`. Give it a higher `priority` than the paid pools so that it fills first.

Recorded durations are in seconds of the reference runner, usually the paid pool. A box is often slower. Set `time-factor` in the pool's `shard` to say by how much, from 0.1 to 10. It defaults to 1.0. A factor of 1.3 means that a task of 100 seconds on the reference runner takes 130 seconds here. The planner scales each task by its pool's factor. It does so in the finish estimates, in a shard's `seconds` and in the runner count. It does not scale `setup-seconds`, which is network time.

`plan` also reads which pool ran each task in the recent plan. It divides the recorded duration by that pool's factor. A slow box then does not make a task look heavy everywhere. A plan stored without a pool, or a pool that the config no longer has, counts as 1.0.

`plan` takes the recent plan from the first tier that has one. The tiers are this branch's runs, the base branch's runs, the default branch's pushes and the merge queue. An entry of the merge queue takes the runs of its pull request for the first tier. For that, the job needs `pull-requests: read`. The base branch comes from `GITHUB_BASE_REF`. Pushes and pull requests on the default branch skip that tier. A stacked pull request finds the plan of the branch below it. The log line names the tier that gave the plan.

`wall-target-seconds` is the time that each shard must finish within. With it, the planner fills the `cost: 0` pools first. Each free runner takes as much work as finishes within the target at its factor and concurrency. The paid pools get only what is left, packed evenly. Without the key, the planner packs all shards evenly. A class of tasks with no paid runner stays even whatever the target, because balancing free runners costs nothing.

`min-shard-seconds` is the least planned work for each runner of an `auto` group, in whole seconds. It defaults to 300. On a fixed fleet the cost is machine time and the queue that other runs wait in. Every shard pays 30 to 40 seconds of start-up for job setup, checkout and installs. A small run spread over 32 shards pays that 32 times and holds 32 runners.

The planner caps a group's shard count at its planned seconds divided by this minimum. It always plans at least one shard. The planned seconds use the best pool's `time-factor`, because that is the time a runner is busy. They do not divide by `concurrency`. The cap works with `max` and the free runners. The count is the least of these caps and the duration formula. A fixed `shards` count or `per-task` keeps its count. `0` turns the minimum off.

```yaml
wall-target-seconds: 600
min-shard-seconds: 300
pools:
  box:
    runs-on: [self-hosted, box]
    capacity: { repo-runners: true, labels: [box] }
    priority: 100
    cost: 0
    shard: { concurrency: 2, time-factor: 1.3 }
  hosted:
    runs-on: ubuntu-latest
    priority: 50
    cost: 1
```

## Batching

A `batch` entry keyed by a task name makes the ready tasks of that name in a shard run one tool invocation, and splits its report back per task. Each task stays a turbo task with its own cache, log, gate and cancel-on-failure. Only its command is replaced: its output is its own share of the report, and its exit code is its own verdict. A batch holds one slot.

A ready member does not start alone. It waits in a pool of its task name's members, and its slot goes to other ready work. The pool starts one batch when it holds `max-members`, when no other member can still become ready in the shard (each is pooled, or waits on a failed task), or when a free slot has no other ready task to take it. The run logs how many members each definition found, each batch with its member count, and each member that ran alone with the reason.

```yaml
batch:
  lint:
    script: "tool --check" # optional: the exact package script text that makes a task a member
    run: "tool --format checkstyle {dirs}" # runs once from the repository root; {dirs} is the members' package directories
    format: checkstyle # the report format that splits the output
    fail-on: error # optional: error (default) or warning, the least serious entry that fails a member
    tail: "node ../../scripts/more-checks.js" # optional: runs per member afterwards, when the batch found nothing in it
    max-members: 16 # optional, default 16
```

`checkstyle` reads Checkstyle XML, which ESLint, Oxlint, ktlint, SwiftLint and Stylelint can write. A file belongs to the member whose package directory is the longest prefix of its path, and a member fails when it has an entry at or above `fail-on`: an error entry by default, or a warning entry too with `fail-on: warning`. Set `warning` when the tool exits 1 on warnings, such as with its warnings denied, because the exit must agree with the report. A member's own entries are its log, one `file:line:column severity message (rule)` line each.

`run` and `tail` see the same `PATH` additions as a package script, so they find a tool in `node_modules/.bin` by its plain name. `run` starts at the repository root and gets the `node_modules/.bin` of the root. A `tail` starts in its package directory and gets the `node_modules/.bin` of that package, then that of the root. npm and bun also add each directory between them, as they do for a script. When turbo does not know the package manager, it adds the package directory and the root. The directories go in front of the `PATH` of the run.

Every member runs its own command when one of these happens:

- The tool does not start.
- A signal ends the tool.
- The output is not a report.
- A file belongs to no member.
- The exit contradicts the report, such as a failure with no entry at or above `fail-on`.

That costs time, never correctness. Each fallback logs a line, ``batch `lint`: 3 members run alone: <reason>``. A failed `tail` logs its member and its exit.

## Permissions

`gate` needs `actions: read` for the runs list, and turbo's token (`TURBO_TOKEN`, `TURBO_TEAMID`) for the remote cache. `plan` reads runner and workflow-run APIs with `github-token`, which defaults to the job's token.

## Limits

Every input reaches the binary as an environment variable, and Linux caps each at 128 KiB (`MAX_ARG_STRLEN`). A step whose input is larger cannot start. That is why `gate` takes `results` and `plan-result` rather than `toJSON(needs)`, which carries the plan job's `matrices` output and passes 128 KiB on a large repository. `shard: ${{ toJSON(matrix) }}` is one matrix entry and stays small. `command: run` without `shard` fails naming the input.

GitHub also limits all of a job's outputs together to 1 MiB. A matrix entry therefore holds no tasks, hashes, environment or sparse set, so the plan job's outputs grow with the number of shards and never with the number of tasks. Each shard reads the rest from the stored plan, which `run` and `checkout-set` reach as the entry's `store` says. If the outputs ever passed 960 KiB, the plan fails with a message that names their size.

The plan job stores the plan in the turbo remote cache when the run has one (`TURBO_TOKEN` with `TURBO_TEAMID` or `TURBO_TEAM`, and remote reads or writes not switched off in `turbo.json`), and otherwise in the Actions cache, which every run has. It names the choice in each matrix entry's `plan.store`, `turbo` or `actions`, so a shard reads the plan from where the plan job wrote it. Each plan is keyed by the run id, the attempt, and the plan step, which is `GITHUB_JOB` with `GITHUB_ACTION`, so the plan jobs and plan steps of one run each store a plan of their own. The runner exposes nothing more to tell apart one reusable workflow called twice from one run, so call it only once per run if it holds a plan step. Jobs of one run share a cache scope, so the shards read what their own plan job wrote, in a pull request too. Only a JavaScript action's step gets the cache service's address and token, which is why the action is one. The plan fails when it can store the plan in neither cache, and a plan that only reached the runner's own disk never counts as stored.

## Setups

A shard's setups from `turboshard.yml` are ordinary GitHub actions or steps. `run` runs each one unchanged, with its post step, alongside the shard's tasks, and holds back only the tasks that need that setup. Tasks with no need for a setup run while it runs. Network-bound setup then overlaps CPU-bound tasks, the runner stays busy and the planner estimates shards that way. A setup's `post:` steps run after the tasks, last setup first. GitHub's `@actions/expressions` evaluates the expressions, through a Node helper that ships with the action.

A later job step reads a setup step's output from the turboshard step: `steps.<turboshard step id>.outputs.<step-id>-<name>`. The name joins the setup step's `id` and the output's name with a hyphen, so an output `v` of step `gen` is `gen-v`. `run` writes them at the end of the shard, in step-id then output-name order.

### Contexts

Setup expressions read `github`, `runner`, `env`, `matrix`, `steps`, `needs` and `vars`. A shard's `run` step has no access to `needs` or `vars`, so the workflow passes them in as JSON, the way GitHub evaluates them in the job:

```yaml
- uses: ./action
  with:
    command: run
    shard: ${{ toJSON(matrix) }}
    needs-context: ${{ toJSON(needs) }}
    vars-context: ${{ toJSON(vars) }}
```

An input that is empty gives an empty context. Each input is an environment variable, so the 128 KiB cap under Limits applies: `toJSON(needs)` carries every output of every needed job, including the plan job's `matrices`, so on a large repository pass a smaller context from a job output instead. `secrets` and `strategy` stay out of reach, and a setup that reads them fails its check.

### Background steps

Setup steps take the runner's concurrency keys, and turboshard runs them as the runner does:

- `background: true` on a `run` or `uses` step starts it and moves on. At most 10 background steps run at once, and the rest queue. A background step cannot be inside a composite action.
- `wait: <id>` or `wait: [<id>, ...]` blocks until those background steps end. `wait-all:` (no value, or a boolean) blocks until every background step that no step has waited for ends. Ending a wait applies the step's outputs and its `GITHUB_ENV` and `GITHUB_PATH` writes, which no step sees before. An id that names no running step is ignored.
- A background step that fails fails the setup at the `wait` or `wait-all` that includes it, unless it has `continue-on-error`. Steps in between run as usual, and a wait step always runs, so it takes no `if`.
- `cancel: <id>` stops one background step: its process group gets `SIGINT`, then `SIGTERM` after 7.5 s and `SIGKILL` after another 2.5 s. The step ends `cancelled`, which is no failure, and `steps.<id>.outcome` reads `cancelled`. A step that failed before the cancel still fails the setup.
- `steps.<id>.outcome` and `steps.<id>.conclusion` of a background step exist only after a wait or cancel for it.
- `parallel:` takes a list of `run` and `uses` steps, which run as background steps and are followed by a wait for exactly those steps. A failure in one fails the setup at the end of the group unless that step has `continue-on-error`. The steps' outputs appear after the group. A group cannot hold `wait`, `cancel` or another `parallel`, and takes no other key.
- `wait`, `wait-all` and `cancel` steps take `id`, `name` and `continue-on-error`, as GitHub's workflow schema allows; the runner does not apply `continue-on-error` to them. `if`, `env`, `uses` and `run` are refused there because the schema has no such key.
- A background action's `post` step reads the same env and path as the setup's other post steps.

**A setup is ready**, and its gated tasks start, when its `steps` have run, which includes every background step ending: at the end of `steps`, an implicit `wait-all` waits for the background steps that no wait ended. The exception is a background step that a `cancel` names in `steps` or in `post`. That step keeps running past the end of `steps`, so a server or a simulator does not hold the setup, and the `cancel` in `post` stops it after the shard's tasks. A failure that such a step had before its cancel fails the setup. To keep a server running past the setup, start it in the background, end `steps` with a step that waits until it answers, and cancel it in `post`.

### Setups turbo needs first

Some setups provide what turbo itself needs before it can start any task: the package manager it looks up once on its own `PATH`, or files that its hashing reads. List them under the top-level `before-tasks`:

```yaml
before-tasks: [node, cutoff]
capabilities:
  node: { steps: [...] }
  cutoff: { after: [node], steps: [...] }
```

A listed capability is an ordinary setup with the same steps, `after:` order, `post:` steps and summary, and every setup still starts when the shard starts. `run` does not start turbo's run, with its hashing, cache lookups and task spawning, until every listed setup that the shard runs is ready. Their `GITHUB_ENV` and `GITHUB_PATH` writes then reach turbo's own environment and every task, whether or not the task has a `needs:` tag for them. If one fails, turbo never starts, the shard fails as a failed setup does, and the post steps still run.

Each entry must be a capability with `steps`; any other name fails when the config loads. The planner adds the listed setups to every shard whose pool lacks them, and counts their time before all of the shard's work, since no task overlaps them.

## Plan hooks

Merge-queue, run-ahead and stack logic is yours. A plan hook is a list of workflow steps, with the same `run`, `uses`, `if`, `id`, expressions, `post` and failure handling as a setup, that `plan` starts at once and runs beside its hashing and GitHub reads. Hooks run at the same time as each other too; a step can read `steps.<id>.outputs` of another hook's step, and then waits for it.

```yaml
plan-hooks:
  queue:
    steps:
      - uses: actions/create-github-app-token@<sha>
        id: token
        with: { app-id: "${{ vars.APP_ID }}", private-key: "${{ secrets.APP_KEY }}" }
      - run: ./.github/turboshard/queue.sh # writes skip=<why> when the queue already covers this run
        env: { GH_TOKEN: "${{ steps.token.outputs.token }}" }
pools:
  box:
    capacity: { runner-group: trx, token-from: queue.token } # the probe waits for the hook
```

**A hook's outputs** are what its steps write to `GITHUB_OUTPUT`: the union over its top-level steps, a later write winning. The plan's hook outputs are the union over hooks in name order, a later hook winning. Names compare without regard to case. These keys decide, and an empty value counts as unset:

| Key              | Does                                                                                               |
| ---------------- | -------------------------------------------------------------------------------------------------- |
| `fail=<reason>`  | Fails the plan with the reason, exit 1; beats every other key                                      |
| `skip=<reason>`  | Plans nothing: `matrices` and `counts` are `{}`, `empty` is `true`, and `skipped` holds the reason |
| `defer=<reason>` | The same, with the reason in `deferred`; the run is left to be deferred                            |
| `defer-to=<run>` | As the `defer-to` input. It must equal the input when both are set                                 |

Every other key passes through as an output of the plan step, unless it is named like one of the plan's own outputs, which fails the plan. GitHub documents that an output missing from `action.yml` can still be set and used, so read a pass-through key as `steps.<plan step id>.outputs.<key>`, and forward it with a job `outputs:` entry as usual.

`plan` waits for the hooks only where it needs them: before it plans and writes its outputs, and, for `token-from` and `defer-to`, in the probe or the lookup that uses them. When a hook says `skip` or `defer`, the plan ends without waiting for the cache check. A failed hook step fails the plan; hook `post` steps run at the end of the plan whatever its result. Each hook's duration is logged as `ran plan hook <name>`.

**A hook with `when: traces-changed`** starts later, once the recorded traces are judged (`traces.skip` must be `on` or `shadow`), and only when some tasks would be skipped if files they read had not changed. `TURBOSHARD_CHANGED_TASKS` names a JSON file that lists them, and the hook answers with the output `unaffected`, a JSON list of the ids of the tasks that those changes cannot affect. The plan leaves these out as if their traces held.

```yaml
plan-hooks:
  schema:
    when: traces-changed
    steps:
      - run: echo "unaffected=$(node scripts/unaffected.ts "$TURBOSHARD_CHANGED_TASKS")" >> "$GITHUB_OUTPUT"
```

```json
[
  {
    "task": "@acme/shop#test",
    "directory": "libs/shop",
    "hash": "0f1e2d3c4b5a6978",
    "changed": ["migrations/0042_orders.sql"]
  }
]
```

`changed` holds every path the task read that the commit has otherwise, and `hash` is where turbo's cache keeps what the task made when it was recorded. The packages that the task loaded are unchanged. A task is not listed when a recent run, or the last attempt of this one, set out to run it at the hash it has now and left no pass. A hook that fails, or that names a task it was not asked about, is ignored with a warning, so those tasks run. A fleet's `token-from` cannot name such a hook, and a hook that starts with the plan cannot read its steps; it can read theirs.

`token-from: <hook>.<output>` in a pool's `capacity` takes the probe token from a hook output instead of `token-env` or `github-token`; naming both `token-from` and `token-env` fails when the config loads, as does a hook that is not defined. Step ids are unique across the hooks, and are separate from the setups' ids.

## Failures

A failed command prints its error, raises an error annotation and exits 1. Otherwise it exits 0.

## How it launches

The action is a `node24` action whose `action.yml` is generated from the binary's input and output types. `index.ts`, which Node runs without a build step, decompresses the brotli binary `bin/linux-x64/turboshard.br`, `bin/linux-arm64/turboshard.br` or `bin/darwin-arm64/turboshard.br` that matches the runner into `$RUNNER_TEMP/turboshard-<hash>` (reused when it exists, written by rename so parallel jobs never collide) and replaces itself (`process.execve`) with it, so the binary is the step's process, gets the runner's signals directly, and keeps the job's whole environment, because only a JavaScript action gets the runtime variables, such as `ACTIONS_RUNTIME_TOKEN`, that `actions/cache` needs. The static binaries for Linux x64 and arm64 and the macOS arm64 binary, which links only the system libraries in `/usr/lib` and `/System`, ship inside the action, so a run downloads nothing, and the action's git SHA pins its content. The binaries link the turbo version the flake input pins. Other operating systems and architectures fail with an error. Each Linux folder also holds `trace-shim.so`, the preload that records the files a task reads; the launcher gives its path to the binary in `TURBOSHARD_TRACE_SHIM`, and macOS has none, so its tasks go unrecorded.
