# Options reorganisation (owner request, 2026-11-28)

Branch `feat/scaling`, worktree `G:/3DSen/wt-scaling`.

## Rules agreed with the owner

- One list per page, in a fixed order; each row is simple or advanced. Advanced rows appear in
  place among the simple ones (dimmed marker), never on another page.
- Advanced mode at two levels: the global switch (as before) and a per-page switch at the top
  of each page, kept in `ui.options_advanced_pages` (page keys whose state is the opposite of the
  global one; changing the global switch clears it).
- Same pages and names on the PC window and the console.
- The RetroArch shaders keep their own window/page with the presets of the four categories (2D,
  2D widescreen, 3D, 3D widescreen), named "Shaders RetroArch" everywhere.
- The 2D picture's rendering: built in (scaling, scanlines) or RetroArch shader; the other's rows
  greyed with a note.
- The classic window (`ui/options.rs` LAYOUT) stays as it is (reference view, golden tests).

## Pages

| Key | Page | Notes |
|---|---|---|
| display | Display | window and output: full screen, VSync, AA, backend, resolution, side by side, performance |
| picture_2d | 2D picture | rendering choice, built-in scaling/scanlines, Shaders RetroArch button, aspect, overscan, HD pack, bezels |
| signal | Signal & colours | signal, TV, palette, decoder, knobs, sprite limit |
| widescreen | Widescreen & hacks | as before |
| render_3d | 3D rendering | style, reflections, geometry, light, shadows, camera |
| emulation | Emulation | run-ahead, smooth scrolling (3D and view advanced), region, advanced |
| audio | Audio | |
| interface | Interface | |
| achievements | RetroAchievements | |

## Progress

- [x] PC new window (`ui/zax_ui/options_new.rs`), 3ce09514; test `every_classic_option_has_one_place`
- [x] Console (`ui/handheld/options.rs`): one main page for both modes (`ROWS`/`TOUCH_ROWS`),
  pages Display, 2D picture (new, `PICTURE_2D_ROWS`), Signal & colours (`NesPicture`), Widescreen,
  3D rendering (merged simple + advanced), Audio, Emulation, Optimisations; `advanced_rows(page)`
  lists the rows the simple mode hides; `OptionRow::PageAdvanced` heads each page with advanced
  rows; `+ ` marks them; the shaders' page comes up from the 2D picture's only. The simple pages
  (`Simple*`) and their arrays are gone; the *Advanced options* hub stays for the game tree only.
- [x] Goldens: `goldens/handheld-option-tree.txt` regenerated; `TWO_PLACES` without res_scale.
- [x] Full test suite run (zax-app + zax-settings, 92 binaries green)
- [ ] Game options (console): untouched, still the RO-3 tree with its hub
