# MACOS: a macOS build made by GitHub Actions

Branch `feat/macos-ci` (worktree `G:/3DSen/wt-macos`), from dev f2075d5f. Not merged, no
release: the owner does that. No Mac is available: every macOS compile runs on GitHub's runners
(`.github/workflows/macos.yml`, push to the branch or workflow_dispatch).

## Done

- The demo ROM, its 3D profile and AccuracyCoin are tracked (owner choice 2027-01-02) so a clean
  checkout builds (`.gitignore` exceptions in `rust/crates/zax-app/demo/`).
- Code (each platform part behind `cfg(target_os = "macos")`):
  - user data in `~/Library/Application Support/Zaxnes` (`user_data_paths.rs`);
  - the program folder (portable.txt, profiles, zxpk, systems, BIOS) is the folder holding
    `Zaxnes.app`, not `Contents/MacOS` (`zax_nes::pack_files::program_directory`);
  - Cmd counts as Ctrl for the shortcuts, menus spell `Cmd+` (`menu_shortcuts::control_held`,
    `platform_text`); the stored bindings keep `Ctrl+`;
  - the wgpu renderer draws through Metal (wgpu `metal` feature on macOS only; the Vulkan
    choice opens Metal and is labelled Metal; the window gets SDL's Metal view);
  - the FCEUX fork links against libc++ (`zax-fceux/build.rs`);
  - native file dialog off by default (rfd on a worker thread; AppKit wants the main thread):
    `ZAXNES_NATIVE_DIALOG=1` turns it on to try;
  - the Wii Remote pairing section says "Not on macOS".
  - Already portable before this lot: GL context (3.3 core forward-compatible, macOS gives
    4.1), GLSL 330, Wii Remote HID stub, RawInput stub, fonts (Arial in /System/Library).
- `rust/build/package-macos.sh`: lipo, Zaxnes.app (Info.plist, icns from branding/, min 11.0),
  ad hoc signature, zips; checks universal archs and system-only dylib links.
- `docs/MACOS-TESTING.md`: the tester's guide, shipped in the zip.
- Local check of the Rust code for `aarch64-apple-darwin`: WSL Ubuntu-24.04, `cargo check` with
  zig as the C compiler (`G:/tmp/mac_check.sh`, `G:/tmp/zigwrap.sh`).

- Workflow: each architecture on its own runner (macos-15 arm64, macos-15-intel), then a
  `package` job on macos-15. Traps met: the runners' CMake 4 refuses sdl2-sys's SDL2
  (`CMAKE_POLICY_VERSION_MINIMUM=3.5`); SDL2's `@available` needs clang's compiler-rt
  (`libclang_rt.osx.a` on the link line through RUSTFLAGS: a Mac user building by hand needs
  the same); the fork's link-check dylib asks for GNU ld's `--no-undefined`, so only its static
  `zaxfceux` target is built (no change to the fork).

## Runs

(latest first)

- 53315271109 (d417e92d): **green**. Artifacts Zaxnes-0.8.2-macos-universal (94 MB) and
  Zaxnes-0.8.2-libretro-macos (9.8 MB); both binaries x86_64 + arm64, minos 11.0, only system
  libraries; Zaxnes.app signed ad hoc, rejected by spctl (not notarised, expected); `zaxnes
  --list-profiles` runs on both runners. Downloaded to G:/tmp/macos-ci-artifacts and checked.
- 53311881033, 53308304251, 53306943175, 53305283740, 53304900520: failures fixed one by one
  (package listing sort, dylib id, compiler-rt, CMake 4, fork link check).

## Left / untested (needs a Mac)

Everything at run time: window, GL, Metal, audio, pads, Retina, file dialog, RetroArch core.
