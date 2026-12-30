# WIDE-POWERBLADE

Power Blade widescreen pack, branch feat/wag-powerblade (packs: wag-powerblade, powerbladewide).

- Done: Power Blade (USA) `5CF536F4` (and its PlayChoice-10 and GoodNES overdumps, the same data
  CRC) and (Europe) `D0DF525E`, every option: margin enemies (objects' margin 56), their shots and
  children on their page with margin_freeze off, asleep, grey tint, slotless, room kept for the
  screen's enemies, blades limited to 4:3 (off: into the margins), no slowdown, smooth scrolling,
  invincible (touch, shot, suit, time; pits and deadly tiles still kill), level select (Select on
  the sector map, the gate too). Edge spawns waived: no generator at the edge (doc section 3).
- Margin decoder `wide_decode/powerblade.rs` (sector screens, 90 % self-check, rows 0-23).
- Judge round 1: the extension's zone time (`$500B` bit 5, `$501E`/`$501F`: the zone's code
  holds the machine, its exit runs the game's cycles in order, the clock to owe time back),
  `CpuBus::interrupt_entry`. Every hook a JMP or a JSR for a JSR with its game cycles queued: at
  margin 0 with the options on the NMI's entry, the pads' read and the main loop are the
  original's at every frame of 6000, the RAM too (stack aside). The margins' game code owed back:
  lag equal to the original's frame by frame, overclock 0.
- Round 2 (agent 2): the whole margin. The pack keeps every object's page (-2 to 2) in hack RAM,
  flipped at bank 11 `$BDB6`, `$A24C` and in the projectiles' move `$BD3F`; the band, the
  distances, the gates' children, the sprites, the records and the blades on 16 bits; the terrain
  past the game's collision map from the decoder's terrain port (`margin_terrain`, the column
  builder's classes; checked cell for cell against the map); the shooters' and projectiles' 4:3
  limits on 16 bits (a margin enemy's shot crosses the screen and hits Nova). At margin 248
  objects live on all five pages, x from -312 to 648. Slotless records and the take-back moved to
  the zone's page 1 (4 KiB shown at once).
- `PLAIN` build (`WIDE_DEFINES=PLAIN`) for the core of feat/wide-new without `$5021`-`$5023`.
- Boss rooms reached by setting `$4C` = 7 (doc section 5): the original has no lag frame in any of
  the seven; the pack none at margins 0 and 128.
- Not done yet: Power Blazer (Japan, mapper 33), GoodNES translations; the per-instruction charges
  inside multi-instruction hooks (the interrupts' exact boundaries).
- Not checked: deadly tiles with invincible; a scene where the original lags in play (none found).
- Round 3 (started): commit 24874438 had taken in the core files of feat/wide-new (staged by a
  test's `git checkout <ref> --`); restored by 9cbac225. Per-instruction trace (probes
  `pctrace.ps1`, `pcdiff3.py`): at margin 0 with the options on, the first timing difference is
  frame 1806, an IRQ asserted inside `wide_bdx`'s charge, taken by the core's
  `defers_interrupt` two cycles after the console's boundary (D, rejected by the core judge).
  Left: the plain core's trace, per-instruction charges for window, spawned, aim, dtarget, dvel,
  bmove and bstep, lag on slowed ROM copies, the unchecked items.
- Round 3 (agent 3, 2026-12-28), on the merged core lot:
  - The PLAIN build, its IVEC +7 vectors and the plain packs removed (the core counts an
    interrupt's entry in the zone).
  - Found by `pctrace.ps1`/`pcdiff3.py`: an IRQ taken between the read and write parts of one
    game instruction's charge (`wide_bmove`, frame 1809); `wide_aim` charging the game's own STA
    `$05` at `$8026` (+3 cycles per aim); `wide_fail` not charging the game's LDX at `$E993`
    (-3); `DTARGET_DONE` at `$BA1E` (an operand byte, `$12`: a JAM) instead of `$BA1F`.
  - Every hook charges one game instruction at a time after its work (`g_rN`, `g_sN`, `g_jsr`;
    the GAME macro gone). A DMC fetch asked for on a charge's last cycle halts the zone's next
    fetch with the halt held (one cycle lost): so the charges are queued and run at the hook's
    exit (`GO`/`g_flush`) unless an IRQ or NMI may come in their time, foreseen from the entries'
    clock (new margin_enemies vectors `wide_nmiv`/`wide_irqv`, the frame's cycles learned).
  - `hold_in` at every hook's entry (brief item 26): from a PATCH=0 state, `OPTS` 0 and 8 equal
    frame for frame (1200 frames), 6E1 equal but the first NMI's entry (the 32 cycles run before
    the bit, owed in that frame) and from frame 226 an IRQ asserted on a charge's last cycle.
  - Drawing code moved to the zone's page 1 (`call_margins`) for room.
  - Results: see the doc's section 5 and the agent's report.
- Doc: docs/hacks/powerblade/WIDESCREEN-HACK.md.

- Judge round (2026-12-30, main session): an entry read past the original's stop (the lists are
  not sorted by column) is no longer made at the game's edge (sector 2 entries 8 and 10 were made
  by the pack only); `beyond_band` takes page 1 from x `$40` and page -1 below `$C0` (objects past
  the original's band kept slots at margins past 128). Births of sectors 0-6 at 128 and sector 2
  at 248 the original's; no object past the band in a slot at margin 248. The DMC case of round 3
  is gone with core lot 2: `0x6E1` at margin 0, the RAM equal every 500 frames over 6000 (USA and
  Europe PAL), `$22` included. The doc regenerated (the charge queue and foresight text removed),
  the packs and docs of the pack repo in step. Open: Power Blazer (Japan) needs its own port
  (mapper 33, 76 of 77 places moved): the game is not complete for A12; one grey pixel at x 255.