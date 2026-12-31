# G.I. Joe: A Real American Hero (USA): the widescreen hack

This document describes completely the modification of *G.I. Joe: A Real American Hero (USA)*
that Zaxnes ships as a built-in hack pack. The appendices hold the new code and the build script,
which writes every hook after checking the bytes it replaces.

Studied from the local disassembly in `gijoewide/disasm/zaxnes-local` (`SOURCE.txt`: rebuilt byte
for byte, SHA-1 `D64AEE0326D862664EEB35A9010CAE31217A0C69`). Its banks are mostly left as data;
the code used there (the object loop, the lists, the handlers, the player's shots) was read from
the ROM's bytes with a 6502 disassembler, at the addresses this document gives.

**Every option of the list is here.** The game had one release, in the USA; its
fan translations and trainers get the same pack (section 5).

---

## 1. Identity

| | |
|---|---|
| Source ROM | *G.I. Joe: A Real American Hero (USA)*, MMC3, 128 KiB PRG, 256 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `1D2D93FF` |
| Pack | `gijoe-widescreen.zxpk` (format 2, NTSC, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), the reset vector, hooks in the fixed banks and in banks `$07`, `$0C` and `$0D`; nothing in the game's free space |

## 2. The game

- MMC3 in PRG mode 0: banks `$0E` and `$0F` fixed at `$C000`/`$E000`. A far call (`$C10F`, A =
  bank x 16 + entry) maps a bank pair at `$8000` and jumps through the bank's table there. The
  reset is `$EED2` (`SEI`, `CLD`, then waits polling `$2002`), the NMI `$EF46`; the NMI calls the
  sound at `$F016` (`JSR $8000`, bank `$0C`).
- **The play loop** (bank `$0C`, `$807A`) waits for the NMI at `$82D6` (the idle loop
  `$C205`-`$C20B`, which also stirs the random byte `$B8`), copies its sprite page `$0200` to
  `$0300` for the NMI's DMA (`$65` = 3 at `$832D`), latches the scroll (`$8338`), then runs the
  frame: the player, the objects (`$E972`), the lists' read-ahead, the sprite build. Start pauses
  (`$8089`), the loop ends at `$80F4` when `$BF` bit 0 is set (a stage cleared, or the team lost).
  A second loop of the same shape (`$823A`) calls the same
  routines (`$82D6`, `$8398`, `$E972`): the hooks below serve it too.
- **The world.** The camera is `$CC:$CB` across and `$CE:$CD` down in world pixels; the scroll
  `$57`/`$5A`, PPUCTRL `$54` (8x16 sprites). A stage's map: its screens' table at `($82)` (an entry
  at `x x 2 + y x $8A`), a screen 16 x 12 metatiles of 16 pixels, their tiles at `($84)` and
  attributes at `($86)` (bits 7-6 the palette, the low nibble the kind: 4 a breakable block, whose
  state is a ring of bits at `$0614`), in banks `$7F`-`$80` of the map. The scroll kind `$C0` picks
  the camera's routine (`$C7D3`); kind 2 adds a far layer, the sky, with its own camera
  `$D0:$CF` = the camera / 4, scroll `$58`/`$5B` and nametable `$55`.
- **The objects.** 16 slots, arrays from `$0400` (`$0400` the type, `$FF` free; `$0410` the list
  entry's id). An object's x and y are on 16 bits relative to the screen (`$0470:$0450`,
  `$0480:$0460`). The object loop (`$E972`) takes each type's descriptor (bank `$06`), asks for its
  graphics set (`$E9CB`, `JSR $C143`: three sprite graphics slots `$07C4`-`$07C6`) and runs its
  handler (`$E9E3`). Each handler moves its object with the camera (`$DF3E`) and calls the removal
  band (`$E769`: the centre past `[-40, 297)` across or `[-40, $E8)` down); some sleep off the
  screen (`$E7BE`).
- **The lists.** Each screen has a list of entries in bank `$0B` (`[x, y, id, kind, ...]`), read
  ahead over the span the camera swept (`$EAD9`: scrolling right from the last camera plus `$121`
  to this one's plus `$120`, left from less `$20` to the last less `$21`; down `$EB5E`; at a
  start, `$EBD4`, from less `$20` to plus `$120`). An entry is made at `$ECD8` (its spawn
  routine through `$ED52`) unless its id is already in a slot.
- **The collisions** (`$E19C`, `$E1B4`, `$E206`) take the boxes' low bytes only, an off-screen box
  clipped or left out by its high byte (`$E1BC`): an object off the screen never collides.
- **The player's shots** are another table (`$05C0`, 14 entries) with an 8-bit x (`$05CE`) and no
  high byte, removed when they wrap (bank `$0D` `$B48C`, `$B524`) and tested against the enemies at
  `$E298`.
- **The sprite build** (`$C61A`, its common part `$C634`): a row's first x (`$C6F8`), the next
  sprite 8 more or less (`$C776`), the store (`$C754`); the game keeps only whether the x's high
  byte is 0 (bit 7 of `$F7`).
- **The game's debug** is still there behind constants: in the play loop (bank `$0C` `$80C7`,
  `LDA #0 / AND #8`) A+B+Left ends the stage (`$BF` = `$21`) and A+B+Right kills; the damage
  routine (`$E40C`) skips the player's damage when a constant (`$E40E`, `LDA #$00 / AND #$08`) has
  bit 3.
- The pad: held `$5E`, pressed `$60` (A `$80`, B `$40`, Select `$20`, Start `$10`, Up `$08`, Down
  `$04`, Left `$02`, Right `$01`). Select changes the weapon (bank `$0C` `$9549`). The mission is
  `$B2`, its stage `$B3`.

## 3. The hack

- **The margins** are Zaxnes' margin decoder for this game
  (`rust/crates/zax-nes/src/wide_decode/gijoe.rs`): each row is read from the stage's map, tried
  first as the playfield (camera `$CB`, scroll `$57`/`$5A`, nametable `$54`) and then as the sky
  layer (`$CF`, `$58`/`$5B`, `$55`); a row is kept only when 24 of 32 of its centre columns show the map's tile with the map's palette
  (the attribute table's): the status bar's and the menus' empty rows show the sky's tile 0 too,
  but not with its palette, so the status bar, the menus and the briefings keep empty margins. The breakable blocks
  come from the game's ring. The nametable bit the game keeps with the scroll (`$54`) is not
  always the frame's as the camera crosses a 256-pixel boundary (2 frames at some crossings, the
  RAM's and the PPU's a frame apart): the place one screen either side is tried too and the one
  whose centre shows the map taken. The 4:3 edges' columns are redrawn from the map (the game
  writes them late): one on the right, two on the left, where the second column shows a stale
  tile on the frames the game's new metatile column lands there (every 16 pixels of scroll).
- **The jet at a stage's end** (the scene the interrupts draw as 7, `$6A`, set at bank `$0C`
  `$87F8`; the decoder's part). The jet flies over the ground in a band of its own scroll
  (`$071A`, from `$0791`, the IRQ `$F932` showing nametable row 7 from `$F95C`), its rear an object
  drawn in sprites, its front four rows of background tiles (`$2100`). The game keeps the band in
  one nametable's width and writes a jet column only as it passes the screen's left edge (bank
  `$0C` `$88C3`: column `($0791 + $28) / 8` of the picture `$89D8`/`$89E8`/`$89F8`/`$8A08` at
  plane column `$0791 / 8 + 1`), blanking it there as the jet goes back (`$890C`), so that nothing
  of it comes round on the right. The margin then showed the rear object and a black bar up to
  the 4:3 edge: the band's rows match no layer of the map and lost the two redrawn left columns,
  and the jet's columns past the edge were never in the nametable. The decoder draws them from the
  game's picture at the place the game writes them (band column `c`, signed from the row's own
  scroll, holds the jet's column `c + 4`), the band's other margin columns empty (one rock, nothing
  round the ring), its centre columns the nametable's; not from step 4 of the stage's end (`$ED`,
  `$897C`), where the game blanks the jet's rows. The jet's four rows are the band's before any
  other test (owner's movie mv6): while few of its columns are on the screen their centre shows
  the map's sky, and the ring's test below took them for the playfield's, their margins the
  nametable's: the jet's body missing in the left margin between its rear object and its front,
  or a copy of its front in the right margin. The jet is drawn once the interrupts show the band
  (its height `$0717` set, `$F91B`) with its scroll the jet's (`$071A`, copied from `$0791` a frame
  late, `$F927`, within 8 pixels): on the scene's first frame the rows still have the playfield's
  scroll, on the next two the band the stale `$FF`, and a piece of the jet showed at the screen's
  left edge, where the original shows nothing. In the same scene the camera goes round within
  one screen (`$87A6`: `$CB` and `$57` count on, `$CC` stays) and no column is written: the
  nametables (both the same) keep the 256 pixels of the map they held when it began (at stage
  1-1's end the second half of screen `$0B` and the first of `$0C`), shown round and round. A row
  whose centre columns each show the map at its place or a screen to either side is the
  playfield's, and its margins are that ring again (before: the map's screens around the camera,
  the bush and the trees of screen `$0A` in the left margin over the water).
- **The margin** is asked for at the reset: the reset vector (`$FFFC`) points to `wide_boot`, which
  does the game's `SEI` and `CLD`, asks for 248 and goes on to `$EED4`, 14 cycles later (two of the
  waits' polls of `$2002`, 7 cycles each: the wait ends on the same cycle). Each play frame's page
  copy asks for it again. Nothing is added to the NMI.
- **The enemies in the margins** (`margin_enemies`). Every hook of the enemies is this option's
  component: with it off the game's code is untouched. The objects' margin OM is the host's
  margin, at most 208 (the band's right edge 297 + OM stays below 512, the game's x high bytes
  being 0, 1 and `$FF`). With OM:
  - the lists' read-ahead moves out by OM (`$EB5B`, `$EBCC`, `$EC1F`); when OM grows (an option or
    the host's margin changed) the places between the old and the new edges are scanned once
    (`$EAE6`);
  - the removal band becomes `[-40 - OM, 297 + OM)` (`$E769`, `wide_band`);
  - the sprite build keeps the x's true high byte (`$C6F8`, `$C776`); a sprite in a margin of OM is
    put in a buffer (`$C754`), which the extension's second sprite page takes at the page copy
    (bank `$0C` `$832D`): no sprite of the screen is pushed out of the game's 64. The page is hidden
    at the pause (`$8089`) and at the loop's end (`$80F4`), and cleared whole at its first copy (the
    extension's RAM as at power-on, or after a state made without the pack: a ready byte), before
    it is turned on. Past 64 margin sprites in a frame, one is overwritten from a place that moves
    each frame: they take turns, as the game's own sprites past its page;
  - the graphics slots: the original draws nothing off the screen, so an object there holds no
    slot. The margins' sprites count apart (`$E9CB`, `$83CB`): an object the original has, in a
    margin, takes a slot as on the screen (the game's request at `$C143`, the original's path), and
    an object of the 4:3 screen that takes it back hides the margins' sprites built with it for
    that frame. An object the original does not have (its turn held, below) changes no slot: the
    slots `$07C4`-`$07CF` are kept through the hold and put back at its end. With its set already
    in a slot it is drawn with that slot's tiles; otherwise (`wide_graphics_x`) it is drawn from
    its set's own CHR bank: a set is the 1 KiB bank the game puts in a slot's MMC3 register (R3-R5
    take `$07C4`-`$07C6` raw, `$82DF` and `$EFF3`), so the object's sprites take slot 0's tiles
    (`$3B` = `$40`, its slot counted apart, `OWN_SLOT`) and their second-page entries carry the
    extension's own-bank flag (`$5401 + 4n` bit 1) and that bank (`$5402 + 4n`): the core reads
    their patterns from it, whatever banks the game shows, the game's slots untouched.
  An object in a margin acts as the original's off the screen: it does not collide (the game's
  test), and the game's soldiers that sleep off the screen (`$E7BE`) sleep there too.
- **Asleep enemies** (`margin_freeze`, tint `margin_freeze_tint`). An entry of the lists made in a
  margin, outside the game's own span (the camera less `$20` to plus `$120`), waits: the object
  loop's call of its handler (`$E9E3`) is skipped until its place reaches that span. It still moves
  with the camera and meets the band. It shows the last picture its handler drew (none yet: its
  kind's first, facing the player), greyed with the tint. With the option on, the game's own
  off-screen sleep (`$E7BE`) is the margins' sleep: the object shows there, still. With it off,
  such an object acts in the margins as on the screen.
- **Slotless sleepers** (`margin_freeze_slotless`). A margin entry takes no slot: it is kept as a
  record (at `$ECD8`, 8 records), drawn each frame after the object loop (`$E9F1`) with its kind's
  first picture where the game would make it, and made by the game's own code when its place
  reaches the game's span. A record whose graphics set is not in one of the three slots is drawn
  from its own CHR bank, as a held object (above: slot 0's tiles, `OWN_SLOT`, the bank on the
  second page); it never takes a game slot. A record leaving the wide view is dropped (the read-ahead finds it
  again); all are dropped at a stage's start.
- **The reserve** (`margin_reserve`). A margin entry is made only while more than 4 of the 16 slots
  are free; otherwise it waits as a record and is tried again each frame, made at the latest when
  its place reaches the game's span, where the game makes it. Checked by a build where every margin
  entry waits (16 slots kept): the same 85 entries made at the original's camera places, within 2
  pixels, over 2400 frames.
- **Edge spawns** (`margin_edge_spawns`). The one kind the game puts at the screen's edge rather
  than where its entry is: the fliers of kind `$39` (bank `$07` handler `$AA3F`), whose first frame
  sets x to 256 (`$AA71`) and which then drift in from the right. With the option one starts past
  the wide view's edge, 256 + OM, one at a time as the game makes them. They never sleep and are
  never records (`margin_freeze`, `margin_freeze_slotless`): a sleeper would jump to the edge when
  it woke.
- **The bosses** (owner's movie mv6, 2026-12-31; part of `margin_enemies`). Six kinds start a
  boss's scene from their spawn routine (the descriptor's +6, called by the lists at `$ED52`): the
  object made in slot 0 (`LDX #$00 / JSR $DDCD`) and a camera kind of its own written to `$C0`:
  `$20` the jet of stage 1-1's end (bank `$06` `$8DA7`: `$C0` = 1, its scene 7 then set at bank
  `$0C` `$87F8`), `$2A` (bank `$09` `$BAFF`), `$2D` (bank `$07` `$A14C`), `$2F` (`$A546`), `$35`
  (`$B2ED`), `$3B` (`$B8A2`). The read-ahead moved out by OM made the jet's entry 128 pixels early,
  at x 407 in the right margin: its handler started the scene at once, the camera at `$0B81`
  instead of `$0C01`. The scene's loop keeps `$CC` (`$87A6`), so the fight ran in screen `$0B` and
  ended when the camera reached `$0C00`, the stage's end: the camera stopped there, the jet waited
  off the screen (x 280, y -8) and never came back to be shot, and the stage could not end (the
  owner's "second part of the boss" was the stage's last screen, the rocks and the pillars of its
  map, in the margins). Now an entry out of the game's span (`entry_x`, page 1, through
  `boss_margin`, resident) is left to the game's own read-ahead when it is one of those kinds, so
  the boss is made where and when the original makes it, and while a boss's scene runs (its kind
  in slot 0, `boss_on`) no margin entry is made and the records are dropped (`records_run`): the
  game's read-ahead makes their entries in its own time (REQUIREMENTS.md D33: the margins send no
  enemy into a boss's fight). The boss itself is drawn whole in the margins as it flies there.
- **The player's attacks in the margins** (`player_attacks_4_3`, off by default). On: the player's shots are
  the original's, unseen past the 4:3 edge and removed there. Off (with an objects' margin): the
  shots' table (`$05C0`, 14 shots; `$05CE` x and `$05DC` y on the screen, 8 bits) gets a ninth bit
  of x in the hack's RAM, set to 0 by the table's one allocator (`$DD0B`: every shot starts at the
  player) and carried through each change of x: the scroll's correction (bank `$0D` `$B475`), the
  moves (`$B524`, `$B58D`, the bouncing shot's step `$B25C`, the blast's `ADC #$08` at a block
  `$B59B`). The edge tests (`$B48C`, `$B27C`,
  `$B524`) remove a shot past `[8 - OM, 248 + OM)` instead of `[8, 256)`. The loop (`$AF8B`) gives the
  high byte to the sprite build (`$21`), which draws the shot in the margin like any object; the
  sparks' single-sprite draw (`$C5DC`) puts theirs in the second page too. The background test
  (`$D16A`) takes the shot's world place with its high byte (`$D17C`); in a margin, a place outside
  the stage's screens hits nothing (`$D1B8`) and a breakable block is a wall (`$D1DC`: the game
  keeps the blocks' state for the screen's columns only, `$0614`). The hit test: an object's box
  wholly in a margin, which the game drops (`$E1BC`), is tested against the shots on 16 bits
  (`wide_box`) and a hit goes to the game's own (`$E2B7`: the damage, the shot removed at `$E344`);
  the game's 8-bit test of a box on the screen (`$E298`) leaves out the shots in a margin, whose
  low byte alone would meet the box on the far side. A box reaching the screen from the left is
  the game's (clipped to the screen). With the option on, or no margin, every hook runs the game's
  code. An asleep enemy runs no handler, so no hit test: the shots pass it as the original's
  off-screen.
- **The enemies' shots** (`$0520`, made at `$DD21`): the original's off-screen enemies never fire
  (`$DD21` drops a shot whose parent is off the screen) and a margin enemy acts as the original's
  off the screen, so it holds its fire until it reaches the 4:3 screen, whatever the options.
- **CPU time** (AGENT-BRIEF item 23, the core's timeless zone, `$5007` bit 6). The extension holds
  the PPU and the APU on every cycle of an instruction of the zone: the hack's own code takes none
  of the game's time, before line 240 or after it, and no overclock line is asked for with
  `no_slowdown` off. Left real are each hook's cycles in the game's ROM (its JSR or JMP and its
  NOPs) in place of the game's instructions it replaced. Every JSR hook is a JMP (3 cycles, the
  time of a short first instruction, so that an interrupt lands at the original's instruction
  boundary as often as possible) to a trampoline of its place (`src/tramps.inc`, written by
  `build.py`): a charge (`$501E`, the machine runs that many cycles now) of the game's cycles there
  (`tools/costs.json`, measured in the probe per place) less the JMP's, the routine, then on past
  the place. A place of several paths charges the path the game would have taken in its routine
  (`ADJ`: `$C6F8`, `$C754`, `$C776` with the game's `JMP` at `$C79B`, `$DD0B`, `$AFFB` with the
  `RTS` at `$B001`, `$B524`, `$E1BC` with the game's clip, `$E769`, `$E7BE`), a debt (`$5020`)
  where the hook takes longer. Where the hack stood in for the game's own code (the screen test at
  `$E7BE`), the game's code runs in its ROM, in its time. The frames' real work is the original's to
  the cycle (the probe's frame by frame count), the noise below aside. The interrupts' vectors
  (`$FFFA`, `$FFFE`) go through the zone; the core counts an interrupt's 7 entry cycles as game
  time even when it breaks into the zone's code (the core lot of feat/wide-new 5cdbdf8d), so nothing
  is charged there and nothing is pushed (but below, page 1).
- **The zone's page 1** (`$500B` = `$C1`, as Vice and Super C): the 4096 bytes of the zone were
  full; the cold code (the records, the reserve, the slotless pictures, the grown margin's gaps, the
  smooth scrolling's report, the level select, the spawns' duplicate test and slot search) runs
  from page 1, shown at `$2800`-`$2FFF` for its calls (`P1_CALL`, from the resident 2 KiB). Page 1
  calls the game's code and page 0's only through the resident `GC_CALL`, which shows page 0 for
  the call, so that every hook the game's code meets finds its trampoline. An NMI or IRQ taken
  while page 1 is shown runs the game's handler with page 0 and returns through `p1_rti_n` /
  `p1_rti_i` (a frame pushed under the game's, in the zone's time), which shows page 1 again.
- **The margins' work held** (`$501F`, the hold kept through the game's code): everything the
  margins add, which the original does not have, takes no game time.
  - Every object the original does not have is marked (`WV_MARK`): made ahead of the game's
    read-ahead (a list's entry out of the game's span, or a record made by the hack), made by the
    hack's held work (its children, its items), or kept past the original's band across
    (`[-40, 297)`, marked at the band `$E769`). A marked object's whole turn is held from the
    loop's slot test (`$E983`) to its next slot (`$E9E9`): its graphics request, handler, draw and
    collision tests (`$E19C`, with `$E1BC` and `$E298`, run from the handlers). The original's
    free slot is charged there (`LDA`, `CMP`, `BCC`, `JMP`: 11 cycles) and the loop's count
    `$070B` is the original's.
  - The spawns' duplicate test (`$DDB3`) and slot search (`$DE0B`) charge the original's cycles,
    the marked objects counted as free slots. When the game's own read-ahead makes an entry whose
    made-ahead copy is alive (no hold, a list's spawn), the copy is handed over: unmarked, the
    game's own object from then on: the game makes the entry as the original does, in the
    original's slot and in its time, and the copy is then dropped (it never ran, asleep) or moved
    over the new object (it ran), keeping its place.
  - What the held work changes stays the hack's: the random state (`$B8`, `$B9`), the graphics
    slots, the game's scratch (`$10`-`$3F`, `$F0`-`$F8`, `$74`; the interrupts write none of them)
    are put back at the hold's end; a free slot an object the original does not have takes keeps
    the original's bytes (all 18 arrays, `$0400`-`$051F`) and gets them back when that object
    leaves it (moved, dropped, or gone in its turn), so that the game's next spawn there finds the
    original's; its sprites go to the second page, the game's page and its count untouched.
  - Enemy shots (`$0520`, 16): one made by held work is marked; the table's search (`$DD14`) is
    the original's (a marked shot in the original's entry moved to the lowest free one, or
    dropped) and the shots' loop (bank `$0D` `$B5C7`) holds a marked shot's turn, charged as the
    original's free entry.
  - Player's shots with `player_attacks_4_3` off: a shot the original removes at the 4:3 edge
    (`$B524`, `$B48C`, `$B27C`) and the hack keeps in the margin is marked; the original's removal
    is charged (its `LDA`, `STA`, `PLA`s and `RTS`, and each `RTS` it lands on back to the loop's
    next shot) and the rest of its turn held; from then on its turns are held as free entries, the
    allocator (`$DD04`) takes its entry where the original does (the shot moved or dropped) and
    the entry gets the original's bytes back when the shot is gone.
  - With `margin_freeze` off, an object the original has, in a margin, runs where the original's
    sleeps (`$E7BE`): the original's sleep after the test is charged by its caller (`$E7FB`: 16
    cycles; bank `$08` `$B101` and `$AFB6`: 8; bank `$07` `$A4BC`: its off-screen path, 46) and
    the rest of the turn held (its handler, move and draw take no game time). Bank `$07`'s path
    also writes slot 0's bytes (`INC $0420`, `$04F0` from `$DC`, `$0500` = `$80`): those are made
    as the original's; its writes to the object itself (`$0420,X`, and its y `$0460,X` = `$80`,
    `$0480,X` = 0) are not, the object acting in the margin instead.
  - What that leaves different, by design (`margin_freeze` off is the option of objects acting in
    the margins): the original's object stays where it went to sleep, the pack's moves (walks,
    turns, fires as its handler does). From the first such object that then reaches the 4:3
    screen at another frame or place than the original's, the game's own work on the screen
    differs (another object to run, collide and draw), so its lag frames do as well; until then
    the frames are the original's (sync places equal frame for frame). From a state made without
    the pack at stage 1-1, frame 4400, the first difference is at frame 12: the object of slot 15,
    made at x 280 in the right margin, has walked onto the screen while the original's still
    sleeps at x 280. In the
    stages 1-3, 1-5 and 2-1 states, 300 frames stay equal. With `margin_freeze` on (21, 761, 7E1)
    the margin objects sleep as the original's and nothing of this applies.
  - Also held: an asleep margin object's turn, an object run where the original's sleeps, a
    player's shot in a margin (the original's loop only skips its free slot, 9 cycles, kept real),
    the read-ahead's strip in a margin and the margins' pieces of its spans (the game's own strip
    and span then scanned in their time), the grown margin's gaps, the records, the slotless
    pictures.
  - The lag frames over the six scripts (2400 play frames from power-on, frame 4200 on), the
    default options without `no_slowdown` (7E1):

    | | t40 | t29 | t53 | j33f4 | j47f6l | j61f5 | total |
    |---|---|---|---|---|---|---|---|
    | original | 87 | 80 | 51 | 200 | 95 | 117 | 630 |
    | margin 0 | 102 | 118 | 57 | 119 | 50 | 138 | 584 |
    | margin 128 | 88 | 135 | 58 | 158 | 59 | 117 | 615 |
    | margin 128, `player_attacks_4_3` off (761) | 113 | 148 | 48 | 134 | 48 | 73 | 564 |

    At margin 0 the lag frames are the original's one for one over the first 1606, 884, 1328, 470,
    604 and 1583 play frames (the same with the interrupt entry counted by the core); then a single
    frame flips and the gameplay differs from there, which swings a script's count either way
    (j47f6l 50 against 95). What remains is below the instruction: an NMI or an IRQ breaking into
    a hook's real cycles is taken at another instruction's end than the original's, a few cycles
    off, its OAM DMA then 513 cycles instead of 514 (or the reverse), the DMC's fetches on other
    cycles.
  - At margin 128 the paths differ from the first margin enemy on (the first random draw that
    differs comes 125 to 1158 play frames in at 7E1). On the frames with the same camera at the
    same frame as the original's: 172 lag frames in the original against 173 (7E1: 38/38, 24/25,
    10/10, 17/17, 12/12, 71/71), 26 against 25 (761); the game's own objects per such frame 1.83
    against 1.83, 1.93/1.98, 1.99/2.02, 2.05/2.02, 2.09/2.14, 2.09/2.10 (7E1), and on 97% of them
    the game's objects sit in the original's slots. On the frames where the camera pairs with the
    original's (the nearest frame within 120): 7E1 360 against 372, 761 220 against 153. From a
    state made without the pack (play, frame 4400; stages 1-3, 1-5 and 2-1), its inputs replayed
    with the pack at margin 128: every sync place (`$C205`, `$E972`, `$EAD9`, `$F2F2`, `$EF46`)
    equal frame for frame over 120 and 300 frames with 7E1, 761 and `margin_freeze` alone (21),
    and with `margin_enemies` alone (01) in those stages, but for the first NMI's entry (the
    hold's debt paid back there); with 01 from frame 4400 the margin object that acts where the
    original's sleeps reaches the screen sooner (frame 12), by design.
