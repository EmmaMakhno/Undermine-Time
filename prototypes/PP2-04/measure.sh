#!/bin/sh
# Runs the measurements of docs/measurements/PP2-04.md on this Linux machine, each Godot run
# under the shared lock /home/user/measure.lock. Results go to prototypes/PP2-04/results/.
#   sh prototypes/PP2-04/measure.sh            measurement without a window, then the benchmark under xvfb
#   sh prototypes/PP2-04/measure.sh pictures   the six pictures of docs/measurements/PP2-04-*.png
#   sh prototypes/PP2-04/measure.sh window     the measurement without a window only
#   PP2_04_RESULTS=<folder> writes the results there instead of results/
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../.." && pwd)
OUT="${PP2_04_RESULTS:-$HERE/results}"   # another folder for runs on another machine
mkdir -p "$OUT"
STAMP=$(date -u +%Y%m%d-%H%M%S)
export PATH="$HOME/.local/bin:$PATH"
python3 "$HERE/gen_rules.py" --check
flock /home/user/measure.lock godot --headless --path "$HERE" --import >/dev/null 2>&1 || true

if [ "${1:-}" = "pictures" ]; then
    for s in whole_map smooth_close see_through level_tunnel_base water level_black_tunnel; do
        name=$(echo "$s" | tr '_' '-')
        PICTURE_SIZE=1920x1080 PICTURE_FRAMES=${PICTURE_FRAMES:-8} PICTURE_TIMEOUT=600 \
            flock /home/user/measure.lock "$ROOT/tools/picture/render.sh" \
            "$HERE/shots/$s.tscn" "$ROOT/docs/measurements/PP2-04-$name.png"
    done
    exit 0
fi

flock /home/user/measure.lock godot --headless --path "$HERE" -- --measure \
    --out="$OUT/measure-$STAMP.txt" > "$OUT/measure-$STAMP-log.txt" 2>&1
[ "${1:-}" = "window" ] && { echo "measure.sh: results in $OUT (stamp $STAMP)"; exit 0; }

flock /home/user/measure.lock timeout 600 \
    xvfb-run --auto-servernum --server-args="-screen 0 1920x1080x24" \
    env LIBGL_ALWAYS_SOFTWARE=1 godot --path "$HERE" --display-driver x11 \
    --rendering-driver opengl3 --audio-driver Dummy -- --bench --quit \
    --bench-out="$OUT/bench-$STAMP.txt" > "$OUT/bench-$STAMP-log.txt" 2>&1
echo "measure.sh: results in $OUT (stamp $STAMP)"
