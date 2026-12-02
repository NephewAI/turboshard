# What the act check must provide for the runnable examples

Two examples run under act: `examples/acme-ui` and `examples/orbit`. `examples/nephew` and `examples/reference` do not (nephew has its own shadow run; reference is a config reference). Each example is a self-contained pnpm workspace with a committed `pnpm-lock.yaml`, so the check copies the directory, runs `git init` and commits it (turbo needs a git repo), and runs its `.github/workflows/ci.yml` on a `push` event. `act -l` parses both workflows; a dry run `act -n` cannot go further than the plan job because the shard matrix is the plan's output. Neither workflow reads `strategy.job-index`.

## Both examples

Binaries on `PATH`: `nodejs_24` (24.x; the launcher needs `process.execve`), `pnpm_10` (10.34.7, as `packageManager` in each root package.json says), `git`, `bash`, `coreutils`, `gnugrep`, `gnused`, `findutils`, `gawk`, `which`, `gnutar`, `zstd`. Turbo itself is linked into the turboshard binary, so the `turbo` npm binary is never started, but `pnpm install` still has to unpack it.

pnpm store: `pnpm_10.fetchDeps` over each example's `pnpm-lock.yaml` (`fetcherVersion = 3`; hash per example), unpacked and exported as in the spike (`npm_config_store_dir`, `npm_config_offline=true`). The lockfile pulls turbo's platform packages for every OS, so the store is large; `supportedArchitectures` in the check's copy of `pnpm-workspace.yaml` would shrink it, and the examples leave it out because users copy them.

Third-party actions, fetched by Nix (`fetchFromGitHub`) and mapped with `--local-repository <owner/repo@ref>=<path>`; the refs are written exactly as in the workflows, and each tag exists on GitHub (checked with `git ls-remote --tags`):

| Action                  | Ref      | How to satisfy it                                                                      |
| ----------------------- | -------- | -------------------------------------------------------------------------------------- |
| `actions/checkout`      | `v7.0.1` | fetched source                                                                         |
| `pnpm/action-setup`     | `v6.1.1` | a stub that only runs `pnpm --version`, as in the spike (pnpm is already on `PATH`)    |
| `actions/setup-node`    | `v7.2.0` | fetched source with Node 24 in the act tool cache, as in the spike                     |
| `nephewai/turboshard`   | `v1`     | the locally built action (`.#action`)                                                  |

`setup-node` runs with `cache: pnpm`, which restores and saves through act's cache server (`--cache-server-addr 127.0.0.1` as in the spike). If that proves flaky offline, the check can patch `cache: pnpm` out of its copy, but the examples keep it because users copy them.

Environment: `GITHUB_API_URL=http://127.0.0.1:<port>` (the mock), `GITHUB_REPOSITORY=<owner>/<repo>` (act derives it from the `origin` remote, so `git remote add origin https://github.com/<owner>/<repo>` in the copy), `RUNNER_TOOL_CACHE` and `AGENT_TOOLSDIRECTORY` as in the spike. `TURBO_TOKEN` and `TURBO_TEAMID` come from `secrets.TURBO_TOKEN` and `vars.TURBO_TEAMID`, which are empty unless the check passes `-s TURBO_TOKEN=...` and `--var TURBO_TEAMID=...`; set both and `TURBO_API=http://127.0.0.1:<port>` through `--env` to use the remote cache mock below.

