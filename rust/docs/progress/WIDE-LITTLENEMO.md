# WIDE: Little Nemo: The Dream Master (USA)

Lot of 2026-12-27 (agent branch `feat/wag-littlenemo`, packs `wag-littlenemo`), game 20 of the
night's list. Model: `crystaliswide` (MMC3); reference for the options: Adventure Island II.

## State: done, every option, three builds (USA, Europe PAL, Japan)

| Point | State |
|---|---|
| A1 margins | done: decoder `wide_decode/littlenemo.rs` from the dream's map (both axes, locks opened from `$06A2`, the area's screens only) |
| A2 enemies in the margins | done: the list's scan window and the removal band moved out by OM (at most 160), four screens scanned, sprites on 16 bits |
| A3 asleep + tint | done: list spawns outside the original's window sleep until its band, out of the collisions both ways |
| A4 `nemo_attacks_4_3` | done: slots 14-15 (candy, scepter) keep the original's band and are hidden in the margins |
| A5 edge spawns | done: five handlers (banks 5 and 6) that make objects at the screen's edge |
| A6 reserve + slotless | done: two slots kept and the changing CHR bank never taken by a margin spawn; records of the slot's bytes, drawn by the game's own draw |
| A7 invincible | done: the touch's test made the game's own blinking skip; pits, spikes, the squeeze still kill |
| A8 no slowdown | done; CPU lines (margin_enemies on, no_slowdown off) measured on lag frames: 16 without a margin (19 lag frames, the original's 19), 128 with one (16; no value of 97-127 gives 19, 124 takes another path) |
| A9 smooth | done: x and y with fractions, at the scheduler's end of frame |
| A10 level select | done: Select on the title opens the game's hidden dream select |
| A11 parity | every option off, margin 0 or 128: byte for byte, stack included, 6000 frames unpinned (USA; Europe and Japan 4000); margin_enemies on at margin 0: logic equal, lag frames 14 against 19 (doc) |
| A12 builds | done: Europe (`E0FFFBD2`, PAL pack) and Pajama Hero Nemo (Japan, `3BE91A23`), from the Hackset archive: their fixed bank moved by a few bytes, their zero page one byte lower from `$7B`; places, relocated bytes and defines per build in `BUILDS`, decoder `EUROPE_JAPAN`; checked into Dreams 2 and 8 (no entry lost, level select, invincible) |
| A13 | disassembly (`zaxnes-local`, checked byte-identical), doc, probes in `littlenemowide/` |

## Choices written down

- The core is the reset vector alone: the margin asked for once, the path 14 cycles longer (two
  polls of the reset's wait), so the game runs as the original from there. Every other hook is in
  the `margin_enemies` component or an aid's (judge round 1: the NMI hook of every frame had made
  the run drift by lag frames with every option off).
- The margins' sprites go to the extension's second sprite page: the game's build (its turning
  order, its stop at 64) keeps the console's page to the original's sprites (judge round 1).
- A sleeper made by the screen-only test (`$D48B`) wakes by that test, not at the band; records
  dropped when the game clears their made flag (a death); the reserve also for records and for the
  six kinds with their own slot loops (two of them take two slots) and the animal's slot 1 ($D8CF, round 2); the decoder's row check
  compares palettes and needs non-blank matches (judge round 1). The three builds are in
  ASKED_AT_RESET (a state made without the pack gets its margin with every option off).
- Pop-in tests (`$D43C` off the screen, `$D48B` on it): the wide view's only for entries outside the
  original's window; an entry of the original's window keeps the game's test, else one held back
  while it was in the margin (CHR bank, slots) was never made once inside the wide view (found in
  Dream 8).
- The reserve never takes group 2's CHR bank in a margin: the game allows one changing bank, and a
  margin enemy holding it kept the original's next kind out.
- Slotless records only for a spawn that made one slot linked to its entry (a pair could be
  linked by slot index).

## Facts (for the next session)

- HANDOFF.md of the local disassembly is wrong in places: camera across `$55:$56`, down `$58:$59`;
  object x `$04C0:$04D0`; buttons A `$01` ... Right `$80`; `$97` is the dream. See `SOURCE.txt`.
- Probe kit: `littlenemowide/probes` (dreamy.ps1 reaches any dream through the game's own code).
