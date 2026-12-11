#!/usr/bin/env bash
# Draws the pictures of docs/measurements/PP2-07-*.png at 1920 x 1080, each under the
# shared lock (one command per lock hold).
# Usage: prototypes/PP2-07/pictures.sh [name ...]   (default: all)
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
OUT="$ROOT/docs/measurements"
"$HERE/prepare.sh"
# name | stop | animation time (s) | movement ("" = each figure's own)
LIST="lineup|line-up|0.3|
sizes|sizes|0.3|
unit6|six|1.1|
worker|worker|0.62|
wall|wall|1.1|
terrain|terrain|0.5|
closeup|close-up|0.3|
fight|fight|0.86|fight
movements|movements|0.45|
mutant|mutant|0.3|"
want=" $* "
echo "$LIST" | while IFS='|' read -r name stop time move; do
	if [ $# -gt 0 ] && [[ "$want" != *" $name "* ]]; then continue; fi
	PICTURE_SIZE=1920x1080 PICTURE_FRAMES=6 PP2_07_STOP="$stop" PP2_07_TIME="$time" PP2_07_MOVE="$move" \
		flock /home/user/measure.lock "$ROOT/tools/picture/render.sh" "$HERE/main.tscn" "$OUT/PP2-07-$name.png"
done
