# WIDE: Bucky O'Hare (USA, Europe, Japan)

Night lot of 2026-12-27 (`widescreen-nuit/PROMPT.md`), one agent; disassembly Yoshimaster96
(`buckyoharewide/disasm`), its three builds rebuilt byte for byte.

## State: every option done, the three builds

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/buckyohare.rs`, the area's screens (between its two entrances) from the layouts, as `UpdateLevelScroll_Horiz` `$D623`; areas scrolling down keep black margins (stacked 256-wide screens) |
| A2 enemies in the margins | done: ninth bit per slot (`$C407`), edge kept within 128 (`$9F03`), list read ahead at the wide edges (`$D9D9`), the game's read never refused (`$DAF4`), scripts seen at x `$F4-$F7`/`$08-$0B`, the low 2 bits kept (`$DE05`), their children moved after the script, two player-distance tests on 16 bits (`$E1EF`, bank 2 `$95F5`), true terrain (`$C2A9`, `$DE44`), 16-bit collisions (`$83D0`, `$8678`, `$8934`), sprites on 16 bits after the game's (`$D158`, `$D272`); spawners left on the screen |
| A3 asleep, tint | done: entries made ahead run no script and take no hit until on the screen, grey |
| A4 attacks 4:3 | done: on, the shots leave at the edge; off, tracked, waking sleepers and pictures, giving their slot back |
| A5 edge spawns | done: the floating logs (bank 2 `$891F`) at the band's edge; the other spawners are random-on-screen or static (doc section 3) |
| A6 reserve, slotless | done: margin holders of a slot the game gives away kept (29 bytes, 16 records) and put back; sleepers as pictures from their first frame |
| A7 invincible | done: the damage's test `$8519` in play, the deadly floors made solid (`$92A6`), the edge push kept in `$0E-$F1` (`$9533`); pits still kill |
| A8 no slowdown | done (`$FBC3`); off: 16 lines without a band, 96 with one, ended at the wait `$FB83`; lag 84 original, 85 hack, 64 with it (the game's own start waits) |
| A9 smooth scrolling | done (`$C3EF`): across and down (down not run); 127 moving frames, offset 0, margins 0 and 128 |
| A10 level select | done: paused, Select (edge-detected) to the next area; past the last one the level cleared as by its boss; level 5 steps through its maze areas in table order |
| A11 parity | every option off, margin 0 and 128: RAM, nametables and work RAM equal over 6000 frames (USA), at 2000/4000/6000 (Europe, Japan) |
| A12 | done: Europe (PAL) and Japan packs from the same sources (`BUILDS`, `B_*` in `wide.s`) |
| A13 | done |

Checks: `buckyoharewide/probes` (the probe test, its accessors patch in `tools`), the hack doc
section 5. Not checked in play: the logs in their own level (checked with a poked spawner), the
escape pod's ride, the deadly sides under invincible, aimed shots of a shooter in a margin.

Judge (2026-12-27): CHANGES fixed: the spawner table read from the zone fantome (PPU registers) made immediates; children of margin scripts kept at the seen x then shifted; fake x keeps its low 2 bits; slug and rolling trooper distances on 16 bits; invincible edge push clamped; blank rows need the area rule; idle loops (FB83, FB85) / Europe (FB85, FB87); Europe's disassembly claim corrected (PRG only, chr_e.bin missing); level 5 level select tested.