- **No slowdown** (component `no_slowdown`, on): the NMI's call of the sound (`$F016`) becomes
  `JSR wide_clock`: overclock 255 first.
- **Smooth scrolling** (component `smooth_scroll`): at the play loop's scroll latch (bank `$0C`
  `$8338`), the camera of the picture the next NMI shows, `$CC:$CB` across and `$CE:$CD` down. Only
  the play loops reach it: the menus report nothing. The camera moves by whole pixels.
- **Invincible** (component `invincible`), bytes only: the game's own debug constant at `$E40E`
  made `LDA #$08`, so the damage routine skips every hit, and the auto-scrolling stages' crush
  (bank `$0D` `$ABE2`) made `RTS`. The pits still kill (bank `$0C` `$94B0`) and so does the clock
  run out (`$8409`); the label says both.
- **Level select** (component `level_select`): hold Up and press Select in play (bank `$0C`
  `$9549`, the weapon change's test, `wide_level`): the stage ends the way the game's debug does
  (`$BF` = `$21`), the next stage follows. Its own edge from the held pad: held Select ends one
  stage. Not while the team dies or a stage ends (`$BF` bits 5-7). The Select is eaten (no weapon
  change); without Up, Select is the game's.

Not here, for this game: nothing of the list. The enemies' shots from the margins are not added:
the original's off-screen enemies never fire (`$DD21`), and the margins' enemies are the
original's off-screen ones. A shot in a margin breaks no block (the game keeps no block state
there).

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the enemies made, moving and drawn in the margins (up to 208 pixels) |
| `invincible` | 1 | off | no damage, no crush in the auto-scrolling stages; pits and the clock still kill |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Up held and Select in play: the next stage |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until the game's own place |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `player_attacks_4_3` | 7 | off | the player's shots unseen past the 4:3 edge, as the original's; off: they fly into the margins and hit the enemies there |
| `margin_edge_spawns` | 8 | on | the kind `$39` fliers made at the wide view's edge |
| `margin_reserve` | 9 | on | margin spawns leave 4 slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

With the widescreen off, the game is the original (the pack is not applied). With every option off
the game's code is the original's but for the reset's 7 real cycles more, which end its first
wait on the same cycle, and the interrupts' vectors through the zone (no time, nothing pushed): the
RAM is the original's (section 5). With `margin_enemies` on at margin 0, the logic and the lag
frames are the original's but for the noise of CPU time above, so a movie recorded without the
pack may lose sync after many busy frames.

## 5. Checks

- The margins (margin 128): mission 1 stages 1 to 4 and mission 2's snow (the sky layer), the
  rows of the map matching the screen 32 of 32 in stage 1-1; the status bar and the menus with
  empty margins. Checked against the judge's findings (script `t40`, options `7E5`, frames
  4300-6600, every frame): no frame with blank margins (before: 8, at the camera's crossings of
  `$0200`, `$0400`, `$0600` and `$0B01`), and the 4:3 edge columns against the previous frame
  shifted by the scroll (`probes/edgecheck.py`): 0 bad left-edge frames of 605 (before: 85 of 2018),
  0 on the right.
- The enemies (margin 128, every enemy option on): the stage's entries made ahead in the right
  margin and drawn there, the ones left behind drawn in the left margin; the same 85 list ids made
  over 2400 play frames as at margin 0 (also with only `margin_enemies`, and with the freeze
  options).
- The reserve: the build where every margin spawn waits makes the 85 entries at the original's
  camera places, within 2 pixels.
- The graphics slots: the jet at the end of stage 1-1 drawn without other objects' tiles (its rear
  unseen in the margin while the screen's objects hold the slots).
- Asleep and its tint: the second page's flags carry the grey bit for the asleep objects.
- The player's shots (margin 128, `player_attacks_4_3` off, from power-on through mission 1 with
  the gun selected): shots drawn in the right margin; a test build recording each
  margin hit (`DEBUG_HIT`) gives at least 13 hits over 1800 play frames, each with the shot's x within the
  box (e.g. shot `$0120`, box `$0114` width 16; shot `$010F`, box `$0102`), its y within the box's
  height, none on the far side; the game's on-screen test no longer meets margin shots by their
  low byte (before that hook, some hits there were the far side's). Option on: the shots stop at
  the 4:3 edge as the original's.
- Edge spawns: a kind `$39` flier made by RAM in a free slot at stage 1-1 (margin 128): x `$0180`
  (256 + 128) with the option, `$0100` without, drifting left on screen. Where the game makes
  them: the stages' lists (bank `$0B`, each stage's table pointer in the fixed bank's table at
  `$C000`, 5 bytes a stage, the stage's index `$B1` = `$82D0`[mission - 1] + stage - 1, bank `$0C`
  `$804F`) read by `probes/lists2.py`: kind `$39` entries in mission 4's stage 4 (index 18).
  Not reached in play here (the scripts end in mission 1; a stage set by RAM hangs the original
  too, the mission's data unloaded), so the option is checked by the RAM-made flier only.
- Invincible: 3000 frames walking into everything: the energy kept at 13 (14 after a pickup);
  without it 13, 9, 5 then a loss.
- Level select: Up and Select in stage 1-1: `$B3` from 1 to 2, the next stage played.
- Smooth scrolling (`SMOOTHLOG`): offsets 0 (and the whole screen of 256) at margins 128 and 0.
- The second page's first frame (from power-on through the title, margin 128, the default
  options, frames 3640 and 3700 of a play run; and the first frame after a state made without
  the pack): nothing at the top left, where the second page's never-written entries showed tile 0.
- The decoder's palette check: stage 1-1, 1-2 and mission 2's snow keep their margins (the sky
  layer included), the status bar's rows empty.
- Parity: from power-on, the same inputs (title, mission 1, 2400 play frames), margin 0, every
  option off: the RAM equal to the original's at each 100th frame up to 6600, the random byte
  `$B8` included (also with `$B8` pinned).
- States: one made without the pack (stage 1-1) played on with it at margin 128 (the margins and
  their enemies drawn at once), and one made with it (stage 1-2, enemies in the margins) played on
  without it: the game goes on, its margin objects off the screen until the band removes them.
- Other builds: the game had no release out of the USA. The Hackset archive's fan translations
  (French, Portuguese, Polish, three Spanish, Indonesian) and trainers (`t1` to `t5`) keep the
  USA's code and maps: every part of the pack is found in each, the decoder takes their CRCs and
  stage 1-1's margins are the USA's (French, Indonesian and `t3` looked at). The mapper 238 pirate
  (`contra_fighter_unl`) is refused.
- The owner's movie `mv1` (2026-12-31, stage 1-1's end, margin 128, options `781`): its two notes
  (frames 0 and 144: "a kind of black bar over the plane's flight") show the jet's rear in the
  left margin, then nothing up to the 4:3 edge, and the bush of the screen before the loop under
  the ground. Found with the rows' scrolls: the band's rows (screen lines 72-103 at frame 144) at
  their own scroll 251, no map layer matched, decoded with no tile; their nametable held only the
  jet's front (`0b 0f ... 2d` at plane columns 0-9, column 31 blank). Now (pictures at frames 1,
  20, 40, 80, 100, 144, 145, 165): the jet whole, its background columns meeting its rear object;
  the grass, the water and the trees of the margins continuous with the centre on both sides
  through the camera's turn (`$0BFF` to `$0B00`, frames 18-20). The change is the decoder's alone:
  the CPU RAM over the movie's 165 frames and 735 more is the same, byte for byte, frame by frame,
  as with the previous Zaxnes at margins 0 and 128, so the parity below holds unchanged. Zaxnes'
  `zax-nes` library tests pass (265).
- Open points:
  - Fixed: one sprite of an asleep record's picture (a soldier's leg, the jet's tiles `$7D` and
    `$6F`) at screen x 256 or 384. The picture's draw hook (`$C636`, `wide_draw_rec`) kept the
    picture per slot with X the slot, but a record's picture runs with X = `$FF`: its stores went
    past the tables into the second page (`WV_FRAME + $FF` = entry 15's x, `WV_FLIP + $FF` = entry
    19's, the values 0 and `$80`). Now a slot only (X below 16). After it, over `t40` (7E5, frames
    4200-6600): no sprite at 384 isolated from its row (50 before), and those at 256 as many as at
    257-260 (objects at the 4:3 edge).
  - A game's object in a margin is given a graphics slot by the game without its count (`$C143`
    counts at the draw), so an object after it may load another set there: the page copy checks
    each sprite's slot still holds the set it was built for, else draws it from that set's own
    CHR bank (the stage 1-1 jet: its tail fin showed a weapon icon before). The set a sprite was
    built for is the one its slot (`$80`) holds at the store (`wide_store`, `$C754`), for every
    draw of the frame: not the last object's request (owner's movie mv7, below).
  - Held objects drawn from their own CHR bank (above, core lot WAG-CORECHR): before it, a held
    object whose set was not loaded was not drawn on 16 to 23% of the frames at margin 128 (six
    scripts, 7E1, play frames 4200-6600, runs up to 210 frames). Checked since on the script
    `t40` (6600 frames from power-on, 7E1, margin 128, every 10th frame): own-bank sprites on 53 of
    the 240 sampled play frames of 4200-6600 (the frames the objects were missing before), drawn
    with whole pictures in the margins.
  - A player's shot the scroll correction (`$B475`) takes past the 4:3 edge with attacks out of
    4:3 is kept in the margin; the original wraps its low byte, and removes it at its next edge
    test when that byte is below 8 (marked then, as the others). When the wrapped byte is 8 or
    more the original keeps a shot on the far side of the screen that the pack does not have
    (the camera must move 9 pixels or more in a frame).
- The owner's movies mv4 (margin 0, no pack: the reference of stage 1-1's end and its jet) and
  mv6 (margin 128, options `783`, "big problem at the boss"; ten notes: the jet's body missing or
  copied in the margins at frames 0-52, then at frames 1162-4442 "shot the second part of the boss,
  it vanished, the stage does not end", "a hitbox?", "I am stuck"). The trace of mv6: the scene
  7 already running at `$0B81` with the jet (slot 0, kind `$20`, id `$C1`) at x 407; at frame
  821 the camera reached `$0C00` and stopped, the jet at (280, -8) for the rest of the movie, then
  drifting left without end (x -1473 at frame 3601). mv4's inputs replayed at margin 128 with the
  old pack: the jet's entry made at frame 326 with the camera at `$0B81`, x 407; without the pack
  at frame 422/423, camera `$0C01`, x 279. With the fix (mv4 at 128, options `783`, `7E5`, `761`
  and `7FF`): the jet made at frame 422, the scene at 423, the camera `$0C01`, x 279, as the
  original. From a state made without the pack at frame 400 of mv4 (just before the scene), the
  same inputs (walk right, then up + B every 3 frames): the original and the pack at margin 128
  with `7E5` the same RAM frame by frame over 1200 frames (but the first frame's read-ahead span,
  the ignored stack, scratch `$10`, `$F9` and the random byte `$B8`), the team lost at frame 899
  in both; with Invincible, `7E7` and `0E` (no margin enemies) the same course: the jet's flight
  ends at 990, it is beaten at 1817 (`$BF` = `$20`) and stage 1-2 starts at 2206 (`$B3` = 2); `30F`
  and `767` (the player's shots into the margins: they meet the jet in the margins) beat it at
  1857, stage 1-2 at 2246; mv4 replayed at 128 with `783` and the movie continued by those inputs:
  the jet beaten at frame 4264, stage 1-2 at 4652. Pictures (`7E5`, `783`) at frames 24-27, 30, 40,
  60, 100-500, 1000-1800: the jet whole, its body in the left margin meeting its rear object, no
  copy in the right margin, nothing at the left edge on the scene's first three frames; the
  fight's margins continuous with the centre (the bushes and trees of the next screens coming in
  on the right as the camera goes on). mv6 itself (a state made with the scene already started
  early) replays its notes' frames 1, 13, 35, 52 with the jet whole (the decoder's part); its fight
  stays broken, the state being the old pack's. Margin 0: mv4's 3600 frames with the new pack and
  decoder, RAM equal frame by frame to the previous pack's (the stack aside); the pack is not
  applied at margin 0 in the application. Found on the way, unchanged (the previous pack the
  same): with the pack forced at margin 0 by the harness, every option off, mv4 parts from the
  original at frame 794 (the player hit during the jet's scene, `$0649` 13 to 11), the noise of
  CPU time of section 4. Zaxnes' `zax-nes` library tests pass.
- The owner's movie mv7 (2026-12-31, stage 1A's caves, margin 128, options 783 in the movie's
  header, decimal: `30F`, so `player_attacks_4_3` off; 70 frames; three notes: frames 0 and 18
  "I shoot and there is a ring, it's normal", frame 19 "here it changes, and it's not the only
  time the shots' sprite is corrupted in the margins"). The rings are the player's shots (the
  table `$05C0`, entries 12 and 13 at x `$E4`-`$FC` going right), which with the option off fly
  on into the right margin; the moment they cross the 4:3 edge they showed as a pink flier, the
  tiles of an enemy. Not an enemy: the objects (`$0400`-`$051F`) and the game's sprite page are
  the same with the old pack and without any. The cause: a margin sprite's store (`wide_store`,
  `$C754`) kept as "the set it was built for" `WV_OWNSET`, which only the object loop's request
  (`$E9CB`) sets. The shots are drawn after that loop with the weapons' set `$3F`, which the play
  loop asks for itself (bank `$0C` `$80A2`: `JSR $C143`, its slot and tile base kept at
  `$07D0`/`$07D1` and taken by the shots' loop, bank `$0D` `$AF78`, and the other shot draws,
  `$973E`, `$97B0`, `$98B8`, `$9924`): their margin sprites carried the last object's set, the
  page copy found it was not the slot's (`$07C4`+) and drew them from that set's CHR bank (the
  enemies of slots 0 and 1, kinds `$10` and `$03` in the right margin here). Now the store takes
  the set from the slot the sprite uses (`$07C4 + $80`), for any of the game's three slots;
  `WV_OWNSET` stays for the own-bank path (`OWN_SLOT`). Checks: mv7 replayed with the new pack
  (pictures at frames 19, 22, 30): the rings drawn as rings in the right margin, where the old
  pack drew the fliers; the script `t40` (6600 frames from power-on, the shots fired every 8
  frames, options 783) at margin 128, frames 4500-5900 every 200: the shots in the margins rings
  (stage 1A's jungle, frame 4700, and 1B, 5300; the old pack's were pink fliers), the enemies
  drawn as before. The change is in the second page only: the CPU RAM of `t40` over its 6600
  frames is the old pack's byte for byte, frame by frame, at margin 128 and at margin 0 (options
  783, and every option off), the stack's return addresses into the zone aside (the zone's code
  moved); so the parity above holds unchanged (at margin 0 with the pack forced and options 783
  both packs part from the original at frame 4493, the CPU time noise of section 4).
- Not checked in play: the bosses of kinds `$2A`, `$2D`, `$2F`, `$35` and `$3B` (by the code only:
  the scripts end in mission 1), the jet's scene past step 2 (the movie ends there; steps 3 and 4 by the
  code only), every stage past mission 2's first (the probe's path stops there), the
  kind `$39` fliers made by the game itself (only by RAM), a shot hitting an enemy in the left
  margin (the probe's runs face right; the code is the right's, signed), the crush in an
  auto-scrolling stage with Invincible, the smooth scrolling's y in a vertical stage, the second
  loop `$823A` beyond the hooks it shares.

### A. `src/wide.s`

