#!/usr/bin/env bash
# Builds the Linux x86_64 desktop binary of the Rust port and packs
# rust/target/package/Zaxnes-<version>-linux-x64.tar.gz.
#
#   rust/build/package-linux-x64.sh
#
# Same recipe as package-linux-aarch64.sh: cargo-zigbuild links against glibc 2.31 whatever the
# host has, so the binary runs on any distribution from 2020 on (Ubuntu 20.04, Debian 11...).
# SDL2 is the system's libSDL2-2.0.so.0, linked dynamically (feature `firmware-sdl`): the
# distribution's SDL2 knows its display server (X11 or Wayland), audio server and GPU driver.
# SDL2 is compiled once from the pinned source of the sdl2-sys crate, with every backend off
# (rust/build/x86_64-sdl2-zig.cmake), only to give the linker its symbols; it is not packaged.
# The Vulkan renderer (feature `wgpu`, `--backend vulkan`) loads the system's libvulkan.so.1 at
# run time, when it is chosen: it is no link dependency.
#   pip install ziglang && cargo install cargo-zigbuild --locked
#   sudo apt install cmake
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
rust_dir="$(cd "$script_dir/.." && pwd)"
root_dir="$(cd "$rust_dir/.." && pwd)"
target=x86_64-unknown-linux-gnu
glibc=2.31
target_dir="${CARGO_TARGET_DIR:-$rust_dir/target}"
out_dir="$target_dir/package"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$rust_dir/Cargo.toml" | head -n 1)"

export SDL2_TOOLCHAIN="${SDL2_TOOLCHAIN:-$script_dir/x86_64-sdl2-zig.cmake}"
# The FCEUX engine is built in (owner decision, 2026-11-12), from the fork built with zig for the
# same glibc (`sh zax/build-linux-zig.sh` in the fork). ZAX_FCEUX_DIR names the fork's root; its
# sources are the commit built, on the fork's public repository, which README.txt names (GPL;
# owner decision 2026-12-31: a link, not a zip in the package).
: "${ZAX_FCEUX_DIR:?set ZAX_FCEUX_DIR to the root of the fceux-zax fork}"
export ZAX_FCEUX_LIB="${ZAX_FCEUX_LIB:-$ZAX_FCEUX_DIR/build-linux-zig}"
(cd "$rust_dir" && cargo zigbuild --locked --release -p zax-app \
    --features firmware-sdl,shaders,fceux-core --target "$target.$glibc")
# The harness of the editor mode (the editor folder's AGENT.md): renders from any angle without
# the window, lists a profile's patterns.
(cd "$rust_dir" && cargo zigbuild --locked --release -p zax-harness --target "$target.$glibc")
binary="$target_dir/$target/release/zaxnes"
harness="$target_dir/$target/release/zax-harness"
[[ -x "$harness" ]] || { echo "error: $harness was not built" >&2; exit 1; }

[[ -x "$binary" ]] || { echo "error: $binary was not built" >&2; exit 1; }

# Refuse a binary that needs a newer glibc, or any library beyond the base system and SDL2.
newest="$(objdump -T "$binary" | grep -o 'GLIBC_[0-9.]*' | sort -Vu | tail -n 1 || true)"
if [[ -n "$newest" && "$(printf '%s\n' "${newest#GLIBC_}" "$glibc" | sort -V | tail -n 1)" != "$glibc" ]]; then
    echo "error: $binary needs $newest, newer than glibc $glibc" >&2
    exit 1
fi
unexpected="$(readelf -d "$binary" | sed -n 's/.*Shared library: \[\(.*\)\]/\1/p' \
    | grep -v -E '^(libc|libm|libdl|libpthread|librt|libgcc_s)\.so|^ld-linux-x86-64|^libSDL2-2\.0\.so\.0$' || true)"
if [[ -n "$unexpected" ]]; then
    echo "error: unexpected dynamic dependencies: $unexpected" >&2
    exit 1
fi
echo "binary: max $newest, dependencies ok"

name="Zaxnes-$version-linux-x64"
stage="$out_dir/stage"
dir="$stage/$name"
rm -rf "$stage"
mkdir -p "$dir/profiles"

install -m 755 "$binary" "$dir/zaxnes"
install -m 755 "$harness" "$dir/zax-harness"
install -m 644 "$root_dir/LICENSE" "$root_dir/THIRD-PARTY-NOTICES.md" "$root_dir/ASSETS-LICENSES.md" \
    "$root_dir/HOWTO-RUN.md" "$dir/"
# GPL: the corresponding source of the FCEUX fork linked into zaxnes is the commit built, on its
# public repository; the commit must be published there already.
fceux_commit="$(git -C "$ZAX_FCEUX_DIR" rev-parse HEAD)"
# A remote this host cannot reach (a Windows path seen from WSL) must not stop the build.
git -C "$ZAX_FCEUX_DIR" fetch -q --all 2>/dev/null || true
if [[ -z "$(git -C "$ZAX_FCEUX_DIR" branch -r --contains "$fceux_commit")" ]]; then
    echo "error: the FCEUX fork's commit $fceux_commit is on no remote branch: push it first" >&2
    exit 1
fi
fceux_source="https://github.com/nixxou/fceux-zax/tree/$fceux_commit"
printf '%s\n' "Déposez ici vos profils .3dn ; ils sont chargés au démarrage. Aucun profil n'est fourni." \
    > "$dir/profiles/README.txt"
cat > "$dir/README.txt" <<EOF
Zaxnes $version — émulateur NES avec rendu 3D (Linux x86_64)
================================================

Nécessite SDL2 (paquet libsdl2-2.0-0 sur Debian/Ubuntu, sdl2 sur Arch/Fedora) et OpenGL 3.3.
Aucune ROM n'est fournie ; les profils 3D faits pour Zaxnes (Faxanadu, Metal Force) sont
intégrés au programme et installés au premier lancement.

    ./zaxnes
    ./zaxnes --rom "jeu.nes" --profile "3D par défaut (sans profil)"
    ./zaxnes --list-profiles

Licence : GNU GPL v3 (LICENSE). Le moteur FCEUX est un fork de FCEUX sous GPL v2 ; ses sources,
au commit compilé, sont sur $fceux_source
EOF

# The package holds the binary, the documents and profiles/README.txt, and nothing else.
shipped="$(cd "$dir" && find . -type f | sort | tr '\n' ' ')"
expected="./ASSETS-LICENSES.md ./HOWTO-RUN.md ./LICENSE ./README.txt ./THIRD-PARTY-NOTICES.md ./profiles/README.txt ./zax-harness ./zaxnes "
if [[ "$shipped" != "$expected" ]]; then
    echo "error: unexpected package contents: $shipped" >&2
    exit 1
fi

archive="$out_dir/$name.tar.gz"
rm -f "$archive"
tar -C "$stage" --owner=0 --group=0 -czf "$archive" "$name"
rm -rf "$stage"
echo "package: $archive"
