# acme-ui

The smallest runnable setup is a pnpm workspace of three TypeScript packages (`tokens`, `button`, `card`) and one GitHub-hosted pool. Its `ci` group task has no script, so turboshard plans its `build`, `test`, `lint` and `typecheck` dependencies.

Copy `.github/` into a repository like this one. To run it:

```sh
pnpm install && pnpm exec turbo run ci   # the tasks, without sharding
```

The workflow plans the tasks, runs each shard with `nephewai/turboshard@v1` and ends with a `ci` job to make a required check in branch protection.
