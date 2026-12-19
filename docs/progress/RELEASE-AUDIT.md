# Release audit (after 0.6.1)

Owner request, 2026-12-19: before a release, check the perf budget, the libretro core (its
options and how it plugs the peripherals), the console mode's options (PortMaster build) and
whatever else may have been missed. Work stays on `dev` (`wt-release`) until it is settled.

## Perf budget

Callgrind, 0.6.1 against dev `a26fa316`, each built from `git archive` in a fresh directory
(`rust/tools/perf`), in WSL.

| Set | ROM | Ir change |
|---|---|---|
| PR-1 (300 frames) | duelito | +0.111 % |
| | m0 | +0.039 % |
| | m1 | +0.111 % |
| | m4 | +0.103 % |
| | metroid | +0.029 % |
| | mm2 | +0.035 % |
| | mmc5 | +0.475 % |
| | oamstr | +0.055 % |
| | readbuf | +0.123 % |
| | smb1 | +0.017 % |
| | smb3 | +0.073 % |
| | vblnmi | +0.105 % |
| | z2 | +0.103 % |
| Level 2 (600 frames, packs) | metroid | -0.035 % |
| | mm2 | -0.020 % |
| | smb1 | -0.053 % |
| | smb3 | +0.007 % |
| | zelda2 | +0.014 % |
| All | total | **+0.058 %** |

Within the +1 % budget of a release.

## Tests

Full suite of zax-app, zax-platform and zax-libretro (bundled, shaders, fceux-core) on
`a26fa316`: 103 suites, no failure. zax-nes: 88 suites green.

## Console mode (handheld, PortMaster)

The PortMaster package is built without `wgpu` (`package-linux-aarch64.sh`: `firmware-sdl`,
`fceux-core`), so its menus take the GL branch: the CRT television look is there, the slang
CRT beam is hidden (`e486575f`).

Settings of the options window that have no `Setting` row in the console's tree, and why:

| Setting | Why |
|---|---|
| `ui.fullscreen`, `ui.hide_cursor_*`, `ui.escape_quits`, `ui.sort_option`, `ui.language` | the desktop's window and lists; the language has its own page |
| `scene.custom_bg_color`, `scene.custom_bg_color_2d` | colours: the console has no colour picker |
| `ui.show_fps`, `ui.profiler`, `audio.volume`, `video.signal_kind`, `achievements.*` | rows of their own, not `Setting` rows |
| `emu.smooth_scroll_view` | a debug view |
| `emu.core` | legacy |
| `audio.latency_ms` | left out on purpose (AUDIO-1, owner request: the console screen is a short curated list) |

## Libretro core

Options: the core has its own list (`zax-libretro/src/options.rs`), the 2D picture's and the
3D's, the widescreen, the hacks, the region, the overscan, the palette, the signal, power-on
RAM and the OAM options. `emu.mxm_fast` is on in the core by default (the NES core's default).

Ports: the frontend's device per port is Auto, NES pad, Zapper or Nothing. Auto resolves
through `zax_ports::resolve`, as the application does (VS. cabinet, game database, profile).

Found missing before the release:

1. **MXM flicker fix**: `emu.mxm_flicker_fix` is the application's (its frame mixer lives in
   `zax-app/src/frame_blend.rs`); the core showed Former Dawn and Hover Boots flickering.
2. **Accessories**: the game database can resolve port 2 to the Arkanoid paddle, the mouse or
   a mat, but the core only plugged pads and Zappers: the port read as a pad with nothing on
   it. Four players (Four Score, Hori) were not offered.
Done:

1. `9f82ca9a`: option *MXM flicker fix* (`zaxnes_mxm_flicker_fix`, on): the 2D frames of the
   boards that alternate two pictures (800, 801, 128.0, 220.1) mixed with the one before, the
   application's frame blend. Checked on the reference image of mapper 800 (Former Dawn): over
   1200 frames each shown frame is the mix of the frame and the one before, 950 of them differ
   from the one before.
2. The accessories of port 2 (`zax_ports::accessory`, as the application): devices *Arkanoid
   paddle* (mouse subclass 0), *SNES mouse* (mouse subclass 1), *Power Pad / Family Trainer*
   (pad subclass 1), chosen by Auto from the game database too. The adapter for players three
   and four (`zax_ports::multitap`), option *Four players* (Auto, Off, On), ports 3 and 4
   declared. Tests in `port_tests.rs` (Arkanoid, World Class Track Meet, Gauntlet II by their
   data CRC). Not tried in RetroArch (none on this machine).

3. Not in the core, and left so for this release: the keyboards (Family BASIC, Subor...), the
   Data Recorder, R.O.B., the Konami Hyper Shot and the other Famicom expansion devices of the
   accessories lot, the Wiimote. They stay the application's.

4. `91e05504`: the core says when a board of MAPPERS-U (written from NintendulatorNRS alone)
   starts, as the application does (log and frontend message).

## Other points

- FRAME-BLEND: the notice of the palette mix turning on and off (Former Dawn) is shown only
  with `ZAXNES_DEBUG_BLEND` set (`2dfa1e82`).
- NintendulatorNRS, the reference of MAPPERS-U, is GPL-2 and was read, not copied, as for the
  lots before it.
- No changelog file in the repository: the release notes are written with the release.

## Versions

`rust/Cargo.toml` and `zaxnes_libretro.info` (`display_version`) are still 0.6.1: to bump
with the release number.
