#!/bin/sh
# Opens every .xs (and, with XTOOL_AUTOOPEN_SVG=1, .svg) file that appeared or changed in the
# watched folder since the last run in xTool Studio. launchd starts it whenever the folder changes
# (see install-autoopen.sh); it can also be run by hand.
#
#   xtool-autoopen.sh <folder>
set -eu

dir=${1:?usage: xtool-autoopen.sh <folder>}
state="$HOME/Library/Application Support/xtool-autoopen"
stamp="$state/last-run"
mkdir -p "$state"
[ -e "$stamp" ] || touch "$stamp"

# Give VectorCraft a moment to finish writing the file.
sleep 1

pattern='*.xs'
[ "${XTOOL_AUTOOPEN_SVG:-0}" = 1 ] && pattern_svg='*.svg' || pattern_svg='*.no-svg'

find "$dir" -maxdepth 1 -type f \( -name "$pattern" -o -name "$pattern_svg" \) -newer "$stamp" -print |
while IFS= read -r f; do
  open -a "xTool Studio" "$f"
done

touch "$stamp"
