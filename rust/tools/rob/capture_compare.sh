#!/usr/bin/env bash
# Lot ROB: builds the release app and captures the robot view side by side (left: the model
# ZAXNES_ROB_COMPARE names, right: the embedded one) at fixed poses, cropped to the robot panel.
#
# usage: rust/tools/rob/capture_compare.sh <out folder> [label]
# Needs: G:/3DSen/rob-roms/{gyromite,stackup}.nes, G:/3DSen/tmp/robrun/gamea.fm2 (GAME A movie),
# G:/3DSen/tmp/robconv/robert/robot.json (Robert's model, the reference poses).
set -euo pipefail
out="$1"
label="${2:-shot}"
here="$(cd "$(dirname "$0")/../.." && pwd)"
mkdir -p "$out"
export TMP=G:/3DSen/tmp TEMP=G:/3DSen/tmp
(cd "$here" && cargo build -j 4 -p zax-app --features bundled --release 2>&1 | grep -E "^error|Finished" -A8)
export ZAXNES_ROB_COMPARE="${ZAXNES_ROB_COMPARE:-G:/3DSen/tmp/robconv/robert/robot.json}"
shoot() {
    local rom="$1" frames="$2" name="$3" movie="${4:-}"
    local args=(--userdata G:/3DSen/tmp/robuser --rom "$rom" --no-audio --size 2560x1000
                --smoke-emulated "$frames" --smoke-shot "$out/full_$name.png")
    if [ -n "$movie" ]; then args+=(--movie "$movie"); fi
    timeout 300 "$here/target/release/zaxnes.exe" "${args[@]}" 2>&1 | grep -E "Assertion|panic" || true
    python -c "
from PIL import Image
im = Image.open(r'$out/full_$name.png'); w, h = im.size
im.crop((w - 1250, 150, w, h - 50)).save(r'$out/${label}_$name.png')"
}
movie=G:/3DSen/tmp/robrun/gamea.fm2
shoot G:/3DSen/rob-roms/gyromite.nes 700 rest "$movie"
shoot G:/3DSen/rob-roms/gyromite.nes 1950 gripped "$movie"
shoot G:/3DSen/rob-roms/gyromite.nes 2600 lifted "$movie"
shoot G:/3DSen/rob-roms/gyromite.nes 3730 on_tray_b "$movie"
shoot G:/3DSen/rob-roms/stackup.nes 700 stackup ""
ls "$out"/"${label}"_*.png
