# WIDE: R.C. Pro-Am (USA)

Night lot of 2026-12-27, game 7 of the list (`widescreen-nuit/PROMPT.md`). The hack's document:
`docs/hacks/rcproam/WIDESCREEN-HACK.md`; sources in `zaxnes_zxpksources/rcproamwide`.

## State: done for the USA build; A12 not done (no other ROM on the disk)

| Item | State |
|---|---|
| A1 decoder | done: `wide_decode/rcproam.rs`, the track from its own map (CIRAM page 0, rows modulo 240; the status bar is CIRAM page 1 after the sprite 0 split at line 167), 941/960 tiles of a race frame, first row and masked column too |
| A2 cars and objects in the margins | done (`margin_enemies`, bit 0): records past the screen to the hack's own list, drawn on the second sprite page at the game's wait for the NMI; the other segments' objects run for their picture |
| A3 asleep, tint | done (bits 5, 6): the other segments' objects' 7 bytes put back after their handler; grey flag, the game's own records never grey |
| A4 attacks 4:3 | not applicable: the weapons are removed by a timer and hit by world distance, past the screen in the original |
| A5 edge spawns | not applicable: no generator, every object placed at the race's start |
| A6 reserve, slotless | not applicable: fixed slots from the race's start; the margins never take a slot (records only, in the hack's list) |
| no_slowdown | done (bit 2): overclock 255 at `$A3DF` |
| smooth_scroll | done (bit 3): camera x and y with fractions at `$A3BE`, 783 moving frames offset 0 |
| invincible | done (bit 1): no puddle/oil touch, no spin from bumps, no crash from barriers or explosions (oil and puddle checked in play, the rest by code) |
| level_select | done (bit 4): Select in a race wins it, the next track follows (checked) |
| parity | every option off: the original's RAM in 5994 of 6000 demo frames (6 cut frames differ in OAM scratch); with the overclock the cut frames end, the demo leaves the original from frame 2747 |
| A12 | not done: USA Rev 1 (`AAED295C`) and Europe Rev 1 (`46931EA0`, PAL) not on the disk |

## Lessons

- The margin work cannot run before the split (line 167): it made the split late and lost
  frames. It runs at the game's wait for the NMI (`$A3E8`), the NMI held off, in overclock time
  asked at the frame's start (`$A247`); the idle loop is the pack's own spin at `$2000`.
- `$5007` needs bit 1 with the decoder: without it the second page's sprites are clipped to the
  nametable extents (nothing far in the margins was drawn).
- The game sets bit 3 of some records' attributes: the grey flag comes from the hack's own list
  only.
- Probes in `rcproamwide/probes` (`run.ps1` wraps the local `zz_new.rs`; the accessors are in
  `tools/zaxnes-probe-accessors.patch`).
