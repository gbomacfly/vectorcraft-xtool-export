#!/bin/sh
# Installs (or removes) a LaunchAgent that opens new .xs files from one folder in xTool Studio,
# so File › Export As › xTool Studio Project into that folder lands directly in Studio.
#
#   ./install-autoopen.sh                 # watches ~/Documents/xTool-Export
#   ./install-autoopen.sh ~/Laser/Export  # watches that folder
#   XTOOL_AUTOOPEN_SVG=1 ./install-autoopen.sh   # also opens .svg files
#   ./install-autoopen.sh --uninstall
set -eu

label=de.gbomacfly.xtool-autoopen
plist="$HOME/Library/LaunchAgents/$label.plist"
bin="$HOME/Library/Application Support/xtool-autoopen/xtool-autoopen.sh"

if [ "${1:-}" = "--uninstall" ]; then
  launchctl bootout "gui/$(id -u)/$label" 2>/dev/null || true
  rm -f "$plist" "$bin"
  echo "removed $label"
  exit 0
fi

dir=${1:-"$HOME/Documents/xTool-Export"}
mkdir -p "$dir"
dir=$(cd "$dir" && pwd -P)
svg=${XTOOL_AUTOOPEN_SVG:-0}

mkdir -p "$(dirname "$bin")" "$HOME/Library/LaunchAgents"
cp "$(dirname "$0")/xtool-autoopen.sh" "$bin"
chmod +x "$bin"
# Start from now: files already in the folder are not opened.
touch "$HOME/Library/Application Support/xtool-autoopen/last-run"

cat > "$plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>$label</string>
  <key>ProgramArguments</key>
  <array>
    <string>/bin/sh</string>
    <string>$bin</string>
    <string>$dir</string>
  </array>
  <key>EnvironmentVariables</key>
  <dict><key>XTOOL_AUTOOPEN_SVG</key><string>$svg</string></dict>
  <key>WatchPaths</key>
  <array><string>$dir</string></array>
  <key>ThrottleInterval</key><integer>2</integer>
</dict>
</plist>
EOF

launchctl bootout "gui/$(id -u)/$label" 2>/dev/null || true
launchctl bootstrap "gui/$(id -u)" "$plist"
echo "watching $dir: new .xs files open in xTool Studio"
