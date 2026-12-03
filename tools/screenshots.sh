#!/bin/sh
# Render the README screenshots (docs/images/*.png) of the four tabs, with example devices from
# tools/demo-tailscaled.py and the vendored Glowgrid fonts, on a headless X server.
# Needs: a debug build (cargo build), Xvfb, ffmpeg (x11grab), python3.
#   tools/screenshots.sh
set -eu

repo=$(cd "$(dirname "$0")/.." && pwd)
out="$repo/docs/images"
tmp=$(mktemp -d)
display=:${SCREENSHOT_DISPLAY:-99}
# the panel's default size, from src/config.rs
width=440
height=600

cleanup() {
    kill "$xvfb" "$daemon" 2>/dev/null || true
    rm -rf "$tmp"
}
trap cleanup EXIT

# fonts from vendor/glowgrid only, so the shots do not depend on what this machine has installed
mkdir -p "$tmp/cache" "$out"
cat > "$tmp/fonts.conf" <<EOF
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig>
  <include ignore_missing="yes">/etc/fonts/fonts.conf</include>
  <dir>$repo/vendor/glowgrid/fonts</dir>
  <include>$repo/vendor/glowgrid/fonts/50-glowgrid.conf</include>
  <cachedir>$tmp/cache</cachedir>
</fontconfig>
EOF

# build the font cache now; otherwise the first run spends its seconds on it and is shot half-drawn
FONTCONFIG_FILE="$tmp/fonts.conf" fc-list >/dev/null

Xvfb "$display" -screen 0 1280x800x24 -nolisten tcp >"$tmp/xvfb.log" 2>&1 &
xvfb=$!
python3 "$repo/tools/demo-tailscaled.py" "$tmp/demo.sock" &
daemon=$!
sleep 2

for tab in devices exit drop set; do
    # a fresh HOME each time: no settings file, no system tokens, the built-in look
    env HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/home/.config" XDG_STATE_HOME="$tmp/home/.state" \
        DISPLAY="$display" GDK_BACKEND=x11 GTK_A11Y=none FONTCONFIG_FILE="$tmp/fonts.conf" \
        PIXELSCALE_SOCKET="$tmp/demo.sock" PIXELSCALE_TAB="$tab" \
        "$repo/target/debug/pixelscale" --window --no-tray >"$tmp/$tab.log" 2>&1 &
    app=$!
    # start-up under Xvfb's software renderer takes seconds: grab until two shots a second apart
    # match (the data has arrived and the rows have stepped in), at most 20 s
    rm -f "$out/$tab.png"
    sleep 3
    for _ in $(seq 20); do
        ffmpeg -loglevel error -f x11grab -video_size "${width}x${height}" -i "$display+0,0" \
            -frames:v 1 -y "$tmp/shot.png"
        if [ -f "$out/$tab.png" ] && cmp -s "$tmp/shot.png" "$out/$tab.png"; then
            break
        fi
        mv "$tmp/shot.png" "$out/$tab.png"
        sleep 1
    done
    kill "$app"
    wait "$app" 2>/dev/null || true
done

# the four side by side, 16 px apart on a transparent ground
ffmpeg -loglevel error -i "$out/devices.png" -i "$out/exit.png" -i "$out/drop.png" -i "$out/set.png" \
    -filter_complex "[0]format=rgba,pad=iw+16:ih:0:0:color=0x00000000[a];[1]format=rgba,pad=iw+16:ih:0:0:color=0x00000000[b];[2]format=rgba,pad=iw+16:ih:0:0:color=0x00000000[c];[3]format=rgba[d];[a][b][c][d]hstack=inputs=4" \
    -y "$out/tabs.png"
rm "$out/exit.png" "$out/drop.png" "$out/set.png"
echo "wrote $out/tabs.png and $out/devices.png"
