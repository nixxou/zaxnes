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

- [ ] PC new window (`ui/zax_ui/options_new.rs`)
- [ ] Console (`ui/handheld/options.rs`)
- [ ] Tests, goldens