```asm
; G.I. Joe: A Real American Hero (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates, the extension's RAM, the game's ROM at $8000-$FFFF). Its
; registers and RAM are at $3000-$3FFF. Talks to the Zaxnes widescreen extension
; (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/gijoe.rs): the area's map.
;
; The game's logic runs in its main loop; the play loop (bank $0C at $8000, $807A) waits for the
; NMI at $82D6 (JSR $C205, the idle loop $C205-$C20B), then copies its sprite page $0200 to $0300,
; which the NMI's OAM DMA shows ($65 = 3), and builds the next frame's into $0200. The margin is
; asked for at the reset and at each play frame's page copy; nothing is added to the NMI. Every
; hook of the enemies is the component margin_enemies, and each aid's code runs only while its
; option is on (a component of its own): with every option off the game is the original's.
; With margin_enemies on and no objects' margin the code gives the game's own results.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page, bits 6-7: the hold
WIDE_CHARGE     = EXT + $01E    ; W: in the hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code (dropped at a frame's start)
WIDE_DEBT       = EXT + $020    ; W: in the hold, cycles the machine stays held once the zone is left
WIDE_WCHARGE    = EXT + $023    ; W: in the hold, write cycles of a game instruction, ending it
WIDE_GOES       = EXT + $024    ; W: in the hold, cycles of a game instruction that goes on
                                ; (bit 7: writes), no interrupt at their end (lot WAG-CORE2)
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
PAGE2           = EXT + $300    ; the second sprite page (64 sprites, OAM format)
PAGE2_HI        = EXT + $400    ; its sprites' x high bytes at +4n, their flags at +4n+1
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
OM_MAX          = 208           ; the objects' margin at most: the removal band's right edge,
                                ; 297 + OM, stays below 512 (the game's x high bytes 0, 1, $FF)

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_NO_SLOWDOWN = $04           ; bit 2: no_slowdown


; The game.
RESET_GO        = $EED4         ; the reset after its SEI and CLD
CAMERA_X        = $CB           ; the camera across, world pixels (low, high)
CAMERA_Y        = $CD           ; the camera down
SPAN_HI_LO      = $0749         ; the read-ahead's span across: its last place (low, high),
SPAN_HI_HI      = $074A
SPAN_LO_LO      = $074B         ; its first place (low, high)
SPAN_LO_HI      = $074C
SPAN_KIND       = $4B           ; 0: scrolled right, 1: left, 2-3: up or down, $FF: a start
STRIDE          = $8A           ; the area's screens across, twice
LIST_SCAN       = $EC22         ; scans the area's lists over the span
BAND_GAME       = $E76C         ; the removal band after its first two instructions
BAND_Y          = $E7A1         ; its test down
BAND_REMOVE     = $E7B5         ; the object removed
SCREEN_GAME     = $E7C1         ; the game's test of the screen after its first load
SPR_SKIP        = $C776         ; the sprite build: the sprite not written
MAP_BANK        = $C0E3         ; maps bank A at the MMC3's register Y
OBJ_X           = $0450         ; the objects' x on the screen, low and high
OBJ_XHI         = $0470

; Hack RAM ($3200 up; $3300-$34FF is the second sprite page).
WV_OM           = EXT + $200    ; the objects' margin of this frame (latched at its start)
WV_LO           = EXT + $201    ; scratch
WV_HI           = EXT + $202
WV_SXHI         = EXT + $203    ; the sprite being built: its x's high byte
WV_N            = EXT + $204    ; the margins' sprites built this frame
WV_PN           = EXT + $205    ; those shown (the second page's last frame)
WV_Y            = EXT + $206    ; the sprite build's Y kept
WV_TINT         = EXT + $207    ; the sprite build's object is drawn asleep (grey)
WV_OMPREV       = EXT + $208    ; the objects' margin the read-ahead last scanned with
WV_X            = EXT + $209    ; scratch
WV_SEL          = EXT + $20F    ; the level select: Select held last frame ($20)
WV_CUR          = EXT + $20B    ; the object loop's slot (its handler running), $FF out of it
WV_LISTING      = EXT + $20C    ; the lists' scan is making an entry
WV_EXLO         = EXT + $20D    ; that entry's place across in the world
WV_EXHI         = EXT + $20E
WV_SLEEP        = EXT + $210    ; per slot: asleep (made ahead of the game's band, not run)
WV_EXL          = EXT + $220    ; per slot: its entry's place across in the world
WV_EXH          = EXT + $230
WV_FRAME        = EXT + $240    ; per slot: the picture it last drew ($10, $3A, $F8 of $C634)
WV_FLIP         = EXT + $250
WV_PRIO         = EXT + $260
WV_DRAWN        = EXT + $270    ; per slot: a picture was drawn since it was made
BUF             = EXT + $500    ; the margins' sprites of the frame being built (64 x 4)
BUF_HI          = EXT + $600    ; their x's high bytes
BUF_FLAGS       = EXT + $640    ; their flags (bit 0: grey)
BUF_SLOT        = EXT + $680    ; their graphics slot ($80 of $C143; OWN_SLOT: their own bank)
BUF_BANK        = EXT + $B00    ; their own CHR bank (1 KiB), with OWN_SLOT
WV_OWNSET       = EXT + $B40    ; the held object's set, not loaded: its own bank
OWN_SLOT        = 6             ; past the game's six ($C143)
WV_CSLOT        = EXT + $B41    ; the page copy's slot check: the slot, the page index
WV_CY           = EXT + $B42
WV_SV0          = EXT + $6E9    ; scan_margins: the game's span kept (4 bytes), X and Y
WV_SV1          = EXT + $6EA
WV_SV2          = EXT + $6EB
WV_SV3          = EXT + $6EC
WV_SVX          = EXT + $6ED
WV_SVY          = EXT + $6EE
WV_IA           = EXT + $6EF    ; the interrupts' A and X kept
WV_IX           = EXT + $6F0
WV_MUSE         = EXT + $6C0    ; per graphics slot (6): the margins' sprites drawn with it
WV_MARK         = EXT + $700    ; per slot: an object the original does not have (MARK_AHEAD,
                                ; MARK_EXTRA), its game work held; 0 the game's own
WV_THELD        = EXT + $710    ; the object loop's slot is held (a marked object's turn)
WV_C70B         = EXT + $711    ; the loop's count ($070B) before a held turn
WV_HLV          = EXT + $712    ; the hold is on (hold_on / hold_off)
WV_DR           = EXT + $715    ; the spawn's duplicate test: 0 none, 1 found (or handed over)
WV_HO           = EXT + $716    ; the slot of a made-ahead copy of the entry ($FF none)
WV_IP           = EXT + $717    ; the NMI's interrupted flags (page 1)
WV_RN           = EXT + $718    ; p1_rti_n's A
WV_RI           = EXT + $719    ; p1_rti_i's A
WV_JA           = EXT + $71A    ; the IRQ's A, X and flags kept
WV_JX           = EXT + $71B
WV_JP           = EXT + $71C
WV_T2           = EXT + $71D    ; scratch
WV_RET          = EXT + $71E    ; the spawn's return place (2 bytes)
WV_DX           = EXT + $720    ; wide_dup's X kept
WV_PEND         = EXT + $721    ; a handover waits for the spawn's end
WV_NEW          = EXT + $722    ; the slot the game's last search gave
WV_SV           = EXT + $723    ; scratch (2 bytes)
WV_RAN          = EXT + $730    ; per slot: a marked object's handler ran
WV_RB8          = EXT + $724    ; the game's random state ($B8, $B9) kept through a hold
WV_RB9          = EXT + $725
WV_IZN          = EXT + $726    ; the page an NMI or IRQ broke into
WV_IZI          = EXT + $727
WV_HX           = EXT + $729
WV_GS           = EXT + $740    ; the graphics slots kept through a hold (12)
WV_SMARK        = EXT + $750    ; per enemy shot: made by the hack's held work
WV_SHADOW       = EXT + $800    ; per slot (18 arrays of 16, as $0400-$051F): the original's
                                ; bytes of a free slot an object it does not have took
WV_SHV          = EXT + $920    ; per slot: WV_SHADOW holds them
WV_PMARK        = EXT + $930    ; per player's shot (14): one the original has removed (kept in
                                ; a margin with the attacks out of 4:3)
WV_PSHV         = EXT + $940    ; per player's shot: WV_PSHADOW holds the original's bytes
WV_PSHADOW      = EXT + $950    ; per player's shot: its 6 arrays ($05C0-$0613) as the
                                ; original's ($950-$9A3)
                                ; original's (removed)
WV_PIDX         = EXT + $9B0    ; pshot_kept: the stack place of the original's RTS
WV_PZ           = EXT + $9B1    ; the game's $00/$01 kept (2 bytes)
WV_PY           = EXT + $9B3    ; pshot_kept: Y kept
WV_PEDGE        = EXT + $9B4    ; the edge test's site: 0 $B48C, 1 $B27C
WV_PX           = EXT + $9B5    ; the shot's X through the stack's read
WV_ZP           = EXT + $A00    ; the game's scratch kept through a hold ($10-$3F, $F0-$F8, $74)
WV_SHELD        = EXT + $72A    ; the shot loop's entry is held
MARK_AHEAD      = 1             ; a list's entry made before the game's read-ahead reached it
MARK_EXTRA      = 2             ; made by the hack's held work, or kept past the original's band

; The zone's pages ($500B, zone data on): page 0 shown at $2800-$2FFF, page 1 the cold code.
WIDE_ZONE       = EXT + $00B
ZONE_PAGE0      = $C0
ZONE_PAGE1      = $C1
ZONE_PAGE2      = $C2
ZONE_PAGE3      = $C3

; The write patterns of CYC (lot WAG-CORE2, WIDESCREEN-EXTENSION.md): $80 + writes * $10 + reads.
W_ZP            = $92           ; STA zp, PHA, PHP: 2 reads, 1 write
W_ABS           = $93           ; STA abs, STA zp,X: 3 reads, 1 write
W_ABSX          = $94           ; STA abs,X / abs,Y: 4 reads, 1 write
W_INCA          = $A4           ; INC abs: 4 reads, 2 writes
W_INCAX         = $A5           ; INC abs,X: 5 reads, 2 writes
W_JSR           = $FF           ; JSR
W_BR            = $83           ; a branch taken in its page (3 reads): the 6502 does not poll
                                ; on its last cycle, so no interrupt at its end ($5024 3); the
                                ; next charge's end takes it

; CYC c1, c2, ...: the game's instructions' cycles given back one instruction at a time (a charge
; each, $501E), so that an interrupt asserted in one is taken at that instruction's end, as on the
; console. The site's JMP (3 cycles, real) stands for the first instruction's start: its first
; number is that instruction's rest (merged with the next when the JMP takes the whole of it). A,
; the flags kept; ignored in the hold.
.macro CYC1 c
.ifnblank c
.if (c) = W_JSR
    LDA      #3                     ; JSR: 3 reads, 2 writes, 1 read
    STA      WIDE_GOES
    LDA      #$82
    STA      WIDE_GOES
    LDA      #1
    STA      WIDE_CHARGE
.elseif (c) >= $80
.if ((c) & $0F) > 0
    LDA      #((c) & $0F)           ; an instruction ending in writes: its reads, then its writes
    STA      WIDE_GOES
.endif
.if ((c) >> 4) & 7
    LDA      #(((c) >> 4) & 7)
    STA      WIDE_WCHARGE
.endif
.else
    LDA      #(c)                   ; 0: an instruction that ended under the site's JMP
    STA      WIDE_CHARGE
.endif
.endif
.endmacro
.macro CYC c1, c2, c3, c4, c5, c6, c7, c8, c9, c10, c11, c12
    PHP
    PHA
    CYC1     c1
    CYC1     c2
    CYC1     c3
    CYC1     c4
    CYC1     c5
    CYC1     c6
    CYC1     c7
    CYC1     c8
    CYC1     c9
    CYC1     c10
    CYC1     c11
    CYC1     c12
    PLA
    PLP
.endmacro

.macro ADJ k
    PHP
    PHA
.if (k) < 0
    LDA      #<(-(k))
    STA      WIDE_CHARGE
.elseif (k) > 0
    LDA      #<(k)
    STA      WIDE_DEBT
.endif
    PLA
    PLP
.endmacro

.segment "CODE"

; The reset (the vector at $FFFC points here instead of $EED2): the zone's hold on (below), the
; margin asked for, the most the decoder fills (the extension gives the host's when it is less),
; the game's SEI and CLD, then the game's reset. Its waits for the PPU poll $2002 every 7 cycles
; (BIT 4, BPL 3): this path takes 7 real cycles more than the game's SEI and CLD (the load and
; store of the hold 6, then a charge of 5 cycles, $501E), so the wait ends on the same cycle, and
; the game runs as without the hack from there.
wide_boot:
    LDA      #LAYOUT_HOLD
    STA      WIDE_LAYOUT
    LDA      #5
    STA      WIDE_CHARGE
    SEI
    CLD
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; ---------------------------------------------------------------------------------------------
; The hack's time: the core's timeless zone ($5007 bit 6, AGENT-BRIEF item 23). The extension holds
; the PPU and the APU on every cycle of an instruction of the zone: the hack's own code takes no
; time of the game's frame, whatever it does and wherever the frame is, before line 240 or after
; it. Left real are a hook's cycles in the game's ROM (its JSR or JMP, its NOPs) in place of the
; game's instructions it replaced: each hook gives the difference back, a charge ($501E: the
; machine runs that many cycles now) when the game's code took longer, a debt ($5020: the machine
; held as long once the zone is left) when the hook takes longer. A hook of one path does it in its
; trampoline (tramps.inc, written by build.py from tools/costs.json, measured in the probe); one of
; several paths with ADJ, the path the game would have taken. So a frame runs late with the hack
; exactly when it runs late without it, and no overclock is asked for (no_slowdown still asks its
; 255 lines).
LAYOUT_HOLD     = $40           ; $5007 bit 6: the zone's code holds the machine

; ADJ k: the hook's real cycles less the game's (k, signed, -255 to 255), A and the flags kept:
; a charge of -k when negative, a debt of k when positive.
; HOLD_ON / HOLD_OFF: the hold kept through the game's code ($501F), A and the flags kept: the
; game's own code run for the margins' extra work (an object the original does not have or
; leaves asleep, a shot the original has removed) takes none of the game's time either. Charges
; and debts are ignored while it is on.
.macro HOLD_ON
    JSR      hold_on
.endmacro
.macro HOLD_OFF
    JSR      hold_off
.endmacro
; HOLD_OFF goes back to the object loop's level (WV_THELD): a marked object's turn stays held
; through the hooks inside it.
hold_on:
    PHP
    PHA
    LDA      WV_HLV                 ; the hold begins: the game's random state kept
    BNE      :+
    LDA      $B8
    STA      WV_RB8
    LDA      $B9
    STA      WV_RB9
    STX      WV_HX
    LDX      #11                    ; and the sprites' graphics slots ($07C4-$07CF)
@save:
    LDA      $07C4,X
    STA      WV_GS,X
    DEX
    BPL      @save
    LDX      #$2F                   ; and the game's scratch ($10-$3F, $F0-$F8, $74: the
@zsave:                             ; handlers' and the sprite build's; the interrupts write
    LDA      $10,X                  ; none of them)
    STA      WV_ZP,X
    DEX
    BPL      @zsave
    LDX      #$08
@fsave:
    LDA      $F0,X
    STA      WV_ZP + $30,X
    DEX
    BPL      @fsave
    LDA      $74
    STA      WV_ZP + $39
    LDX      WV_HX
:   LDA      #$01
    BNE      hold_set
hold_off:
    PHP
    PHA
    LDA      WV_THELD
    BNE      hold_set
    LDA      WV_HLV                 ; the hold ends: the random state as the original's (the held
    BEQ      :+                     ; work's draws of $C512 are not the original's)
    LDA      WV_RB8
    STA      $B8
    LDA      WV_RB9
    STA      $B9
    STX      WV_HX
    LDX      #11
@rest:
    LDA      WV_GS,X
    STA      $07C4,X
    DEX
    BPL      @rest
    LDX      #$2F
@zrest:
    LDA      WV_ZP,X
    STA      $10,X
    DEX
    BPL      @zrest
    LDX      #$08
@frest:
    LDA      WV_ZP + $30,X
    STA      $F0,X
    DEX
    BPL      @frest
    LDA      WV_ZP + $39
    STA      $74
    LDX      WV_HX
:   LDA      #$00
hold_set:
    STA      WIDE_HOLD
    STA      WV_HLV
    PLA
    PLP
    RTS

; ---------------------------------------------------------------------------------------------
; The resident 2 KiB ($2000-$27FF, always shown): what may run while the zone shows page 1 (the
; cold code, $500B = $C1, as Vice and Super C): the interrupts' entries, the page switches, the
; calls into page 1 (P1_CALL, from page 0) and out of it (GC, to the game's code or page 0's),
; and the helpers page 1 calls directly. Page 1's code calls nothing else: the game's code it
; runs goes through GC, so that every hook it meets finds page 0.

; The interrupts (the vectors at $FFFA and $FFFE point here instead of the game's $EF46 and
; $F34C): the core counts an interrupt's 7 entry cycles as game time even when it breaks into the
; zone's code (feat/wide-new 5cdbdf8d), so nothing is charged here. One taken while page 1
; is shown runs the game's handler with page 0 (its hooks there), and returns through p1_rti,
; which shows page 1 again before the RTI to the interrupted place (a frame pushed under the
; game's; the zone's time).
wide_nmi:
    STA      WV_IA            ; HOLD_IN without the stack (the stack's bytes stay the
    LDA      WIDE_LAYOUT            ; original's): 22 real cycles owed when the hold was off
    AND      #LAYOUT_HOLD
    BNE      :+
    LDA      WIDE_LAYOUT
    ORA      #LAYOUT_HOLD
    STA      WIDE_LAYOUT
    LDA      #22
    STA      WIDE_DEBT
:
    STX      WV_IX
    TSX
    LDA      $0103,X                ; the interrupted place's high byte (nothing pushed: the
    AND      #$E0                   ; stack's bytes stay the original's)
    CMP      #$20
    BNE      @go
    LDA      WIDE_ZONE
    CMP      #ZONE_PAGE0
    BEQ      @go
    STA      WV_IZN
    LDA      #ZONE_PAGE0
    STA      WIDE_ZONE
    LDA      $0101,X
    STA      WV_IP
    LDA      #>p1_rti_n
    PHA
    LDA      #<p1_rti_n
    PHA
    LDA      WV_IP
    PHA
@go:
    LDX      WV_IX
    LDA      WV_IA
    JMP      $EF46
p1_rti_n:
    STA      WV_RN
    LDA      WV_IZN
    STA      WIDE_ZONE
    LDA      WV_RN
    RTI
wide_irq:
    STA      WV_JA            ; HOLD_IN without the stack (the stack's bytes stay the
    LDA      WIDE_LAYOUT            ; original's): 22 real cycles owed when the hold was off
    AND      #LAYOUT_HOLD
    BNE      :+
    LDA      WIDE_LAYOUT
    ORA      #LAYOUT_HOLD
    STA      WIDE_LAYOUT
    LDA      #22
    STA      WIDE_DEBT
:
    STX      WV_JX
    TSX
    LDA      $0103,X
    AND      #$E0
    CMP      #$20
    BNE      @go
    LDA      WIDE_ZONE
    CMP      #ZONE_PAGE0
    BEQ      @go
    STA      WV_IZI
    LDA      #ZONE_PAGE0
    STA      WIDE_ZONE
    LDA      $0101,X
    STA      WV_JP
    LDA      #>p1_rti_i
    PHA
    LDA      #<p1_rti_i
    PHA
    LDA      WV_JP
    PHA
@go:
    LDX      WV_JX
    LDA      WV_JA
    JMP      $F34C
p1_rti_i:
    STA      WV_RI
    LDA      WV_IZI
    STA      WIDE_ZONE
    LDA      WV_RI
    RTI

; HOLD_IN (AGENT-BRIEF item 26): the first instruction of every entry into the zone. A state made
; without the pack, loaded with it, has $5007 bit 6 clear: the entry's code then runs in the game's
; time until the bit is set here; those cycles are owed back exactly (the JSR 6, PHP 3, PHA 3,
; LDA 4, AND 2, BNE 2, LDA 4, ORA 2, STA 4: 30, the store's last cycle the last real one), so the
; game's frame runs as without the pack from the first hook on. With the bit set (always, from
; the reset on) all of it is held. A, X, Y and the flags kept.
hold_in:
    PHP
    PHA
    LDA      WIDE_LAYOUT
    AND      #LAYOUT_HOLD
    BNE      :+
    LDA      WIDE_LAYOUT
    ORA      #LAYOUT_HOLD
    STA      WIDE_LAYOUT
    LDA      #30
    STA      WIDE_DEBT
:   PLA
    PLP
    RTS

; The page switches, A and the flags kept.
to_p0:
    PHP
    PHA
    LDA      #ZONE_PAGE0
    BNE      to_page
to_p2:
    PHP
    PHA
    LDA      #ZONE_PAGE2
    BNE      to_page
to_p3:
    PHP
    PHA
    LDA      #ZONE_PAGE3
    BNE      to_page
to_p1:
    PHP
    PHA
    LDA      #ZONE_PAGE1
to_page:
    STA      WIDE_ZONE
    PLA
    PLP
    RTS

; A call into page 1 from page 0 (or the game's code), and one out of page 1 into the game's code
; or page 0's: A, X, Y and the flags passed both ways.
.macro P1_CALL target
    JSR      to_p1
    JSR      target
    JMP      to_p0
.endmacro
.macro P3_CALL0 target
    JSR      to_p3
    JSR      target
    JMP      to_p0
.endmacro
.macro P2_CALL0 target
    JSR      to_p2
    JSR      target
    JMP      to_p0
.endmacro
.macro GC_CALL target
    JSR      to_p0
    JSR      target
    JMP      to_p1
.endmacro
p1_records_run:
    P1_CALL  records_run
p1_records_clear:
    P1_CALL  records_clear
p1_find_record:
    P1_CALL  find_record
p1_store_record:
    P1_CALL  store_record
p1_free_slots:
    P1_CALL  free_slots
wide_pictures:
    P1_CALL  pictures_x
p1_gap_scan:
    P1_CALL  gap_scan
wide_level:
    P1_CALL  level_x
wide_smooth:
    P1_CALL  smooth_x
p1_dup:
    P1_CALL  dup_x
p1_alloc:
    P1_CALL  alloc_x
p1_handover:
    P1_CALL  handover_x
wide_shot_scroll:
    P2_CALL0 wide_shot_scroll_x
wide_shot_move2:
    P2_CALL0 wide_shot_move2_x
wide_shot_x8:
    P2_CALL0 wide_shot_x8_x
wide_shot_nudge:
    P2_CALL0 wide_shot_nudge_x
p1_salloc:
    P2_CALL0 salloc_x
p1_sturn:
    P2_CALL0 sturn_x
p1_snext:
    P2_CALL0 snext_x
shadow_save:                        ; from page 1
    JSR      to_p2
    JSR      shadow_save_x
    JMP      to_p1
shadow_back:                        ; from page 1
    JSR      to_p2
    JSR      shadow_back_x
    JMP      to_p1
shadow_settle:                      ; from page 1
    JSR      to_p2
    JSR      shadow_settle_x
    JMP      to_p1
p2_pshot_out:
    P2_CALL0 pshot_out_x
p2_pshot_settle:
    P2_CALL0 pshot_settle_x
p2_pshot_kept:
    P2_CALL0 pshot_kept_x
wide_step:
    P3_CALL0 wide_step_x
p2_settle:                          ; from page 0
    P2_CALL0 shadow_settle_x
p1_sleep_cost:
    P2_CALL0 sleep_cost_x
free_slots:
    JSR      to_p2
    JSR      free_slots_x
    JMP      to_p1
find_record:
    JSR      to_p2
    JSR      find_record_x
    JMP      to_p1
store_record:
    JSR      to_p2
    JSR      store_record_x
    JMP      to_p1
wide_test:
    JSR      to_p2
    JSR      wide_test_x
    JMP      to_p1
wide_copy:
    JSR      p1_copy
    JMP      $C526                  ; the game's call after STA $65 (its JSR charged)
p1_copy:
    P1_CALL  wide_copy_x
wide_edge:
    P1_CALL  wide_edge_x
page2_hide_all:
    P1_CALL  page2_hide_x
p1_entry:
    P1_CALL  entry_x
move_slot:                          ; from page 1
    JSR      to_p2
    JSR      move_slot_x
    JMP      to_p1
p1_box_shots:
    P1_CALL  box_shots_x
scan_margins:
    P1_CALL  scan_margins_x
draw_asleep:
    P1_CALL  draw_asleep_x
wide_graphics:
    P1_CALL  wide_graphics_x
wide_one:
    P1_CALL  wide_one_x
gc_gfx_ask:
    GC_CALL  GFX_ASK
gc_screen_43:
    GC_CALL  screen_43
gc_buf_index:
    GC_CALL  buf_index
gc_list_make:
    GC_CALL  LIST_MAKE
gc_map_bank:
    GC_CALL  MAP_BANK
gc_picture:
    GC_CALL  PICTURE
gc_span_scan:
    GC_CALL  span_scan

; The span's place X (0: the last, 2: the first) plus or less OM.
span_add:
    LDA      SPAN_HI_LO,X
    CLC
    ADC      WV_OM
    STA      SPAN_HI_LO,X
    LDA      SPAN_HI_HI,X
    ADC      #$00
    STA      SPAN_HI_HI,X
    RTS

span_sub:
    LDA      SPAN_HI_LO,X
    SEC
    SBC      WV_OM
    STA      SPAN_HI_LO,X
    LDA      SPAN_HI_HI,X
    SBC      #$00
    STA      SPAN_HI_HI,X
    RTS

; Carry clear when the place WV_THI:WV_TLO is in the game's span across: the camera less $20 to
; plus $120.
span_test:
    LDA      WV_TLO
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_THI
    SBC      CAMERA_X + 1
    STA      WV_HI
    LDA      WV_LO
    CLC
    ADC      #$20
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    BMI      @out
    CMP      #$01
    BCC      @in
    BNE      @out
    LDA      WV_LO
    CMP      #$41
    BCS      @out
@in:
    CLC
    RTS
@out:
    SEC
    RTS
; The game's span (and X, Y) kept, and put back.
span_keep:
    STX      WV_SVX
    STY      WV_SVY
    LDA      SPAN_HI_LO
    STA      WV_SV0
    LDA      SPAN_HI_HI
    STA      WV_SV1
    LDA      SPAN_LO_LO
    STA      WV_SV2
    LDA      SPAN_LO_HI
    STA      WV_SV3
    RTS
span_back:
    LDA      WV_SV0
    STA      SPAN_HI_LO
    LDA      WV_SV1
    STA      SPAN_HI_HI
    LDA      WV_SV2
    STA      SPAN_LO_LO
    LDA      WV_SV3
    STA      SPAN_LO_HI
    LDX      WV_SVX
    LDY      WV_SVY
    RTS

; Z clear (A not 0) when the shots run on 16 bits: an objects' margin, player_attacks_4_3 off.
shots_wide:
    LDA      WV_OM
    BEQ      :+
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    EOR      #OPT_ATTACKS
:   RTS

; Shot X's high byte A stored, and given to the draw and the background test.
shot_set_hi:
    STA      SHOT_HI,X
    STA      $21
    STA      WV_BGHI
    RTS

; The table's allocator ($DD06, in place of LDA $05C0,X / CMP #$FF / BNE $DD0F / CLC / RTS, each
; turn of its loop): a free shot found, its high
; byte 0 (the player's shots start on the screen).
wide_shot_alloc:
    JSR      hold_in
    CYC      1, 2                   ; the LDA's rest (the site's JMP its 3), CMP #$FF
    LDA      $05C0,X
    CMP      #$FF
    BEQ      @free
    LDA      WV_PMARK,X             ; one the original removed: free there, moved out of the way
    BEQ      @next
    JSR      p2_pshot_out
@free:
    CYC      2, 2, 6                ; BNE, CLC, RTS
    LDA      #$00
    STA      SHOT_HI,X
    STA      WV_PMARK,X
    CLC
    RTS
@next:
    CYC      W_BR                      ; BNE taken
    JMP      $DD0F

; The loop's start of a shot (bank $0D $AF8B, in place of LDA #$00 / STA $21 / STA $23).
wide_shot_hi:
    LDA      #$00
    STA      $23
    STA      $21
    STA      WV_BGHI
    JSR      shots_wide
    BEQ      :+
    LDA      SHOT_HI,X
    STA      $21
    STA      WV_BGHI
    LDA      WV_PMARK,X
    BEQ      :+
    ADJ      (8 + 3 + 5) - 9        ; LDA, CMP, BEQ, the site's JMP and charge, less the game's free slot
    HOLD_ON
:   RTS

; The loop's next shot (bank $0D $AFFB, in place of DEX / BMI $B001 / JMP $AF84): at its end,
; the background test and the single sprite's draw back to the game's (WV_BGHI 0).
wide_shot_next:
    JSR      hold_in
    PHA
    LDA      WV_HLV                 ; a held shot: the site's JMP ran held
    BEQ      :+
    JSR      p2_pshot_settle
    HOLD_OFF
    CYC      3
:   PLA
    DEX
    BMI      :+
    CYC      1, 3
    JMP      $AF84
:   CYC      3, 6                   ; DEX, BMI and the RTS at $B001
    LDA      WV_BGHI
    BEQ      :+
    LDA      #$00
    STA      WV_BGHI
    STA      $21
:   RTS

; The edge's test (bank $0D $B48C and $B27C, in place of LDA $20 / CMP #$08, the game's BCC
; to the removal after it): carry clear when the shot is removed.
wide_shot_edge2:                    ; $B27C (its removal LDA, STA, RTS)
    LDA      #$01
    BNE      :+
wide_shot_edge:                     ; $B48C (LDA, STA, PLA, PLA, RTS)
    LDA      #$00
:   STA      WV_PEDGE
    JSR      shots_wide
    BNE      :+
    LDA      $20
    CMP      #$08
    RTS
:   LDA      $21
    STA      WV_NHI
    LDA      $20
    JSR      shot_keep
    BCC      @rts                   ; removed, as the original (or kept by both)
    LDA      WV_PMARK,X
    BNE      @set
    LDA      $20                    ; the original's test, on the low byte alone (a shot the
    CMP      #$08                   ; scroll correction $B475 took past the edge has its high
    BCS      @set                   ; byte set, the original's wrapped there)
    STX      WV_PX
    TSX                             ; the original removes it ($B49C or $B28F): kept, the rest
    LDA      #3                     ; of its turn held
    STA      WIDE_CHARGE            ; the game's BCC taken
    TXA
    CLC
    ADC      #5                     ; $B48C's: PLA, PLA, RTS past the trampoline's return
    STA      WV_PIDX
    LDA      WV_PEDGE
    BEQ      :+
    DEC      WV_PIDX
    DEC      WV_PIDX                ; $B27C's: RTS
:   LDX      WV_PX
    STY      WV_PY
    JSR      p2_pshot_kept
@set:
    SEC
@rts:
    RTS

; Carry set when the place WV_NHI:A is kept: [8 - OM, 248 + OM).
shot_keep:
    STA      WV_ST
    LDA      WV_NHI
    BEQ      @keep
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_OM                  ; left: x + OM - 8 >= 0
    SEC
    SBC      #$08
    CLC
    ADC      WV_ST
    RTS
@right:
    LDA      WV_OM                  ; right: x - 256 < OM - 8
    SEC
    SBC      #$08
    CMP      WV_ST
    BEQ      @out
    BCS      @keep
@out:
    CLC
    RTS
@keep:
    SEC
    RTS

; A shot's move (bank $0D $B524, in place of CMP #$08 / BCS $B52B / JMP $B546: A the new x, the
; carry the ADC's or the SBC's, $05EA bit 7 the direction): the high byte followed, the shot
; kept or removed.
wide_shot_move:
    JSR      hold_in
    PHP
    PHA
    CMP      #$08                  ; CMP 2 and BCS 3 taken (2), or BCS 2 and JMP 3 (1, 3),
    LDA      #2                     ; the site's JMP standing for the CMP and a cycle
    BCS      :+
    LDA      #1
    STA      WIDE_CHARGE
    LDA      #3
:   STA      WIDE_CHARGE
    PLA
    PHA
    JSR      shots_wide
    BNE      @wide
    PLA
    PLP
    CMP      #$08
    BCS      @keep
    JMP      $B546
@keep:
    JMP      $B52B
@wide:
    PLA
    STA      WV_SLO
    LDA      $05EA,X
    BMI      @sub
    PLP
    LDA      SHOT_HI,X
    ADC      #$00
    JMP      @hi
@sub:
    PLP
    LDA      SHOT_HI,X
    SBC      #$00
@hi:
    STA      WV_NHI
    LDA      WV_SLO
    JSR      shot_keep
    BCC      @remove
    LDA      WV_PMARK,X             ; already one the original removed: its turn held
    BNE      @set
    LDA      WV_SLO
    CMP      #$08
    BCS      @set
    STX      WV_PX
    TSX                             ; the original removes it ($B546: PLA, PLA, RTS): kept, the
    TXA                             ; rest of its turn held
    CLC
    ADC      #3
    STA      WV_PIDX
    LDX      WV_PX
    STY      WV_PY
    LDA      #$00
    STA      WV_PEDGE
    JSR      p2_pshot_kept
@set:
    LDA      WV_NHI
    JSR      shot_set_hi
    LDA      WV_SLO
    JMP      $B52B
@remove:
    JMP      $B546

; The bosses (owner's movie mv6, stage 1-1's jet). Six kinds start a boss's scene from their
; spawn routine (desc +6, the list's call at $ED52): the object made in slot 0 (LDX #$00 /
; JSR $DDCD) and a camera kind of its own written to $C0 (kind $20 the jet, bank $06 $8DA7: $C0 = 1,
; then its scene 7 at bank $0C $87F8; $2A bank $09 $BAFF; $2D bank $07 $A14C; $2F $A546; $35 $B2ED;
; $3B $B8A2). Made ahead in a margin, such an entry starts the scene 128 pixels early: the jet's
; loop began with the camera at $0B81 instead of $0C01, its fight ran out at the stage's end
; ($0C00, the camera stopped) and it never came back to be shot (the stage could not end).
; boss_margin: carry set when the entry being made ($1C, its place WV_EXHI:WV_EXLO) is out of the
; game's span (a margin's) and is a boss's or comes while a boss's scene runs: it is left to the
; game's own read-ahead, which makes it where the original does. Called from page 1 (entry_x).
boss_margin:
    LDA      WV_EXLO
    STA      WV_TLO
    LDA      WV_EXHI
    STA      WV_THI
    JSR      span_test
    BCC      boss_no                ; in the game's span: as the game
    LDY      #$03
    LDA      ($1C),Y
    JSR      boss_kind
    BCS      boss_yes
; boss_on: carry set while a boss's scene runs (its object in slot 0).
boss_on:
    LDA      $0400
; boss_kind: carry set when A is one of the six kinds.
boss_kind:
    CMP      #$20
    BEQ      boss_yes
    CMP      #$2A
    BEQ      boss_yes
    CMP      #$2D
    BEQ      boss_yes
    CMP      #$2F
    BEQ      boss_yes
    CMP      #$35
    BEQ      boss_yes
    CMP      #$3B
    BEQ      boss_yes
boss_no:
    CLC
    RTS
boss_yes:
    SEC
    RTS


resident_end:



; The play loop's pause (bank $0C $8089, in place of LDA #$A2 / JSR $C10F): the second page
; hidden while the status screen shows.
wide_pause:
    JSR      page2_hide_all
    LDA      #$A2
    JMP      $C10F

; The play loop's end (bank $0C $80F4, in place of LDA #$00 / STA $07C1: a stage cleared, or the
; player dead): the second page hidden.
wide_leave:
    JSR      page2_hide_all
    LDA      #$00
    STA      $07C1
    RTS

; No slowdown (the component no_slowdown): the NMI's call of the sound ($F016, in place of
; JSR $8000, bank $0C mapped): nearly a frame more of CPU time (overclock 255), then the game's
; call.
wide_clock:
    LDA      #$FF
    STA      WIDE_OVERCLOCK
    JMP      $8000

; ---------------------------------------------------------------------------------------------
; Enemies in the margins (margin_enemies).
;
; An object keeps its x on 16 bits relative to the screen ($0470 high, $0450 low), moved with the
; camera by its handler ($DF3E). The area's lists are read ahead in a span the camera sweeps
; ($EAD9: from the last frame's camera plus $121 to this one's plus $120 scrolling right, the
; camera less $20 to the last less $21 scrolling left; $EBD4 at a start: less $20 to plus $120);
; an object is removed when its centre is past [-40, 297) ($E769, which every handler calls).
; Collisions take only objects on the screen (the box's high byte 0 or clipped from $FF, $E1BC),
; and the sprite build ($C61A) leaves out a sprite whose x's high byte is not 0.
;
; The hack moves the read-ahead and the band out by the objects' margin OM and draws the sprites
; that fall in a margin on the extension's second sprite page, so that no sprite of the screen is
; pushed out of the game's 64. Off the 4:3 screen an object acts as the original's off the
; screen.

; The read-ahead's spans scrolling across ($EB5B, in place of JSR $EC22): out by OM.
wide_span_across:
    LDA      WV_OM
    BEQ      @scan
    HOLD_ON                         ; the margin's strip: entries the original does not have yet
    JSR      span_keep
    LDA      SPAN_KIND
    BNE      @left
    LDX      #$00                   ; right: both ends plus OM
    JSR      span_add
    LDX      #$02
    JSR      span_add
    JMP      @held
@left:
    LDX      #$00                   ; left: both ends less OM
    JSR      span_sub
    LDX      #$02
    JSR      span_sub
@held:
    JSR      span_scan
    JSR      span_back
    HOLD_OFF
@scan:
    JMP      LIST_SCAN              ; the game's own strip, in its time

; The spans up and down ($EBCC) and a start's ($EC1F, in place of STA $0750): across from the
; camera less $20 less OM to the camera plus $120 plus OM.
; The margins' pieces are scanned first, under the hold (the original has no such entries), then
; the game's own span, in its real time: the game's scan (the start's goes on after the hook).
wide_span_down:
    JSR      scan_margins
    JMP      LIST_SCAN

wide_span_start:
    STA      $0750
    JSR      p1_records_clear
    LDA      WV_OM
    STA      WV_OMPREV
    JMP      scan_margins

; The span's margins of OM, the game's span left as it is: [first - OM, first - 1] and
; [last + 1, last + OM], each kept inside the area's lists, scanned with the hold kept on.
span_widen:
    LDA      WV_OM
    BEQ      :+
    LDX      #$02                   ; the first place less OM
    JSR      span_sub
    LDX      #$00                   ; the last plus OM
    JSR      span_add
:   RTS

; The span kept inside the area's lists: the screens -1 to STRIDE / 2 (the lists' table has one
; empty column each side); carry set when nothing is left to scan.
span_clamp:
    LDA      WV_OM
    BNE      :+
    CLC                             ; no objects' margin: the game's span as it is
    RTS
:   LDA      STRIDE
    LSR      A
    STA      WV_HI
    LDA      SPAN_HI_HI
    BMI      @none                  ; the last place left of the area
    CMP      WV_HI
    BCC      :+
    BEQ      :+
    LDA      WV_HI                  ; past the right column: its last place
    STA      SPAN_HI_HI
    LDA      #$FF
    STA      SPAN_HI_LO
:   LDA      SPAN_LO_HI
    BMI      @first                 ; left of the area: from the left column ($FF) on
    CMP      SPAN_HI_HI
    BCC      @ok
    BNE      @none
    LDA      SPAN_LO_LO
    CMP      SPAN_HI_LO
    BEQ      @ok
    BCS      @none
@ok:
    CLC
    RTS
@first:
    CMP      #$FF
    BEQ      @ok
    LDA      #$FF
    STA      SPAN_LO_HI
    LDA      #$00
    STA      SPAN_LO_LO
    CLC
    RTS
@none:
    SEC
    RTS

span_scan:
    JSR      span_clamp
    BCS      :+
    JMP      LIST_SCAN
:   RTS

; The read-ahead's frame start ($EAE6, in place of LDY #$07 / LDA #$0B / JSR $C0E3, the lists'
; bank mapped at $A000): when OM grew since the last scan (an option or the host's margin
; changed), the places between the old and the new edges are scanned once, so that nothing there
; is lost.
wide_ahead:
    LDY      #$07
    LDA      #$0B
    JSR      MAP_BANK
    JSR      p1_records_run
    LDA      WV_OM
    CMP      WV_OMPREV
    BEQ      @done
    BCC      @less
    LDA      SPAN_KIND
    PHA
    LDA      #$FF
    STA      SPAN_KIND
    HOLD_ON
    JSR      p1_gap_scan
    HOLD_OFF
    PLA
    STA      SPAN_KIND
@less:
    LDA      WV_OM
    STA      WV_OMPREV
@done:
    RTS

; The removal band ($E769, in place of LDA $47 / LSR A): with OM, an object is removed when its
; centre is past [-40 - OM, 297 + OM); without, the game's own test.
wide_band:
    JSR      hold_in
    JSR      p3_band
    CMP      #$01
    BEQ      @y
    BCS      @remove
    LDA      $47                    ; without OM: the game's own band
    LSR      A
    JMP      BAND_GAME
@y:
    JMP      BAND_Y
@remove:
    JMP      BAND_REMOVE
p3_band:
    P3_CALL0 band_x

; ---------------------------------------------------------------------------------------------
; The sprites. The sprite build ($C61A, its common part from $C634) reads a picture's rows: a
; row's first sprite takes the object's x ($21:$20) plus its offset ($C6F3), the next ones 8 more
; or less ($C776), the game keeping only whether the x's high byte is 0 (bit 7 of $F7, toggled
; at each carry). The hack keeps the true high byte (WV_SXHI); a sprite in a margin of OM is
; written to the frame's buffer of the margins' sprites, which the extension's second sprite
; page takes when the game shows its own page (the page copy, bank $0C $832D).

; A row's first x ($C6F8, in place of LDA $21 / ADC $10 / BEQ / LDA $F7 / ORA #$80 / STA $F7):
; the game's flag, and the high byte kept.
wide_sx:
    LDA      $21
    ADC      $10
    STA      WV_SXHI
    BEQ      @zero
    CYC      0, 3, 2, 3, 2, W_ZP    ; LDA $21 under the JMP, ADC, BEQ, LDA, ORA, STA
    LDA      $F7
    ORA      #$80
    STA      $F7
    RTS
@zero:
    CYC      0, 3, 4
    RTS

; A sprite's store ($C754, in place of BIT $F7 / BVS $C776 / BMI $C776): on the screen, on to the
; game's store ($C75A, A the picture's byte shifted, the carry set); off it, the sprite in a
; margin of OM put in the buffer; otherwise left out as the game does.
wide_store:
    BIT      $F7
    BVC      :+
    CYC      0, W_BR                   ; BIT and BVS taken
    JMP      @out
:   BMI      @margin
    PHA
    LDA      WV_HLV                 ; the hack's held work (an object or shot the original does
    BNE      @held                  ; not have): on the second page, the game's sprites untouched
    PLA
    CYC      0, 2, 2
    RTS
@held:
    PLA
    STA      WV_LO
    JMP      @put
@margin:
    CYC      0, 2, W_BR             ; BIT, BVS, BMI taken
    STA      WV_LO
    LDA      WV_OM
    BEQ      @out
    LDA      WV_SXHI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      $F1                    ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @out
    BCS      @put
@right:
    LDA      $F1                    ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @out
@put:
    STY      WV_Y
    JSR      buf_index              ; the buffer's entry (full: one overwritten, rotating)
    STA      WV_BI
    ASL      A
    ASL      A
    TAY
    LDA      $F2
    STA      BUF,Y
    LDA      WV_LO                  ; the tile as the game makes it (ROL with the carry set, + $3B)
    ASL      A
    ORA      #$01
    CLC
    ADC      $3B
    STA      BUF + 1,Y
    LDA      $F0
    STA      BUF + 2,Y
    LDA      $F1
    STA      BUF + 3,Y
    LDY      WV_BI
    LDA      WV_SXHI
    STA      BUF_HI,Y
    LDA      WV_TINT
    STA      BUF_FLAGS,Y
    LDA      $80                    ; the graphics slot it uses ($C143), counted for the margins
    STA      BUF_SLOT,Y
    CMP      #$03
    BCS      @ownset
    STX      WV_X
    TAX
    INC      WV_MUSE,X
    LDA      GRAPHICS,X             ; the set it was built from: the one its slot holds now (the
    STA      BUF_BANK,Y             ; copy checks the slot still holds it). Not WV_OWNSET, the last
    LDX      WV_X                   ; object's: the shots' draws (slot $07D0, set $3F asked at bank
    JMP      @stored                ; $0C $80A4) took an enemy's bank in the margins (mv7)
@ownset:
    LDA      WV_OWNSET              ; its own bank (read with OWN_SLOT only)
    STA      BUF_BANK,Y
@stored:
    LDY      WV_Y
@out:
    PLA                             ; the hook's return: on to the game's next sprite
    PLA
    JMP      SPR_SKIP

; ---------------------------------------------------------------------------------------------
; Asleep enemies (margin_freeze, its tint margin_freeze_tint). An entry of the area's lists made
; in a margin, out of the place the game makes its entries at (the camera less $20 to plus $120
; across, $EBD4), waits there, its handler not run, until its place reaches that span; it still
; moves with the camera ($DF3E) and is removed by the band ($E769). The game's own sleep off the
; screen ($E7BE, which some handlers call: the object neither runs nor is drawn off the 4:3
; screen) is the option's sleep in the margins: with it on such an object shows there, still;
; with it off it acts in the margins as on the screen. An asleep object is drawn with the last
; picture its handler drew (none yet: its first, with its facing), greyed with the tint.

OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
SCROLL_MOVE     = $DF3E         ; moves object X with the camera
OBJ_LOAD        = $DE51         ; object X's place into $20-$23
OBJ_BAND        = $E769         ; the removal band (carry set: removed)
OBJ_RUN         = $C4B1         ; JMP ($0042): the handler or spawn routine
PICTURE         = $C634         ; draws picture $10 of object X ($3A facing, $F8 priority)
OBJ_FLAGS       = $0430         ; bit 7: the facing ($3A)

; The lists' entry being made ($ECD8, in place of LDY #$00 / SEC, the lists' bank at $A000): its
; place across kept. An entry of a margin (out of the game's span) is kept as a record instead of
; made: a picture with margin_freeze_slotless (and margin_freeze) on, a waiting spawn with
; margin_reserve on when RES_KEEP slots or fewer are free; an entry that is a record already is
; left to it.
wide_entry:
    JSR      p1_entry
    BCS      :+
    LDY      #$00
    SEC
    LDA      ($1C),Y                ; the game's, the hook in their place (charged)
    SBC      $CB
    RTS
:   PLA                             ; the hook's return dropped: on to the list's next entry
    PLA
    JMP      LIST_NEXT

; The entry's spawn routine ($ED52, in place of JSR $C4B1): marked as a list's spawn.
wide_list_spawn:
    LDA      #$01
    STA      WV_LISTING
    JSR      OBJ_RUN
    LDA      #$00
    STA      WV_LISTING
    LDA      WV_PEND                ; a made-ahead copy handed over: settled
    BEQ      :+
    LDA      #$00
    STA      WV_PEND
    HOLD_ON
    JSR      p1_handover
    HOLD_OFF
    LDA      #$FF
    STA      WV_HO
:   RTS

; A slot made ($DE1B, in place of STA $0400,X): awake, no picture yet; a list's entry made out of
; the game's span with margin_freeze on is asleep.
wide_slot:
    STA      $0400,X
    PHA
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_DRAWN,X
    STA      WV_RAN,X
    LDA      WV_HLV                 ; made in the hack's held work: extra
    BEQ      :+
    LDA      #MARK_EXTRA
:   STA      WV_MARK,X
    LDA      WV_LISTING
    BEQ      @done
    LDA      WV_EXLO
    STA      WV_EXL,X
    LDA      WV_EXHI
    STA      WV_EXH,X
    LDA      WV_OM
    BEQ      @done
    JSR      entry_window
    BCC      @span
    LDA      #MARK_AHEAD            ; made ahead of the game's read-ahead: handed over when the game
    STA      WV_MARK,X              ; makes its entry (wide_dup)
    LDA      $0400,X                ; the kind $39 fliers never sleep (they place themselves)
    CMP      #KIND_FLIER
    BEQ      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      #$01
    STA      WV_SLEEP,X
    BNE      @done
@span:
    LDA      WV_HLV                 ; in the span, made by the hack ahead of the game's scan (a
    BEQ      @done                  ; record): handed over as well
    LDA      #MARK_AHEAD
    STA      WV_MARK,X
@done:
    PLA
    RTS

; The list spawns' test of a duplicate ($DDB3, in place of LDY #$0F / LDA $0400,Y: the hook takes
; the whole loop over the slots, dup_x). The loop's cycles are the original's, as if the objects
; the original does not have (WV_MARK) were free slots; a live slot with the entry's id ($4D) is
; the game's duplicate ($DDC1: PLA, PLA, RTS). A made-ahead copy of the entry, met by the game's
; own read-ahead (no hold, a list's spawn), is handed over: from now on the game's own object,
; not made again, and the original's spawn of it charged (its slot search, its init and
; placement, the kind's code after the test, measured). Then on the duplicate's way: PLA, PLA,
; RTS, or for a kind that jumps to the test (its return the list's, $ED55) the RTS at $DE0A.
wide_dup:
    JSR      hold_in
    STX      WV_DX
    TSX
    LDA      $0101,X                ; the test's return place (less 1)
    STA      WV_RET
    LDA      $0102,X
    STA      WV_RET + 1
    JSR      p1_dup
    LDX      WV_DX
    LDA      WV_DR
    BNE      :+
    JMP      $DDC7                  ; no duplicate: the game's spawn
:   JMP      $DDC1

; The game's other loops over the object slots (AGENT-BRIEF item 27): an object the original does
; not have (WV_MARK) is the original's empty slot there, its cycles the empty slot's. Bank $08
; $A092 (a kind's search for others of its kind, LDA $0400,Y / CMP $53 / BNE $A0D4) and $BA6B
; (its removal of them all, BNE $BA77), bank $0A $9792 (the draw of every object, LDA $0400,X /
; BMI $97C3). The site's JMP stands for the LDA's first 3 cycles.
wide_kind_find:
    JSR      hold_in
    LDA      WV_MARK,Y
    BEQ      :+
    CYC      1, 3, W_BR                ; LDA, CMP $53, BNE taken
    JMP      $A0D4
:   CYC      1
    LDA      $0400,Y
    JMP      $A095
wide_kind_kill:
    JSR      hold_in
    LDA      WV_MARK,Y
    BEQ      :+
    CYC      1, 3, 3
    JMP      $BA77
:   CYC      1
    LDA      $0400,Y
    JMP      $BA6E
wide_draw_all:
    JSR      hold_in
    LDA      WV_MARK,X
    BEQ      :+
    CYC      1, W_BR                   ; LDA, BMI taken
    JMP      $97C3
:   CYC      1
    LDA      $0400,X
    JMP      $9795

; The enemy shots' search, loop test and next entry (salloc_x, sturn_x, snext_x, page 1).
wide_salloc:
    JSR      hold_in
    STX      WV_DX
    JSR      p1_salloc
    BCS      :+
    JMP      $DD20
:   JMP      $DD1E
wide_sturn:
    JSR      hold_in
    JSR      p1_sturn
    LDA      $0520,X
    CMP      #$FF
    JMP      $B5D2
wide_snext:
    JSR      hold_in
    JSR      p1_snext
    DEX
    BMI      :+
    JMP      $B621
:   JMP      $B624
; A shot made ($DD72, in place of STA $0520,Y): marked when the hack holds (its parent is an
; object the original does not have).
wide_smade:
    STA      $0520,Y
    PHA
    LDA      WV_HLV
    STA      WV_SMARK,Y
    PLA
    RTS

; The free slot's search ($DE0B, in place of LDX #$0F / LDA $0400,X: the hook takes the whole
; search, alloc_x): the original's cycles, the objects it does not have counted free; then a slot
; free here (carry clear, $DE19: CLC, RTS), or none (set, $DE17: SEC, RTS).
wide_alloc:
    JSR      hold_in
    JSR      p1_alloc
    BCS      :+
    JMP      $DE19
:   JMP      $DE17

; Carry clear when slot X's entry is in the game's span across: the camera less $20 to plus $120.
entry_window:
    LDA      WV_EXL,X
    STA      WV_TLO
    LDA      WV_EXH,X
    STA      WV_THI
    JMP      span_test

; The same for the entry being made.
ex_window:
    LDA      WV_EXLO
    STA      WV_TLO
    LDA      WV_EXHI
    STA      WV_THI
    JMP      span_test

; The object loop's call of the handler ($E9E3, in place of JSR $C4B1): an asleep object only
; moves with the camera, meets the band and shows its picture; it wakes in the game's span.
wide_handler:
    STX      WV_CUR
    LDA      WV_SLEEP,X
    BEQ      @run
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @wake
    LDA      WV_OM
    BEQ      @wake
    LDA      WV_MARK,X              ; made ahead: asleep until the game makes its entry (the
    CMP      #MARK_AHEAD            ; handover drops it for the game's own)
    BEQ      :+
    JSR      entry_window
    BCC      @wake
:   HOLD_ON                         ; a margin's object the original does not have
    JSR      SCROLL_MOVE
    JSR      OBJ_LOAD
    JSR      OBJ_BAND
    BCS      @gone
    JSR      draw_asleep
    HOLD_OFF
    RTS
@gone:
    HOLD_OFF
    LDA      #$00
    STA      WV_SLEEP,X
    RTS
@wake:
    LDA      #$00
    STA      WV_SLEEP,X
@run:
    PHA
    LDA      WV_MARK,X              ; a marked object's handler ran (its state is not the
    BEQ      :+                     ; original's fresh one any more)
    LDA      #$01
    STA      WV_RAN,X
:   PLA
    JSR      OBJ_RUN                ; its RTS into the zone is the game's, as its own to $E9E6
    HOLD_OFF                        ; (wide_onscreen held an object the original leaves asleep)
    RTS

; The object loop's slot test ($E983, in place of LDA $0400,X / CMP #$FE, the flags for its BCC):
; an object the original does not have (WV_MARK: made ahead of the game's read-ahead, made by the
; hack's held work, or kept past the original's band) takes its whole turn held, its draw and
; collision tests in it, and the original's free slot is charged (LDA, CMP, BCC, JMP: 11 cycles,
; 6 charged by the trampoline with its JMP); the loop's count is the original's (wide_next).
wide_turn:
    LDA      $0400,X
    CMP      #$FE
    BCS      @game
    LDA      WV_MARK,X
    BEQ      @game
    CYC      2, 3
    LDA      $070B
    STA      WV_C70B
    LDA      #$01
    STA      WV_THELD
    HOLD_ON
@game:
    LDA      $0400,X
    CMP      #$FE
    RTS

; The object loop's next slot ($E9E9, in place of INX / CPX #$10): out of the loop, no slot.
wide_next:
    JSR      p2_settle
    LDA      WV_THELD
    BEQ      :+
    LDA      WV_C70B                ; a held turn: the loop's count as the original's (a free slot)
    STA      $070B
    LDA      #$00
    STA      WV_THELD
    HOLD_OFF
    CYC      4                      ; the site's JMP and the trampoline's charge, held with the turn
    JMP      :++
:   HOLD_OFF
:   INX
    CPX      #$10
    BNE      :+
    LDA      #$FF
    STA      WV_CUR
    CPX      #$10
:   RTS

; The picture's draw ($C636, in place of LDA #$00 / STA $74): kept for the object the loop runs.
wide_draw_rec:
    CPX      #$10                   ; a slot only: a record's picture runs with X = $FF
    BCS      :+                     ; (draw_picture), past these tables (the second page)
    CPX      WV_CUR
    BNE      :+
    LDA      $10
    STA      WV_FRAME,X
    LDA      $3A
    STA      WV_FLIP,X
    LDA      $F8
    STA      WV_PRIO,X
    LDA      #$01
    STA      WV_DRAWN,X
:   LDA      #$00
    STA      $74
    LDA      $3B                    ; the game's, the hook in its place
    RTS

; Object X drawn asleep: its last picture (or its first), greyed with margin_freeze_tint.
; The game's test of the screen ($E7BE, in place of LDA $0470,X): carry clear when object X is
; on the 4:3 screen (its handler runs and draws it). With OM, an object in a margin is on it too
; with margin_freeze off; with it on it stays the game's asleep, drawn with its last picture. The
; game's own test after the load it replaces ($E7C1-$E7F1) runs in its ROM, in its real time (the
; hold keeps only the hack's code off the game's time).
wide_onscreen:
    JSR      hold_in
    ADJ      3 - 4                  ; the game's LDA $0470,X, the site's JMP
    LDA      OBJ_XHI,X
    JSR      SCREEN_GAME
    BCS      :+
    JMP      @on
:   LDA      WV_OM
    BEQ      @off
    LDA      OBJ_XHI,X              ; in a margin of OM across
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @off
    LDA      $47                    ; left: x + width + OM past 0
    CLC
    ADC      OBJ_X,X
    BCC      :+
    BCS      @down
:   CLC
    ADC      WV_OM
    BCC      @off
    BCS      @down
@right:
    LDA      OBJ_X,X
    CMP      WV_OM
    BCS      @off
@down:
    JSR      screen_down            ; the game's test down
    BCS      @off
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @margin_on
    HOLD_ON                         ; drawn asleep: the original draws nothing
    JSR      draw_asleep
    HOLD_OFF
@off:
    SEC
    RTS
@margin_on:
    STX      WV_T2                  ; the original's sleep after the test, by its caller (sleep_cost)
    TSX
    LDA      $0101,X
    STA      WV_SV
    LDA      $0102,X
    STA      WV_SV + 1
    JSR      p1_sleep_cost
@hold:
    LDX      WV_T2
    HOLD_ON                         ; its handler runs where the original's sleeps (to wide_handler)
@on:
    CLC
    RTS

screen_43:
    LDA      OBJ_XHI,X
    BPL      @flat
    LDA      $47
    EOR      #$FF
    CMP      OBJ_X,X
    BCS      off_43
    BCC      screen_down
@flat:
    BEQ      screen_down
    LDA      OBJ_X,X
    BNE      off_43
screen_down:
    LDA      $0480,X
    BPL      @flat
    LDA      $46
    EOR      #$FF
    CMP      $0460,X
    BCS      off_43
    BCC      on_43
@flat:
    BNE      off_43
    LDA      $0460,X
    CMP      #$C1
    BCC      on_43
off_43:
    SEC
    RTS
on_43:
    CLC
    RTS

; ---------------------------------------------------------------------------------------------
; The reserve (margin_reserve) and slotless sleepers (margin_freeze_slotless). The game has 16
; object slots for its enemies, items and blasts; the margins' entries take them too. With the
; reserve, a margin's entry (out of the game's span) is made only while more than RES_KEEP slots
; are free; otherwise it waits as a record, tried again each frame, and is made at the latest
; when its place reaches the game's span, where the game makes it (its slot then the game's, free
; or not). With slotless sleepers (and margin_freeze), a margin's entry takes no slot at all: a
; record drawn each frame with its first picture, greyed with the tint, made when its place
; reaches the game's span. A record whose place leaves the wide view is dropped (the lists'
; read-ahead finds it again), and all are dropped at an area's start.

OPT_RESERVE     = $02           ; bit 9 (the options' second byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10: margin_freeze_slotless
.ifndef RES_KEEP
RES_KEEP        = 4             ; slots kept free for the game's own (a test build sets 16: every
.endif                          ; margin spawn waits for the game's span)
RES_SIZE        = 8
REC_WAITING     = 1
REC_PICTURE     = 2
LIST_NEXT       = $ECC0         ; the lists' scan: the next entry
LIST_MAKE       = $ECD8         ; the lists' scan: the entry at ($1C) made
DESCRIPTORS     = $8000         ; bank $06: the kinds' descriptors
GRAPHICS        = $07C4         ; the sprites' three graphics slots ($C143)

WV_RFL          = EXT + $280    ; per record: 0 free, REC_WAITING or REC_PICTURE
WV_RID          = EXT + $288    ; the entry's id ($4D)
WV_RPL          = EXT + $290    ; the entry's pointer ($1C)
WV_RPH          = EXT + $298
WV_R8C          = EXT + $2A0    ; its screen across and down ($8C, $8D), the span's kind ($4B)
WV_R8D          = EXT + $2A8
WV_R4B          = EXT + $2B0
WV_RXL          = EXT + $2B8    ; its place across in the world
WV_RXH          = EXT + $2C0
WV_RYL          = EXT + $2C8    ; its place down in its screen
WV_RKIND        = EXT + $2D0    ; its kind ($53)
WV_RIX          = EXT + $2D8    ; the record being run
WV_RETRY        = EXT + $2D9    ; a record is being made
WV_TLO          = EXT + $2DA    ; a place across to test
WV_THI          = EXT + $2DB
WV_T            = EXT + $2DC    ; scratch
WV_SAVE         = EXT + $2E0    ; the game's bytes a picture's draw borrows (16)
WV_GFX          = EXT + $2F0    ; the graphics slots before an object's request (3)


; ---------------------------------------------------------------------------------------------
; Edge spawns (margin_edge_spawns). The one kind the game puts at the screen's edge rather than
; where its list entry is: the kind $39 (fliers drifting in from the right, bank 7 $AA3F), whose first frame sets
; its x to 256, past the right edge ($AA71). With the option it starts past the wide view's right
; edge instead, 256 + OM (its centre 16 pixels within the band's 297 + OM); one at a time, as the
; game makes them.

OPT_EDGE        = $01           ; bit 8 (the options' second byte): margin_edge_spawns

; Its first frame's x (bank 7 $AA71, in place of LDA #$00 / STA $0450,X / LDA #$01 /
; STA $0470,X).
; ---------------------------------------------------------------------------------------------
; The sprites' graphics slots. The game has three sprite graphics slots ($07C4-$07C6, each a
; bank of tiles at +$40, +$80, +$C0, the CHR banks set from them after the wait, bank $0C
; $82D9); an object asks for its set before its handler ($E9CB, JSR $C143) and takes a free slot
; when its set is not loaded; a slot is free while nothing drew with it this frame ($07CA
; counts), and one nothing drew with last frame is emptied ($8398). Off the screen the original
; draws nothing, so it holds no slot. The margins' sprites count apart (WV_MUSE): a slot they use
; is busy for the margins' objects (no two of them take it from each other within a frame, which
; showed their sprites with the other's tiles) and kept from one frame to the next, but an object
; on the 4:3 screen may take it as in the original; the margins' sprites already built with it
; are then hidden.

GFX_ASK         = $C143         ; object X asks for graphics set A ($3B, $80 set)
GFX_USED        = $07CA         ; per slot: drawn with this frame

; The object loop's request ($E9CB, in place of JSR $C143).
; The counts' reset ($83CB, in place of LDA #$00 / STA $07CA): the margins' too.
wide_use_reset:
    LDA      #$00
    STA      GFX_USED
    LDY      #$05
:   STA      WV_MUSE,Y
    DEY
    BPL      :-
    RTS

; A: the buffer's entry for the next margin sprite. Full (64), one is overwritten, from a place
; that moves each frame (wide_copy): past 64 the margins' sprites take turns, as the game's own
; past its page.
buf_index:
    LDA      WV_N
    CMP      #$40
    BCS      :+
    INC      WV_N
    RTS
:   LDA      WV_OVF
    CLC
    ADC      #$01
    AND      #$3F
    STA      WV_OVF
    RTS

; Out of play: the second page's sprites hidden.
; ---------------------------------------------------------------------------------------------
; The player's attacks in the margins (player_attacks_4_3 off, with an objects' margin; on, or
; no margin, the game's own code runs). The player's shots are a table of 14 ($05C0 the kind,
; $FF free; $05CE x and $05DC y on the screen, 8 bits; $05EA the direction, bit 7 to the left),
; run by bank $0D's loop ($AF82), which sets the sprite build's x high byte $21 to 0 for each.
; The game removes a shot when its x leaves [8, 256) (the scroll's correction $B475 and the
; tests $B48C, $B524, $B27C), tests the background at the shot's world place ($D16A, the
; camera plus the screen x, its high byte taken as 0) and the shots against an object's box on
; the screen only ($E298, behind the box's clip $E1BC). The hack keeps a ninth bit for each shot
; (SHOT_HI, its x's high byte: 0, 1 or $FF): 0 when it is made ($DD04, the one allocator of
; the table), carried through every change of x (the scroll, the moves), given to $21 for the
; draw (the sprite build's margins, above; the single sprite's draw $C581 too), to the
; background test, and to a hit test on 16 bits against an object wholly in a margin. A shot is
; removed past [8 - OM, 248 + OM). In a margin a breakable block is a wall (its state is kept
; by the game for the screen's columns only, $0614), and outside the stage's map nothing is hit.
OPT_ATTACKS     = $80           ; bit 7: player_attacks_4_3
SHOT_HI         = EXT + $6D0    ; per shot (14): its x's high byte
WV_BGHI         = EXT + $6E0    ; the shot being run: its x's high byte (0 out of the shots' loop)
WV_NHI          = EXT + $6E1    ; a shot's new high byte
WV_OFS          = EXT + $6E2    ; an offset added to a shot's x
WV_SLO          = EXT + $6E3    ; a shot's new x
WV_ST           = EXT + $6E4    ; scratch
WV_BI           = EXT + $6E5    ; the buffer entry being written
WV_READY        = EXT + $6E6    ; READY once the second page was cleared
WV_ROT          = EXT + $6E7    ; the buffer's overwrite place of the next frame
WV_OVF          = EXT + $6E8    ; the buffer's last overwritten entry
READY           = $5A
KIND_FLIER      = $39          ; the fliers placed at the edge by their first frame ($AA71)

; The background test's world place ($D17C, in place of LDA $CC / ADC #$00): the shot's high
; byte added (0 out of the shots' loop: the game's own).
wide_bg_hi:
    LDA      $CC
    ADC      WV_BGHI
    RTS

; The background test's map ($D1B8, in place of JSR $D7E3): a shot in a margin outside the
; stage's screens hits nothing.
wide_bg_map:
    LDA      WV_BGHI
    BEQ      @map
    LDA      $25
    ASL      A
    BCS      @none
    CMP      $8A
    BCS      @none
@map:
    JMP      $D7E3
@none:
    PLA
    PLA
    LDA      #$00
    STA      $74
    STA      $48
    JMP      $D1E7

; The breakable block's state ($D1DC, in place of JSR $D6C3): in a margin, a wall.
wide_bg_ring:
    LDA      WV_BGHI
    BNE      :+
    JMP      $D6C3
:   LDA      #$01
    RTS

; The single sprite's x ($C5DC, in place of LDA ($AD),Y / CLC / ADC $20 / STA $0203,X), used by
; the shots' sparks: in a margin, the sprite to the buffer of the margins' sprites, hidden on
; the game's page.
; The game's hit test of the shots against a box on the screen ($E298, in place of
; LDA $05C0,Y / CMP #$F0, its BCS to the next shot after it): a shot in a margin is left out,
; its low byte alone would meet the box on the far side.
wide_shot_on:
    JSR      shots_wide
    BEQ      :+
    LDA      SHOT_HI,Y
    BEQ      :+
    SEC
    RTS
:   LDA      $05C0,Y
    CMP      #$F0
    RTS

; The box's clip ($E1BC, in place of LDA $25 / BEQ $E1D2): an object's box wholly off the
; screen (x high byte not 0, nor $FF reaching the screen) is tested against the shots on 16
; bits; on the screen, or reaching it, the game's own tests.
wide_box:
    JSR      hold_in
    LDA      $25
    BNE      :+
    CYC      0, W_BR                ; LDA under the JMP, BEQ taken
    JMP      $E1D2
:   CMP      #$FF
    BNE      @far
    LDA      $F0
    CLC
    ADC      $F4
    BCC      @short
    CYC      0, 2, 2, 2             ; the game's LDA (under the JMP), BEQ, CMP and BNE
    JMP      $E1C4                  ; the game's clip of a box reaching the screen
@far:
    CYC      0, 2, 2, W_BR, 6       ; the game's LDA, BEQ, CMP, BNE taken and RTS
    JMP      @off
@short:
    CYC      0, 2, 2, 2, 3, 2, 3, 2, 6 ; the game's LDA to BCS and RTS
@off:
    JSR      shots_wide
    BNE      @shots
    RTS                             ; the game's: no collision off the screen
@shots:
    JSR      p1_box_shots           ; a shot in the box: the game's hit by shot Y
    BCS      :+
    RTS
:   JMP      $E2B7

.include "tramps.inc"

wide_end:

.segment "PAGE1"
; ---------------------------------------------------------------------------------------------
; Page 1 ($2800-$2FFF while its calls run, P1_CALL): the cold code. It calls the game and page 0
; through GC_CALL only.

; Smooth scrolling (the component smooth_scroll): after the play loop's wait for the NMI, where the
; game latches the scroll the next NMI writes (bank $0C $8338, in place of LDA $54 / STA $56; $57
; and $5A into $59 and $5C): the camera of that picture, across ($CC:$CB) and down ($CE:$CD), in
; world pixels (the scroll's low bytes, $CC40). Only the play loop reaches it: the menus report
; nothing.
smooth_x:
    LDA      CAMERA_X
    STA      REPORT + 1
    LDA      CAMERA_X + 1
    STA      REPORT + 2
    LDA      CAMERA_Y
    STA      REPORT + 4
    LDA      CAMERA_Y + 1
    STA      REPORT + 5
    LDA      #$05                   ; x and y
    STA      REPORT
    LDA      $54
    STA      $56
    RTS

; Level select (the component level_select): the player's test of Select (bank $0C $9549, in place
; of LDA $EB / AND #$20, Z for its BEQ): Up held and Select pressed (its own edge, from the held
; pad $5E) in play, the game neither dying nor ending a stage ($BF bits 5-7 clear, the gate of its
; pause), ends the stage the way its debug code does ($BF = $21, bank $0C $80E8, A+B+Left behind
; a constant): the stage's end, then the next stage. The Select is eaten (no change of weapon);
; otherwise the game's test.
level_x:
    LDA      $5E
    AND      #$20
    TAY
    EOR      WV_SEL                 ; pressed this frame
    STY      WV_SEL
    AND      WV_SEL
    BEQ      @game
    LDA      $5E
    AND      #$08                   ; Up held
    BEQ      @game
    LDA      $BF
    AND      #$E0
    BNE      @game
    LDA      #$21
    STA      $BF
    LDA      #$00                   ; Z set: no Select for the game
    RTS
@game:
    LDA      $EB
    AND      #$20
    RTS

; The two gaps of a grown OM: right [cam + $121 + old, cam + $120 + OM], left [cam - $20 - OM,
; cam - $21 - old]; down as the start's span.
gap_scan:
    JSR      span_down_start
    LDA      CAMERA_X               ; right
    CLC
    ADC      #$21
    STA      SPAN_LO_LO
    LDA      CAMERA_X + 1
    ADC      #$01
    STA      SPAN_LO_HI
    LDA      SPAN_LO_LO
    CLC
    ADC      WV_OMPREV
    STA      SPAN_LO_LO
    LDA      SPAN_LO_HI
    ADC      #$00
    STA      SPAN_LO_HI
    LDA      CAMERA_X
    CLC
    ADC      #$20
    STA      SPAN_HI_LO
    LDA      CAMERA_X + 1
    ADC      #$01
    STA      SPAN_HI_HI
    LDX      #$00
    JSR      span_add
    JSR      gc_span_scan
    JSR      span_down_start
    LDA      CAMERA_X               ; left
    SEC
    SBC      #$21
    STA      SPAN_HI_LO
    LDA      CAMERA_X + 1
    SBC      #$00
    STA      SPAN_HI_HI
    LDA      SPAN_HI_LO
    SEC
    SBC      WV_OMPREV
    STA      SPAN_HI_LO
    LDA      SPAN_HI_HI
    SBC      #$00
    STA      SPAN_HI_HI
    LDA      CAMERA_X
    SEC
    SBC      #$20
    STA      SPAN_LO_LO
    LDA      CAMERA_X + 1
    SBC      #$00
    STA      SPAN_LO_HI
    LDX      #$02
    JSR      span_sub
    JMP      gc_span_scan

; The span down of a start: the camera less $20 to plus $E0 ($EC04).
span_down_start:
    LDA      CAMERA_Y
    SEC
    SBC      #$20
    STA      $074D
    LDA      CAMERA_Y + 1
    SBC      #$00
    STA      $074E
    LDA      CAMERA_Y
    CLC
    ADC      #$E0
    STA      $074F
    LDA      CAMERA_Y + 1
    ADC      #$00
    STA      $0750
    RTS

; All records dropped (an area's start).
records_clear:
    LDA      #$00
    LDX      #RES_SIZE - 1
:   STA      WV_RFL,X
    DEX
    BPL      :-
    RTS

; Each frame, at the read-ahead's start (the lists' bank at $A000): the records tried.
records_run:
    JSR      boss_on                ; a boss's scene: no margin spawn, the records dropped (the
    BCS      records_clear          ; game's read-ahead makes their entries in its time)
    LDX      #RES_SIZE - 1
@next:
    LDA      WV_RFL,X
    BNE      :+
    JMP      @skip
:   STX      WV_RIX
    LDA      WV_RXL,X
    STA      WV_TLO
    LDA      WV_RXH,X
    STA      WV_THI
    JSR      span_test
    BCC      @make                  ; in the game's span: made held, handed over by the game's scan
    LDA      WV_OM
    BEQ      @make                  ; no margin any more
    JSR      wide_test
    BCS      @drop                  ; out of the wide view
    LDX      WV_RIX
    LDA      WV_RFL,X
    CMP      #REC_PICTURE
    BNE      @waiting
    LDA      WIDE_OPTIONS_HI        ; a picture waits for the span while the option is on
    AND      #OPT_SLOTLESS
    BEQ      @waiting
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BNE      @kept
@waiting:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @make
    JSR      free_slots
    CMP      #RES_KEEP + 1
    BCC      @kept
@make:
    HOLD_ON                         ; made by the hack: the game's scan hands it over (wide_dup)
    LDX      WV_RIX
    LDA      #$00
    STA      WV_RFL,X
    LDA      WV_RPL,X
    STA      $1C
    LDA      WV_RPH,X
    STA      $1D
    LDA      WV_R8C,X
    STA      $8C
    LDA      WV_R8D,X
    STA      $8D
    LDA      WV_R4B,X
    STA      $4B
    LDA      #$01                   ; the scan's span across left empty: no other entry made
    STA      $0D
    STA      WV_RETRY
    LDA      #$00
    STA      $0E
    JSR      gc_list_make
    LDA      #$00
    STA      WV_RETRY
    LDY      #$07
    LDA      #$0B
    JSR      gc_map_bank
    HOLD_OFF
    JMP      @kept
@drop:
    LDX      WV_RIX
    LDA      #$00
    STA      WV_RFL,X
@kept:
    LDX      WV_RIX
@skip:
    DEX
    BMI      :+
    JMP      @next
:   RTS

; After the object loop ($E9F1, in place of LDA $070B): the slotless sleepers' pictures.
pictures_x:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @done
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @done
    LDA      WV_OM
    BEQ      @done
    HOLD_ON
    LDX      #RES_SIZE - 1
@record:
    LDA      WV_RFL,X
    CMP      #REC_PICTURE
    BNE      :+
    STX      WV_RIX
    JSR      draw_picture
    LDX      WV_RIX
:   DEX
    BPL      @record
    HOLD_OFF
@done:
    LDA      $070B
    RTS

; Record WV_RIX drawn with its kind's first picture, where the game would make it (its place
; less the kind's offsets, $DDD2), facing the player; nothing when its graphics are not in one
; of the three slots ($C143's, which it does not take). The game's bytes the draw uses are kept.
draw_picture:
    LDX      #$0F
:   LDA      $20,X                  ; $20-$2F
    STA      WV_SAVE,X
    DEX
    BPL      :-
    LDA      $51
    PHA
    LDA      $52
    PHA
    LDA      $AD
    PHA
    LDA      $AE
    PHA
    LDA      $46
    PHA
    LDA      $47
    PHA
    LDA      $3B
    PHA
    LDA      $80
    PHA
    LDA      $3A
    PHA
    LDA      $F8
    PHA
    LDA      $10
    PHA
    LDX      WV_RIX
    LDA      WV_RKIND,X             ; the kind's descriptor (bank $06 at $8000, as the loop maps it)
    ASL      A
    TAY
    LDA      DESCRIPTORS,Y
    STA      $51
    LDA      DESCRIPTORS + 1,Y
    STA      $52
    LDY      #$05                   ; its graphics in a slot
    LDA      ($51),Y
    BEQ      @flat
    STA      WV_OWNSET              ; the set (the copy checks its slot still holds it)
    LDY      #$00
    CMP      GRAPHICS
    BEQ      @slot
    INY
    CMP      GRAPHICS + 1
    BEQ      @slot
    INY
    CMP      GRAPHICS + 2
    BEQ      @slot
    STA      WV_OWNSET              ; not loaded: drawn from its own CHR bank, as a held object
    LDA      #OWN_SLOT              ; (wide_graphics_x): slot 0's tiles, the bank on the second
    STA      $80                    ; page (flags bit 1)
    LDA      #$40
    BNE      @set
@slot:
    STY      $80
    INY
    TYA
    LSR      A                      ; slot 0, 1, 2: $40, $80, $C0
    ROR      A
    ROR      A
    BNE      @set
@flat:
    LDA      #$03                   ; no graphics of its own: no slot counted
    STA      $80
    LDA      #$00
@set:
    STA      $3B
    LDY      #$0A                   ; its pictures and size
    LDA      ($51),Y
    STA      $AD
    INY
    LDA      ($51),Y
    STA      $AE
    INY
    LDA      ($51),Y
    STA      $47
    INY
    LDA      ($51),Y
    STA      $46
    LDA      WV_RXL,X               ; its place on the screen
    SEC
    SBC      CAMERA_X
    STA      $20
    LDA      WV_RXH,X
    SBC      CAMERA_X + 1
    STA      $21
    LDA      WV_RYL,X
    SEC
    SBC      CAMERA_Y
    STA      $22
    LDA      WV_R8D,X
    SBC      CAMERA_Y + 1
    STA      $23
    LDY      #$01
    LDA      $20
    SEC
    SBC      ($51),Y
    STA      $20
    LDA      $21
    SBC      #$00
    STA      $21
    INY
    LDA      $22
    SEC
    SBC      ($51),Y
    STA      $22
    LDA      $23
    SBC      #$00
    STA      $23
    LDA      #$00                   ; facing the player: left from the right margin
    STA      $10
    STA      $F8
    LDY      $21
    BMI      :+
    LDA      #$80
:   STA      $3A
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   LDX      #$FF
    JSR      gc_picture
    LDA      #$00
    STA      WV_TINT
@none:
    PLA
    STA      $10
    PLA
    STA      $F8
    PLA
    STA      $3A
    PLA
    STA      $80
    PLA
    STA      $3B
    PLA
    STA      $47
    PLA
    STA      $46
    PLA
    STA      $AE
    PLA
    STA      $AD
    PLA
    STA      $52
    PLA
    STA      $51
    LDX      #$0F
:   LDA      WV_SAVE,X
    STA      $20,X
    DEX
    BPL      :-
    RTS

; ---------------------------------------------------------------------------------------------
; The spawns' duplicate test and slot search (wide_dup, wide_alloc), their cycles the original's.

; The duplicate test's loop ($DDB3-$DDC6) as the original runs it, the slots of WV_MARK free:
; LDY 2; a free slot 12 (LDA, BMI taken, DEY, BPL), a live one 21 (LDA, BMI, LDA, CMP, BNE
; taken, DEY, BPL), the last BPL 1 less; the duplicate's slot 15 (to its BNE not taken). Charged
; less the hook's JMP. WV_DR: 0 none (Y $FF), 1 the game's duplicate (Y its slot), 1 or 2 handed
; over (2: the kind jumped to the test, its return the list's).
dup_x:
    LDA      #$00
    STA      WV_DR
    LDA      #$FF
    STA      WV_HO
    LDY      #$0F
@loop:
    CPY      #$0F                   ; LDA $0400,Y (the first one's 3 cycles under the JMP)
    BNE      :+
    CYC      1
    JMP      @test
:   CYC      4
@test:
    LDA      $0400,Y
    BMI      @free
    LDA      WV_MARK,Y
    BEQ      @game
    LDA      WV_HLV                 ; the hack's own scan or a record: a copy is a duplicate, as
    BNE      @game                  ; for the game
    LDA      WV_LISTING
    BEQ      @game
    LDA      $4D
    CMP      $0410,Y
    BNE      @free
    LDA      WV_HO
    BPL      @free
    STY      WV_HO                  ; the made-ahead copy (the original has a free slot there)
@free:
    CYC      W_BR                      ; BMI taken
    JMP      @next
@game:
    LDA      $4D
    CMP      $0410,Y
    BEQ      @dup
    CYC      2, 3, 4, W_BR             ; BMI, LDA, CMP, BNE taken
@next:
    CYC      2                      ; DEY
    DEY
    BMI      :+
    CYC      W_BR                      ; BPL taken
    JMP      @loop
:   CYC      2                      ; BPL
    LDA      WV_HO                  ; a made-ahead copy: the game makes its entry as the original
    BMI      :+                     ; does (no duplicate), the copy settled after the spawn
    LDA      #$01                   ; (wide_list_spawn)
    STA      WV_PEND
:   RTS
@dup:
    CYC      2, 3, 4, 2             ; BMI, LDA, CMP, BNE
    INC      WV_DR
    RTS

; The original's slot search ($DE0B-$DE18), the slots of WV_MARK free, charged one instruction
; at a time: LDX 2 (under the JMP with a cycle of the first LDA); a slot LDA 4, CMP 2, BEQ 3 taken
; on a free one, else 2, DEX 2, BPL 3 (2 at the end). The game's CLC or SEC and RTS run real. X the
; original's slot ($FF none).
de0b_cost:
    LDX      #$0F
@loop:
    CPX      #$0F
    BNE      :+
    CYC      1, 2
    JMP      @test
:   CYC      4, 2
@test:
    LDA      $0400,X
    CMP      #$FF
    BEQ      @free
    LDA      WV_MARK,X
    BNE      @free
    CYC      2, 2                   ; BEQ, DEX
    DEX
    BMI      :+
    CYC      W_BR                      ; BPL taken
    JMP      @loop
:   CYC      2
    RTS
@free:
    CYC      W_BR                      ; BEQ taken
    RTS

; The slot search (wide_alloc). The game's own (no hold): the original's slot, the objects it does
; not have counted free, and its cycles charged less the real ones (the hook's JMP, the game's CLC
; or SEC and RTS: 11); a marked object in that slot is moved first to the lowest free slot (none:
; it is dropped), held work. The hack's (held): the lowest free slot, so that the made-ahead
; objects keep out of the slots the game takes from the top. X and the carry as the game's.
alloc_x:
    LDA      WV_HLV
    BEQ      @game
    JSR      shadow_settle
    LDX      #$00
:   LDA      $0400,X
    CMP      #$FF
    BEQ      @found
    INX
    CPX      #$10
    BNE      :-
    LDX      #$FF
    SEC
    RTS
@found:
    JSR      shadow_save
    CLC
    RTS
@game:
    JSR      shadow_settle
    JSR      de0b_cost
    STX      WV_NEW
    BMI      @none
    LDA      $0400,X
    CMP      #$FF
    BEQ      @free
    LDY      #$00                   ; a marked object there: to the lowest free slot
:   LDA      $0400,Y
    CMP      #$FF
    BEQ      @move
    INY
    CPY      #$10
    BNE      :-
    JSR      drop_slot              ; none free: dropped (the original does not have it)
    JMP      @free
@move:
    STX      WV_SV
    STY      WV_SV + 1
    TYA                             ; to Y from X
    PHA
    TXA
    TAY
    PLA
    TAX
    JSR      move_slot
    LDX      WV_SV
@free:
    LDX      WV_NEW
    CLC
    RTS
@none:
    LDX      #$FF
    SEC
    RTS

; Slot X dropped: free, unmarked (a handover's copy forgotten).
drop_slot:
    LDA      #$FF
    STA      $0400,X
    LDA      #$00
    STA      WV_MARK,X
    STA      WV_SLEEP,X
    JSR      shadow_back
    CPX      WV_HO
    BNE      :+
    LDA      #$FF
    STA      WV_HO
:   RTS

; After a list's spawn that handed a made-ahead copy over (wide_dup): the game made the entry
; as the original, in the original's slot (WV_NEW). A copy that never ran (asleep since made,
; margin_freeze) is dropped: the game's object is the original's. One that ran (margin_freeze
; off, made ahead) replaces the new object's state, its place and turns kept; an extra one (kept
; past the original's band) is dropped. Held work. No spawn (no slot): the copy stays marked.
handover_x:
    LDX      WV_HO
    BMI      @done
    LDY      WV_NEW
    BMI      @done
    LDA      $0400,Y
    CMP      #$FF
    BEQ      @done
    LDA      $0410,Y
    CMP      $0410,X
    BNE      @done
    LDA      WV_RAN,X
    BEQ      @drop
    LDA      WV_MARK,X
    CMP      #MARK_AHEAD
    BNE      @drop
    TXA                             ; the copy to the game's slot
    PHA
    TYA
    TAX
    PLA
    TAY
    JSR      move_slot
    LDA      #$00
    STA      WV_MARK,X
    STA      WV_SLEEP,X
    STA      WV_RAN,X
    RTS
@drop:
    JSR      drop_slot
@done:
    RTS

wide_graphics_x:
    STA      WV_T
    STA      WV_OWNSET              ; the set asked (the copy checks its slot still holds it)
    LDA      WV_THELD               ; a held turn (an object the original does not have): the game's
    BEQ      @screen                ; slots untouched (the hold's end puts them back): a set already
    LDA      WV_T                   ; loaded is used; another is drawn from its own CHR bank
    LDY      #$05
:   CMP      GRAPHICS,Y
    BEQ      :+
    DEY
    BPL      :-
    STA      WV_OWNSET              ; not loaded: the set is the 1 KiB CHR bank the game would
    LDA      #OWN_SLOT              ; put in its slot (R3-R5 = $07C4-$07C6, $EFF3), so the
    STA      $80                    ; object's sprites take slot 0's tiles ($3B = $40) and the
    LDA      #$40                   ; second page reads them from that bank (flags bit 1)
    STA      $3B
    RTS
:   JMP      gc_gfx_ask
@screen:
    LDA      GRAPHICS               ; the slots before
    STA      WV_GFX
    LDA      GRAPHICS + 1
    STA      WV_GFX + 1
    LDA      GRAPHICS + 2
    STA      WV_GFX + 2
    LDA      WV_T
    JSR      gc_gfx_ask
    LDY      $80                    ; a slot the margins used, taken for another set: their
    CPY      #$03                   ; sprites of it hidden
    BCS      @done
    LDA      WV_MUSE,Y
    BEQ      @done
    LDA      GRAPHICS,Y
    CMP      WV_GFX,Y
    BEQ      @done
    LDA      #$00
    STA      WV_MUSE,Y
    STX      WV_X
    TYA
    LDX      #$00
    LDY      #$00
:   CPX      WV_N
    BCS      :++
    CMP      BUF_SLOT,X
    BNE      :+
    PHA
    LDA      #$F0
    STA      BUF,Y
    PLA
:   INY
    INY
    INY
    INY
    INX
    BNE      :--
:   LDX      WV_X
@done:
    RTS
@game:
    LDA      WV_T
    JMP      gc_gfx_ask


wide_one_x:
    LDA      ($AD),Y
    STA      WV_OFS
    CLC
    ADC      $20
    STA      $0203,X
    PHP
    LDA      WV_BGHI
    BNE      :+
    PLP
    RTS
:   LDA      #$00
    BIT      WV_OFS
    BPL      :+
    LDA      #$FF
:   PLP
    ADC      WV_BGHI
    BEQ      @out                   ; on the screen
    STA      WV_NHI
    LDA      #$F8                   ; hidden on the game's page
    STA      WV_ST
    LDA      WV_NHI
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @hide
    LDA      $0203,X                ; left: x - 256 + OM >= 0
    CLC
    ADC      WV_OM
    BCC      @hide
    BCS      @put
@right:
    LDA      $0203,X                ; right: x - 256 < OM
    CMP      WV_OM
    BCS      @hide
@put:
    JSR      gc_buf_index
    STA      WV_BI
    ASL      A
    ASL      A
    TAY
    LDA      $0200,X
    STA      BUF,Y
    LDA      $0201,X
    STA      BUF + 1,Y
    LDA      $0202,X
    STA      BUF + 2,Y
    LDA      $0203,X
    STA      BUF + 3,Y
    LDY      WV_BI
    LDA      WV_NHI
    STA      BUF_HI,Y
    LDA      #$00
    STA      BUF_FLAGS,Y
    LDA      #$FF
    STA      BUF_SLOT,Y
@hide:
    LDA      WV_ST
    STA      $0200,X
@out:
    RTS


scan_margins_x:
    LDA      WV_OM
    BNE      :+
    RTS
:
    HOLD_ON
    JSR      span_keep
    SEC                             ; left: to the first place less 1, from it less OM
    LDA      WV_SV2
    SBC      #$01
    STA      SPAN_HI_LO
    LDA      WV_SV3
    SBC      #$00
    STA      SPAN_HI_HI
    LDX      #$02
    JSR      span_sub
    JSR      gc_span_scan
    CLC                             ; right: from the last place plus 1, to it plus OM
    LDA      WV_SV0
    ADC      #$01
    STA      SPAN_LO_LO
    LDA      WV_SV1
    ADC      #$00
    STA      SPAN_LO_HI
    LDA      WV_SV0
    STA      SPAN_HI_LO
    LDA      WV_SV1
    STA      SPAN_HI_HI
    LDX      #$00
    JSR      span_add
    JSR      gc_span_scan
    JSR      span_back
    HOLD_OFF
    RTS


draw_asleep_x:
    LDA      WV_DRAWN,X
    BEQ      @first
    LDA      WV_FRAME,X
    STA      $10
    LDA      WV_FLIP,X
    STA      $3A
    LDA      WV_PRIO,X
    STA      $F8
    JMP      @draw
@first:
    LDA      #$00
    STA      $10
    STA      $F8
    LDA      OBJ_FLAGS,X
    STA      $3A
@draw:
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      :+
    LDA      #$01
    STA      WV_TINT
:   JSR      gc_picture
    LDA      #$00
    STA      WV_TINT
    RTS


; The shots against a box wholly in a margin (wide_box): carry set and Y the shot when one hits.
box_shots_x:
    LDA      #$00
    STA      $71
    LDY      #$0D
@loop:
    LDA      $05C0,Y
    CMP      #$F0
    BCS      @next
    LDA      $05CE,Y                ; the shot's x less the box's, on 16 bits: in [0, width)
    SEC
    SBC      $24
    STA      WV_ST
    LDA      SHOT_HI,Y
    SBC      $25
    BNE      @next
    LDA      WV_ST
    CMP      $F4
    BCS      @next
    LDA      $05DC,Y                ; its y less the box's: in [0, height)
    SEC
    SBC      $26
    STA      WV_ST
    LDA      #$00
    SBC      $27
    BNE      @next
    LDA      WV_ST
    CMP      $F5
    BCS      @next
.ifdef DEBUG_HIT
    LDA      SHOT_HI,Y              ; a test build: the hit's shot and box in unused RAM
    STA      $07F1
    LDA      $05CE,Y
    STA      $07F2
    LDA      $05DC,Y
    STA      $07F3
    LDA      $25
    STA      $07F4
    LDA      $24
    STA      $07F5
    LDA      $26
    STA      $07F6
    LDA      $F4
    STA      $07F7
    STY      $07F0
.endif
    SEC
    RTS
@next:
    DEY
    BPL      @loop
    CLC
    RTS

; wide_entry's work: carry set to leave the entry (a record), clear to make it.
entry_x:
    LDY      #$00
    LDA      ($1C),Y
    STA      WV_EXLO
    LDA      $8C
    STA      WV_EXHI
    LDA      WV_RETRY               ; a record being made: as the game
    BNE      @go
    LDA      WV_OM
    BEQ      @go
    JSR      boss_margin            ; a boss's, or during a boss: the game's alone (resident)
    BCS      @skip
    LDY      #$03                   ; the kind $39 fliers come in from the edge on their first
    LDA      ($1C),Y                ; frame ($AA71): made as the game makes them, never a record
    CMP      #KIND_FLIER
    BEQ      @go
    LDY      #$02                   ; a record already
    LDA      ($1C),Y
    JSR      find_record
    BCC      @skip
    LDA      WV_EXLO
    STA      WV_TLO
    LDA      WV_EXHI
    STA      WV_THI
    JSR      span_test
    BCC      @go                    ; in the game's span: made as the game makes it
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @reserve
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @reserve
    LDA      #REC_PICTURE
    JSR      store_record
    BCC      @skip
@reserve:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @go
    JSR      free_slots
    CMP      #RES_KEEP + 1
    BCS      @go
    LDA      #REC_WAITING
    JSR      store_record
    BCC      @skip
@go:
    CLC
    RTS
@skip:
    SEC
    RTS


wide_edge_x:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_EDGE
    BEQ      :+
    LDA      WV_OM
:   STA      OBJ_X,X
    LDA      #$01
    STA      OBJ_XHI,X
    RTS

page2_hide_x:
    LDA      #$F0
    LDY      #$00
:   STA      PAGE2,Y
    INY
    INY
    INY
    INY
    BNE      :-
    STY      WV_PN
    STY      WV_N
    RTS


; Each play frame, at its start (the page copy, wide_copy): the margin asked for, the second
; sprite page on, the zone's hold kept on. The second page is hidden when the play loop pauses or
; ends.
frame_settings:
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      #$04 | LAYOUT_HOLD
    STA      WIDE_LAYOUT
    RTS


; OM: the host's margin, at most OM_MAX, a multiple of 8; 0 with margin_enemies off or no margin.
objects_margin:
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      :+
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      :++
    LDA      #OM_MAX
:   RTS
:   AND      #$F8
    RTS


; The page copy of the play loop (bank $0C $832D, in place of LDA #$03 / STA $65): the game
; shows the page it built; the second page takes the margins' sprites built with it. Then the
; next frame's objects' margin, latched for the whole frame.
wide_copy_x:
    LDA      #$03
    STA      $65
    TXA
    PHA
    TYA
    PHA
    LDA      WV_READY               ; the first copy (the RAM as at power-on, or a state made
    CMP      #READY                 ; without the pack): every entry past the buffer hidden
    BEQ      :+
    LDA      #READY
    STA      WV_READY
    LDA      #$40
    STA      WV_PN
:   LDY      #$00
    LDX      #$00
@copy:
    CPX      WV_N
    BCS      @hide
    LDA      BUF,Y
    STA      PAGE2,Y
    LDA      BUF + 1,Y
    STA      PAGE2 + 1,Y
    LDA      BUF + 2,Y
    STA      PAGE2 + 2,Y
    LDA      BUF + 3,Y
    STA      PAGE2 + 3,Y
    LDA      BUF_HI,X
    STA      PAGE2_HI,Y
    LDA      BUF_BANK,X             ; an own bank's number (used with flags bit 1)
    STA      PAGE2_HI + 2,Y
    LDA      #$00
    STA      PAGE2_HI + 3,Y
    LDA      BUF_SLOT,X
    CMP      #OWN_SLOT
    BCS      @own
    CMP      #$03
    BCS      @plain
    ; A slot of the game's three: the set the sprite was built for must still be there. The game
    ; gives a slot to an object off its screen without counting it ($C143: counted at the draw),
    ; so an object after it may load another set there in the same frame: then the sprite is
    ; drawn from its set's own CHR bank, its tile moved to slot 0's ($40-$7F).
    STA      WV_CSLOT
    LDA      BUF_BANK,X
    BEQ      @plain
    STY      WV_CY
    LDY      WV_CSLOT
    CMP      GRAPHICS,Y
    PHP                             ; (LDY sets Z: the compare kept)
    LDY      WV_CY
    PLP
    BEQ      @plain
    LDA      WV_CSLOT               ; tile - slot x $40
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_CSLOT
    LDA      PAGE2 + 1,Y
    SEC
    SBC      WV_CSLOT
    STA      PAGE2 + 1,Y
@own:
    LDA      BUF_FLAGS,X
    ORA      #$02                   ; drawn from its own CHR bank
    BNE      @flags
@plain:
    LDA      BUF_FLAGS,X
@flags:
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    INX
    BNE      @copy
@hide:
    CPX      WV_PN                  ; the last frame's others hidden
    BCS      @done
    LDA      #$F0
    STA      PAGE2,Y
    INY
    INY
    INY
    INY
    INX
    BNE      @hide
@done:
    LDA      WV_N
    STA      WV_PN
    LDA      #$00
    STA      WV_N
    LDA      WV_ROT                 ; past 64 margin sprites, the ones overwritten rotate
    STA      WV_OVF
    CLC
    ADC      #23
    AND      #$3F
    STA      WV_ROT
    JSR      objects_margin
    STA      WV_OM
    JSR      frame_settings
    PLA
    TAY
    PLA
    TAX
    RTS



p1_end:

.segment "PAGE2"
; ---------------------------------------------------------------------------------------------
; Page 2 ($2800-$2FFF while its calls run, from page 1 only: P2_CALL): code that calls nothing.

; The object of slot Y moved to slot X (free): every array of the slot, the hack's too, the enemy
; shots made by it ($0530, a live shot's $0520 bit 7 clear) and the handover's copy follow; slot
; Y freed. X and Y kept.
move_slot_x:
    LDA      WV_MARK,Y              ; a marked object into a free slot: that slot's bytes kept
    BEQ      :+
    LDA      $0400,X
    CMP      #$FF
    BNE      :+
    JSR      shadow_save_x
:   .repeat 18, k
    LDA      $0400 + k * $10,Y
    STA      $0400 + k * $10,X
    .endrepeat
    LDA      WV_SLEEP,Y
    STA      WV_SLEEP,X
    LDA      WV_EXL,Y
    STA      WV_EXL,X
    LDA      WV_EXH,Y
    STA      WV_EXH,X
    LDA      WV_FRAME,Y
    STA      WV_FRAME,X
    LDA      WV_FLIP,Y
    STA      WV_FLIP,X
    LDA      WV_PRIO,Y
    STA      WV_PRIO,X
    LDA      WV_DRAWN,Y
    STA      WV_DRAWN,X
    LDA      WV_MARK,Y
    STA      WV_MARK,X
    LDA      WV_RAN,Y
    STA      WV_RAN,X
    STY      WV_T2
    LDY      #$0F
:   LDA      $0520,Y
    BMI      :+
    LDA      $0530,Y
    CMP      WV_T2
    BNE      :+
    TXA
    STA      $0530,Y
:   DEY
    BPL      :--
    LDY      WV_T2
    CPY      WV_HO
    BNE      :+
    STX      WV_HO
:   LDA      #$FF
    STA      $0400,Y
    LDA      #$00
    STA      WV_MARK,Y
    STA      WV_SLEEP,Y
    TXA
    PHA
    TYA
    TAX
    JSR      shadow_back_x
    PLA
    TAX
    RTS

; A free slot X an object the original does not have takes: its bytes, the original's (free
; there), kept (once). X kept.
shadow_save_x:
    LDA      WV_SHV,X
    BNE      :+
    .repeat 18, k
    LDA      $0400 + k * $10,X
    STA      WV_SHADOW + k * $10,X
    .endrepeat
    LDA      #$01
    STA      WV_SHV,X
:   RTS

; Slot X left by such an object (free): the original's bytes back, so that a later spawn there
; finds what the original's finds. X kept.
shadow_back_x:
    LDA      WV_SHV,X
    BEQ      :+
    .repeat 18, k
    LDA      WV_SHADOW + k * $10,X
    STA      $0400 + k * $10,X
    .endrepeat
    LDA      #$00
    STA      WV_SHV,X
    STA      WV_MARK,X
    STA      WV_SLEEP,X
:   RTS

; Every slot with kept bytes: freed (its object gone, held or not), the bytes back; the game's
; own object there (handed over), forgotten. A, X and Y kept.
shadow_settle_x:
    PHA
    TXA
    PHA
    LDX      #$0F
@loop:
    LDA      WV_SHV,X
    BEQ      @next
    LDA      $0400,X
    CMP      #$FF
    BNE      :+
    JSR      shadow_back_x
    JMP      @next
:   LDA      WV_MARK,X
    BNE      @next
    STA      WV_SHV,X
@next:
    DEX
    BPL      @loop
    PLA
    TAX
    PLA
    RTS


; The free object slots, in A.
free_slots_x:
    LDY      #$00
    LDX      #$0F
:   LDA      $0400,X
    CMP      #$FF
    BNE      :+
    INY
:   DEX
    BPL      :--
    TYA
    RTS

; Carry clear when a record has the id A.
find_record_x:
    LDX      #RES_SIZE - 1
:   LDY      WV_RFL,X
    BEQ      :+
    CMP      WV_RID,X
    BEQ      @yes
:   DEX
    BPL      :--
    SEC
    RTS
@yes:
    CLC
    RTS

; The entry at ($1C) kept as a record of kind A: carry clear when kept (none free: set).
store_record_x:
    STA      WV_T
    LDX      #RES_SIZE - 1
:   LDA      WV_RFL,X
    BEQ      @put
    DEX
    BPL      :-
    SEC
    RTS
@put:
    LDA      WV_T
    STA      WV_RFL,X
    LDY      #$02
    LDA      ($1C),Y
    STA      WV_RID,X
    INY
    LDA      ($1C),Y
    STA      WV_RKIND,X
    LDY      #$01
    LDA      ($1C),Y
    STA      WV_RYL,X
    LDA      $1C
    STA      WV_RPL,X
    LDA      $1D
    STA      WV_RPH,X
    LDA      $8C
    STA      WV_R8C,X
    LDA      $8D
    STA      WV_R8D,X
    LDA      $4B
    STA      WV_R4B,X
    LDA      WV_EXLO
    STA      WV_RXL,X
    LDA      WV_EXHI
    STA      WV_RXH,X
    CLC
    RTS

; Carry clear when WV_THI:WV_TLO is in the wide view's span: the camera less $20 less OM to plus
; $120 plus OM.
wide_test_x:
    LDA      WV_TLO
    SEC
    SBC      CAMERA_X
    STA      WV_LO
    LDA      WV_THI
    SBC      CAMERA_X + 1
    STA      WV_HI
    LDA      WV_OM                  ; + $20 + OM
    CLC
    ADC      #$20
    STA      WV_T
    LDA      WV_LO
    CLC
    ADC      WV_T
    STA      WV_LO
    LDA      WV_HI
    ADC      #$00
    BMI      @out
    STA      WV_HI
    LDA      WV_T                   ; at most $140 + 2 OM: $120 + OM + WV_T
    CLC
    ADC      WV_OM
    STA      WV_T
    LDA      #$01
    ADC      #$00
    STA      WV_X
    LDA      WV_T
    CLC
    ADC      #$20
    STA      WV_T
    LDA      WV_X
    ADC      #$01
    STA      WV_X                   ; WV_X:WV_T = $140 + 2 OM
    LDA      WV_T
    CMP      WV_LO
    LDA      WV_X
    SBC      WV_HI
    BCC      @out
    CLC
    RTS
@out:
    SEC
    RTS


; The scroll's correction (bank $0D $B475, in place of LDA $05CE,X / CLC / ADC $C4 /
; STA $05CE,X): the camera's move $C4 (signed) on 16 bits; A the new x as the game's.
wide_shot_scroll_x:
    LDA      $05CE,X
    CLC
    ADC      $C4
    STA      $05CE,X
    PHP
    JSR      shots_wide
    BEQ      @plp
    LDA      #$00
    BIT      $C4
    BPL      :+
    LDA      #$FF
:   PLP
    ADC      SHOT_HI,X
    JSR      shot_set_hi
    JMP      @lo
@plp:
    PLP
@lo:
    LDA      $05CE,X
    RTS

; The other move (bank $0D $B58D, in place of STA $05CE,X, the carry the ADC's or the SBC's).
wide_shot_move2_x:
    STA      $05CE,X
    PHP
    JSR      shots_wide
    BEQ      @plp
    LDA      $05EA,X
    BMI      @sub
    PLP
    LDA      SHOT_HI,X
    ADC      #$00
    JMP      shot_set_hi
@sub:
    PLP
    LDA      SHOT_HI,X
    SBC      #$00
    JMP      shot_set_hi
@plp:
    PLP
    RTS

; A shot turned into a blast at a block (bank $0D $B59B, in place of STA $05CE,X after its
; ADC #$08): the carry into the high byte. (A shot in a margin meets no breakable block, and the
; game's alignment $D716 keeps a blast on the screen below $F0: kept for any place.)
wide_shot_x8_x:
    STA      $05CE,X
    BCC      :+
    JSR      shots_wide
    BEQ      :+
    LDA      SHOT_HI,X
    CLC
    ADC      #$01
    JSR      shot_set_hi
    LDA      $05CE,X
:   RTS

; The bouncing shot's step of 1 (bank $0D $B25C, in place of CLC / ADC $20 / STA $20; A +1 or
; -1).
wide_shot_nudge_x:
    STA      WV_OFS
    CLC
    ADC      $20
    STA      $20
    PHP
    JSR      shots_wide
    BEQ      @plp
    LDA      #$00
    BIT      WV_OFS
    BPL      :+
    LDA      #$FF
:   PLP
    ADC      SHOT_HI,X
    JMP      shot_set_hi
@plp:
    PLP
    RTS

; The enemy shots ($0520 table, 16; bank $0D's loop $B5C7) of objects the original does not have
; (made while the hack holds, WV_SMARK): the original's free entry there. salloc_x stands for the
; table's search ($DD14: LDY 2; an entry LDA 4, BMI 3 taken on a free one, else 2, DEY 2, BPL
; 3/2; none: PLA, PLA, RTS): the game's own search gets the original's entry (a marked shot there
; moved to the lowest free entry, or dropped), its cycles the original's; the hack's held
; spawns take the lowest free entry. Carry set: none (Y $FF).
salloc_x:
    LDA      WV_HLV
    BEQ      @game
    LDY      #$00
:   LDA      $0520,Y
    BMI      @found
    INY
    CPY      #$10
    BNE      :-
    LDY      #$FF
    SEC
    RTS
@found:
    CLC
    RTS
@game:
    LDY      #$0F
@loop:
    CPY      #$0F
    BNE      :+
    CYC      1
    JMP      @test
:   CYC      4
@test:
    LDA      $0520,Y
    BMI      @free
    LDA      WV_SMARK,Y
    BNE      @free
    CYC      2, 2                   ; BMI, DEY
    DEY
    BMI      :+
    CYC      W_BR                      ; BPL taken
    JMP      @loop
:   CYC      2
    SEC
    RTS
@free:
    CYC      W_BR                      ; BMI taken
    LDA      $0520,Y
    BMI      @ok
    STY      WV_T2                  ; a marked shot there: to the lowest free entry
    LDX      #$00
:   LDA      $0520,X
    BMI      @move
    INX
    CPX      #$10
    BNE      :-
    LDA      #$FF                   ; none: dropped
    STA      $0520,Y
    BNE      @back
@move:
    .repeat 10, k
    LDA      $0520 + k * $10,Y
    STA      $0520 + k * $10,X
    .endrepeat
    LDA      #$01
    STA      WV_SMARK,X
    LDA      #$FF
    STA      $0520,Y
@back:
    LDX      WV_DX
@ok:
    LDA      #$00
    STA      WV_SMARK,Y
    CLC
    RTS

; The loop's entry test ($B5CD, LDA $0520,X / CMP #$FF, then its BEQ): a marked live shot is the
; original's free entry (LDA, CMP, BEQ taken), its turn held to the loop's next entry; another
; the game's (LDA, CMP).
sturn_x:
    LDA      $0520,X
    CMP      #$FF
    BEQ      @game
    LDA      WV_SMARK,X
    BEQ      @game
    CYC      1, 2, W_BR             ; LDA, CMP, BEQ taken
    LDA      #$01
    STA      WV_SHELD
    HOLD_ON
    RTS
@game:
    CYC      1, 2
    RTS

; The loop's next entry ($B61E, DEX / BMI $B624, then JMP $B5C9): a held turn ends, the site's
; JMP that ran held given back; DEX 2 and BMI (3 taken at the end, else 2), the JMP standing for
; 3 of them.
snext_x:
    LDA      WV_SHELD
    BEQ      :+
    LDA      #$00
    STA      WV_SHELD
    HOLD_OFF
    CYC      3
:   CPX      #$00
    BNE      :+
    CYC      2
    RTS
:   CYC      1
    RTS


; The original's sleep after its test of the screen (wide_onscreen, an object in a margin with
; margin_freeze off), charged by the test's caller (its return place in WV_SV): the move routine
; ($E7FB: BCC, PLA, PLA, RTS 16), bank $08 $B101 and $AFB6 (BCC, RTS 8), bank $07 $A4BC (BCC and its
; off-screen path to its RTS, 46: its writes not made, the object acting in the margin). The
; rest of the turn held.
sleep_cost_x:
    LDA      WV_SV + 1
    LDX      WV_SV
    CMP      #>($E7FD - 1)
    BNE      :+
    CPX      #<($E7FD - 1)
    BNE      :+
    CYC      2, 4, 4, 6
    RTS
:   CMP      #>($B104 - 1)
    BNE      :+
    CPX      #<($B104 - 1)
    BNE      :+
    CYC      2, 6
    RTS
:   CMP      #>($AFB9 - 1)
    BNE      :+
    CPX      #<($AFB9 - 1)
    BNE      :+
    CYC      2, 6
    RTS
:   CMP      #>($A4BF - 1)
    BNE      :+
    CPX      #<($A4BF - 1)
    BNE      :+
    CYC      2, W_INCAX, W_INCA, 3, W_ABS, 2, W_ABS, W_ABSX, 2, W_ABSX, 6
    LDA      WV_HLV                 ; an object the original has (not held work): the path's
    BNE      :+                     ; writes to slot 0's bytes made as the original's ($0420,
    INC      $0420                  ; $04F0, $0500); its own ($0420,X, $0460,X, $0480,X: back
    LDA      $DC                    ; on its place) left out, the object acting in the margin
    STA      $04F0
    LDA      #$80
    STA      $0500
:   RTS

; The player's shot X kept in a margin where the original removes it (attacks out of 4:3): its
; bytes as the original leaves them kept (WV_PSHADOW, $05C0 free), the shot marked, the original's
; removal charged ($B546 / $B49C: LDA, STA, PLA, PLA, RTS; $B28F: LDA, STA, RTS) and the RTS
; it lands on after it, each RTS ($60) to the loop's next shot ($AFFB, whose hook charges itself);
; the rest of the shot's turn held. WV_PIDX: the stack place ($0100 + it) of the removal's RTS.
pshot_kept_x:
    STX      WV_T2
    LDA      WV_PSHV,X
    BNE      @saved
    .repeat 6, k
    LDA      $05C0 + k * 14,X
    STA      WV_PSHADOW + k * 14,X
    .endrepeat
    LDA      #$FF
    STA      WV_PSHADOW,X
    LDA      #$01
    STA      WV_PSHV,X
@saved:
    LDA      #$01
    STA      WV_PMARK,X
    LDA      WV_PEDGE
    BNE      @short
    CYC      2, W_ABSX, 4, 4, 6
    JMP      @pz
@short:
    CYC      2, W_ABSX, 6
@pz:
    LDA      $00
    STA      WV_PZ
    LDA      $01
    STA      WV_PZ + 1
    LDX      WV_PIDX
@walk:
    LDA      $0100,X                ; the return place there, + 1
    CLC
    ADC      #$01
    STA      $00
    LDA      $0101,X
    ADC      #$00
    STA      $01
    INX
    INX
    CMP      #>$AFFB
    BNE      :+
    LDA      $00
    CMP      #<$AFFB
    BEQ      @end
:   LDY      #$00
    LDA      ($00),Y
    CMP      #$60
    BNE      @end
    CYC      6
    JMP      @walk
@end:
    LDA      WV_PZ
    STA      $00
    LDA      WV_PZ + 1
    STA      $01
    LDX      WV_T2
    LDY      WV_PY
    HOLD_ON
    RTS

; Shot X, one the original removed, in the entry the game's search takes there: moved to the
; lowest free entry (its own bytes there kept first), or dropped; entry X gets the original's
; bytes back. X kept.
pshot_out_x:
    STX      WV_T2
    STY      WV_PY
    LDY      #$00
:   LDA      $05C0,Y
    CMP      #$FF
    BEQ      @move
    INY
    CPY      #14
    BNE      :-
    BEQ      @back
@move:
    TYA
    TAX
    LDA      WV_PSHV,X
    BNE      :+
    .repeat 6, k
    LDA      $05C0 + k * 14,X
    STA      WV_PSHADOW + k * 14,X
    .endrepeat
    LDA      #$01
    STA      WV_PSHV,X
:   LDX      WV_T2
    .repeat 6, k
    LDA      $05C0 + k * 14,X
    STA      $05C0 + k * 14,Y
    .endrepeat
    LDA      SHOT_HI,X
    STA      SHOT_HI,Y
    LDA      #$01
    STA      WV_PMARK,Y
@back:
    LDX      WV_T2
    JSR      pshot_back_x
    LDY      WV_PY
    RTS

; Entry X's original bytes back (its marked shot gone). X kept.
pshot_back_x:
    LDA      WV_PSHV,X
    BEQ      :+
    .repeat 6, k
    LDA      WV_PSHADOW + k * 14,X
    STA      $05C0 + k * 14,X
    .endrepeat
    LDA      #$00
    STA      WV_PSHV,X
:   LDA      #$00
    STA      WV_PMARK,X
    RTS

; After a marked shot's held turn: gone (free), its entry the original's bytes back. A, X kept.
pshot_settle_x:
    PHA
    LDA      WV_PMARK,X
    BEQ      :+
    LDA      $05C0,X
    CMP      #$FF
    BNE      :+
    JSR      pshot_back_x
:   PLA
    RTS


p2_end:

.segment "PAGE3"
; ---------------------------------------------------------------------------------------------
; Page 3 ($2800-$2FFF while its calls run, from page 0 only: P3_CALL0): code that calls only
; the resident part.

band_x:
    CYC      0, 2                   ; the game's LDA $47 (under the site's JMP) and LSR
    LDA      WV_OM
    BNE      :+
    LDA      #$00
    RTS
:   LDA      $47
    LSR      A
    STA      $10
    LDA      $46
    LSR      A
    STA      $11
    CLC
    LDA      $20
    ADC      $10
    STA      $24
    LDA      $21
    ADC      #$00
    STA      $25
    CLC
    LDA      $22
    ADC      $11
    STA      $26
    LDA      $23
    ADC      #$00
    STA      $27
    CYC      W_ZP, 3, 2, W_ZP, 2, 3, 3, W_ZP, 3, 2, W_ZP, 2 ; the game's from STA $10
    CYC      3, 3, W_ZP, 3, 2, W_ZP, 3 ; to LDA $25
    LDA      $25                    ; the game's test across ($E78F-$E7A0), as the original
    BEQ      @in0                   ; runs it, path by path
    BMI      @neg
    CYC      2, W_BR, 3, 2             ; BEQ, BPL taken, LDA $24, CMP #$29
    LDA      $24
    CMP      #$29
    BCS      :+
    CYC      2                      ; BCS: kept
    JMP      @ret_y
:   CYC      W_BR                      ; BCS taken: the original removes it
    JMP      @orig_out
@neg:
    CYC      2, 2, 3, 2             ; BEQ, BPL, LDA $24, CMP #$D8
    LDA      $24
    CMP      #$D8
    BCC      :+
    CYC      2, W_BR                   ; BCC, BCS taken: kept
    JMP      @ret_y
:   CYC      W_BR                      ; BCC taken: the original removes it
    JMP      @orig_out
@in0:
    CYC      W_BR                      ; BEQ taken
    JMP      @ret_y
; The original removes it ($E7B5). The wide band too: the game's removal. Kept in a margin of OM:
; the original's removal charged (LDA, STA, SEC, RTS), the object from now on extra (WV_MARK), the
; rest of its turn held.
@orig_out:
    LDA      $25
    BMI      @left
    LDA      WV_OM                  ; right: kept below 297 + OM
    CLC
    ADC      #$29
    STA      WV_LO
    LDA      #$01
    ADC      #$00
    STA      WV_HI
    LDA      $24
    CMP      WV_LO
    LDA      $25
    SBC      WV_HI
    BCC      @kept
    JMP      @ret_remove
@left:
    LDA      #$D8                   ; left: kept from -40 - OM on
    SEC
    SBC      WV_OM
    STA      WV_LO
    LDA      #$FF
    SBC      #$00
    STA      WV_HI
    LDA      $24
    CMP      WV_LO
    LDA      $25
    SBC      WV_HI
    BCS      @kept
    JMP      @ret_remove
@kept:
    CYC      2, W_ABSX, 2, 6
    LDA      #MARK_EXTRA
    STA      WV_MARK,X
    HOLD_ON
    JMP      @ret_y
@ret_y:
    LDA      #$01
    RTS
@ret_remove:
    LDA      #$02
    RTS

; The next sprite of the row ($C778, in place of the game's step after its LDA #$08): 8 more (or
; less when mirrored), the game's flag toggled at a carry as it does, the high byte followed. The
; game's step from BIT $3A and its JMP at $C79B: the hook's JMP stands for the BIT.
wide_step_x:
    LDA      #$08
    BIT      $3A
    BMI      :+
    JMP      @left
:
    CLC
    ADC      $F1
    STA      $F1
    BCC      @rdone
    INC      WV_SXHI
    CYC      0, 2, 2, 3, W_ZP, 2, 3, 2, W_ZP, 3, 3 ; BIT under the JMP, BPL, CLC, ADC, STA, BCC, LDA, EOR, STA, JMP, JMP
    JMP      @flip
@rdone:
    CYC      0, 2, 2, 3, W_ZP, W_BR, 3, 3 ; BIT, BPL, CLC, ADC, STA, BCC taken, JMP, JMP
    RTS
@left:
    EOR      #$FF
    SEC
    ADC      $F1
    STA      $F1
    BCS      @ldone
    DEC      WV_SXHI
    CYC      0, W_BR, 2, 2, 3, W_ZP, 2, 3, 2, W_ZP, 3 ; BIT, BPL taken, EOR, SEC, ADC, STA, BCS, LDA, EOR, STA, JMP
@flip:
    LDA      $F7
    EOR      #$80
    STA      $F7
    RTS
@ldone:
    CYC      0, W_BR, 2, 2, 3, W_ZP, W_BR, 3 ; BIT, BPL taken, EOR, SEC, ADC, STA, BCS taken, JMP
    RTS


p3_end:
```

