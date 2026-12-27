# WIDE: R.C. Pro-Am

Night lot of 2026-12-27, game 7 of the list (`widescreen-nuit/PROMPT.md`). The hack's document:
`docs/hacks/rcproam/WIDESCREEN-HACK.md`; sources in `zaxnes_zxpksources/rcproamwide`.

## State: done in the four builds (USA, Europe, USA Rev 1, Europe Rev 1)

| Item | State |
|---|---|
| A1 decoder | done: `wide_decode/rcproam.rs`, the track from its own map (CIRAM page 0, rows modulo 240; the status bar after the sprite 0 split), tables per build (`USA`, `EUROPE`, `REV1`, `EUROPE_REV1`) |
| A2 cars and objects in the margins | done (`margin_enemies`, bit 0): records past the screen to the hack's own list, drawn on the second sprite page at the game's wait for the NMI; the other segments' objects run for their picture |
| A3 asleep, tint | done (bits 5, 6): the other segments' objects' 7 bytes put back after their handler; grey flag, the game's own records never grey |
| A4 attacks 4:3 | not applicable: the weapons are removed by a timer and hit by world distance, past the screen in the original |
| A5 edge spawns | not applicable: no generator, every object placed at the race's start |
| A6 reserve, slotless | not applicable: fixed slots from the race's start; the margins never take a slot (records only, in the hack's list) |
| no_slowdown | done (bit 2): overclock 255 at the frame's start and the bumps' call; cleared at `$A806` (results, loads) |
| smooth_scroll | done (bit 3): camera x and y with fractions, 783 moving frames offset 0 |
| invincible | done (bit 1): no puddle/oil touch, no spin from bumps, no crash from barriers or explosions (USA: oil and puddle checked in play, the rest by code; other builds by code identity) |
| level_select | done (bit 4): Select in a race wins it, the next track follows (checked in the four builds) |
| parity | core = reset vector + checks only, every per-frame hook in margin_enemies or the aids; played input press2.txt, 6000 frames, all RAM: options off equal in the four builds; margins on: the race the original's (2270 race frames in both, no lag), one frame of drift at the race's exit (USA) or the game over (Europe), none in the Rev 1 builds |
| A12 | done: Europe (AxROM, PAL), USA Rev 1 and Europe Rev 1 (MMC1, 32 KiB PRG, CHR-ROM: race frame rewritten, sprite lists in another form), each played into a race at margin 128 |

## Lessons

- Second judge: the four per-frame hooks were in the core: every race frame paid 84 cycles with every option off, and the title started a frame late. Core = reset vector (14 cycles, two vblank polls) and byte checks.
- The game's scratch $10-$25 must be kept over the hack's work (Rev 1's speed display reads $20 before writing it).
- The decoder's row check must not count tile $00 (grass and every menu's blank) out of a race.

- The margin work cannot run before the split (line 167): it made the split late and lost
  frames. It runs at the game's wait for the NMI, its 200 overclock lines asked there (not at the
  frame's start, where the game's logic got them too and lost fewer frames than the original).
- Parity hangs on the cycle: the split is a 7-cycle poll and the sprite DMA is one cycle longer on
  odd cycles, so every hack path before the split is balanced to 14 cycles, with no branch across
  a page (`CULL_PAD`); a 7-cycle change at the frame's start was enough to lose a frame.
- `$5007` needs bit 1 with the decoder: without it the second page's sprites are clipped to the
  nametable extents.
- The PRG window shows the pack's code, not PRG-ROM, while a pack runs: it cannot read bank 1.
- A bank 1 NMI vector stub (9 cycles in the boot's bank 1 NMIs) shifted the European boot by a
  frame: not used.
- Probes in `rcproamwide/probes` (`run.ps1` wraps the local `zz_new.rs`; `reloc.py` finds the
  USA's code in another build with its absolute operands masked; `phase.ps1`/`phcmp.py` compare
  the cycle at which PCs are reached; `pagefit.py` the page crossings).