Mock API routes, GitHub side (the workflow's own repo is `<owner>/<repo>`):

- `GET /repos/<owner>/<repo>/actions/workflows/ci.yml/runs?...` answers `{"total_count": 0, "workflow_runs": []}`. The plan reads recent runs from it, and orbit's `gate` job reads it to look for a newer run (an empty list means none).

Turbo remote cache, when `TURBO_TOKEN` is set. Without a token the cache is local to each job's checkout; then plan and run still work, but the gate cannot read the plan and failed-task lists the shards wrote, so with no token expect it to see an empty plan (not verified here). The mock needs turbo's artifact API, which `vendor/turborepo-upstream/crates/turborepo-vercel-api-mock` already implements and `mock-server.js` can mirror with an in-memory map:

- `GET /v8/artifacts/status` answers `{"status": "enabled"}`.
- `POST /v8/artifacts` with `{"hashes": [...]}` answers `{"<hash>": null}` for a miss or `{"<hash>": {"size": 1, "taskDurationMs": 100, "tag": "..."}}` for a hit.
- `PUT /v8/artifacts/<hash>` stores the body (201 with `"<hash>"`; keeps the `x-artifact-duration` and `x-artifact-tag` headers).
- `GET /v8/artifacts/<hash>` returns the stored body with those headers, or 404.
- `HEAD /v8/artifacts/<hash>` returns 200 with the headers, or 404.
- `POST /v8/artifacts/events` answers 200 (analytics).

All of those accept `Authorization: Bearer <TURBO_TOKEN>` and a `teamId` or `slug` query parameter.

## acme-ui

Nothing beyond the above. One pool, `ubuntu-latest`, mapped with `-P ubuntu-latest=-self-hosted`. The plan emits one `default` matrix whose entries run `runs-on: ubuntu-latest`. The `ci` job is a shell gate and calls nothing.

## orbit

Pools: `box` (`runs-on: [self-hosted, linux, orbit]`, fixed fleet, priority 100) and `github` (`ubuntu-latest`). Map every label act might look up to the host: `-P ubuntu-latest=-self-hosted -P self-hosted=-self-hosted -P linux=-self-hosted -P orbit=-self-hosted`. If the check would rather have no `box` shards, the mock can report every runner busy, since a probe that finds none free sends the work to `github`.

Environment: `RUNNER_READ_TOKEN` is read from `secrets.RUNNER_READ_TOKEN` (`-s RUNNER_READ_TOKEN=test`); any non-empty value will do, the mock does not check it. `{workers}` renders to the pool's `cpus`, which reaches `test` as `TEST_WORKERS`.

Mock API routes for the runner-group capacity probe (`<owner>` is the repository's owner):

- `GET /orgs/<owner>/actions/runner-groups?per_page=100&page=1`

  ```json
  {
    "total_count": 1,
    "runner_groups": [{ "id": 7, "name": "orbit", "inherited": false }]
  }
  ```

- `GET /orgs/<owner>/actions/runner-groups/7/runners?per_page=100&page=1`, six idle runners (the config reserves one):

  ```json
  {
    "total_count": 6,
    "runners": [
      {
        "id": 1,
        "name": "orbit-1",
        "os": "linux",
        "status": "online",
        "busy": false,
        "labels": [
          { "id": 1, "name": "self-hosted", "type": "read-only" },
          { "id": 2, "name": "Linux", "type": "read-only" },
          { "id": 3, "name": "X64", "type": "read-only" },
          { "id": 4, "name": "orbit", "type": "custom" }
        ]
      }
    ]
  }
  ```

  Repeat the runner object with ids 2 to 6. `crates/turboshard/src/actions/api/fixtures/runners-in-group.json` shows GitHub's own shape.

Capabilities, which the shard's `run` starts for the tasks tagged with them (`@orbit/db` carries `needs:postgres` and `@orbit/e2e` carries `needs:browser`, both in their `turbo.json`):

- `postgres` runs `.github/actions/postgres`, a composite action that uses `initdb`, `pg_ctl` (and with them `psql` for debugging) from `PATH`, or `/usr/lib/postgresql/*/bin` on a GitHub-hosted image. It starts a private-socket server under `$RUNNER_TEMP/orbit-pg` and exports `PGHOST`, `PGUSER` and `PGDATABASE`. The check needs `postgresql` on `PATH` (nixpkgs `postgresql`, 17 or 18), and `$RUNNER_TEMP` short enough for a Unix socket path (under about 80 characters), and a non-root user, since `initdb` refuses root. No network, no Docker. I ran this action's script and the `@orbit/db` test against `postgresql-18.7`; both pass.
- `browser` runs `pnpm --filter @orbit/e2e exec playwright install chromium`. The example pins `playwright@1.64.1`, which must equal the version of nixpkgs' `playwright-driver` in the check's nixpkgs (1.64.1 at the spike's locked rev `c555305`; if the check bumps nixpkgs, bump `packages/e2e/package.json` and relock). Put `playwright-driver.browsers` in a writable directory of symlinks (`cp -rs ${browsers}/. $TMPDIR/browsers`, then `chmod -R u+w` the directories) and export `PLAYWRIGHT_BROWSERS_PATH=$TMPDIR/browsers` and `PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=true`: `install` then finds Chromium present and downloads nothing, but it still writes a lock file into the browsers directory, which the read-only store path would refuse. Chromium may want `FONTCONFIG_FILE` pointing at an empty fonts config in the sandbox. I did not run the end-to-end test here (no `nix build` in this phase), so this part is untested.

The example's workflow does not pass `--with-deps`, because the hosted and self-hosted images already carry Chromium's system libraries.
