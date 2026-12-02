# acme-ui

The smallest runnable setup: a pnpm workspace of three TypeScript packages (`tokens`, `button`, `card`), one GitHub-hosted pool and the `ci` group task, which has no script, so turboshard plans its `build`, `test`, `lint` and `typecheck` dependencies.

Copy `.github/` into a repository like this one. To run it:

```sh
pnpm install && pnpm exec turbo run ci   # the tasks, without sharding
```

The workflow plans the tasks, runs each shard with `nephewai/turboshard@v1` and ends with a `ci` job to require in branch protection.
