#!/usr/bin/env bash
# Joins the two macOS builds (aarch64 and x86_64) into universal binaries and packs
#   <out>/Zaxnes-<version>-macos-universal.zip   (Zaxnes.app, profiles/README.txt, the licences)
#   <out>/Zaxnes-<version>-libretro-macos.zip    (zaxnes_libretro.dylib and its .info)
#
#   rust/build/package-macos.sh <arm64 dir> <x86_64 dir> <out dir>
#
# Each build directory holds `zaxnes` and `libzax_libretro.dylib` of one architecture, as the
# `build` job of .github/workflows/macos.yml leaves them. Runs on macOS only (lipo, iconutil,
# codesign, ditto). The app is signed ad hoc: it is not notarised, the tester opens it with
# right-click > Open (docs/MACOS-TESTING.md).
#
# FCEUX_COMMIT names the commit of the fceux-zax fork linked into zaxnes (GPL: README.txt links
# its sources there).
set -euo pipefail

arm="$1"
intel="$2"
out="$(mkdir -p "$3" && cd "$3" && pwd)"
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
rust_dir="$(cd "$script_dir/.." && pwd)"
root_dir="$(cd "$rust_dir/.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$rust_dir/Cargo.toml" | head -n 1)"
: "${FCEUX_COMMIT:?set FCEUX_COMMIT to the fceux-zax commit linked into zaxnes}"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# --- universal binaries -------------------------------------------------------------------------
lipo -create "$arm/zaxnes" "$intel/zaxnes" -output "$work/zaxnes"
lipo -create "$arm/libzax_libretro.dylib" "$intel/libzax_libretro.dylib" \
    -output "$work/zaxnes_libretro.dylib"
for binary in "$work/zaxnes" "$work/zaxnes_libretro.dylib"; do
    lipo -info "$binary"
    archs="$(lipo -archs "$binary")"
    [[ "$archs" == *arm64* && "$archs" == *x86_64* ]] || {
        echo "error: $binary is not universal ($archs)" >&2
        exit 1
    }
done
# Only the system's libraries: nothing from Homebrew or the build tree.
for binary in "$arm/zaxnes" "$intel/zaxnes" "$arm/libzax_libretro.dylib" "$intel/libzax_libretro.dylib"; do
    # A dylib's first entry is its own install name (set below), not a dependency.
    skip=2
    [[ "$binary" == *.dylib ]] && skip=3
    foreign="$(otool -L "$binary" | tail -n +"$skip" | awk '{print $1}' \
        | grep -v -E '^(/usr/lib/|/System/Library/|@rpath/libzax_libretro)' || true)"
    if [[ -n "$foreign" ]]; then
        echo "error: $binary links outside the system: $foreign" >&2
        exit 1
    fi
done
otool -L "$arm/zaxnes"

# --- Zaxnes.app --------------------------------------------------------------------------------
name="Zaxnes-$version-macos-universal"
dir="$work/$name"
app="$dir/Zaxnes.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$dir/profiles"
install -m 755 "$work/zaxnes" "$app/Contents/MacOS/zaxnes"

iconset="$work/zaxnes.iconset"
mkdir -p "$iconset"
icon() { cp "$root_dir/branding/zaxnes-icon-$1.png" "$iconset/icon_$2.png"; }
icon 16 16x16
icon 32 16x16@2x
icon 32 32x32
icon 64 32x32@2x
icon 128 128x128
icon 256 128x128@2x
icon 256 256x256
icon 512 256x256@2x
icon 512 512x512
iconutil -c icns "$iconset" -o "$app/Contents/Resources/zaxnes.icns"

cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>Zaxnes</string>
    <key>CFBundleExecutable</key>
    <string>zaxnes</string>
    <key>CFBundleIconFile</key>
    <string>zaxnes</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.nixxou.zaxnes</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Zaxnes</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>$version</string>
    <key>CFBundleVersion</key>
    <string>$version</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.games</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>NSMicrophoneUsageDescription</key>
    <string>Some Famicom games and accessories read the microphone (the Famicom's second pad, the karaoke microphone).</string>
</dict>
</plist>
EOF
plutil -lint "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
codesign --force --deep -s - "$app"
codesign --verify --deep --strict --verbose=2 "$app"

install -m 644 "$root_dir/LICENSE" "$root_dir/THIRD-PARTY-NOTICES.md" "$root_dir/ASSETS-LICENSES.md" \
    "$root_dir/HOWTO-RUN.md" "$dir/"
install -m 644 "$root_dir/docs/MACOS-TESTING.md" "$dir/"
printf '%s\n' "Put your .3dn profiles here; they are loaded at start-up. No profile is shipped." \
    > "$dir/profiles/README.txt"
fceux_source="https://github.com/nixxou/fceux-zax/tree/$FCEUX_COMMIT"
cat > "$dir/README.txt" <<EOF
Zaxnes $version: a NES emulator with 3D rendering (macOS 11 or later, Apple Silicon and Intel)
=============================================================================================

This build is a test build: the app is not notarised. The first time, right-click Zaxnes.app
and choose Open, or run: xattr -dr com.apple.quarantine Zaxnes.app
MACOS-TESTING.md says what to test and how to send the log back.

No ROM is shipped apart from the demo game FlappyZaxNes; the 3D profiles made for Zaxnes are
built in and installed at the first start. User data: ~/Library/Application Support/Zaxnes
(a portable.txt file next to Zaxnes.app keeps it in a userdata folder beside the app instead).

Licence: GNU GPL v3 (LICENSE). The FCEUX engine is a fork of FCEUX under the GPL v2; its sources,
at the commit built, are at $fceux_source
EOF

shipped="$(cd "$dir" && find . -type f -not -path './Zaxnes.app/*' | LC_ALL=C sort | tr '\n' ' ')"
expected="./ASSETS-LICENSES.md ./HOWTO-RUN.md ./LICENSE ./MACOS-TESTING.md ./README.txt ./THIRD-PARTY-NOTICES.md ./profiles/README.txt "
if [[ "$shipped" != "$expected" ]]; then
    echo "error: unexpected package contents: $shipped" >&2
    exit 1
fi
(cd "$dir" && find Zaxnes.app -print | sort)
rm -f "$out/$name.zip"
ditto -c -k --sequesterRsrc --keepParent "$dir" "$out/$name.zip"

# --- the libretro core -------------------------------------------------------------------------
core="$work/core"
mkdir -p "$core"
install -m 755 "$work/zaxnes_libretro.dylib" "$core/zaxnes_libretro.dylib"
install_name_tool -id zaxnes_libretro.dylib "$core/zaxnes_libretro.dylib"
codesign --force -s - "$core/zaxnes_libretro.dylib"
install -m 644 "$rust_dir/crates/zax-libretro/zaxnes_libretro.info" "$core/"
rm -f "$out/Zaxnes-$version-libretro-macos.zip"
(cd "$core" && ditto -c -k --sequesterRsrc . "$out/Zaxnes-$version-libretro-macos.zip")

ls -l "$out"
