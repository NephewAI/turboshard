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
- `nix` holds the build, checks and lint modules; `ast-grep-rules` and
  `rule-tests` hold the code rules and their tests.
- `pins` has one directory per supported turbo version, and
  `patches/turborepo` the fork's patches for each.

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
Nix fetches the pinned tag and applies the patches in
`patches/turborepo/<version>/` to it, and the dev shell links the result.
`nix run .#edit-turbo` prints a throwaway checkout with the patches as commits,
`nix run .#export-turbo-patches -- <path>` saves its commits back as patches,
and `nix run .#pin-turbo -- <x.y.z>` carries the patches to a new turbo version.
Nothing upstream lives in the repository tree.

## Releases

A tag runs the release workflow. It builds the newest pin's static binary for
x64 and arm64 and commits it into the action with the files from
`nix build .#action`. The action's git SHA pins the binaries, so there is no
download and no checksum.
