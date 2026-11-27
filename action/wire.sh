#!/usr/bin/env bash
# Points the generated outputs at the step that runs the binary: ghactions names it cargo-run.
set -euo pipefail

sed -i 's/steps\.cargo-run\.outputs/steps.install-script.outputs/' "${1:?usage: wire.sh action.yml}"
