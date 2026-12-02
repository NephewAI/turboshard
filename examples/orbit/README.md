# orbit

A pnpm workspace of four packages (`core`, `db`, `web`, `e2e`) on two pools: a fixed self-hosted fleet (`box`, limited by its runner group's free runners) and GitHub-hosted overflow. It shows capabilities too: `db` is tagged `needs:postgres`, which starts PostgreSQL through a local composite action, and `e2e` is tagged `needs:browser`, which installs Playwright's Chromium first.

Copy `.github/` into a repository like this one. To run the tasks without sharding, with `postgresql` on `PATH` and `PGHOST`, `PGUSER` and `PGDATABASE` pointing at it:

```sh
pnpm install && pnpm exec turbo run lint typecheck test test:e2e
```

The workflow needs the `RUNNER_READ_TOKEN` secret, a token that may read the `orbit` runner group.
