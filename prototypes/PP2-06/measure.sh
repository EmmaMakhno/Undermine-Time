#!/bin/sh
# Runs every command of docs/measurements/PP2-06.md on this Linux machine, each Godot run under
# the shared lock /home/user/measure.lock.
#   sh prototypes/PP2-06/measure.sh            rule check, tests, autoplay
#   sh prototypes/PP2-06/measure.sh pictures   the seven pictures docs/measurements/PP2-06-*.png
#   sh prototypes/PP2-06/measure.sh export     the Windows build in prototypes/PP2-06/build/
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
export PATH="$HOME/.local/bin:$PATH"
python3 "$HERE/gen_rules.py" --check
flock /home/user/measure.lock godot --headless --path "$HERE" --import >/dev/null 2>&1 || true

case "${1:-}" in
pictures)
    for s in base_above level_multi tools support_before tower_after collapsing cut_above; do
        name=$(echo "$s" | tr '_' '-')
        PICTURE_SIZE=1920x1080 PICTURE_FRAMES=${PICTURE_FRAMES:-8} PICTURE_TIMEOUT=600 \
            flock /home/user/measure.lock "$ROOT/tools/picture/render.sh" \
            "$HERE/shots/$s.tscn" "$ROOT/docs/measurements/PP2-06-$name.png"
    done
    ;;
export)
    mkdir -p "$HERE/build"
    flock /home/user/measure.lock godot --headless --path "$HERE" \
        --export-release "Windows Desktop" "$HERE/build/PP2-06.exe"
    (cd "$HERE/build" && rm -f PP2-06-windows.zip && zip -q PP2-06-windows.zip PP2-06.exe \
        && sha256sum PP2-06-windows.zip && ls -l PP2-06-windows.zip)
    ;;
*)
    flock /home/user/measure.lock timeout 300 godot --headless --path "$HERE" \
        --script res://tests/run_tests.gd 2>&1 | grep -E "tests:|FAIL"
    flock /home/user/measure.lock timeout 600 godot --headless --path "$HERE" -- --autoplay \
        2>&1 | grep "autoplay:"
    ;;
esac