### B. `tools/build.py`

```python
"""Builds the G.I. Joe: A Real American Hero (USA) widescreen hack pack.

Usage: python -I tools/build.py <G.I. Joe (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/gijoe.rs).
"""

NAME = 'G.I. Joe (USA) widescreen'
SOURCE_CRC = 0x1D2D93FF         # G.I. Joe - A Real American Hero (USA), data without the header
# The builds: (name, region, places moved from the USA's).
BUILDS = {
    0x1D2D93FF: (NAME, 'ntsc', {}),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes). The reset vector: the reset
# goes through the hack's code first (the margin asked for once, the reset's wait ending on the
# game's own cycle). Nothing else: the enemies in the margins are a component of their own.
HOOKS = [
    (0xFFFC, 'd2 ee', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
    # The interrupts: their entry charged back when they break into the zone (AGENT-BRIEF 25).
    (0xFFFA, '46 ef', lambda s: bytes([s['wide_nmi'] & 0xFF, s['wide_nmi'] >> 8])),
    (0xFFFE, '4c f3', lambda s: bytes([s['wide_irq'] & 0xFF, s['wide_irq'] >> 8])),
]
# The enemies in the margins, a component of their own (applied only with the option
# margin_enemies on, as Blades of Steel's: with it off no hook of the pack costs a cycle in the
# game's frame, and a movie made without the pack replays the same). The other widescreen options
# read their bits in its code.
ENEMIES = ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
    # The play loop's pause and end: the second sprite page hidden.
    ((0x0C, 0x808B), '20 0f c1', lambda s: jsr(s['wide_pause'])),
    ((0x0C, 0x80F6), '8d c1 07', lambda s: jsr(s['wide_leave'])),
    # The enemies in the margins (margin_enemies, its bit read by the code; 0 or no margin: the
    # game's results): the lists' read-ahead (its spans across, up and down, at a start, and its
    # frame start), the removal band, the sprite build's x, step and store, the page copy.
    (0xEB5B, '20 22 ec', lambda s: jsr(s['wide_span_across'])),
    (0xEBCC, '20 22 ec', lambda s: jsr(s['wide_span_down'])),
    (0xEC1F, '8d 50 07', lambda s: jsr(s['wide_span_start'])),
    (0xEAEA, '20 e3 c0', lambda s: jsr(s['wide_ahead'])),
    (0xE769, 'a5 47 4a', lambda s: jmp(s['wide_band'])),
    (0xC6F8, 'a5 21 65 10 f0 06 a5 f7 09 80 85 f7',
     lambda s: jsr(s['wide_sx']) + jmp(0xC704)),
    (0xC778, '24 3a 10 10 18 65 f1 85 f1 90 06 a5 f7 49 80 85 f7 4c 9b c7 49 ff 38 65 f1'
             ' 85 f1 b0 06 a5 f7 49 80 85 f7',
     lambda s: jsr(s['wide_step']) + jmp(0xC704)),
    (0xC754, '24 f7 70 1e 30 1c', lambda s: jsr(s['wide_store'])),
    ((0x0C, 0x832F), '85 65 20 26 c5', lambda s: jsr(s['wide_copy'])),
    # Asleep enemies (margin_freeze and its tint, their bits read by the code): the lists' entry
    # and its spawn routine, a slot made, the object loop's handler call and next slot, the
    # picture's draw, the game's test of the screen.
    (0xECDB, 'b1 1c e5 cb', lambda s: jsr(s['wide_entry'])),
    (0xED52, '20 b1 c4', lambda s: jsr(s['wide_list_spawn'])),
    (0xDE1B, '9d 00 04', lambda s: jsr(s['wide_slot'])),
    # The spawns' duplicate test and slot search, their cycles the original's (the objects it
    # does not have counted free), the made-ahead objects handed over.
    (0xDDB5, 'b9 00 04', lambda s: jmp(s['wide_dup'])),
    (0xDE0D, 'bd 00 04', lambda s: jmp(s['wide_alloc'])),
    # The game's other loops over the object slots: the objects the original does not have are
    # its empty slots there (a kind's search and removal of its kind, bank $08; the draw of
    # every object, bank $0A).
    ((0x08, 0xA092), 'b9 00 04', lambda s: jmp(s['wide_kind_find'])),
    ((0x08, 0xBA6B), 'b9 00 04', lambda s: jmp(s['wide_kind_kill'])),
    ((0x0A, 0x9792), 'bd 00 04', lambda s: jmp(s['wide_draw_all'])),
    # The enemy shots of objects the original does not have: marked when made, the table's search
    # and its loop's entries as the original's (free there).
    (0xDD16, 'b9 20 05', lambda s: jmp(s['wide_salloc'])),
    (0xDD72, '99 20 05', lambda s: jsr(s['wide_smade'])),
    ((0x0D, 0xB5CD), 'bd 20 05 c9 ff', lambda s: jmp(s['wide_sturn'])),
    ((0x0D, 0xB61E), 'ca 30 03', lambda s: jmp(s['wide_snext'])),
    (0xE983, 'bd 00 04 c9 fe', lambda s: jsr(s['wide_turn'])),
    (0xE9E3, '20 b1 c4', lambda s: jsr(s['wide_handler'])),
    (0xE9E9, 'e8 e0 10', lambda s: jsr(s['wide_next'])),
    (0xC638, '85 74 a5 3b', lambda s: jsr(s['wide_draw_rec'])),
    (0xE7BE, 'bd 70 04', lambda s: jmp(s['wide_onscreen'])),
    # The reserve and slotless sleepers (margin_reserve, margin_freeze_slotless, their bits read
    # by the code): the lists' entry (above, wide_entry), the records run at the read-ahead's
    # start (wide_ahead), the pictures drawn after the object loop.
    (0xE9F1, 'ad 0b 07', lambda s: jsr(s['wide_pictures'])),
    # Edge spawns (margin_edge_spawns, its bit read by the code): the kind $39 fliers' first frame
    # at the right edge (bank 7).
    ((0x07, 0xAA73), '9d 50 04 a9 01 9d 70 04', lambda s: jsr(s['wide_edge']) + jmp(0xAA7B)),
    # The sprites' graphics slots (with the enemies in the margins): an object's request, the
    # frame start's test of a slot and the counts' reset.
    (0xE9CB, '20 43 c1', lambda s: jsr(s['wide_graphics'])),
    ((0x0C, 0x83CD), '8d ca 07', lambda s: jsr(s['wide_use_reset'])),
    # The player's attacks in the margins (player_attacks_4_3 off, its bit read by the code; on:
    # the game's results): the shots' allocator, the loop's start and next shot, the scroll's
    # correction, the edge's tests, the moves, the bouncing shot's step (bank $0D); the
    # background test's world place, map and breakable blocks, the single sprite's x, the
    # box's clip before the hit test.
    (0xDD06, 'bd c0 05 c9 ff d0 02 18 60', lambda s: jmp(s['wide_shot_alloc'])),
    ((0x0D, 0xAF8D), '85 21 85 23', lambda s: jsr(s['wide_shot_hi'])),
    ((0x0D, 0xAFFB), 'ca 30 03 4c 84 af', lambda s: jmp(s['wide_shot_next'])),
    ((0x0D, 0xB475), 'bd ce 05 18 65 c4 9d ce 05', lambda s: jsr(s['wide_shot_scroll'])),
    ((0x0D, 0xB48C), 'a5 20 c9 08', lambda s: jsr(s['wide_shot_edge'])),
    ((0x0D, 0xB27C), 'a5 20 c9 08', lambda s: jsr(s['wide_shot_edge2'])),
    ((0x0D, 0xB524), 'c9 08 b0 03 4c 46 b5', lambda s: jmp(s['wide_shot_move'])),
    ((0x0D, 0xB58D), '9d ce 05', lambda s: jsr(s['wide_shot_move2'])),
    ((0x0D, 0xB59B), '9d ce 05', lambda s: jsr(s['wide_shot_x8'])),
    ((0x0D, 0xB25D), '65 20 85 20', lambda s: jsr(s['wide_shot_nudge'])),
    (0xD17C, 'a5 cc 69 00', lambda s: jsr(s['wide_bg_hi'])),
    (0xD1B8, '20 e3 d7', lambda s: jsr(s['wide_bg_map'])),
    (0xD1DC, '20 c3 d6', lambda s: jsr(s['wide_bg_ring'])),
    (0xC5DC, 'b1 ad 18 65 20 9d 03 02', lambda s: jsr(s['wide_one'])),
    (0xE1BC, 'a5 25 f0 12', lambda s: jmp(s['wide_box'])),
    (0xE298, 'b9 c0 05 c9 f0', lambda s: jsr(s['wide_shot_on'])),
    # The NMI: each frame's hack time started (the last frame's owed when it ran late).
])
# The game's code the hack relies on: (place, length): the reset's start, the lists' scan, the
# band's tests, the sprite build's next sprite.
CHECKS = [(0xEED4, 0x06), (0xEC22, 0x06), (0xE76C, 0x03), (0xE7A1, 0x04), (0xE7B5, 0x09),
          (0xC704, 0x04), (0xC79B, 0x03), (0xC0E3, 0x0C), (0xDF3E, 0x06), (0xDE51, 0x06),
          (0xC4B1, 0x03), (0xC634, 0x02), (0xC7B3, 0x03), (0xE7C1, 0x31),
          # The shots' code the attacks' hooks go on to: the allocator's next slot, the loop's
          # shot, the moves' store and removal, the map's lookup, the background test's end and
          # breakable block, the box's clip, the hit by a shot.
          (0xDD0F, 0x04), ((0x0D, 0xAF84), 0x05), ((0x0D, 0xB52B), 0x03), ((0x0D, 0xB546), 0x08),
          (0xD7E3, 0x04), (0xD1E7, 0x06), (0xD6C3, 0x04), (0xE1D2, 0x04), (0xE1C4, 0x07),
          (0xE2B7, 0x04),
          # The duplicate test's ways on and the slot search's ends.
          (0xDDC1, 0x03), (0xDDC7, 0x03), (0xDE0A, 0x01), (0xDE17, 0x04),
          # The slot loops' tests on.
          ((0x08, 0xA095), 0x04), ((0x08, 0xBA6E), 0x04), ((0x0A, 0x9795), 0x02),
          (0xDD1E, 0x03), ((0x0D, 0xB5D2), 0x02), ((0x0D, 0xB621), 0x04)]
# The aids: (component, label, label_fr, hooks).
AIDS = [
    ENEMIES,
    # No slowdown: the NMI's call of the sound (JSR $8000, bank $0C): the overclock first.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xF016, '20 00 80', lambda s: jsr(s['wide_clock'])),
    ]),
    # Smooth scrolling: the scroll latched for the next NMI after the play loop's wait (bank $0C
    # $8338, LDA $54 / STA $56).
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'Défilement lissé (RAM du jeu)', [
        ((0x0C, 0x8338), 'a5 54 85 56', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the game's own debug flag of its damage routine ($E40C: LDA #$00 /
    # AND #$08 / BEQ, the constant made $08: every hit, touch and shot returns at once), and the
    # auto-scrolling stages' deaths pinned at the screen's edge (bank $0D $ABE2, its first byte
    # an RTS: the player stays pinned). Pits still kill, the clock still runs out.
    ('invincible', 'Invincible (pits and the clock still kill)',
     'Invincible (les trous et le chrono tuent toujours)', [
        (0xE40E, 'a9 00', 'a9 08'),
        ((0x0D, 0xABE2), 'a4 d6', '60 d6'),
    ]),
    # Level select: hold Up and press Select in play: the stage ends the way the game's debug
    # code ends it (src/wide.s wide_level).
    ('level_select', 'Level select (hold Up, press Select in play: next stage)',
     'Choix du niveau (Haut tenu, Select en jeu : stage suivant)', [
        ((0x0C, 0x9549), 'a5 eb 29 20', lambda s: jsr(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (MMC3: places in 8 KiB banks, the pack's in 16 KiB ones).

import json
import os
import shutil
import subprocess
import sys
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cycles  # noqa: E402


PACK_START = 0x2000
PACK_SIZE = 0x1000
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NOP = 0xEA


def jsr(target):
    return bytes([0x20, target & 0xFF, target >> 8])


def jmp(target):
    return bytes([0x4C, target & 0xFF, target >> 8])


def bank8k(place):
    """A place as (8 KiB bank, CPU address): a CPU address alone is of the fixed banks ($C000
    and $E000, PRG mode 0)."""
    if not isinstance(place, tuple):
        assert place >= 0xC000, hex(place)
        place = (FIXED - 1 if place < 0xE000 else FIXED, place)
    return place


def pack_place(place):
    """The pack's place: the 16 KiB bank and an address whose low 14 bits are the offset."""
    bank, address = bank8k(place)
    return bank >> 1, 0x8000 | ((bank & 1) << 13) | (address & 0x1FFF)


def offset_of(place):
    bank, address = bank8k(place)
    return bank * 0x2000 + (address & 0x1FFF)


def new_bytes(value, sym):
    """A hook's new bytes: bytes, a hex string, or a function of the symbols."""
    if callable(value):
        value = value(sym)
    if isinstance(value, str):
        value = bytes.fromhex(value)
    return bytes(value)


def tool(name):
    return [name] if shutil.which(name) else ['wsl', '-e', name]


def wsl_path(path):
    if shutil.which('ca65'):
        return path
    drive, rest = os.path.splitdrive(os.path.abspath(path))
    return '/mnt/' + drive[0].lower() + rest.replace('\\', '/')


def site_key(place):
    bank, address = bank8k(place)
    return f'{bank:02X}_{address:04X}'


def site_names(new):
    """The hack's routines a hook's new bytes name (a function of the symbols)."""
    if not callable(new):
        return []
    return [c for c in new.__code__.co_consts if isinstance(c, str) and c.startswith('wide_')]


def dummy_bytes(new):
    """A hook's new bytes with every routine at $2000 (their shape: JSR, JMP and their targets)."""
    names = site_names(new)
    return new_bytes(new, {n: 0x2000 for n in names}) if callable(new) else b''


def jsr_shaped(new):
    """Whether a hook's new bytes are a JSR to the hack's code (then maybe a JMP back)."""
    shape = dummy_bytes(new)
    return len(shape) >= 3 and shape[0] == 0x20 and shape[1:3] == bytes([0x00, 0x20])


def write_tramps():
    """src/tramps.inc: each JSR hook becomes a JMP (3 cycles, the time of a short first
    instruction, so that an interrupt lands at the original's boundary as often as possible) to a
    trampoline of its place: a charge ($501E) of the game's cycles there less the JMP's
    (tools/costs.json: the game's cycles of the code each place replaced, measured in the probe;
    a place of several paths has 3 and charges its own path, ADJ in wide.s), the routine, then
    on past the place (or to the place's own JMP target). The zone's hold keeps the trampoline's
    own cycles off the game's time."""
    costs = json.load(open(os.path.join(ROOT, 'tools', 'costs.json')))
    tramps = ['; Written by tools/build.py: the hook places\' trampolines (see LAYOUT_HOLD).', '']
    for place, original, new in [h for aid in AIDS for h in aid[3]]:
        if not jsr_shaped(new):
            continue
        key = site_key(place)
        assert key in costs, key
        d = costs[key]
        name = site_names(new)[0]
        shape = dummy_bytes(new)
        _, address = bank8k(place)
        back = shape[4] | (shape[5] << 8) if len(shape) >= 6 and shape[3] == 0x4C else \
            address + len(bytes.fromhex(original))
        lines = [f'tj_{key}:', '    JSR      hold_in']  # AGENT-BRIEF item 26
        # The game's instructions there, one charge set each with its read/write pattern (lot
        # WAG-CORE2: $5024 for the reads of an instruction that goes on, $5023 for its writes,
        # $501E for reads that end it), the JMP's 3 cycles standing for the first one's start; a
        # place charging its own paths (3) charges nothing here. A first instruction shorter than
        # the JMP leaves the rest owed (a debt), the place's interrupt boundary inside the JMP.
        opl = cycles.ops(original)
        if isinstance(d, list):
            each = list(d)
        elif d == 3:
            each = []
        else:
            each = cycles.straight(original)
            assert sum(each) == d, (key, each, d)
        regs, owe = [], 3
        for k, c in enumerate(each):
            skip = min(owe, c)
            owe -= skip
            if c - skip > 0 or (k == 0 and skip == c and owe == 0):
                regs += [r for r in cycles.charges(opl[k], c, skip) if r[1] or k == 0]
        # a first instruction ended under the JMP: $501E 0 marks its boundary (WIDESCREEN-EXTENSION.md)
        regs = [r for k, r in enumerate(regs) if r[1] or (k == 0 and r[0] == '1E')]
        if regs or (owe and each):
            lines += ['    PHP', '    PHA']
            for reg, v in regs:
                target = {'1E': 'WIDE_CHARGE', '24': 'WIDE_GOES', '23': 'WIDE_WCHARGE'}[reg]
                lines += [f'    LDA      #${v:02X}', f'    STA      {target}']
            if owe and each:
                lines += [f'    LDA      #{owe}', '    STA      WIDE_DEBT']
            lines += ['    PLA', '    PLP']
        lines += [f'    JSR      {name}', f'    JMP      ${back:04X}', '']
        tramps += lines
    open(os.path.join(ROOT, 'src', 'tramps.inc'), 'w', newline='\n').write('\n'.join(tramps))


class SiteSyms(dict):
    """The symbols as one hook place sees them: its routines through its trampolines."""

    def __init__(self, sym, key):
        super().__init__(sym)
        self.key = key

    def __getitem__(self, name):
        tramp = f'tr_{self.key}_{name}'
        return dict.__getitem__(self, tramp if tramp in self else name)


def assemble(defines=()):
    write_tramps()
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    # The zone's code: the resident 2 KiB and page 0's 2 KiB (file $0000-$0FFF), the unshown rest
    # of page 0 ($1000-$1FFF), page 1 (file $2000, shown at $2800-$2FFF), as Vice's.
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O;\n'
        '         GAP: start = $0000, size = $1000, fill = yes, fillval = $FF, file = %O;\n'
        '         PAGE1: start = $2800, size = $0800, fill = yes, fillval = $FF, file = %O;\n'
        '         GAP2: start = $0000, size = $1000, fill = yes, fillval = $FF, file = %O;\n'
        '         PAGE2: start = $2800, size = $0800, fill = yes, fillval = $FF, file = %O;\n'
        '         GAP3: start = $0000, size = $1000, fill = yes, fillval = $FF, file = %O;\n'
        '         PAGE3: start = $2800, size = $0800, fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; PAGE1: load = PAGE1, type = ro; '
        'PAGE2: load = PAGE2, type = ro; PAGE3: load = PAGE3, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g', '-I', wsl_path(os.path.join(ROOT, 'src'))]
                   + [a for d in defines for a in ('-D', d)]
                   + [wsl_path(os.path.join(ROOT, 'src', 'wide.s')), '-o', wsl_path(obj)], check=True)
    subprocess.run(tool('ld65') + ['-C', wsl_path(cfg), '-o', wsl_path(binary), '-Ln',
                                   wsl_path(labels), wsl_path(obj)], check=True)
    sym = {}
    for line in open(labels):
        parts = line.split()
        if len(parts) >= 3 and parts[0] == 'al':
            sym[parts[2].lstrip('.')] = int(parts[1], 16)
    return open(binary, 'rb').read(), sym


def pack(data, out):
    tools = os.environ.get('ZAXNES_TOOLS')
    if not tools or not os.path.isfile(os.path.join(tools, 'hackpack.py')):
        sys.exit('ZAXNES_TOOLS: the rust/tools folder of Zaxnes (its hackpack.py) is needed')
    sys.path.insert(0, tools)
    import hackpack
    extra = [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    assert sym['resident_end'] <= 0x2800, f'the resident code past $27FF: {sym["resident_end"]:#x}'
    assert sym['wide_end'] <= PACK_START + PACK_SIZE, f'page 0 past $2FFF: {sym["wide_end"]:#x}'
    page1 = sym['p1_end'] - 0x2800
    assert page1 <= 0x800, f'page 1 takes {page1} bytes'
    page2 = sym['p2_end'] - 0x2800
    assert page2 <= 0x800, f'page 2 takes {page2} bytes'
    page3 = sym['p3_end'] - 0x2800
    assert page3 <= 0x800, f'page 3 takes {page3} bytes'
    used = 0x5000 + ((page3 + 0xFF) & ~0xFF)
    name, region, moved = BUILD
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new, tramped=False):
        original = bytes.fromhex(original)
        if tramped and jsr_shaped(new):
            new = jmp(sym['tj_' + site_key(place)])
        else:
            new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
        place = moved.get(place, place)
        at = offset_of(place)
        assert data[at:at + len(original)] == original, f'{place}: not the expected bytes'
        group.hook(*pack_place(place), original, new)

    core = result.component('widescreen').group('core', label='Base', label_fr='Base')
    for place, length in CHECKS:
        core.check(*pack_place(moved.get(place, place)), length)
    for place, original, new in HOOKS:
        hook(core, place, original, new)
    for component, label, label_fr, places in AIDS:
        group = result.component(component).group(component, label=label, label_fr=label_fr)
        for place, original, new in places:
            hook(group, place, original, new, tramped=True)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes (page 0 to {sym["wide_end"]:04X}, page 1 {page1}, page 2 {page2}, page 3 {page3}, resident to '
          f'{sym["resident_end"]:04X}, {len(core.hooks)} hooks), '
          f'pack CRC {zlib.crc32(built):08X}')


def main():
    image = open(sys.argv[1], 'rb').read()
    header = 16 if image[:4] == b'NES\x1a' else 0
    data = image[header:]
    global BUILD
    crc = zlib.crc32(data)
    assert crc in BUILDS, f'not a known build of {NAME[:-11]}'
    BUILD = BUILDS[crc]
    if len(sys.argv) > 3 and sys.argv[2] == '--pack':
        pack(data, sys.argv[3])
        return
    sys.exit('usage: build.py <rom> --pack <out.zxpk>')


if __name__ == '__main__':
    main()
```
