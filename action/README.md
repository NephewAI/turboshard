# turboshard

Shards Turborepo tasks across GitHub Actions runners by cache misses, task tags and live runner capacity. One action, four commands, chosen by the `command` input.

| Command | Runs in | Does |
| --- | --- | --- |
| `plan` | The plan job | Hashes the graph, asks the remote cache, probes capacity, plans, and writes the matrices |
| `run` | Each shard | Runs the shard's tasks in one in-process turbo run, shortest first, and stores failures for the gate |
| `gate` | The gate job | Gives the required check its verdict from every job's result |
| `install` | Anywhere | Puts the binary on `PATH` and outputs its path as `bin` |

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
      matrix: ${{ fromJSON(needs.plan.outputs.matrices).default }}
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
        with: { command: gate, needs: "${{ toJSON(needs) }}" }
```

## Configuration

The config file, `.github/turboshard.yml` by default, is described by the published JSON Schema and the Pkl package; see the config reference in the turboshard docs.

## Permissions

`gate` needs `actions: read` for the runs list, and turbo's token (`TURBO_TOKEN`, `TURBO_TEAMID`) for the remote cache. `plan` reads runner and workflow-run APIs with `github-token`, which defaults to the job's token.

## Exit codes

| Exit | Meaning |
| --- | --- |
| 0 | A plan, including an empty one; a shard whose tasks all passed; a gate that passed |
| 1 | A task or a setup failed in `run`, or the gate failed |
| 2 | A config, tag, template or input error |
| 3 | A task has no eligible pool, or a group can't fit under `max` |
| 4 | turbo failed or disagreed: a version mismatch, a graph error, or a hash mismatch |
| 70 | Anything else: a bug, or a service such as GitHub failing past its retries |

## How it installs

The action is a composite action generated from the binary's input and output types. Its one step downloads the build for the runner and the repository's exact turbo version (from `package.json`), checks its SHA-256 against `checksums.json`, caches it under `$RUNNER_TOOL_CACHE`, and runs it. v1 runs on Linux x64 and arm64.
