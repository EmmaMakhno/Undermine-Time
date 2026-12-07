#!/usr/bin/env bash
# Draws one Godot scene to a PNG file on a machine without a screen (task PP0-06).
#
# Usage:
#   tools/picture/render.sh <scene> <output.png>
#
#   <scene>       path of a .tscn or .scn file. It must lie inside a Godot project, that is,
#                 in a directory that holds project.godot, or below one.
#                 Without arguments the demo scene tools/picture/demo.tscn is drawn to
#                 picture.png in the current directory.
#   <output.png>  path of the PNG file to write.
#
# Settings (environment variables):
#   PICTURE_SIZE    width x height in pixels          default: 1280x720
#   PICTURE_FRAMES  frames drawn before the capture   default: 4
#   PICTURE_TIMEOUT seconds before Godot is stopped   default: 120
#
# Method: Godot runs under a virtual X server (xvfb-run) with the OpenGL compatibility
# renderer; Mesa draws in software (llvmpipe). `godot --headless` cannot be used, because
# its dummy renderer produces no image. See docs/measurements/PP0-06.md.
#
# Needs: godot on PATH (tools/setup.sh), xvfb-run, Mesa with llvmpipe.
# Exit code 0: the PNG file was written. Any other code: it was not.

set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SCENE="${1:-$HERE/demo.tscn}"
OUT="${2:-$PWD/picture.png}"
SIZE="${PICTURE_SIZE:-1280x720}"
FRAMES="${PICTURE_FRAMES:-4}"
TIMEOUT="${PICTURE_TIMEOUT:-120}"

fail() { printf 'render.sh: ERROR: %s\n' "$*" >&2; exit 1; }

command -v godot >/dev/null 2>&1 || fail "godot is not on PATH; run tools/setup.sh"
command -v xvfb-run >/dev/null 2>&1 || fail "xvfb-run is not installed; run tools/setup.sh"
[ -f "$SCENE" ] || fail "scene file not found: $SCENE"

SCENE="$(realpath "$SCENE")"
OUT="$(realpath -m "$OUT")"
mkdir -p "$(dirname "$OUT")"

# Find the Godot project that holds the scene.
PROJECT="$(dirname "$SCENE")"
while [ ! -f "$PROJECT/project.godot" ]; do
    [ "$PROJECT" != "/" ] || fail "no project.godot found above $SCENE"
    PROJECT="$(dirname "$PROJECT")"
done
RES_PATH="res://${SCENE#"$PROJECT"/}"

rm -f "$OUT"
status=0
timeout "$TIMEOUT" \
    xvfb-run --auto-servernum --server-args="-screen 0 ${SIZE}x24" \
    env LIBGL_ALWAYS_SOFTWARE=1 \
    godot --path "$PROJECT" \
        --display-driver x11 \
        --rendering-driver opengl3 \
        --rendering-method gl_compatibility \
        --audio-driver Dummy \
        --resolution "$SIZE" \
        --script "$HERE/capture.gd" \
        -- "$RES_PATH" "$OUT" "$FRAMES" || status=$?

[ "$status" -eq 0 ] || fail "godot ended with exit code $status"
[ -s "$OUT" ] || fail "godot ended without writing $OUT"
echo "render.sh: wrote $OUT"
