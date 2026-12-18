# Lot FRAME-BLEND

Branch `feat/frame-blend`, worktree `C:/zaxbuild/wt-blend`, from dev 7fdf15f9 (owner request,
2026-12-15). Two display options:

- `video.frame_blend`: the 2D picture of a game that alternates two pictures, mixed as the eye
  did on a CRT.
- `video.crt_beam`: the Blur Busters CRT beam simulator on fast displays.

## Why

Something Nerdy's MXM games (Former Dawn) draw two versions of a sprite on alternate frames,
banks 80/81 against 82/83, with the parity in RAM `$7B`. This is temporal dithering: colours the
NES has not got.

- On a CRT, each spot flashes very brightly for about a millisecond, and the eye fuses the
  alternation.
- A flat panel holds every frame at a low, steady level, so the alternation is seen as a flicker.
- MesenMXM ships with `<VideoFilter>FrameBlender</VideoFilter>`, an equal mix of the last two
  frames.

## Settings since 2026-12-18 (owner)

The owner asked that the fix of the MXM flicker be chosen where the boards it acts on are named,
in the Emulation tab. The settings are now:

| Setting | Where | Kind | Values | Default |
| --- | --- | --- | --- | --- |
| `emu.mxm_flicker_fix`, "MXM flicker fix (mappers 800, 801)" | Emulation, simple row after EverDrive | Choice | Disabled / Palette mix / Frame blend | Palette mix |
| `video.frame_blend`, "Frame blend (every game)" | NES picture > 2D picture, built in | Switch | off / on | off |

- `emu.mxm_flicker_fix` replaces `emu.mxm_palette_mix` (on/off) and the Auto value of
  `video.frame_blend`. Neither was released, so no migration is needed.
- Palette mix: the palette mix on 800 and 801, while their phase is seen flipping. On 128.0 and
  220.1, which tell no phase, the frames are mixed (the old Auto).
- Frame blend: the old Auto, the last two frames mixed on 800, 801, 128.0 and 220.1.
- `video.frame_blend` on: the old Always, every game's frames mixed. It takes precedence over the
  fix's frame blend, not over the palette mix while it runs.
- In the code, `frame_blend::Mode::of(every_game, fix)` gives Off / Auto / Always, and a board
  the palette mix watches is left out of Auto.

The section below describes the first version, three values with Auto the default.

## `video.frame_blend` (`crates/zax-app/src/frame_blend.rs`)

The setting took three values. Auto was the default.

- **Off**: nothing is kept or compared.
- **Auto**: works only on the boards whose games dither: 800, 801, 128.0 and 220.1
  (`board_dithers`).
  - It reads the colour indices of the last four emulated frames. A pixel that goes A, B, A, B is
    dithered.
  - 32 such pixels in two frames in a row start the blend. The blend then holds for 30 frames
    after the last dithered frame.
  - Every other game is untouched, and no frame is copied for it.
- **Always**: mixes every game's last two frames, as Mesen's option does.

Where the blend applies:

- The colours mixed are the ones the picture is drawn in: the palette and TV look in force, or
  the composite decoder's output when that is on.
- The blend is applied after `colour_picture`, in `update_scene`.
- A frame drawn twice (120 Hz display) is mixed with the same previous frame.
- A Famicom 3D System picture is never mixed, because its alternation is the two eyes.
- Only the 2D picture is mixed.

Checked by the scratch probe `tests/zz_blend.rs` (not committed), 3000 frames with Start and A
pressed now and then:

| ROM | Board | Frames blended |
| --- | --- | --- |
| Former Dawn demo v3.2 | 800 | 1460, from frame 143 |
| Hover Boots demo | 801 | 0 (no alternation seen in that time) |
| m302 control ROM | 302 | 0, nothing compared |

## `video.crt_beam` (`crates/zax-app/src/crt_beam.rs`)

The setting is a switch, off by default.

The shader is `subframe-bfi/crt-beam-simulator.slangp` from libretro/slang-shaders, by Mark
Rejhon and Timothy Lottes, MIT. It is added to both packs, `pack-roots.txt` and
`pack-roots-light.txt`.

- **Subframes**: `crt_beam::subframes` gives the rounded display rate over the game's nominal
  rate. It is 2 at 120 Hz, 4 at 240 Hz and at most 16, and 0 below 1.9 times the game's rate.
  The preset is only added from 2 subframes up.
- **Combination**: the beam simulator is appended after the mode's preset with the combination
  separator, or used alone.
  - `parse_combination` keeps the window size of the preceding preset's last pass when the beam
    follows it, so a CRT's mask is drawn at the window's resolution.
- **librashader**: `SlangShaders::set_subframes` and `update` count the refresh within the
  emulated frame.
  - The count goes round when a frame is drawn more often, for example on a pause.
  - `record` passes `FrameOptions { total_subframes, current_subframe }` only when there is more
    than one subframe. Otherwise it passes `None`, as before.
- **Redraws**: the render skip is off while the beam is active, so every refresh is drawn.
- **libretro**: nothing to do, RetroArch carries the shader and its subframes itself.

## Cost

- The zax-nes core is unchanged.
- With the blend off, or in Auto on any other board, the cost is one setting read and one board
  check per drawn frame.
- With the beam off, or a display below 120 Hz, nothing changes in the pipeline.

## Tests

- zax-settings: all tests pass.
- zax-app lib: 333 tests pass. The new ones are 4 for `frame_blend` and 1 for `crt_beam`.
- The options goldens are regenerated:
  - desktop list;
  - handheld tree, which also gains `emu.everdrive`, missing from the golden since lot EVERDRIVE;
  - handheld walk.
- The full app integration suite has not been run.

## Not done

- The beam simulator has not been seen on a 120 Hz+ display.
- The blend has not been seen in the app; only the probe has run.
- Lead: a hack that ends the alternation and draws the mixed colour directly, for 3D, where two
  frames of voxels cannot be mixed.
  - The mixed flag would ride bit 7 of the picture byte through the marked palette, like
    `OPAQUE_PIXEL`. For a marked entry, the low 6 bits would carry the entry number.
  - The mixing table would be kept per line, or per pixel, because the palette can change during
    a frame. First measure whether Former Dawn writes its palette during the frame.
