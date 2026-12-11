#!/usr/bin/env bash
# Exports the Windows x86_64 build (preset "Windows Desktop", pck embedded in the exe)
# and zips it. Output: prototypes/PP2-07/build/ (not committed).
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
"$HERE/prepare.sh"
mkdir -p "$HERE/build"
rm -f "$HERE/build/PP2-07-art-test.exe" "$HERE/build/PP2-07-art-test.zip"
flock /home/user/measure.lock godot --headless --path "$HERE" --export-release "Windows Desktop" "$HERE/build/PP2-07-art-test.exe"
(cd "$HERE/build" && zip -q PP2-07-art-test.zip PP2-07-art-test.exe)
ls -l "$HERE/build"
sha256sum "$HERE/build/PP2-07-art-test.zip"
