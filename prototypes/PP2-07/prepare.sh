#!/usr/bin/env bash
# Copies spec/params.toml into the project, so that the game reads the rule values
# from it (CLAUDE.md rule 5) also in the exported build, which has no repository.
# Run before every run, picture or export. The copy is not committed (.gitignore).
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cp "$HERE/../../spec/params.toml" "$HERE/params.toml"
