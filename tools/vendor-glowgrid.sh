#!/bin/sh
# Refresh vendor/glowgrid: the pinned copy of the Glowgrid design system files Pixelscale builds with
# when the Nix flake input is not used (plain `cargo build`). Never edit vendor/glowgrid by hand.
#   tools/vendor-glowgrid.sh /path/to/pixel_design_system [REV]     (REV defaults to that checkout's HEAD)
# Keep REV equal to the commit flake.lock pins for the pixel_design_system input.
set -eu

src=${1:?usage: tools/vendor-glowgrid.sh /path/to/pixel_design_system [REV]}
rev=$(git -C "$src" rev-parse "${2:-HEAD}")
dest=$(cd "$(dirname "$0")/.." && pwd)/vendor/glowgrid

rm -rf "$dest"
mkdir -p "$dest"
# committed files only, at exactly that revision
git -C "$src" archive "$rev" -- \
    kit/gtk4/tokens.css kit/gtk4/glowgrid.css kit/rust/tokens.rs \
    fonts/50-glowgrid.conf fonts/README.txt \
    fonts/ArkPixel/ArkPixel10-Regular.otf fonts/ArkPixel/ArkPixel12-Regular.otf fonts/ArkPixel/OFL.txt \
    fonts/Silkscreen fonts/VT323 |
    tar -x -C "$dest"
echo "$rev" > "$dest/REVISION"
echo "vendor/glowgrid now at $rev"
