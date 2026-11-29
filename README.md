# turboshard-src

The source of turboshard, which shards Turborepo tasks across GitHub Actions
runners by cache misses, task tags and live runner capacity. Run
`nix build .#action` to make the files of the listed repository; users read
`action/README.md`.

## Layout

- `crates/turboshard-plan` is the pure planner.
- `crates/turboshard-config` is the config file: its shape, spans and names.
- `crates/turboshard-turbo` wraps turbo's graph, cache and shard run.
- `crates/turboshard-setups` runs a shard's setup actions and speaks the
  runner's protocol.
- `crates/turboshard` is the library and the binary: commands, the GitHub
  API and the environment.
- `tests/parity` compares the shared input walk with turbo's own.
- `tests/fixtures`, `tests/e2e` and `examples` hold the fixtures, the end-to-end
  scripts and the worked workflows.
- `action` holds the launcher, the installer and the user documentation. The
  build writes `action.yml` from the `Actions` derive.
- `nix` holds the build, checks and lint modules; `ast-grep-rules` and
  `rule-tests` hold the code rules and their tests.
- `pins` has one directory per supported turbo version, and
  `patches/turborepo` the fork's patches for each.

## Develop

```sh
nix develop                 # links patched crates, vendors turbo
nix develop -c cargo nextest run --workspace
nix fmt
nix flake check
```

`AGENTS.md` has the full workflow and the code rules.

## How the turbo patches work

turbo's crates are path dependencies on `vendor/turborepo`: a checkout of the
pinned tag with the patches in `patches/turborepo/<version>/` applied as
commits. `nix run .#vendor-turbo` makes it, `nix run .#export-turbo-patches`
saves new commits back as patches, and `nix run .#pin-turbo -- <x.y.z>` carries
the patches to a new turbo version. Nix applies the same patch files to the
tag, so builds and checks never read `vendor/`.

## Releases

A tag runs the release workflow. It builds every pin's static binary for x64
and arm64 with `nix build .#release`, gzips them with checksums, and publishes
them with the files from `nix build .#action`. The installer in the action
picks the asset that matches the repository's turbo version.
