# Gargoyle's Quest II (USA): the widescreen hack

## 1. Identity

| | |
|---|---|
| Source ROM | *Gargoyle's Quest II (USA)*, MMC3, 128 KiB PRG, 128 KiB CHR-ROM |
| Source data (iNES header excluded) | CRC-32 `F0E9971B` |
| Other builds | *Gargoyle's Quest II (Europe)* `86C495C6` (PAL pack, same code); *Red Arremer II (Japan)* `530BCCB4` (its own pack, `-D JAPAN`) |
| Packs | `gargoylesquest2-widescreen.zxpk`, `gargoylesquest2-europe-widescreen.zxpk`, `redarremer2-japan-widescreen.zxpk` (format 2, MMC3) |
| Changes | new code in the zone fantome (`$2000`; the extension's registers and RAM at `$3000`-`$3FFF`), hooks in the fixed banks and in banks 10, 12 and 13; nothing in the game's free space |
| Disassembly | `disasm/zaxnes-local` (made locally from the ROM, rebuilt byte for byte; its HANDOFF swaps x and y, see below) |

## 2. The game

Addresses are of the USA build. Bank *n* is the file's 8 KiB bank *n*; the game maps banks in
pairs (`$FF33`: bank A at `$8000`, A + 1 at `$A000`), the last two fixed at `$C000`/`$E000`.

- **Tasks.** The game runs tasks (`$80`-`$8F`); its scheduler waits for a ready one at
  `$FEA4`-`$FEB7` (the idle loop). The NMI (`$C000`) copies the camera to the scroll (`$C014`),
  writes it (`$C0B5`), counts the frame (`$C0E8 INC $92`) and readies the task waiting for the
  frame; it returns through `$C122`, which runs the sound unless a bank switch was interrupted
  (`$FF5E`, deferred to `$FF59`). The interrupted PC is kept at `$E8`/`$E9` and stirs the random
  numbers (`$E660`, `$E719`...).
- **Axes** (the disassembly's HANDOFF has them swapped). Across: objects `$0328` (pixels) and
  `$033C` (screens of 256), the camera `$FC`/`$F9`, written first to `$2005`. Down: objects `$0364`
  (0-239) and `$0378` (screens of 240), the camera `$FA`/`$FB`. The previous frame's camera at
  `$AA`-`$AD` (`$E438`; screens `$FE` at a room's start, `$D967`).
- **Maps.** `$40` is the map, 0-29: 0-2 top-down (overworld, towns, castle; vertical
  mirroring, both nametables across), 3 and up side views (horizontal mirroring, one nametable
  across, the status bar rows 24-29 of the second nametable by an MMC3 IRQ, `$C15E`). A map is
  `$27` screens across (`$28 + 1`, `$D563`) and `$29 + 1` down (`$D581`); its screen list at the
  word `$5E` (fixed bank), a screen index `y x $27 + x`.
- **Map data** (the drawers `$C9A7`, `$CACA`, `$CEF5`, `$CFA2`, `$D0A6`). A screen: 64 bytes at the
  word `$50` plus 64 x its number, banks `$41`/`$41 + 1` (2, or 4 past `$C000` less `$4000`), 8 x 8
  blocks of 32 x 32 (the last row half used); a block: 4 metatiles at the word `$52` plus 4 x the
  block in the map's tile banks (`$D0ED` by map); a metatile: 4 tiles at the words `$54`, `$56`,
  `$58`, `$5A`, its kind and palette at `$5C` (low 2 bits the palette). In a side map a metatile of
  kind `$A0`/`$B0` is a changeable place: its rank in the map's list (`$6C`, 3 bytes: screen index,
  block, quadrant) selects a bit of `$0680` (bit rank & 7 of byte rank / 8, `$CF58`), set when the
  block is broken or the item taken (bank 12 `$8BAC`); the game then draws tile 0.
- **Objects.** 20 slots: 0 Firebrand, 1-3 his shots (`$F478` loops them), 4-19 enemies and their
  shots (free slot `$F521`/`$F531`). Every slot's handler runs each frame (bank 12 `$87E0`); after
  it, `$8816` takes the shots' hits (`$F478`) and the touch of Firebrand (`$F3DC`). All
  positions are 16-bit world positions; the hits and the touch take 16-bit distances, but for
  `$F117` (Firebrand's distance across, its low byte only, 4 callers in the handlers), `$F2F8`
  (the solid and platform tests take bit 0 of the high byte only) and the block breaker's screen
  x (bank 12 `$8B90`, 8-bit: it acts between 20 and 239).
- **The spawn list** (side maps, bank 13 `$B520`): per map, a list per screen row; an entry
  (screen across, x, y, kind) is made when it comes into the 256 x 240 view: in it now and not in
  last frame's (`$B584`-`$B5C1`). Its rank (`$02 +` its place in the row) is kept in the slot
  (`$0404`); `$0100` keeps the ranks made for good (`$F661`); without a free slot the row stops
  for the frame (`$B5C6`) and the entry is lost until it comes in again.
- **The sprite build** (bank 10 `$8000`, objects in alternating order): for a world object
  (`$04CC` bit 4) its x and y less the camera's; on the screen it sets bit 7 of `$04CC` (drawn; the
  hits and the touch need it); off it, kept unseen up to 64 pixels past an edge and removed past
  them (side maps, `$80B8`), Firebrand's shots removed as soon as they leave it (`$80A7`). That is
  the game's own sleep off the screen (D27): an object 1-64 pixels off acts but cannot touch nor
  be hit. Its sprites go to `$0200` from `$9F`, x = `$13` + the sprite's offset (`$822B`).
- **Top-down maps**: the people of a town are made with the room (bank 9 `$BA80`, `$DC81`); off
  the screen they are not drawn, never removed.
- **Damage.** The touch of an enemy or its shot, and the floors of kind `$E0` (`$E865` sets `$68`,
  `$E3ED` the hurt state 5) put Firebrand in state 5, whose first frame takes a life point
  (bank 12 `$8390 DEC $38`); some kinds take one at the touch (`$88F5`); floors of kind `$F0` kill
  at once (state 6). Life `$38`, lives `$39`; the game's own invincibility after a hit is `$0544`.
- **Pads**: new presses `$14`, held `$16` (A `$80`, B `$40`, Select `$20`, Start `$10`, U/D/L/R
  8/4/2/1). Start pauses in a side map (`$E30B`); Select is never read in play.
- **Dead debug code** at `$E49D`, reached by nothing: `INC $40` (29 wraps to 0), the map's start
  position from `$DE1C`/`$DE3A`/`$DE58`/`$DE76`, the map loaded (`$D832`, `$DCA8`), on to the play
  loop (`$E430`).

## 3. The hack

- **Margins (A1)**: the decoder `wide_decode/gargoylesquest2.rs` reads the map's screens exactly as
  the drawers do (the pointers in RAM, the layout and tile banks, the changeable places and their
  bits in `$0680`), rows at the world row modulo 30, columns modulo 32 (side) or 64 (top-down). A
  row is kept when its 31 visible columns (column 0 is where the game draws the next column) show
  the map's tiles and colours: all of them (a row of sky), or 12 non-blank ones with 3 misses at
  most (sprites never count; a dialog box, the menus, the title and the status bar differ). The
  margins go up to 248 pixels. A side map's status bar is a split: the IRQ (latch `$BF`, `$DB25`;
  handler `$C15E`) writes `$2006` = `$2B00` at the end of line 191, the second nametable's row 24
  from its fine Y 2, so lines 192-197 (the box's top frame) are a row the PPU keeps none of, and
  the playfield's last row kept starts anywhere from line 182 to 189 as the camera's height has
  it. The decoder asks the core (`wide_decode/gargoylesquest2.rs`, owner's movie mv2) to end its
  rows at that split and read the strip between the last row and the split
  (`ends_rows_at_splits`, `decodes_split_strips`, as Crystalis), and the screen's top row shown
  from a fine Y past 1 (`decodes_top_strip`): the margins' playfield reaches line 191 exactly as
  the centre's, from line 0 when the PPU shows the map there.
- **The core**: the reset vector only (`wide_boot`): the zone's hold on, the margin asked once,
  then the game's reset (`$FDD2`) on the game's own cycle (a debt of 2). With every option off the
  hack runs no other code (no NMI hook, no overclock request).
- **The frame (in `margin_enemies`)**: the NMI's frame count (`$C0E8`): the zone's hold and the
  second sprite page (`$5007` = `$44`), the margin asked for, the enemies' margin of the frame.
- **Enemies in the margins (A2, the component `margin_enemies`)**: its hooks are applied only with
  the option on. The list's view is widened by the margin (`wide_entry`, `$B587`), the sprite
  build's screen and band too (`wide_vis`, `$8062`: on the screen in the wide view, kept unseen 64
  pixels past it, removed past them); a sprite in a margin goes to the second sprite page
  (`$5300`, its high byte at `$5400`), the game's own sprite put below the screen, so the 4:3
  screen's sprites keep the game's page (`wide_spr_x`, `$8230`); `$F117` returns `$FF` past 255
  pixels, its own byte and flags within 255 or with no margin (`wide_dx`); `$F2F8` tests the whole
  high byte (`$F318`); the block breaker's screen x is 16-bit, 0 off the 4:3 screen (its
  `CMP #$14 / BCC` then skips it), the game's byte with no margin (`wide_brk`, bank 12 `$8B90`).
  The people of the towns are drawn in the margins the same way.
- **Sprite banks of the margins' draws (owner's movie mv1)**: the sprite build loads four 1 KiB
  sprite banks a frame, one per slot of tiles (`$0128`-`$012B`, copied to `$EE`-`$F1` at `$E46B`,
  written by the NMI `$C0A0`); an object's picture names its slot and bank (its first byte, bank
  10 `$81A5`), the first draw of the build that needs a slot takes it (`$81CD`) and a later one
  needing another bank there is not drawn (`$81CA`; a side map's slot 1, `$AE`, is never taken but
  by Firebrand, bank 4). The hack's held draws (an object in a margin, asleep, a picture) put the
  slots back after them, so that the original game's draws after them go on as without them; but
  a margin object's taking was then lost, and its sprites showed the tiles of whatever bank the
  slot got: bank 0 when no draw of the game's took it (the town people at the top left and left of
  the owner's notes, a garbled blob and a "staff", map 1, frame 211; the side maps' margin enemies
  too, slot 3), or another object's. Now each taking of a held draw is noted (`claim_note`: the
  slot, the bank and the second page's sprites it made) and settled at the build's end
  (`claim_resolve`, `wide_spr_end`, after the pictures): a slot 1, 2 or 3 that no draw of the
  game's took is given to it (no 4:3 sprite uses that slot's bank this frame); a slot the game's
  draws took with the same bank keeps the sprites; slot 0 left free (it keeps bank 0, which the
  pause's cursor `$E23C`, tile `$2B`, expects; on a top-down map it is Firebrand's), or a slot
  taken with another bank, leaves them out, as the game leaves out an object it cannot draw. The
  pictures take their banks the same way (`claim_save` / `claim_note` around each).
- **Asleep (A3, `margin_freeze`, `margin_freeze_tint`)**: an entry made in a margin sleeps: the
  object loop skips it like an empty slot (`wide_loop`, `$87E4`: no handler, no hit, no touch), its
  bit 7 is cleared after the build (`wide_spr_end`, `$8041`), its sprites are grey on the second
  page; it wakes when the game's own test makes its entry (it comes into the 4:3 view). Only the
  list's entries sleep. An asleep enemy cannot be hit (out of the collisions both ways), so it
  wakes at its band only.
- **Firebrand's shots (A4, `firebrand_attacks_4_3`)**: on, slots 1-3 keep the game's screen (removed
  as they leave it), and an enemy off the 4:3 screen is not hit (`wide_hit`, bank 12 `$882A`: the
  game leaves such an enemy out of the collisions, bit 7 of `$04CC` clear, which the margin sets for
  it to be drawn); off, they are on the screen in the margins and removed past the wide view,
  hitting the enemies there (`$F478` takes 16-bit distances and no screen box across).
- **The reserve (A6, `margin_reserve`)**: a margin's spawn leaves two enemy slots free and waits,
  retried each frame while its entry is in the wide view, made at the latest by the game's own test;
  when the game's own spawn finds no slot, an asleep enemy gives its slot (its "made" bit cleared:
  it never acted) and waits again.
- **Slotless (A6, `margin_freeze_slotless`)**: an asleep entry takes no slot: it is listed each
  frame and drawn by the game's own draw (`$8052`) in an empty slot lent for the draw alone, its 14
  bytes put back; the game's own spawn makes it when it comes into the 4:3 view. While it holds a
  picture the lent slot's handler is the game's removal (`$F692`): a frame that ends during the
  pictures (a late frame) and a state taken then, loaded without the pack, the game's object loop
  removes it on its first turn (with the pack the draw goes on and puts the slot back).
- **The pause**: the play loop's `JSR $E00E` (`$E311`) runs through `wide_pause`, which marks the
  pause: the NMI then keeps the second page as it is (the margins' sprites stay with the game's
  4:3 ones); the page is cleared as before once the game leaves play without
  building its sprites.
- **Blocks in the margins** are not broken: the claw shot's break (bank 12 `$8B75`, kind `$B0`
  tiles) takes the block's x on the 4:3 screen (`wide_brk`, 0 off it), as a broken block is
  redrawn through the 32-column nametable ring, where a column of a margin is one of the 4:3
  picture's (the ring holds the 31 shown and the next): the game would write the block's blank into
  a visible column.
- **Invincible (A7)**: bytes only: the hurt state's `DEC $38` and the touch's `DEC $38` made
  `LDA $38`: hits knock Firebrand back (and give the game's blinking), his life kept. The floors of
  instant death (kind `$F0`) are made hurting ones: the play loop's `INY` to the dying state 6
  (`$E408`) made a `NOP`, so they give state 5, as the floors `$E0` (knocked back, life kept).
- **No slowdown (A8)**: the NMI's `STX $90 / INX` (`$C0EC`), after the core: overclock 255.
- **Smooth scrolling (A9)**: the play loop's wait for the frame (`$E479`, `JSR $FF18`), the camera
  final for the next picture: x `$F9:$FC`, y `$FB x 240 + $FA`, and in a side map the playfield's
  bottom line 192. No fraction (the game keeps none).
- **Level select (A10)**: the play loop's door test (`$E388`): Select pressed (edge-detected from
  the held byte) while playing (no door, no dying, Firebrand's state below 4 in a side map as the
  pause allows, standing on the grid on a top-down map as the talk allows) runs the game's dead
  debug code `$E49D`: the next map from its start; Left held: the previous one. The story flags are
  not changed (a map reached early is as walked to).
- **CPU time** (no_slowdown off): the hack's code runs in the core's timeless zone (`$5007` bit 6):
  the machine (PPU, APU) stands still while it runs. Each hook gives back the game's instructions
  it replaces **one by one, with their read and write cycles** (WIDESCREEN-EXTENSION.md, lot
  WAG-CORE2): `$501E n` for an instruction whose cycles are all reads, `$5024 n` then `$5023 n` for
  one that ends in writes (`STA abs,X` `$5024 4` / `$5023 1`, `INC zp` `$5024 3` / `$5023 2`, `PHA`
  `$5024 2` / `$5023 1`), `$5024 3`, `$5024 $82`, `$501E 1` for a `JSR` (the routines `c0`-`cjsr`
  at the code's end, A and the flags kept). An NMI, the status bar's split IRQ or a DMC fetch so
  lands on the game's own instruction boundary and cycle. Every hook is a `JMP` in place of an
  instruction of at least 3 cycles (the `JMP` stands for it, or for its first three, and the hook
  charges the rest: no boundary of the game's falls inside the patch), all reads but for a
  sprite's `STA` and, in the NMI where no frame ends, `INC $92` and `STX $90` (so no store of the
  game's is left for after a frame's end), or a `JSR` in place of the game's own
  `JSR` (`$882A`, `$88E2`, `$E311`, `$E479`, `$B5C3`: `$501E 0`, the same return pushed). No branch
  or jump lands inside the bytes a hook replaces past its first (`probes/hookscan.py` over the
  three builds). The hack writes a byte of the game's before it charges the instruction that
  writes it, never ahead of the instructions before it. Where it can, a hook runs the game's own
  code in the game's time rather than charging a copy of it: the list's tests of an entry across
  the 4:3 view (`$B58D`-`$B5C2`, its spawn hooked at `$B5C3`), the sprite build's x test
  (`$8065`-`$807E`). The places: the NMI's `INC $92 / LDX #$FF` (`$C0E8`), the list's start
  `LDX $40 / CPX #$03` (`$B520`), an entry's `LDA $05 / SBC $F9` (`$B587`, after the game's `SEC /
  SBC $FC`), the object loop's `LDY $0300,X` (`$87E4`) and its next slot's `LDX $A6 / CPX #$14`
  (`$880F`, after the game's `INC $A6`), the sprite build's `LDA $9D / LSR A` (`$8012`, Japan
  `$8010`, after its `INC $95` and `INC $9D`), its slots' `LDA $0300,X / BEQ / JSR $8052`
  (`$801B`, `$8031`: the draw's return pushed as the game's), its x test's `LDA $0328,X`
  (`$8062`), a sprite's `STA $0203,X` (`$8230`, after the game's `LDA $13 / CLC / ADC $07`), the
  build's end `LDA $40 / CMP #$03` (`$8041`, after its `DEC $95`; Japan `$803D`), `$F117`'s first
  `LDA`, the block breaker's `LDA $0328,X / SEC / SBC $FC` (`$8B90`), the level select's `LDA $B1 /
  BNE` (`$E388`) and no_slowdown's `STX $90 / INX` (`$C0EC`). No overclock is asked for. The
  game's work the hack adds runs with the hold kept through the game's code (`$501F`): the asleep
  and the margins' pictures (the lent slot), the margins' spawns, and every object the original game
  has not (`WV_GONE`: removed by the game's band test, made in a margin, or made by one of those):
  its handler and collisions (from the object loop's `$87E4` to its next slot, `$880F`, the game's
  time an empty slot's: `LDY`, `BEQ` taken across a page, `INC $A6`, `LDX $A6` charged; the game's
  random numbers `$E6`/`$E7` put back after it) and its draw (the sprite build's slots, `$801B` /
  `$8031`, an empty slot's `LDA` and `BEQ` taken; the build's sprite banks `$0128`-`$012B` (a taking
  settled at the build's end, above), `$18` and `$0610` put back, all its sprites on the second
  page). The game's work the hack stands in
  for is charged as the game's path takes it, instruction by instruction:
  - a list entry (`wide_entry`): across the 4:3 view the game's own tests run (out of the view in
    y, the entry is no longer waiting nor a picture); off it, the game's skip (`LDA`, `SBC`, `BNE`
    taken); the game's spawn (`wide_spawn`, `$B5C3`) charges its search of a free slot as the game's
    (`orig_free`: `LDX`, then `LDA` / `BEQ` / `INX` / `CPX` / `BNE` a slot passed, an object the
    original game has not counted as the empty slot it is there, `CLC` or `SEC`, `RTS`, the `BCS`),
    then its `INY`, `LDA ($10),Y` (6 across a page) and `JSR`, and runs `$B5DA` in the game's time,
    an asleep enemy of the entry removed first (held) and made again as the game makes it;
  - an object off the 4:3 screen that the original game has (in its 64-pixel band, or removed by
    it this frame): the game's own draw of it runs first, in the game's time, with no margins
    (`WV_MODE`, the game's own x test, `vis_game`), its effects undone (the object's bytes,
    `$00`-`$03`, `$10`-`$13`, `$18`, `$0610`), then the hack's draw held; one the game removed is
    the original game's no more;
  - an enemy drawn in a margin that the original game has (its bit 7 set by the margin's draw, the
    game's clear, `WV_MRG`): a shot's hit (`$882A`) and Firebrand's touch (`$88E2`) charge the
    game's quick miss (`SEC`, `LDA`, `BEQ`, `LDA`, `BPL` taken, `RTS`; the touch's `BPL` across a
    page) and run the hack's test held; a hit test also runs held with the hidden shots (kept in a
    margin) once the game's own has missed;
  - `$F117` charges its routine to its `RTS` (`PHA`'s write included), right or left.
  An object the original game has not is hidden between its turns (`hide`): its slot holds what
  the original game's holds, all 30 of the game's per-slot tables (`$0300`-`$0557`): what the
  game's removal left in it, or the slot as it was before the margin's spawn or before the held
  handler that made the object; the object's own bytes are kept (`WV_KST`, 600 bytes in the game's
  layout) and swapped in for its turns. The game's searches of the slots (a free one `$F521`, a
  rank `$B5F9`, the platforms `$F238`, the shots `$F478`) see the original game's slot, and an
  object the game makes there starts on the original's leftover bytes; a slot the game makes an
  object in (its kind, x, flags or rank no longer the ones left) is the game's again. When the
  game's own spawn makes an entry whose object the hack kept: asleep, or kept past the wide view,
  it is removed first and made again as the game makes it (the "made once" bit cleared only for
  one the margin made); kept in the wide view (REQUIREMENTS C3), it stands in: the game's spawn
  runs in the game's time, then its slot is put back as before and the kept enemy is the original
  game's from then on. An object the original game removed (or one it made) cannot touch
  Firebrand (`wide_touch`). The hold is on from the reset (`wide_boot`: `$5007` bit 6, a debt of 2
  for the two instructions before it, written with no push), so every aid's hook gives back the
  game's cycles with margin_enemies off too. A state made without the pack has `$5007` at 0 when
  loaded with it: every hook starts with `zone_on`, which sets bit 6 when it is clear and owes the
  28 cycles run in the game's time until then (the JSR 6, `PHP` 3, `BIT` 4, `BVS` 2, `PHA` 3,
  `LDA` 4, `ORA` 2, `STA` 4), and costs nothing once it is on. The object loop's next slot
  (`wide_next`) clears the margin mark of every empty slot first, so a slot emptied by another
  object's handler is not taken as in a margin at its own turn. An interrupt's entry in the zone
  is the game's time (the core). `idle_loop` `$FEA4`-`$FEB9`.
  Left to the core (WIDESCREEN-EXTENSION.md, "Not covered"): a taken branch without a page cross
  polls the IRQ at its first cycle on the console; the core polls a charged branch as any
  instruction, so an IRQ raised on the branch's second cycle is taken after the branch instead of
  after the next instruction (the empty slot's `BEQ` at `$801E`, the skip's `BNE` at `$B58B`: the
  split one instruction early, 2 or 5 cycles, in 0 to 2 frames of 2000). And the NMI saves the PC
  it interrupted in `$E8`/`$E9` and the stack pointer in `$A7` (`$C106`, its task switch): an NMI
  taken on a game boundary inside a hook (after one of its charges) saves the zone's address and a
  stack 4 bytes deeper (a charge's call), for that frame only; a frame that ends inside a hook's `JMP` that
  stands for a store (`$8230`) shows that byte before its write. Both are gone the next frame.

**Not here, for this game.**

- **Edge spawns (A5, `margin_edge_spawns`)**: not listed. Every enemy comes from the maps' spawn
  lists (bank 13 `$B520`) or from another object (`$EF65`/`$EFB3`, at its own position). A scan of
  the whole PRG for reads of the camera (`LDA`/`ADC`/`SBC`/`LDX` of `$F9`, `$FA`, `$FB`, `$FC`) finds
  only the list, the sprite build, the scrolling and drawers, the menus' text (`$F925`, banks 6, 7
  and 9) and two objects that remove themselves off the screen (bank 13 `$B2C8`, bank 12 `$8B90`):
  no code makes an enemy at the screen's edge.
- **Bosses (D33)**: with `margin_freeze` on (off by default), margin entries of a locked arena stay
  asleep pictures until they come into the 4:3 view, which a locked camera never shows: they never
  join a fight. With it off they act as any margin enemy.

## 4. Options and aids

| Key | Bit | Default | What it does |
|---|---|---|---|
| `margin_enemies` | 0 | on | the map's enemies (and the town people) made, moving and drawn in the margins |
| `invincible` | 1 | off | the touch of enemies, their shots and the floors (hurting and deadly) knock Firebrand back, no life lost |
| `no_slowdown` | 2 | on | extra CPU time each frame (overclock 255): no lag frames |
| `smooth_scroll` | 3 | off | the camera reported to Zaxnes |
| `level_select` | 4 | off | Select in play: the next map (Left + Select: the previous one) |
| `margin_freeze` | 5 | off | enemies made in a margin asleep until they come into the 4:3 view |
| `margin_freeze_tint` | 6 | off | the asleep enemies in grey |
| `firebrand_attacks_4_3` | 7 | off | Firebrand's shots removed at the 4:3 edge, as the original's; no hit off the 4:3 screen |
| `margin_reserve` | 9 | on | margin spawns leave two slots free and wait when they cannot |
| `margin_freeze_slotless` | 10 | off | asleep enemies are pictures and take no slot |

## 5. Checks

The probe (`probes/`, accessors `tools/zaxnes-probe-accessors.patch`), the USA build:

- **Decoder**: the model (`probes/model.py`) against the nametables: map 9 934 of 960 tiles, the
  26 others column 0 (the next column) and none in the playfield; the town (map 1) every tile of
  the shown 32 columns. Pictures at margin 128: side maps and towns continuous; title, dialogs,
  menus and the status bar plain.
- **Changeable places (REVIEW point 3)**: map 17, the platform of ranks 0-7: before, drawn in the
  right margin; its bits set in `$0680` (as `$8BAC` does), gone from the right margin at once; the
  game's own redraw when it scrolls into the screen gives the same (the model matches the
  nametables with the bits set, 954 of 960, column 0 the rest).
- **Objects made (REVIEW point 2)**: the player swept across maps 4 and 6 at margin 0 and at 128,
  RNG pinned: every kind made as many times or more with the margins, with every option set; with
  `margin_freeze` the margin's entries are made asleep or as pictures and the game's own spawns
  happen where the original's do; with the reserve a margin spawn refused (map 6, kind `$48`) was
  made where the game makes it. Enemies removed at -192 (margin 128) instead of -64.
- **Second page**: at map 6 frame 520, two grey sprites (`$5401` = 1) of the asleep enemies in
  slots 4-7, their high byte 1.
- **Shots**: `firebrand_attacks_4_3` on: removed at dx 257; off: at 386 (margin 128).
- **A shot's hit in a margin** (staged, `probes/hit.ps1`): map 5 (the judge's state `m5hit.st`), a
  shootable kind `$17` held in place (its handler an `RTS`, `$03DC` = `$C0`), the camera held at
  `$70`, Firebrand shooting right: the enemy at screen x 258 or 277 (the right margin) is hit once
  with `firebrand_attacks_4_3` off (`663`), never with it on (`6E3`) nor in the original (margin 0);
  at screen x 224 it is hit in all three.
- **A block in a margin** (staged, `probes/brk.ps1`): map 8's breakable blocks (kind `$B0`, x
  `$580`), the claw shot (`$37` = 1, handler `$8B75`) fired at them by Firebrand held at their
  height, the camera held: with the block at screen x 336 (the right margin) it stays (`$0682` = 0),
  with it at 208 it breaks (`$0682` = 4), as in the original.
- **Invincible**: map 4, 1500 frames into enemies: life 3 kept through hurt states; without the
  option 3 to 1 and a death. A deadly floor (`$68` = `$F0` poked in play, map 4): with the option,
  state 5, life 3 kept, back to play; without, state 6, life 0, a life lost.
- **Distance across (`wide_dx`)**: the game's `$F117` and the hack's compared over 400,000 pairs of
  positions: the same result and carry for every distance within 255 pixels at margins 0 and 128,
  and for every pair at margin 0.
- **Charged instruction by instruction (lot WAG-CORE2, after the core took interrupts at the
  game's own boundaries).** The probe's per-frame RAM and picture hashes (`JOUT` in
  `probes/zz_new.rs`; the stack page left out, the hooks' calls write below the stack pointer),
  the pack against `PATCH=0` at margin 0, from power-on with the author's inputs (9000 frames,
  the door pokes at f3500, f5200, f6800): before, options `1` and `6E1` differed in the picture
  at f3777 and f5798 (4-5 pixels on row 192: the split IRQ late in the `JSR` of the sprite x's
  `$822B` site) and in RAM at f3808, f5943, f5944, f6877; now the picture is equal at every
  frame, and RAM at every frame but f5943 and f5944 (one event: the vblank falls in a sprite's
  `STA $0203,X`, f5943 ends inside its site's `JMP` before the store, the NMI then saves the zone's
  PC in `$E8`/`$E9` and a stack 4 bytes deeper in `$A7`; gone at f5945). Europe and Japan the
  same (4 and 5 frames, all of that kind; the picture equal at every frame). Every option off: RAM
  (the stack included) and picture equal at every frame, the three builds. A state made with
  `PATCH=0` (f4000) and loaded with the pack, 3000 frames (the judge's `k` input): RAM and picture
  equal at every frame with `0`, `1` and `6E1`.
  Lag (2000 frames from the map states, the `j` and `k` inputs of `probes/press.ps1`, phase 1),
  each pack run against its reference frame for frame (`PATCH=0` for `1` and `6E1`; options `02`,
  the invincibility, for `6E3`), and the frames where the status bar's split (`$C172`) runs on
  another dot than the original's:

  | Map, input | Lag (original) | `1` / `6E1` / `6E3`, margin 0 | `6E1` / `6E3`, margin 128 | Split dots off, margin 0 (before) | Margin 128 (before) |
  |---|---|---|---|---|---|
  | 4 j | 431 (`02`: 100) | one for one | one for one | 1 / 1 / 2 (15 / 15 / 32) | 1 / 2 (15 / 32) |
  | 4 k | 471 (44) | one for one | one for one | 1 / 1 / 0 (8 / 8 / 12) | 1 / 0 (236 / 12) |
  | 6 j | 409 (54) | one for one | one for one | 2 / 2 / 1 (4 / 4 / 17) | 2 / 1 (4 / 17) |
  | 6 k | 451 (28) | one for one | one for one | 0 / 0 / 0 (6 / 6 / 9) | 0 / 0 (231 / 9) |
  | 7 j | 106 (16) | one for one | one for one | 0 / 0 / 0 (9 / 9 / 10) | 0 / 0 (9 / 10) |
  | 7 k | 6 (6) | one for one | one for one | 0 / 0 / 0 (7 / 7 / 7) | 0 / 0 (7 / 7) |
  | 8 j | 386 (5) | one for one | one for one | 0 / 0 / 1 (6 / 6 / 12) | 0 / 1 (6 / 12) |
  | 8 k | 452 (50) | one for one | one for one | 0 / 0 / 2 (14 / 14 / 14) | 0 / 2 (14 / 216, its lag parted) |

  The split frames left are the core's branch poll (an IRQ raised in the empty slot's `BEQ` or the
  skip's `BNE`, taken after the branch instead of after the next instruction; section 3). At
  margin 0 RAM is equal at every frame of these runs but those where the NMI lands inside a hook
  (`$E8`/`$E9`/`$A7`, 0 to 3 frames of 2000). At margin 128 with `6E1` maps 4 and 6 (`k`) parted
  from f912 and f432 before this lot: an enemy of the original's (flags bit 2) drawn off the 4:3
  screen animates in the game's own draw, which the hack undid, and its held draw in a margin, as
  on the screen, does not animate it; its animation is now the game's draw's (`wide_slot`). With
  `81` (no freeze: the margin's enemies awake) margin 128: lag one for one on all 8, the split off
  in 0 or 1 frames but map 6 (30 and 25 frames: a game spawn in a slot a margin enemy used finds
  its handler byte `$0530` already set, the object's first turn 18 cycles short; open). With `1`
  (Firebrand's attacks 4:3 off: his shots hit the margin's enemies, as designed) map 7 `j` parts
  (109 lag frames against 106), the others one for one.
- **CPU time, before lot WAG-CORE2** (lag: the frames where the main loop's count `$9D` did not move, 2000 frames from
  the map states with the judge's inputs, right held 60 of every 90 frames, A, B twice, at its 8
  phases 1, 8, 16, 31, 46, 53, 61, 76, `probes/phases.ps1`): the original (options `02`, margin 0)
  against the pack (`6E3`, no_slowdown off) at margin 0 and at margin 128.

  | Map | Run | Phases 1, 8, 16, 31, 46, 53, 61, 76 | Sum |
  |---|---|---|---|
  | 4 | original | 100 61 32 21 57 105 38 36 | 450 |
  | 4 | pack, margin 0 | 100 61 32 21 57 105 38 36 | 450 |
  | 4 | pack, margin 128 | 100 61 32 21 57 105 38 36 | 450 |
  | 6 | original | 54 46 43 52 48 52 51 55 | 401 |
  | 6 | pack, margin 0 | 54 46 43 52 48 52 51 55 | 401 |
  | 6 | pack, margin 128 | 54 46 43 52 48 52 51 55 | 401 |
  | 7 | original | 16 25 19 16 19 22 14 22 | 153 |
  | 7 | pack, margin 0 | 16 25 19 16 19 22 14 22 | 153 |
  | 7 | pack, margin 128 | 16 25 19 16 19 22 14 22 | 153 |
  | 8 | original | 5 6 3 9 5 5 5 5 | 43 |
  | 8 | pack, margin 0 | 5 6 3 9 5 5 5 5 | 43 |
  | 8 | pack, margin 128 | 5 6 3 9 5 5 5 5 | 43 |

  With the judge's own input (right 150 of every 240 frames, shots, a hover, back left 60; its map
  states, `probes/phases.ps1 -Pattern k`): every run at margin 0 one for one (4 maps x 8 phases);
  at margin 128, 29 of 32 one for one, and the 3 others (map 4 phases 8, 46, 76) one for one until
  a kept enemy in the wide view stands in for the game's spawn (f610, f1347, f857: the original
  makes a new enemy at its spawn point, the pack keeps the one the player sees, REQUIREMENTS C3),
  where the runs part. The status bar's split (`$C172`) fell on the original's dot in 98 to 99 %
  of the frames, within 9 dots otherwise (an interrupt taken in a charge's piece, before lot
  WAG-CORE2's charges instruction by instruction, above).

  In all 64 runs the pack's lag frames are the original's one for one (the same frame numbers,
  `probes/o4o.py`). The game's own time was also compared at landmarks of every frame (the object
  loop's, the list's and the sprite build's slots, `PPUAT` in `probes/zz_new.rs`, `probes/padelta.py`):
  map 7 phase 1 at margin 128 over 900 frames and map 4 phase 8 over 470 hit the same PPU dot
  (the only differences a few dots for one landmark when an interrupt is taken in a charge).
  The probe's `CYCLOG` traces of each frame (`PPUALL`, `probes/qdiff.py`) found what an earlier
  build missed: the slot loop's branch across a page (22 cycles an empty slot), the touch's (22),
  the shots' margin test (`CPX` flags), the build's palette owners and the random numbers changed
  by held work, the handler byte left in a hidden slot, a nested hold's end. Before (cost
  counting with overclock lines): map 4 450 / 543 / 664, map 6 401 / 337 / 389, map 7
  153 / 153 / 168, map 8 43 / 46 / 41.

  Other option sets at margin 128 against the original (the pack with every option off, which is
  the original byte for byte; phases 1, 31, 61): `01` and `21` (no invincibility, no freeze or
  slotless: the margin's enemies take slots) one for one on maps 4 and 6; map 7 parts with `01`
  and `21` because `firebrand_attacks_4_3` is off there (Firebrand's shots hit the margin's
  enemies, as designed), one for one with `81`. A state made without the pack (map 9 at f3600,
  options `18`, margin 0, the judge's input): 424 lag frames in both, one for one, all RAM equal but the unused bytes below the stack
  pointer.
- **The lent slot**: map 4 at margin 128, 2000 frames: 11 frames end in the pictures' draw, the
  lent slot 19 holding a picture (kind `$21`, rank `$FF`) with the removal as its handler; a state
  taken at f192 and loaded with the pack goes on and puts the slot back. Loaded without it, the
  slot is empty after one frame, but the game does not go on: the state was taken with the CPU in
  the hack's code, which the original lacks (the states section only promises a state made at the
  game's wait; any late frame ends in the hack's code).
- **The pause**: map 7, Start at f781 with 9 sprites on the second page: they stay through the
  pause (`WV_BUILT` held at 1; the page was cleared 3 frames in before), the game's own sprites too.
- **Level select**: from map 3, Select 30 times: maps 4 to 29 then 0 (the overworld), each loaded
  and played; Left + Select back one. Ignored while hurt (state 5).
- **Smooth scrolling**: map 4, 600 frames walking: on the 538 moving frames the camera equals the
  playfield's scroll (483) or the same modulo 256 (55, the one-nametable ring). Down, map 9 swept
  vertically: the report written in a frame equals the next picture's playfield y (modulo 240) on
  all 7 moving frames (`probes/smoothy.py`).
- **Parity (A11)**: every option off, nothing pinned, against `PATCH=0`: 6000 frames from power-on
  (title, intro, castle, town) at margin 0 and at margin 128, and 6000 from a state of map 9
  (walking, jumps, shots): all RAM byte for byte, the stack, `$E4`-`$E8` and `$A8` included, and the
  nametables, at every frame compared. (An earlier build's boot pushed for its debt, which left
  `$01FC`/`$01FD` different for the first 5 frames; the boot now writes its debt with no push.)
  With an aid on (smooth scrolling, the level select) the hooks' calls write below the stack
  pointer, so the unused bytes there (`$01FC`/`$01FD`) differ; all the rest is equal. The same from power-on for the European and Japanese builds.
  (The game stirs its random numbers with the interrupted PC `$E8`: a first core with an NMI hook
  moved them; the core is now the reset alone.)
- **States**: states made without the pack load with it (all the runs above); a state made with
  asleep enemies loads without the pack and plays on.
- **Builds**: Europe and Japan run from power-on into map 9 at margin 128, every part found, the
  level select into maps 10 and 11.

- **The owner's movie mv1 (2026-12-31, map 1, margin 128, options `525`)**, replayed with
  `zax-harness render --movie` (the pack from `ZAXNES_PACKS_DIR`): at the notes' frame 211 the
  two town people of the left margin (slots 14 and 17, kind `$0A`, x `$01A8` and `$0198`, camera
  `$01C0`) drew as a garbled blob and a "staff": they need slot 1, which no draw of the game's took
  (`$0128`-`$012B` = `14 00 16 00`); they now draw as people, slot 1 given its bank (`14 15 16
  00`), as the same people look when they walk on the 4:3 screen (frame 2). Frame 511 the same (a
  person at the left edge). The white band near the right edge of the notes (world x `$02E0`) is
  the town's own map: the original draws it on the 4:3 screen at frame 511 (screen x 144-159).
- **Side maps (the sprite banks)**: from power-on to map 4 (A through the dialogs, the level
  select, right), options `F5`/`F1`, margin 128: against the previous pack, RAM equal at every frame
  but `$012B`/`$F1` (slot 3 now given, 333 to 339 frames) and unused bytes below the stack; the
  right margin's enemy (map 4, frame 7692 USA, 9649 Japan) drew garbled, now whole. The pause's
  cursor (slot 0, bank 0) unchanged with a margin enemy shown. The Europe and Japan builds the same.
- **Margin 0 after this fix**: the movie at margin 0 (its header's margin set to 0) and the
  power-on runs above at margin 0 (options `0` and `F1`, USA, Europe, Japan): RAM equal to the
  previous pack at every frame (but, Europe and Japan, 1 or 2 frames of a byte below the stack
  pointer where an interrupt fell in the zone's code, whose addresses moved). (The harness's
  power-on runs of the pack, the previous one too, with every option off, part from its
  `--no-builtin-patches` run at frame 15, `$E8` 2 or 4 bytes apart: the NMI one instruction
  apart; not studied in this lot.)

- **The owner's movie mv2 (2026-12-31, map 3, the castle's graveyard, margin 128, options
  `525`; note at frame 145: the line between the ground and the black under it moves frame by
  frame)**, replayed with `zax-harness render --movie`, the wide picture (`-2d.png`, what the app
  composes) of frames 1-188 with the core before and after (Zaxnes `fix/gq2m2-core`, the pack
  unchanged): the status bar's split is on line 192 (`$2006` = `$2B00` at the end of line 191,
  dots 258-264, every frame); before, the right margin's ground ended on line 189 to 196 as the
  camera's height had it (8 different lines in 139 frames, over the box's top frame in 72 frames),
  while the 4:3 picture's ends on 191 in every frame; after, the margins end on 191 in every frame
  (but where the map's own last line is black there, as in the centre), the status bar's lines
  192-197 have empty margins in every frame, and column 0 (the masked column the decoder draws)
  shows no map past the split. The pictures differ from before only on lines 190-196 of the right
  margin and column 0, and at the top (lines 0-7) where the screen's top row is the map's: the
  margins now start on line 0 with the centre (in frames where the PPU shows another row there,
  the game's own top line hidden by a TV, the margins stay empty as before). Maps 3 to 8 and the
  castle (map 2, top-down, no split) through the level select, 24 pictures: the same, the castle
  unchanged. Margin 0 (the movie's header margin set to 0): the CPU RAM trace equal at every frame
  to the core before, and the picture equal; at margin 128 the RAM trace equal too (the decoder
  draws, it changes no emulation). The three packs rebuilt from `src/wide.s`: byte for byte the
  same as `packs/` (`2C149F78`, `92B8073D`, `5B9B2E3A`).

**Not checked**: a shot's hit and a block's break in a margin in unstaged play (the game's camera
keeps Firebrand near the screen's middle and his shots' range is short, so neither happens without
the staging above); the owner's movies (none for the game); the Japanese build beyond its first
maps.

### A. `src/wide.s`

```asm
; Gargoyle's Quest II (USA) widescreen hack: the code the patched places call.
;
; Assembled for $2000: the zone fantome, which Zaxnes shows to instruction fetches only from
; power-on, the extension unlocked; the game's data reads there still reach the PPU, so the code
; reads no data of its own (immediates and the extension's RAM). Its registers and RAM are at
; $3000-$3FFF. Talks to the Zaxnes widescreen extension (rust/docs/WIDESCREEN-EXTENSION.md).
;
; The margins are the decoder's (rust/crates/zax-nes/src/wide_decode/gargoylesquest2.rs): the
; map's screens, from the game's own layouts.
;
; The game runs tasks; the NMI ($C000) readies the one that waits for the frame and its frame
; count is the hack's per-frame call (the core). The enemies' hooks are the component
; margin_enemies (applied only with that option on): their code reads the other widescreen
; options' bits. Each aid is a component of its own.

EXT             = $3000
WIDE_HOST       = EXT + $002    ; R: the margin the host offers
WIDE_REQ        = EXT + $003    ; W: margin asked for
WIDE_OVERCLOCK  = EXT + $006    ; W: extra CPU time each frame, in scanlines
WIDE_LAYOUT     = EXT + $007    ; bit 2: the second sprite page, bit 6: the zone's code held
WIDE_CHARGE     = EXT + $01E    ; W: in the hold, the machine runs that many CPU cycles now
WIDE_HOLD       = EXT + $01F    ; W: bit 0, the hold kept through the game's code
WIDE_DEBT       = EXT + $020    ; W: in the hold, cycles the machine stays held once the zone is left
WIDE_WRITE      = EXT + $023    ; W: in the hold, write cycles of a game instruction that ends there
WIDE_GO         = EXT + $024    ; W: in the hold, cycles of a game instruction that goes on (bit 7: writes)
WIDE_OPTIONS    = EXT + $00A    ; R: the options' bits 0-7
WIDE_OPTIONS_HI = EXT + $01D    ; R: the options' bits 8-15
PAGE2           = EXT + $300    ; the second sprite page (64 sprites, OAM format)
PAGE2_HI        = EXT + $400    ; its sprites' high bytes of x at +4n, flags at +4n+1 (bit 0: grey)
REPORT          = EXT + $7F0    ; the camera report of the smooth scrolling

OPT_ENEMIES     = $01           ; bit 0: margin_enemies
OPT_FREEZE      = $20           ; bit 5: margin_freeze
OPT_TINT        = $40           ; bit 6: margin_freeze_tint
OPT_ATTACKS     = $80           ; bit 7: firebrand_attacks_4_3
OPT_RESERVE     = $02           ; bit 9 (high byte): margin_reserve
OPT_SLOTLESS    = $04           ; bit 10 (high byte): margin_freeze_slotless

.ifndef MAX_MARGIN
MAX_MARGIN      = 248           ; the decoder fills any margin the host offers
.endif
.ifndef OM_MAX
OM_MAX          = 248           ; the objects' x are 16-bit, their tests made 16-bit
.endif
; The CPU time. The zone's code runs held ($5007 bit 6): the machine (the PPU, the APU) stands
; still while the CPU runs it, from its first instruction to the game's code again. A hook site's
; own JMP (or a JSR in place of the game's JSR) runs in the game's time and stands for the first
; cycles of the first instruction it replaces, never shorter than it; each path gives back the
; game's instructions it replaces one by one, with their read and write cycles (c0-c6, w2,
; cw21-cw41, cw32, cjsr below: $501E, $5023, $5024), so that an interrupt or a DMC fetch lands on
; the game's own instruction boundary and cycle (WIDESCREEN-EXTENSION.md, lot WAG-CORE2). Where it
; can, the hook runs the game's own code instead, in the game's time. The game's own work
; for what the original game does not have (an enemy the game would have removed or not made yet,
; a picture, a margin's spawn) runs with the hold kept through the game's code ($501F), and the
; game's work the hack stands in for is paid as the game's own path would take it, computed from
; the same tests (the list's entries, the free slot's search) or run as the game's (the sprite
; build of an object off the 4:3 screen: the game's own draw of it run first, its effects undone).
; No overclock is asked for with no_slowdown off: the game lags as the original, frame for frame.
RESERVE_FREE    = 2             ; enemy slots a margin's spawn leaves free for the game's own

; Hack RAM ($3200-$32FF, $3500-$37EF: $3300-$34FF is the second sprite page).
WV_OM           = EXT + $200    ; the enemies' margin of this frame (0: the original)
WV_OMS          = EXT + $201    ; the margin of Firebrand's shots (0 with attacks 4:3)
WV_M            = EXT + $202    ; scratch: the margin of the object being drawn
WV_DXL          = EXT + $203    ; the object being drawn: its x less the camera's
WV_DXH          = EXT + $204
WV_DOBJ         = EXT + $205    ; its slot ($FF: none)
WV_P2           = EXT + $206    ; the second page's next sprite (x 4)
WV_P2OLD        = EXT + $207    ; the sprites of the second page last built
WV_BUILT        = EXT + $208    ; frames since the last sprite build
INIT_MARK       = $A8          ; (a state of an older pack makes them again)
WV_INIT         = EXT + $209    ; INIT_MARK once the second page is cleared and the tables made
WV_T0           = EXT + $20A    ; scratch
WV_T1           = EXT + $20B
WV_T2           = EXT + $20C
WV_Y            = EXT + $20D    ; the list entry: its offset (x fine), its rank
WV_RANK         = EXT + $20E
WV_FLAGS        = EXT + $20F    ; bit 0 O, 1 Op, 2 W, 3 Wp, 4 y new
WV_SEL          = EXT + $210    ; Select held last frame (level select)
WV_PICT         = EXT + $211    ; a picture is being drawn
WV_NPIC         = EXT + $212    ; the pictures listed this frame
WV_SAVE         = EXT + $230    ; the lent slot's bytes (14)
WV_LEND         = EXT + $222    ; the slot lent to the pictures, the picture drawn
WV_PIDX         = EXT + $223
WV_DGREY        = EXT + $224    ; the object being drawn is asleep (1) or awake (0)
WV_BITS         = EXT + $248    ; a byte's bits 0-7 (8): the zone has no data of its own
WV_DEXTRA       = EXT + $22A    ; the object being drawn is in a margin
WV_PAUSED       = EXT + $252    ; the game's pause runs ($E00E)
WV_HELD         = EXT + $254    ; the object loop's slot runs held (an enemy the game has not)
WV_MODE         = EXT + $255    ; 1: the sprite build runs as the game's own (no margins)
WV_SX           = EXT + $25A
WV_OSLOT        = EXT + $25B    ; the game's free slot ($FF none)
WV_GONE         = EXT + $5A0    ; per slot: an object the original game has not (removed or not made)
WV_TYP          = EXT + $5C0    ; per slot: its kind before a held handler (an object it makes)
WV_OSAVE        = EXT + $5E0    ; an object's bytes and the game's temporaries kept (18)
WV_HID          = EXT + $600    ; per slot: an object the original game has not, hidden (below)
WV_SIGX         = EXT + $614    ; per slot: the hidden slot's x, flags and rank (the game's left)
WV_SIGF         = EXT + $628
WV_SIGR         = EXT + $63C
WV_STAND        = EXT + $25F    ; a kept enemy standing in for the game's spawn ($FF none)
WV_SHID         = EXT + $260    ; the spawn's slot: hidden, kept before the spawn
WV_SGONE        = EXT + $261
WV_CH           = EXT + $262    ; copy_slot's scratch
WV_CM           = EXT + $263
WV_CN           = EXT + $264
WV_LPREV        = EXT + $265    ; the zone's mode before the NMI's write
WV_FX           = EXT + $266    ; the game's spawn's slot
WV_RJ           = EXT + $267    ; the sprite build's slot site: where the game goes on (2)
WV_Y6           = EXT + $269    ; the entry's y fine (the game's $06 once its test reads it)
WV_AN           = EXT + $26A    ; an object's animation after the game's own draw (3)
SLOT_ARRAYS     = 30            ; the game's per-slot tables: $0300 + 20 n, n 0-29 ($0300-$0557)
WV_KST          = EXT + $800    ; the slots kept, in the game's layout (600 bytes): a hidden
                                ; object's own bytes, or an unhidden one's slot as the game left it
WV_SNAP         = EXT + $B00    ; a slot as the original game has it, kept for a moment (600)
K_RANK          = WV_KST + $104 ; (the kept object's rank, x, x page in WV_KST)
K_X             = WV_KST + $28
K_XP            = WV_KST + $3C
WV_HDRAW        = EXT + $25C    ; a held draw runs: all its sprites on the second page
WV_DSAVE        = EXT + $650    ; the game's palette owners ($0128-$012B), $18 and $0610 kept (6)
WV_MRG          = EXT + $664    ; per slot: in the collisions by the hack's draw alone (in a margin)
WV_MADEM        = EXT + $678    ; per slot: made by a margin's spawn (never by the original game)
WV_RNG          = EXT + $25D    ; the game's random numbers ($E6, $E7) kept around a held slot (2)
; The sprite banks a held draw took (the game's $81CD: the first object of the build that needs a
; bank in one of the four sprite slots $0128-$012B takes it, later ones needing another bank are
; not drawn). A held draw's taking is put back at once (the original game's draws after it go on as
; without it) and noted; the build's end (claim_resolve) gives it the slot when no draw of the game
; took it, else keeps its sprites only when the bank is the same.
WV_CLN          = EXT + $6A0    ; the takings noted this frame
WV_CLP0         = EXT + $6A1    ; the second page's next sprite before the held draw
WV_CSAVE        = EXT + $6A4    ; $0128-$012B before the held draw (4)
CLAIM_MAX       = 32
WV_CLS          = EXT + $700    ; per taking: the slot (0-3), the bank, the second page's sprites
WV_CLB          = EXT + $720    ; from WV_CLA to WV_CLE (x 4)
WV_CLA          = EXT + $740
WV_CLE          = EXT + $760
OBJ_TABLES      = $0300
RANDOM          = $E6           ; the game's random numbers ($C405), 16 bits
WV_MASK         = EXT + $220    ; scratch: a rank's bit and byte
WV_BYTE         = EXT + $221
WV_SLEEP        = EXT + $500    ; per slot: its list rank + 1 while asleep, 0 awake (20)
WV_PEND         = EXT + $520    ; per rank: waiting for a slot (32 bytes, a bit each)
WV_PIC          = EXT + $540    ; per rank: a picture, asleep without a slot (32 bytes)
WV_PICX         = EXT + $560    ; the pictures of this frame (8): x, x high, y, y page,
WV_PICXH        = EXT + $568    ; flags, kind, action
WV_PICY         = EXT + $570
WV_PICYH        = EXT + $578
WV_PICF         = EXT + $580
WV_PICK         = EXT + $588
WV_PICA         = EXT + $590
PIC_MAX         = 8

; The game.
FRAME_COUNT     = $92           ; the NMI's frame counter
.ifdef JAPAN
RESET_GO        = $FE02         ; the reset after its SEI and CLD
.else
RESET_GO        = $FDD2         ; the reset after its SEI and CLD
.endif
MAP             = $40           ; the map (0-2 top-down, 3 and up side views)
CAM_X           = $FC           ; the camera across: pixels, screens of 256
CAM_X_PAGE      = $F9
CAM_Y           = $FA           ; the camera down: pixels 0-239, screens of 240
CAM_Y_PAGE      = $FB
PREV_X          = $AA           ; the last frame's camera ($E438; $FE screens at a room's start)
PREV_X_PAGE     = $AB
PREV_Y          = $AC
PREV_Y_PAGE     = $AD
OBJ_TYPE        = $0300
OBJ_X           = $0328
OBJ_X_PAGE      = $033C
OBJ_Y           = $0364
OBJ_Y_PAGE      = $0378
OBJ_RANK        = $0404         ; the list entry a slot was made from ($FF none)
OBJ_FLAGS       = $04CC         ; bit 7: on the screen (collisions), bit 4: world position
OBJ_ACTION      = $04F4
OBJ_ANIM        = $0508
OBJ_FRAME       = $04E0
OBJ_BLINK       = $0544
OBJ_HANDLER     = $0530         ; its handler (high byte; bit 7: set)
OBJ_HANDLER_LO  = $051C
OBJ_0418        = $0418
KILLED          = $0100         ; per rank: killed for good (the game's bits, $B5E7)
SPR_SLOT        = $9E           ; the sprite build's slot
LIST_ROW        = $10           ; the list's row (word), its y page $07, its first rank $02
.ifdef JAPAN                    ; Red Arremer II (Japan): the fixed bank's routines moved
FREE_SLOT       = $F933         ; an enemy slot free (X, carry clear)
REMOVE          = $FAA4         ; removes slot X
HIT_TEST        = $F88A         ; a shot's hit on enemy X (carry clear: hit, Y the shot)
TOUCH_TEST      = $F7EE         ; Firebrand's touch of enemy X (carry clear: touched)
.else
TOUCH_TEST      = $F3DC         ; Firebrand's touch of enemy X (carry clear: touched)
HIT_TEST        = $F478         ; a shot's hit on enemy X (carry clear: hit, Y the shot)
FREE_SLOT       = $F521         ; an enemy slot free (X, carry clear)
REMOVE          = $F692         ; removes slot X
.endif
LIST_SPAWN      = $B5DA         ; bank 13: makes the entry (Y its kind) in slot X
LIST_SKIP       = $B5D1         ; bank 13: the next entry (Y at the x fine byte)
LIST_NEXT       = $B5D3         ; bank 13: the next entry (Y at the kind byte)
LIST_STOP       = $B5D6         ; bank 13: the row ends (no slot)
KIND_FLAGS      = $BDF4         ; bank 13: by kind, the object's flags, type, action
KIND_TYPE       = $BE44
KIND_ACTION     = $BEE4
.ifdef JAPAN                    ; bank 10 four bytes earlier, the play loop 16 bytes later
VIS_ON          = $807B
VIS_REMOVE      = $80A9
VIS_TEST        = $8061
DRAW_OBJECT     = $804E
SPR_START_RET   = $8013
SLOT_A          = $8019
SLOT_B          = $802F
SPRX_RET        = $822F
SPR_END_RET     = $8041
NEXT_MAP        = $E4AD
PLAY_DOOR       = $E3BE
LEVEL_RET       = $E39C
FRAME_WAIT      = $FF48
PAUSE           = $E01E
.else
VIS_ON          = $807F         ; bank 10: the y test, the x on the screen
VIS_REMOVE      = $80AD         ; bank 10: removed (past the band)
VIS_TEST        = $8065         ; bank 10: the x test after its first LDA $0328,X
DRAW_OBJECT     = $8052         ; bank 10: an object's sprites
SPR_START_RET   = $8015         ; bank 10: the sprite build's BCS after its LDA $9D / LSR
SLOT_A          = $801B         ; bank 10: the build's slot sites (LDA / BEQ / JSR $8052)
SLOT_B          = $8031
SPRX_RET        = $8233         ; bank 10: a sprite's x tests, after its STA $0203,X
SPR_END_RET     = $8045         ; bank 10: the build's end, after its LDA $40 / CMP #$03
NEXT_MAP        = $E49D         ; the game's dead debug code: the next map, from its start
PLAY_DOOR       = $E3AE         ; the play loop: a door's path ($B1 counting)
LEVEL_RET       = $E38C         ; the play loop after its LDA $B1 / BNE
FRAME_WAIT      = $FF18         ; the task waits for the next frame
PAUSE           = $E00E         ; the play loop's pause (Start in a side map)
.endif
NMI_RET         = $C0EC         ; the NMI after its INC $92 / LDX #$FF
CLOCK_RET       = $C0EF         ; the NMI after its STX $90 / INX
LIST_GO         = $B524         ; bank 13: the list after its LDX $40 / CPX #$03
LIST_TEST       = $B58D         ; bank 13: an entry's tests across the 4:3 view, from its LDA $04
LOOP_RET        = $87E7         ; bank 12: the object loop's BEQ after its LDY $0300,X
NEXT_RET        = $8813         ; bank 12: the object loop's BNE after its LDX $A6 / CPX #$14
BRK_RET         = $8B96         ; bank 12: the block breaker's CMP after its x on the screen
PAD_HELD        = $16           ; A $80, B $40, Select $20, Start $10, U 8, D 4, L 2, R 1
PAD_SELECT      = $20
PAD_LEFT        = $02
PLAYER_STATE    = $30           ; 0-3 playing, 4 and up hurt, dying, cut scenes
DOOR            = $EB
DOOR_WAIT       = $B1
DYING           = $69

; A debt (n cycles, 1-255; A and the flags kept): only for the hack's own instructions that ran
; before the hold was set (a state made without the pack). A charge or a debt made while the hold
; is kept through the game's code ($501F) is ignored by the core: that time is not the game's. The
; charges are the routines c0-cjsr (end of the zone's code), one per game instruction.
.macro DEBT n
    PHP
    PHA
    LDA      #n
    STA      WIDE_DEBT
    PLA
    PLP
.endmacro
; The hold kept through the game's code (A and the flags kept), and its end: kept on inside a held
; slot of the object loop (WV_HELD), whose own end clears it.
.macro HOLD_ON
    JSR      hold_on
.endmacro
.macro HOLD_OFF
    JSR      hold_off
.endmacro
.segment "CODE"
.org $2000

; ---------------------------------------------------------------------------------------------
; The core: the reset only (the vector at $FFFC points here instead of $FDD0): the zone's code held
; from the reset (every aid's hook then gives back the game's cycles it replaces), the game's SEI
; and CLD, the margin asked for once (the decoder fills any the host offers), then the game's
; reset. The LDA / STA before the hold 6 cycles, the game's SEI and CLD 4: a debt of 2, the reset
; going on on the game's own cycle. Nothing else of the hack runs while every option is off: each
; per-frame hook is in its option's component.
wide_boot:
    LDA      #$40
    STA      WIDE_LAYOUT
    SEI
    CLD
    LDA      #2                     ; (no push: the stack as the game's)
    STA      WIDE_DEBT
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    JMP      RESET_GO

; The frame's settings (the component margin_enemies): the NMI's frame count ($C0E8, a JMP in
; place of INC $92 / LDX #$FF), reached by both of its paths. The margin asked for, the enemies'
; margin of the frame, the zone's hold and the second sprite page, then the game's two
; instructions (X = $FF, the LDX's flags), each charged (the JMP the INC's reads).
wide_nmi:
    LDA      WIDE_LAYOUT            ; (held already, but in a state made without the pack)
    STA      WV_LPREV
    LDA      #$44                   ; the zone's code held (from its next instruction), the
    STA      WIDE_LAYOUT            ; second sprite page
    LDA      #MAX_MARGIN
    STA      WIDE_REQ
    LDA      WV_INIT
    CMP      #INIT_MARK
    BEQ      @ready
    LDA      WV_LPREV               ; the four before ran in the game's time without the hold
    AND      #$40
    BNE      :+
    DEBT     14
:   JSR      page2_clear_all
    LDA      #INIT_MARK
    STA      WV_INIT
@ready:
    LDA      #$00
    STA      WV_OMS
    LDA      WIDE_OPTIONS
    AND      #OPT_ENEMIES
    BEQ      @om
    LDA      WIDE_HOST
    CMP      #OM_MAX
    BCC      @om
    LDA      #OM_MAX
@om:
    STA      WV_OM
    BEQ      @shots
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BNE      @shots
    LDA      WV_OM
    STA      WV_OMS
@shots:
    LDA      #$00                   ; no overclock (no_slowdown's, after this, asks for it)
    STA      WIDE_OVERCLOCK
    LDA      WV_PAUSED              ; the pause: the second page kept
    BNE      @game
    ; the second page cleared when no sprite build ran for 4 frames (a menu, a change of map)
    INC      WV_BUILT
    LDA      WV_BUILT
    CMP      #$04
    BNE      @game
    LDA      #$00
    STA      WV_P2
    JSR      page2_clear
    JSR      forget_all             ; (a map's change: the objects gone)
@game:
    INC      FRAME_COUNT
    JSR      w2                     ; INC $92: its writes
    LDX      #$FF
    JSR      c2                     ; LDX #$FF
    JMP      NMI_RET

; The second page's sprites from WV_P2 to the last build's count put below the screen.
page2_clear:
    LDX      WV_P2
@loop:
    CPX      WV_P2OLD
    BCS      @done
    LDA      #$F8
    STA      PAGE2,X
    LDA      #$00
    STA      PAGE2_HI,X
    STA      PAGE2_HI + 1,X
    INX
    INX
    INX
    INX
    BNE      @loop
@done:
    LDA      WV_P2
    STA      WV_P2OLD
    RTS

page2_clear_all:
    LDA      #$00
    STA      WV_P2
    LDA      #$FC
    STA      WV_P2OLD
    JSR      page2_clear
    LDA      #$F8                   ; the last one (the loop stops below $FC)
    STA      PAGE2 + $FC
    LDA      #$00
    STA      PAGE2_HI + $FC
    STA      PAGE2_HI + $FD
    LDX      #$13
@sleep:
    STA      WV_SLEEP,X
    DEX
    BPL      @sleep
    LDX      #$07                   ; the bits of a byte
    LDA      #$80
@bits:
    STA      WV_BITS,X
    LSR      A
    DEX
    BPL      @bits
    LDX      #$13
    LDA      #$00
@gone:
    STA      WV_GONE,X
    STA      WV_HID,X
    STA      WV_MRG,X
    STA      WV_MADEM,X
    DEX
    BPL      @gone
    STA      WV_PAUSED
    STA      WV_HELD
    STA      WV_MODE
    RTS

; ---------------------------------------------------------------------------------------------
; No slowdown (the component no_slowdown): the NMI's STX $90 / INX ($C0EC), after the core's
; settings: nearly a frame more of CPU time (overclock 255), then the game's two instructions.
; The zone's hold set when it is off (a state made without the pack: wide_boot never ran), at the
; head of each hook: its own instructions up to the STA ran in the game's time (the JSR 6, PHP 3,
; BIT 4, BVS 2, PHA 3, LDA 4, ORA 2, STA 4: 28), given back as a debt; the rest held. Held already,
; it costs nothing. A, X, Y and the flags kept.
zone_on:
    PHP
    BIT      WIDE_LAYOUT
    BVS      @on
    PHA
    LDA      WIDE_LAYOUT
    ORA      #$40
    STA      WIDE_LAYOUT
    DEBT     28
    PLA
@on:
    PLP
    RTS

wide_clock:                         ; (a JMP in place of STX $90 / INX)
    JSR      zone_on
    LDA      #$FF                   ; (A as before: the game's next LDY / LDA load theirs)
    STA      WIDE_OVERCLOCK
    STX      $90
    JSR      c0                     ; STX $90 (the site's JMP its cycles)
    INX
    JSR      c2                     ; INX
    JMP      CLOCK_RET

; ---------------------------------------------------------------------------------------------
; Smooth scrolling (the component smooth_scroll): the play loop's wait for the next frame
; ($E479, in place of JSR $FF18), the frame's logic done and its camera final (the NMI copies it
; for the next picture, $C014). Across $F9:$FC; down $FB screens of 240 plus $FA; in a side map
; the playfield ends at line 192 (the status bar below it, its own scroll).
wide_smooth:
    JSR      zone_on
    JSR      c0                     ; the game's JSR $FF18 (the site's JSR)
    LDA      CAM_X
    STA      REPORT + 1
    LDA      CAM_X_PAGE
    STA      REPORT + 2
    ; y = $FB x 240 + $FA = $FB x 256 - $FB x 16 + $FA
    LDA      CAM_Y_PAGE
    ASL      A
    ASL      A
    ASL      A
    ASL      A
    STA      WV_T0
    LDA      CAM_Y_PAGE
    LSR      A
    LSR      A
    LSR      A
    LSR      A
    STA      WV_T1
    LDA      #$00
    SEC
    SBC      WV_T0
    STA      WV_T0
    LDA      CAM_Y_PAGE
    SBC      WV_T1
    STA      WV_T1
    LDA      WV_T0
    CLC
    ADC      CAM_Y
    STA      REPORT + 4
    LDA      WV_T1
    ADC      #$00
    STA      REPORT + 5
    LDA      #192
    STA      REPORT + 7
    LDA      MAP
    CMP      #$03
    LDA      #$05                   ; x and y
    BCC      @report
    LDA      #$15                   ; x, y and the playfield's bottom
@report:
    STA      REPORT
    JMP      FRAME_WAIT

; ---------------------------------------------------------------------------------------------
; Level select (the component level_select): the play loop's test of a door's wait ($E388, a JMP
; in place of LDA $B1 / BNE $E3AE). Select pressed (edge-detected from the held buttons) while the
; player plays (no door, no dying; in a side map Firebrand's state below 4, as the pause allows;
; on a top-down map standing on the grid, as the talk allows) runs the game's own dead debug code
; at $E49D: the next map from its start (Left held: the previous one). Otherwise the game's
; two instructions.
wide_level:
    JSR      zone_on
    LDA      PAD_HELD
    AND      #PAD_SELECT
    STA      WV_T0                  ; held now
    LDA      WV_SEL
    EOR      #$FF
    AND      WV_T0                  ; held now, not last frame
    STA      WV_T1
    LDA      WV_T0
    STA      WV_SEL
    LDA      WV_T1
    BEQ      @play
    LDA      DOOR
    ORA      DOOR_WAIT
    ORA      DYING
    BNE      @play
    LDA      MAP
    CMP      #$03
    BCC      @grid
    LDA      PLAYER_STATE
    CMP      #$04
    BCS      @play
    BCC      @go
@grid:
    LDA      OBJ_X
    AND      #$0F
    CMP      #$08
    BNE      @play
    LDA      OBJ_Y
    AND      #$0F
    CMP      #$08
    BNE      @play
@go:
    LDA      PAD_HELD
    AND      #PAD_LEFT
    BEQ      @next
    LDA      MAP                    ; back two, the debug code's INC giving the one before
    SEC
    SBC      #$02
    BCS      @prev
    ADC      #$1E
@prev:
    STA      MAP
@next:
    JMP      NEXT_MAP               ; (the debug code ends at $E430)
@play:
    JSR      c0                     ; LDA $B1 (the site's JMP its cycles)
    LDA      DOOR_WAIT
    BEQ      @done
    JSR      c3                     ; BNE taken
    JMP      PLAY_DOOR
@done:
    JSR      c2                     ; BNE not taken (A 0, Z set: the game's LDA $EB next)
    JMP      LEVEL_RET

wide_end_aids:


; ---------------------------------------------------------------------------------------------
; Enemies in the margins (the component margin_enemies).
;
; The game makes a map's enemies from its spawn list (bank 13 $B520): an entry is made when it
; comes into the 256 x 240 view (in it now, not in last frame's). Each object keeps a 16-bit
; world position; the sprite build (bank 10 $8052) marks it on the screen (bit 7 of $04CC: drawn,
; it collides) or off it, removes an enemy 64 pixels past the screen and Firebrand's shots (slots
; 1-3) as soon as they leave it. The collisions take 16-bit distances, but for two tests ($F117,
; $F2F8) made 16-bit here, with the block breaker's screen x (bank 12 $8B90). With Firebrand's
; attacks 4:3 an enemy off the 4:3 screen is not hit (bank 12 $882A), as the game's.
;
; The hack widens the list's view, the screen of the sprite build and its removal band by the
; enemies' margin OM; the sprites in a margin go to the second sprite page with their high byte
; of x. An entry made in a margin sleeps (margin_freeze): its handler is not run, it is out of
; the collisions (bit 7 kept clear), drawn grey (margin_freeze_tint), until the game's own test
; would make it (it comes into the 4:3 view). With margin_freeze_slotless it takes no slot: a
; picture drawn in a lent slot, made by the game's own spawn when it comes into the 4:3 view.
; With margin_reserve a margin's spawn leaves two enemy slots free and waits when it cannot;
; and the game's own spawn takes an asleep enemy's slot when no other is free.

; A rank's bit: WV_BYTE its byte (0-31), WV_MASK its bit (A = the rank, the bit from WV_BITS).
; Keeps X and Y.
rank_bit:
    STX      WV_T2
    PHA
    LSR      A
    LSR      A
    LSR      A
    STA      WV_BYTE
    PLA
    AND      #$07
    TAX
    LDA      WV_BITS,X
    STA      WV_MASK
    LDX      WV_T2
    RTS

; WV_PEND / WV_PIC of the rank WV_RANK: set (A = the table's offset, 0 pending, $20 picture),
; cleared, or tested (Z clear when set). Keep X.
bit_offset:
    LDA      WV_RANK
    JSR      rank_bit
    RTS

pend_set:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PEND,X
    ORA      WV_MASK
    STA      WV_PEND,X
    PLA
    TAX
    RTS

pend_clear:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_MASK
    EOR      #$FF
    AND      WV_PEND,X
    STA      WV_PEND,X
    LDA      WV_MASK
    EOR      #$FF
    AND      WV_PIC,X
    STA      WV_PIC,X
    PLA
    TAX
    RTS

pic_set:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PIC,X
    ORA      WV_MASK
    STA      WV_PIC,X
    PLA
    TAX
    RTS

pend_test:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PEND,X
    AND      WV_MASK
    STA      WV_T2
    PLA
    TAX
    LDA      WV_T2
    RTS

pic_test:
    JSR      bit_offset
    TXA
    PHA
    LDX      WV_BYTE
    LDA      WV_PIC,X
    AND      WV_MASK
    STA      WV_T2
    PLA
    TAX
    LDA      WV_T2
    RTS

; Whether the rank WV_RANK is killed for good (the game's bit, $B5E7) or held by a slot (the
; game's own test of its spawn, $B5F9): Z clear when it is. Keeps nothing.
rank_taken:
    LDA      WV_RANK
    JSR      rank_bit
    LDX      WV_BYTE
    LDA      KILLED,X
    AND      WV_MASK
    BNE      @done
    LDX      #$13
@slot:
    LDA      WV_HID,X               ; a hidden object: its rank kept
    BEQ      :+
    LDA      K_RANK,X
    CMP      WV_RANK
    BEQ      @held
:   LDA      OBJ_TYPE,X
    BEQ      @next
    LDA      OBJ_RANK,X
    CMP      WV_RANK
    BEQ      @held
@next:
    DEX
    CPX      #$03
    BNE      @slot
    LDA      #$00
    RTS
@held:
    LDA      #$01
@done:
    RTS

; The list's start each frame (bank 13 $B520, a JMP in place of LDX $40 / CPX #$03): the pictures
; of the frame listed again; at a room's start (the last camera $FE, $D967) the waiting entries and
; the pictures forgotten. Then the game's two instructions and their flags.
wide_list_start:
    JSR      zone_on
    JSR      c0                     ; LDX $40 (the site's JMP its cycles)
    LDA      #$00
    STA      WV_HELD
    STA      WV_NPIC
    LDA      PREV_X_PAGE
    CMP      #$FE
    BNE      @game
    LDX      #$5F                   ; the asleep slots, the waiting entries, the pictures
    LDA      #$00
@clear:
    STA      WV_SLEEP,X
    DEX
    BPL      @clear
    JSR      forget_all
@game:
    LDX      MAP
    CPX      #$03
    JSR      c2                     ; CPX #$03
    JMP      LIST_GO

; An entry's x within [start - M, start + 256 + M): A the high byte, WV_T0 the low byte of the
; entry less the camera, M in WV_T1. Carry set when it is.
in_view:
    CMP      #$00
    BEQ      @in
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_T0                  ; left: low + M past 255
    CLC
    ADC      WV_T1
    RTS
@right:
    LDA      WV_T0                  ; right: low below M
    CMP      WV_T1
    BCS      @out
@in:
    SEC
    RTS
@out:
    CLC
    RTS

; An entry of the list (bank 13 $B587, a JMP in place of LDA $05 / SBC $F9, after the game's SEC /
; SBC $FC: A the low byte of its x less the camera's, the carry), $04 its x fine, $05 its x page,
; Y at its x fine byte, $07 the row's y page. Across the 4:3 view the game's own tests run, in the
; game's time ($B58D on), its spawn at $B5C3 (wide_spawn); out of the view in y, the entry is no
; longer waiting nor a picture. Off it, the game's skip is charged (LDA / SBC / BNE taken, to
; $B5D1); an entry coming into a margin (into the wide view, or waiting there) is made asleep, or
; made a picture, or waits for a slot, its work held. With OM = 0 the game's own results and
; cycles.
wide_entry:
    JSR      zone_on
    STA      WV_T0                  ; (the game's SEC / SBC $FC ran: A the low byte, the carry)
    LDA      $05
    SBC      CAM_X_PAGE
    JSR      c0                     ; LDA $05 (the site's JMP its cycles)
    JSR      c3                     ; SBC $F9
    BNE      @off
    JMP      @view                  ; across the 4:3 view
@off:
    JSR      c3                     ; BNE taken, to the game's skip
    ; the quick test: an entry out of the wide view now, neither waiting nor a picture, has
    ; nothing to make or to forget: the game's skip
    CMP      #$01
    BNE      @quick_left
    LDA      WV_T0                  ; right: in the margin when low < OM
    CMP      WV_OM
    BCC      @whole
    BCS      @quick
@quick_left:
    CMP      #$FF
    BNE      @far
    LDA      WV_T0                  ; left: in the margin when low + OM carries
    CLC
    ADC      WV_OM
    BCS      @whole
@quick:
    TYA                             ; the byte of its rank's bits, waiting or a picture
    LSR      A
    LSR      A
    CLC
    ADC      $02
    LSR      A
    LSR      A
    LSR      A
    TAX
    LDA      WV_PEND,X              ; (the byte of 8 ranks: the whole test for any of them)
    ORA      WV_PIC,X
    BNE      @whole
    JMP      LIST_SKIP
@far:                               ; a screen or more past the wide view: no bits (an entry
    JMP      LIST_SKIP              ; leaving the view had them cleared on its way out)
@whole:
    JSR      entry_rank
    LDA      WV_Y6                  ; (the game's $06 for the margin's spawn and tests)
    STA      $06
    ; the y view, the game's: in it now, else the entry is skipped
    JSR      y_view
    BEQ      @y_now
    JMP      @out_wide
@y_now:
    LDA      #$00
    STA      WV_FLAGS
    LDA      $06
    SEC
    SBC      PREV_Y
    BCS      :+
    SBC      #$0F
    CLC
:   LDA      $07
    SBC      PREV_Y_PAGE
    BEQ      :+
    LDA      #$10                   ; new in the y view
    STA      WV_FLAGS
:   ; x now: W (the wide view), and last frame: Wp
    LDA      $04
    SEC
    SBC      CAM_X
    STA      WV_T0
    LDA      $05
    SBC      CAM_X_PAGE
    LDX      WV_OM
    STX      WV_T1
    JSR      in_view
    BCC      :+
    LDA      WV_FLAGS
    ORA      #$04
    STA      WV_FLAGS
:   LDA      $04
    SEC
    SBC      PREV_X
    STA      WV_T0
    LDA      $05
    SBC      PREV_X_PAGE
    LDX      WV_OM
    STX      WV_T1
    JSR      in_view
    BCC      :+
    LDA      WV_FLAGS
    ORA      #$08
    STA      WV_FLAGS
:   LDA      WV_FLAGS
    AND      #$04
    BNE      @margin
@out_wide:
    JSR      pend_clear             ; out of the wide view: no longer waiting, no picture
    LDY      WV_Y
    JMP      LIST_SKIP
@margin:
    ; in a margin: made when it comes into the wide view (not Wp or new in y) or waits there
    LDA      WV_FLAGS
    AND      #$18
    CMP      #$08
    BNE      @margin_new
    JSR      pend_test
    BNE      @margin_new
    JSR      pic_test
    BEQ      @skip
    JMP      @list_picture
@skip:
    LDY      WV_Y
    JMP      LIST_SKIP
@margin_new:
    JSR      pend_clear
    JSR      rank_taken
    BNE      @skip
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      @made
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_SLOTLESS
    BEQ      @made
    JSR      pic_set                ; asleep without a slot: a picture
    JMP      @list_picture
@made:
    LDA      WIDE_OPTIONS_HI
    AND      #OPT_RESERVE
    BEQ      @free
    LDX      #$13                   ; the reserve: at least RESERVE_FREE + 1 slots free
    LDY      #$00
@count:
    LDA      OBJ_TYPE,X
    ORA      WV_HID,X
    BNE      :+
    INY
:   DEX
    CPX      #$03
    BNE      @count
    CPY      #RESERVE_FREE + 1
    BCC      @wait
@free:
    LDX      #$04                   ; a free slot, not a hidden one (the game's $F521 would take it)
:   LDA      OBJ_TYPE,X
    ORA      WV_HID,X
    BEQ      @spawn_margin
    INX
    CPX      #$14
    BNE      :-
@wait:
    JSR      pend_set               ; no room: it waits, retried each frame in the wide view
    JMP      @skip
@spawn_margin:
    JSR      to_snap                ; the slot as the original game has it
    LDY      WV_Y
    INY
    INY
    LDA      (LIST_ROW),Y
    HOLD_ON
    JSR      LIST_SPAWN
    HOLD_OFF
    LDA      #$00
    STA      WV_SLEEP,X
    LDA      OBJ_TYPE,X
    BEQ      @next
    LDA      OBJ_RANK,X
    CMP      WV_RANK
    BNE      @next
    LDA      #$01                   ; an enemy the original game has not made
    STA      WV_MADEM,X
    LDA      WIDE_OPTIONS
    AND      #OPT_FREEZE
    BEQ      :+
    LDA      WV_RANK                ; asleep until the game's own spawn
    CLC
    ADC      #$01
    STA      WV_SLEEP,X
:   JSR      hide_new
@next:
    JSR      c2                     ; the game's INY / INY at $B5D1 to $B5D3
    JSR      c2
    LDY      WV_Y
    INY
    INY
    JMP      LIST_NEXT

@view:
    ; across the 4:3 view: the game's own tests, in the game's time (its spawn: wide_spawn)
    JSR      c2                     ; BNE not taken
    JSR      entry_rank
    JSR      y_view                 ; out of the view in y: no longer waiting, no picture
    BEQ      :+
    JSR      pend_clear
:   LDY      WV_Y
    JMP      LIST_TEST

@list_picture:
    ; listed for the sprite build (at most PIC_MAX a frame), unless killed or held
    JSR      rank_taken
    BNE      @gone
    LDX      WV_NPIC
    CPX      #PIC_MAX
    BCS      @full
    LDA      $04
    STA      WV_PICX,X
    LDA      $05
    STA      WV_PICXH,X
    LDA      $06
    STA      WV_PICY,X
    LDA      $07
    STA      WV_PICYH,X
    LDY      WV_Y
    INY
    INY
    LDA      (LIST_ROW),Y
    TAY
    LDA      KIND_FLAGS,Y
    STA      WV_PICF,X
    LDA      KIND_TYPE,Y
    STA      WV_PICK,X
    LDA      KIND_ACTION,Y
    STA      WV_PICA,X
    INC      WV_NPIC
@full:
    LDY      WV_Y
    JMP      LIST_SKIP
@gone:
    JSR      pend_clear
    LDY      WV_Y
    JMP      LIST_SKIP

; The game's spawn of an entry across the 4:3 view (bank 13 $B5C3, in place of its JSR $F521, the
; same cycles; WV_Y and WV_RANK from wide_entry): its slot as the original game's would be, the
; free slot's search charged as the game's (orig_free); an asleep enemy of that entry put back
; first, as never made.
wide_spawn:
    JSR      zone_on
    JSR      c0                     ; the game's JSR $F521 (the site's JSR)
    PLA                             ; the site's return dropped: the game's paths go on below
    PLA
    JSR      pend_clear             ; no longer waiting, no picture
    ; an enemy of this entry the original game has not: asleep, or kept past the wide view,
    ; removed (the game makes it again as its own); kept in the wide view, it stands in for the
    ; game's spawn (the spawn runs, its object taken back)
    LDA      #$FF
    STA      WV_STAND
    LDX      #$13
@wake:
    LDA      WV_HID,X
    BEQ      @wnext
    LDA      K_RANK,X
    CMP      WV_RANK
    BNE      @wnext
    LDA      WV_SLEEP,X
    BNE      @wdrop
    LDA      K_X,X                  ; in the wide view: [camera - OM, camera + 256 + OM)
    SEC
    SBC      CAM_X
    STA      WV_T0
    LDA      K_XP,X
    SBC      CAM_X_PAGE
    LDY      WV_OM
    STY      WV_T1
    JSR      in_view
    BCC      @wdrop
    STX      WV_STAND
    JMP      @wnext
@wdrop:
    JSR      unhide
    BEQ      @wnext
    JSR      forget
@wnext:
    DEX
    CPX      #$03
    BNE      @wake
    JSR      orig_free              ; the game's search of a free slot, paid as the game's
    HOLD_ON
    JSR      FREE_SLOT
    HOLD_OFF
    BCC      @made
    LDA      WV_OSLOT               ; none in the original game either: the row ends, as its
    BMI      @stop
    LDA      WIDE_OPTIONS_HI        ; with the reserve, an asleep enemy gives its slot
    AND      #OPT_RESERVE
    BEQ      @stop
    LDX      #$13
@evict:
    LDA      WV_HID,X
    BEQ      :+
    LDA      WV_SLEEP,X
    BNE      @evicted
:   DEX
    CPX      #$03
    BNE      @evict
@stop:
    JMP      LIST_STOP              ; no slot: the row ends, as the game's
@evicted:
    JSR      unhide
    BEQ      @stop
    LDA      WV_RANK                ; the asleep one waits again for its turn, as never made
    PHA
    LDA      OBJ_RANK,X
    STA      WV_RANK
    JSR      pend_set
    PLA
    STA      WV_RANK
    JSR      forget
    HOLD_ON
    JSR      FREE_SLOT
    HOLD_OFF
    BCS      @stop
@made:
    STX      WV_FX
    LDA      WV_HID,X               ; the slot before the spawn (a hidden one: the original game's
    STA      WV_SHID                ; empty slot)
    LDA      WV_GONE,X
    STA      WV_SGONE
    JSR      to_snap
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_GONE,X
    STA      WV_HID,X
    STA      WV_MADEM,X
    STA      WV_MRG,X
    ; the game's INY, LDA ($10),Y (one more across a page), JSR $B5DA and, after the spawn, its
    ; JMP $B5D3 (its BCS charged by orig_free)
    JSR      c2                     ; INY
    LDA      WV_Y
    CLC
    ADC      #$02
    CLC
    ADC      LIST_ROW
    BCS      :+
    JSR      c5                     ; LDA ($10),Y
    JMP      :++
:   JSR      c6                     ; (across a page)
:   JSR      cjsr                   ; JSR $B5DA
    LDY      WV_Y
    INY
    INY
    LDA      (LIST_ROW),Y
    JSR      LIST_SPAWN             ; (the game's time, as the game's spawn)
    LDX      WV_STAND               ; a kept enemy stands in: the spawn's slot as it was, the
    BMI      :+                     ; kept one the original game's from now
    LDX      WV_FX
    JSR      snap_to_game
    LDA      WV_SHID
    STA      WV_HID,X
    LDA      WV_SGONE
    STA      WV_GONE,X
    LDX      WV_STAND
.ifdef STANDLOG
    INC      EXT + $2F0            ; (a test build: the stand-ins counted)
.endif
    JSR      unhide
    LDA      #$00
    STA      WV_GONE,X
    STA      WV_MADEM,X
:   JSR      c3                     ; JMP $B5D3
    LDY      WV_Y
    INY
    INY
    JMP      LIST_NEXT

; The entry's offset and rank kept, its y fine read (WV_Y6: the game writes its $06 at $B59D, the
; margin's paths before their spawn); Y kept.
entry_rank:
    STY      WV_Y
    TYA
    LSR      A
    LSR      A
    CLC
    ADC      $02
    STA      WV_RANK
    INY
    LDA      (LIST_ROW),Y
    STA      WV_Y6
    DEY
    RTS

; The entry's y page less the camera's, as the game's test reads it (WV_Y6 its y fine, $07 the
; row's y page): 0 (Z set) in the y view.
y_view:
    LDA      WV_Y6
    SEC
    SBC      CAM_Y
    BCS      :+
    SBC      #$0F
    CLC
:   LDA      $07
    SBC      CAM_Y_PAGE
    RTS

; The game's free slot ($F521: from slot 4 up, the first empty one; an object the original game
; has not is an empty slot there): WV_OSLOT ($FF none). Its instructions charged one by one, from
; its LDX #$04 to its RTS, and the spawn's BCS after it ($B5C6). Keeps Y.
orig_free:
    JSR      c2                     ; LDX #$04
    LDX      #$04
@loop:
    JSR      c4                     ; LDA $0300,X
    LDA      OBJ_TYPE,X
    BEQ      @found
    LDA      WV_GONE,X
    BNE      @found
    JSR      c2                     ; BEQ not taken
    JSR      c2                     ; INX
    INX
    JSR      c2                     ; CPX #$14
    CPX      #$14
    BEQ      @none
    JSR      c3                     ; BNE taken
    JMP      @loop
@none:
    LDA      #$FF
    STA      WV_OSLOT
    JSR      c2                     ; BNE not taken
    JSR      c2                     ; SEC
    JSR      c6                     ; RTS
    JMP      c3                     ; BCS taken
@found:
    STX      WV_OSLOT
    JSR      c3                     ; BEQ taken
    JSR      c2                     ; CLC
    JSR      c6                     ; RTS
    JMP      c2                     ; BCS not taken

; An enemy the original game has not (slot X, shown: unhide) removed, held, its slot then as the
; original game has it (WV_KST); one the margin made (asleep, or awake with margin_freeze off) put
; back as never made: its "made once" bit cleared ($F661 sets it at the spawn of some kinds; the
; original game never made it). Keeps X.
forget:
    JSR      asleep
    ORA      WV_MADEM,X
    BEQ      :+
    LDA      OBJ_RANK,X
    CMP      #$FF
    BEQ      :+
    JSR      rank_bit
    LDY      WV_BYTE
    LDA      WV_MASK
    EOR      #$FF
    AND      KILLED,Y
    STA      KILLED,Y
:   TXA
    PHA
    HOLD_ON
    JSR      REMOVE
    HOLD_OFF
    PLA
    TAX
    JSR      kst_to_game
    LDA      #$00
    STA      WV_SLEEP,X
    STA      WV_GONE,X
    STA      WV_MADEM,X
    STA      WV_MRG,X
    RTS

; The object loop (bank 12 $87E4, a JMP in place of LDY $0300,X, the BEQ kept): an asleep enemy is skipped as an empty slot (its handler and its collisions not run). An
; awake enemy the original game has not (wide_slot: removed by the game, or made in a margin) runs
; its handler and its collisions held, to the slot's end (wide_next): the game's time is an empty
; slot's.
wide_loop:
    JSR      zone_on
    JSR      c1                     ; LDY $0300,X: its last cycle (the site's JMP its first three)
    JSR      unhide                 ; a hidden object back for its turn
    LDA      WV_SLEEP,X
    BEQ      @awake
    SEC
    SBC      #$01
    CMP      OBJ_RANK,X
    BNE      @stale
    LDA      OBJ_TYPE,X
    BEQ      @stale
    JSR      hide
    LDY      #$00
    JMP      LOOP_RET
@stale:
    LDA      #$00
    STA      WV_SLEEP,X
@awake:
    LDA      OBJ_TYPE,X
    BEQ      @empty
    LDA      WV_GONE,X
    BNE      @held
    LDY      OBJ_TYPE,X
    JMP      LOOP_RET
@empty:
    STA      WV_GONE,X
    STA      WV_MRG,X
    LDY      #$00
    JMP      LOOP_RET
@held:
    STX      WV_SX                  ; every slot as it is (the kinds: an object the handler makes
    LDX      #$13                   ; is one the original game has not, its slot then as here)
:   LDA      OBJ_TYPE,X
    STA      WV_TYP,X
    JSR      to_snap
    DEX
    BPL      :-
    LDX      WV_SX
    LDA      RANDOM                 ; the random numbers as the original game's: what the held
    STA      WV_RNG                 ; slot takes of them is given back at its end
    LDA      RANDOM + 1
    STA      WV_RNG + 1
    JSR      c4                     ; the original's BEQ taken across a page (its slot empty)
    LDA      #$01
    STA      WV_HELD
    HOLD_ON
    LDY      OBJ_TYPE,X
    JMP      LOOP_RET

; The object loop's next slot (bank 12 $880F, a JMP in place of LDX $A6 / CPX #$14, after the game's
; INC $A6). After a held slot: the hold ends, the objects its handler made marked as the original
; game's not, the INC and the LDX charged whole (they ran held; the slot's LDY and BEQ charged by
; wide_loop).
wide_next:
    JSR      zone_on
    LDA      WV_HELD
    BEQ      @game
    LDA      #$00
    STA      WV_HELD
    HOLD_OFF
    LDA      WV_RNG
    STA      RANDOM
    LDA      WV_RNG + 1
    STA      RANDOM + 1
    LDX      #$13
@made:
    LDA      WV_TYP,X
    BNE      :+
    LDA      OBJ_TYPE,X
    BEQ      :+
    LDA      #$00                   ; (made over a hidden one: that one is gone)
    STA      WV_HID,X
    STA      WV_MADEM,X
    JSR      hide_new
:   DEX
    BPL      @made
    LDX      $A6                    ; the slot just run (the game's INC $A6 ran)
    DEX
    JSR      hide                   ; (removed: no longer marked)
    JSR      cw32                   ; INC $A6, whole
    JSR      c3                     ; LDX $A6, whole
    JMP      @slots
@game:
    JSR      c0                     ; LDX $A6 (the site's JMP its cycles)
@slots:
    LDX      #$13                   ; a slot emptied in this turn: no margin mark (a new object
:   LDA      OBJ_TYPE,X             ; made there in the same loop would take it)
    ORA      WV_HID,X
    BNE      :+
    STA      WV_MRG,X
:   DEX
    BPL      :--
    LDX      $A6
    CPX      #$14
    JSR      c2                     ; CPX #$14
    JMP      NEXT_RET

; The game's pause (the play loop's JSR $E00E at $E311, the same cycles): marked while it runs,
; the NMI then keeps the second page as it is.
wide_pause:
    JSR      zone_on
    JSR      c0                     ; the game's JSR $E00E (the site's JSR)
    LDA      #$01
    STA      WV_PAUSED
    JSR      PAUSE
    LDA      #$00
    STA      WV_PAUSED
    RTS

; Whether slot X is asleep (Z clear when it is). Keeps X and Y.
asleep:
    LDA      WV_SLEEP,X
    BEQ      @done
    SEC
    SBC      #$01
    CMP      OBJ_RANK,X
    BNE      @no
    LDA      OBJ_TYPE,X
    BEQ      @done
    LDA      #$01
    RTS
@no:
    LDA      #$00
@done:
    RTS

; The sprite build's start (bank 10 $8012, a JMP in place of LDA $9D / LSR A, after the game's INC
; $95, its palette owners cleared and INC $9D; Japan $8010): the second page from its first sprite,
; then the game's two instructions, charged (the site's JMP the LDA's cycles).
wide_spr_start:
    JSR      zone_on
    LDA      #$00
    STA      WV_P2
    STA      WV_BUILT
    STA      WV_HELD
    STA      WV_MODE
    STA      WV_CLN
    LDA      #$FF
    STA      WV_DOBJ
    LDA      $9D
    JSR      c0                     ; LDA $9D
    LSR      A
    JSR      c2                     ; LSR A
    JMP      SPR_START_RET

; A slot of the sprite build (bank 10 $801B and $8031, a JMP in place of LDA $0300,X / BEQ / JSR
; $8052, NOPs after it; the game goes on at WV_RJ): an empty slot; an object the original game has
; across the 4:3 view, at a screen position or with no margin: the game's draw (its JSR's return
; pushed as the game's); an object the original game has not (asleep, removed by the game, made in
; a margin): its draw held, the game's time an empty slot's. An object the original game has off
; the 4:3 screen: the game's own draw of it first (WV_MODE, no margins: its x test, its removal), in
; the game's time, its effects undone; then the hack's draw held. One the game removed is marked as
; the original game's not (WV_GONE). Each game instruction charged (the site's JMP the LDA's first
; three cycles).
wide_slot_a:
    JSR      zone_on
    LDA      #<(SLOT_A + 8)
    STA      WV_RJ
    LDA      #>(SLOT_A + 8)
    BNE      wide_slot
wide_slot_b:
    JSR      zone_on
    LDA      #<(SLOT_B + 8)
    STA      WV_RJ
    LDA      #>(SLOT_B + 8)
wide_slot:
    STA      WV_RJ + 1
    JSR      c1                     ; LDA $0300,X: its last cycle
    JSR      unhide
    LDA      OBJ_TYPE,X
    BNE      @object
    STA      WV_GONE,X
    JSR      c3                     ; BEQ taken
    JMP      (WV_RJ)
@object:
    LDA      WV_GONE,X
    BNE      @held
    JSR      asleep
    BNE      @held
    LDA      #$00                   ; the margin of its kind
    CPX      #$00
    BEQ      :+
    LDA      WV_OMS
    CPX      #$04
    BCC      :+
    LDA      WV_OM
:   CMP      #$00
    BEQ      @game
    LDA      OBJ_FLAGS,X            ; at a screen position: the game's
    AND      #$10
    BEQ      @game
    LDA      OBJ_X,X
    SEC
    SBC      CAM_X
    LDA      OBJ_X_PAGE,X
    SBC      CAM_X_PAGE
    BNE      @both
@game:
    LDA      #$00
    STA      WV_MRG,X
    JSR      c2                     ; BEQ not taken
    LDA      WV_RJ + 1              ; the JSR's return pushed as the game's (its last byte)
    PHA
    LDA      WV_RJ
    SEC
    SBC      #$01
    PHA
    JSR      cjsr                   ; JSR $8052
    JMP      DRAW_OBJECT
@held:
    JSR      c3                     ; BEQ taken (the original game's empty slot)
    JSR      draw_held
    JSR      asleep                 ; asleep: out of the collisions
    BEQ      :+
    LDA      OBJ_FLAGS,X
    AND      #$7F
    STA      OBJ_FLAGS,X
:   JSR      hide                   ; (removed by the hack past the margins: no longer marked)
    JMP      (WV_RJ)
@both:
    JSR      orig_save
    LDA      #$01
    STA      WV_MODE
    JSR      c2                     ; BEQ not taken
    JSR      cjsr                   ; JSR $8052
    JSR      DRAW_OBJECT            ; the game's own draw, in the game's time
    LDX      SPR_SLOT
    LDA      #$00
    STA      WV_MODE
    LDA      OBJ_ANIM,X             ; its animation as the game's own draw left it (off the
    STA      WV_AN                  ; screen it animates even a hidden kind, flags bit 2, which
    LDA      OBJ_FRAME,X            ; the hack's draw, as on the screen, does not)
    STA      WV_AN + 1
    LDA      OBJ_BLINK,X
    STA      WV_AN + 2
    LDA      OBJ_TYPE,X             ; 0: the game removed it (its slot as the game left it kept)
    STA      WV_T2
    BNE      :+
    JSR      to_snap
:   JSR      orig_restore
    JSR      draw_held              ; the hack's, held
    LDA      OBJ_FLAGS,X            ; in the collisions by the hack's draw alone
    AND      #$80
    STA      WV_MRG,X
    LDA      OBJ_TYPE,X
    BEQ      @none
    LDA      WV_T2
    BNE      :+
    JSR      hide_new               ; kept in a margin: the original game has it no more
    JMP      (WV_RJ)
:   LDA      WV_AN                  ; the original game's object: its animation the game's
    STA      OBJ_ANIM,X
    LDA      WV_AN + 1
    STA      OBJ_FRAME,X
    LDA      WV_AN + 2
    STA      OBJ_BLINK,X
    JMP      (WV_RJ)
@none:
    STA      WV_GONE,X
    JMP      (WV_RJ)

; The hack's draw of slot X, held: the game's sprite banks of the build ($0128-$012B), $18 and
; $0610 kept around it (the original game's draws after it go on as without it; a bank the held
; draw took is noted for the build's end, claim_resolve), its sprites all on the second page (none
; of the game's page taken). X the slot after it.
draw_held:
    JSR      claim_save
    LDA      $18
    STA      WV_DSAVE + 4
    LDA      $0610
    STA      WV_DSAVE + 5
    LDA      #$01
    STA      WV_HDRAW
    HOLD_ON
    JSR      DRAW_OBJECT
    HOLD_OFF
    LDA      #$00
    STA      WV_HDRAW
    JSR      claim_note
    LDA      WV_DSAVE + 4
    STA      $18
    LDA      WV_DSAVE + 5
    STA      $0610
    LDX      SPR_SLOT
    RTS

; Before a held draw: the game's sprite banks of the build and the second page's next sprite kept.
; Keeps X (claim_note does not).
claim_save:
    LDY      #$03
:   LDA      $0128,Y
    STA      WV_CSAVE,Y
    DEY
    BPL      :-
    LDA      WV_P2
    STA      WV_CLP0
    RTS

; After a held draw: a sprite slot it took (free before it, its bank now set: the game's $81CD) is
; noted with the second page's sprites the draw made (at most one slot a draw, CLAIM_MAX more than
; the held draws of a build: 19 slots and 8 pictures), and every slot put back as before.
claim_note:
    LDY      #$03
@slot:
    LDA      WV_CSAVE,Y
    BNE      @back
    LDA      $0128,Y
    BEQ      @back
    LDX      WV_CLN
    CPX      #CLAIM_MAX
    BCS      @back
    STA      WV_CLB,X
    TYA
    STA      WV_CLS,X
    LDA      WV_CLP0
    STA      WV_CLA,X
    LDA      WV_P2
    STA      WV_CLE,X
    INC      WV_CLN
@back:
    LDA      WV_CSAVE,Y
    STA      $0128,Y
    DEY
    BPL      @slot
    RTS

; The build's end: each bank a held draw took, in the order of the draws. Slot 1, 2 or 3 that no
; draw of the game took is given to it (its bank loaded by the NMI for that slot, which no sprite of
; the 4:3 screen uses this frame; a side map's slot 1 is never taken by a held draw, $AE, and holds
; Firebrand's bank 4); a slot taken with the same bank keeps its sprites; slot 0 left free (bank 0,
; the pause's cursor; Firebrand's slot on a top-down map), or a slot taken with another bank (a
; later draw of the game's, or an earlier held one), leaves them out, as the game leaves out an
; object it cannot draw. (Before, the takings were only
; put back: such sprites showed the tiles of whatever bank the slot got, owner's movie mv1.)
claim_resolve:
    LDX      #$00
@loop:
    CPX      WV_CLN
    BCS      @done
    LDY      WV_CLS,X
    LDA      $0128,Y
    BNE      :+
    CPY      #$01                   ; slot 0 left free keeps bank 0, which the pause's cursor
    BCC      @hide                  ; ($E23C, tile $2B) expects there
    LDA      WV_CLB,X
    STA      $0128,Y
    BNE      @next                  ; (a bank is never 0 once taken)
:   CMP      WV_CLB,X
    BEQ      @next
@hide:
    LDA      WV_CLE,X
    STA      WV_CLP0
    LDY      WV_CLA,X
    JSR      page2_hide
@next:
    INX
    BNE      @loop
@done:
    RTS

; The second page's sprites from Y to WV_CLP0 (x 4) put below the screen. Keeps X.
page2_hide:
@loop:
    CPY      WV_CLP0
    BCS      @done
    LDA      #$F8
    STA      PAGE2,Y
    INY
    INY
    INY
    INY
    BNE      @loop
@done:
    RTS

; The slot (X) and the game's temporaries of its draw ($00-$03, $10-$13) kept before the game's own
; draw (the slot in WV_KST: the original game has the object, WV_KST is free), and put back. Keep X.
orig_save:
    JSR      game_to_kst
    LDY      #$03
:   LDA      $00,Y
    STA      WV_OSAVE,Y
    LDA      $10,Y
    STA      WV_OSAVE + 4,Y
    DEY
    BPL      :-
    RTS

orig_restore:
    JSR      kst_to_game
    LDY      #$03
:   LDA      WV_OSAVE,Y
    STA      $00,Y
    LDA      WV_OSAVE + 4,Y
    STA      $10,Y
    DEY
    BPL      :-
    RTS

; A slot's 30 tables (X) copied: to_snap the game's to WV_SNAP, snap_to_game back, game_to_kst and
; kst_to_game with WV_KST, kst_swap both ways. Keep X and Y.
to_snap:
    LDA      #$00
    STA      WV_CM
    LDA      #>WV_SNAP
    JMP      copy_slot
snap_to_game:
    LDA      #$40
    STA      WV_CM
    LDA      #>WV_SNAP
    JMP      copy_slot
game_to_kst:
    LDA      #$00
    BEQ      :+
kst_to_game:
    LDA      #$40
    BNE      :+
kst_swap:
    LDA      #$80
:   STA      WV_CM
    LDA      #>WV_KST
; A the page of the hack's copy (its tables at + 20 n + X, as the game's), WV_CM bit 7 a swap, bit
; 6 into the game's (the zero page's pointers kept around it).
copy_slot:
    STA      WV_CH
    TYA
    PHA
    LDY      #$03
:   LDA      $00,Y
    PHA
    DEY
    BPL      :-
    STX      $00                    ; $00: the game's ($0300 + X), $02: the hack's
    LDA      #>OBJ_TABLES
    STA      $01
    STX      $02
    LDA      WV_CH
    STA      $03
    LDA      #SLOT_ARRAYS
    STA      WV_CN
    LDY      #$00
@loop:
    BIT      WV_CM
    BMI      @swap
    BVS      @in
    LDA      ($00),Y
    STA      ($02),Y
    JMP      @next
@in:
    LDA      ($02),Y
    STA      ($00),Y
    JMP      @next
@swap:
    LDA      ($00),Y
    PHA
    LDA      ($02),Y
    STA      ($00),Y
    PLA
    STA      ($02),Y
@next:
    LDA      $00
    CLC
    ADC      #20
    STA      $00
    BCC      :+
    INC      $01
:   LDA      $02
    CLC
    ADC      #20
    STA      $02
    BCC      :+
    INC      $03
:   DEC      WV_CN
    BNE      @loop
    LDY      #$00
:   PLA
    STA      $00,Y
    INY
    CPY      #$04
    BNE      :-
    PLA
    TAY
    RTS

; An object's x on the screen (bank 10 $8062, a JMP in place of the game's test to its CMP #$40
; / BCS): its x less the camera's; on the 4:3 screen on to the y test; in the margin of its kind
; (the enemies' OM, Firebrand's shots' OMS, none for Firebrand) on to the y test as on the
; screen; past it, 64 pixels kept as the game's off-screen, then removed (held: the hack's own
; draws). Across the 4:3 view, with no margin, or for the game's own draw (WV_MODE), the game's own
; test, in the game's time (vis_game).
wide_vis:
    JSR      zone_on
    LDA      WV_MODE
    BEQ      :+
    LDA      #$00
    STA      WV_DGREY
    STA      WV_DEXTRA
    LDA      #$FF
    STA      WV_DOBJ
    JMP      vis_game
:   LDA      WV_SLEEP,X             ; asleep: its sprites grey (wide_spr_x)
    BEQ      :+
    JSR      asleep
:   STA      WV_DGREY
    LDA      #$00
    STA      WV_DEXTRA
    LDA      OBJ_X,X
    SEC
    SBC      CAM_X
    STA      WV_DXL
    LDA      OBJ_X_PAGE,X
    SBC      CAM_X_PAGE
    STA      WV_DXH
    STX      WV_DOBJ
    BNE      @off
    JMP      vis_game
@off:
    LDA      #$00                   ; (an object off the 4:3 screen with a margin: held)
    CPX      #$00
    BEQ      @margin
    LDA      WV_OMS
    CPX      #$04
    BCC      @margin
    LDA      WV_OM
@margin:
    STA      WV_M
    CMP      #$00                   ; (the CPX's flags otherwise)
    BNE      :+
    JMP      vis_game
:   LDA      WV_DXL                 ; the game's $13 (its own test writes it otherwise)
    STA      $13
    LDA      #$01
    STA      WV_DEXTRA
    LDA      WV_DXH
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BEQ      :+
    JMP      vis_game
:   LDA      WV_DXL                 ; left: in it when low + M carries
    CLC
    ADC      WV_M
    BCS      @inside
    EOR      #$FF                   ; past it by 256 - (low + M)
    ADC      #$01
    JMP      @beyond
@right:
    LDA      WV_DXL
    SEC
    SBC      WV_M
    BCC      @inside
@beyond:
    INC      $00
    CMP      #$40
    BCS      @remove
    JMP      VIS_ON
@inside:
    JMP      VIS_ON
@remove:
    JMP      VIS_REMOVE

; The game's own x test ($8062-$807D): its first LDA (the site's JMP its first three cycles), then
; the game's code from $8065, in the game's time.
vis_game:
    LDA      OBJ_X,X
    JSR      c1                     ; LDA $0328,X: its last cycle
    JMP      VIS_TEST

; A sprite's x (bank 10 $8230, a JMP in place of the STA $0203,X after LDA $13 / CLC / ADC $07): X the
; sprite's offset in the page, $07 its signed x in the object. On the 4:3 screen it stays in the
; game's page; in a margin it goes to the second page with its high byte (grey for an asleep
; enemy or a picture), the game's sprite put below the screen; past the margins it is left out.
; The carry says it to the game's next tests (kept: carry set for a sprite left of its object),
; at $8233. The site is the STA alone ($8230, its JMP the STA's first three cycles): the game's
; LDA $13 / CLC / ADC $07 run in the game's time, their boundaries the game's own.
wide_spr_x:
    JSR      zone_on
    STA      $0203,X                ; the game's own byte first (its LDA $13 / CLC / ADC $07 ran)
    JSR      cw11                   ; STA $0203,X: its last read and its write
    LDA      WV_DOBJ
    CMP      SPR_SLOT
    BNE      @screen_object
    LDA      WV_DXH                 ; the quick path: an awake object across the 4:3 view, its
    ORA      WV_PICT                ; sprite on it (the game's sum without a carry out)
    ORA      WV_DGREY
    ORA      WV_HDRAW
    BNE      @whole
    LDA      $07
    BMI      @quick_left
    CLC
    ADC      WV_DXL
    BCS      @whole
    STA      $0203,X
    LDA      $07                    ; carry clear: a right offset
    ASL      A
    JMP      SPRX_RET
@quick_left:
    CLC
    ADC      WV_DXL
    BCC      @whole
    STA      $0203,X
    LDA      $07                    ; carry set: a left offset
    ASL      A
    JMP      SPRX_RET
@screen_object:
    LDA      #$00
    STA      WV_DEXTRA
    LDA      $13                    ; an object at a screen position
    STA      WV_DXL
    LDA      #$00
    STA      WV_DXH
    TXA                             ; asleep or not (wide_vis's for an object at a world one)
    PHA
    LDX      SPR_SLOT
    JSR      asleep
    STA      WV_DGREY
    PLA
    TAX
@whole:
    TYA
    PHA
    LDY      #$00                   ; the sprite's offset, sign-extended
    LDA      $07
    BPL      :+
    DEY
:   CLC
    ADC      WV_DXL
    STA      WV_T0
    TYA
    ADC      WV_DXH
    STA      WV_T1
    BNE      @margin
    LDA      WV_PICT                ; grey: an asleep enemy or a picture (all its sprites on
    ORA      WV_DGREY               ; the second page), and any held draw
    ORA      WV_HDRAW
    BNE      @page2
    LDA      WV_T0                  ; on the screen: the game's page
    STA      $0203,X
    PLA
    TAY
    LDA      $07                    ; kept: carry set for a negative offset
    ASL      A
    JMP      SPRX_RET
@margin:
    LDA      WV_OM
    STA      WV_M
    LDA      WV_T1
    CMP      #$01
    BEQ      @right
    CMP      #$FF
    BNE      @out
    LDA      WV_T0
    CLC
    ADC      WV_M
    BCS      @page2
    BCC      @out
@right:
    LDA      WV_T0
    CMP      WV_M
    BCS      @out
@page2:
    LDY      WV_P2
    CPY      #$FC
    BCS      @out
    LDA      $0200,X
    STA      PAGE2,Y
    LDA      $0201,X
    STA      PAGE2 + 1,Y
    LDA      $0202,X
    STA      PAGE2 + 2,Y
    LDA      WV_T0
    STA      PAGE2 + 3,Y
    LDA      WV_T1
    STA      PAGE2_HI,Y
    LDA      WV_PICT
    ORA      WV_DGREY
    BEQ      @tint
    LDA      WIDE_OPTIONS
    AND      #OPT_TINT
    BEQ      @tint
    LDA      #$01
@tint:
    STA      PAGE2_HI + 1,Y
    INY
    INY
    INY
    INY
    STY      WV_P2
@out:
    PLA
    TAY
    LDA      $07                    ; left out: carry clear for a negative offset
    ASL      A
    ROL      A
    EOR      #$01
    LSR      A
    JMP      SPRX_RET

; The sprite build's end (bank 10 $8041, a JMP in place of LDA $40 / CMP #$03 after the game's DEC
; $95; Japan $803D): the pictures drawn by the game's own draw in an
; empty slot lent for it, held (the original game has them not), the asleep enemies kept out of
; the collisions (their bit 7 cleared), the second page's rest cleared; then the game's two
; instructions, charged (the site's JMP the first's reads).
wide_spr_end:
    JSR      zone_on
    LDA      WV_NPIC
    BNE      :+
    JMP      @asleep
:
    LDX      #$13                   ; an empty enemy slot
@empty:
    LDA      OBJ_TYPE,X
    ORA      WV_HID,X
    BEQ      @lend
    DEX
    CPX      #$03
    BNE      @empty
    JMP      @asleep
@lend:
    STX      WV_LEND                  ; the lent slot
    JSR      slot_save
    LDA      #$00
    STA      WV_PIDX
    LDA      $18
    STA      WV_DSAVE + 4
    LDA      $0610
    STA      WV_DSAVE + 5
    HOLD_ON
@picture:
    LDY      WV_PIDX
    LDX      WV_LEND
    LDA      WV_PICK,Y
    STA      OBJ_TYPE,X
    LDA      WV_PICF,Y
    STA      OBJ_FLAGS,X
    LDA      WV_PICA,Y
    STA      OBJ_ACTION,X
    LDA      WV_PICX,Y
    STA      OBJ_X,X
    LDA      WV_PICXH,Y
    STA      OBJ_X_PAGE,X
    LDA      WV_PICY,Y
    STA      OBJ_Y,X
    LDA      WV_PICYH,Y
    STA      OBJ_Y_PAGE,X
    LDA      #$00
    STA      OBJ_ANIM,X
    STA      OBJ_FRAME,X
    STA      OBJ_BLINK,X
    LDA      #$FF
    STA      OBJ_RANK,X
    LDA      #>REMOVE               ; a frame ending in the draw (a state taken then, loaded
    STA      OBJ_HANDLER,X          ; without the pack): the game's object loop removes it
    LDA      #<REMOVE
    STA      OBJ_HANDLER_LO,X
    STX      SPR_SLOT
    JSR      claim_save
    LDA      #$01
    STA      WV_PICT
    JSR      DRAW_OBJECT
    LDA      #$00
    STA      WV_PICT
    JSR      claim_note             ; (its bank noted for claim_resolve)
    INC      WV_PIDX
    LDA      WV_PIDX
    CMP      WV_NPIC
    BEQ      :+
    JMP      @picture
:
    HOLD_OFF
    LDA      WV_DSAVE + 4
    STA      $18
    LDA      WV_DSAVE + 5
    STA      $0610
    LDX      WV_LEND
    JSR      slot_restore
@asleep:
    JSR      claim_resolve          ; the held draws' sprite banks
    LDX      #$13
@clear:
    LDA      OBJ_TYPE,X             ; an empty slot: no margin mark
    ORA      WV_HID,X
    BNE      :+
    STA      WV_MRG,X
:   LDA      WV_SLEEP,X
    BEQ      :+
    JSR      asleep
    BEQ      :+
    LDA      OBJ_FLAGS,X
    AND      #$7F
    STA      OBJ_FLAGS,X
:   DEX
    BPL      @clear
    JSR      page2_clear
    LDA      MAP                    ; the game's LDA $40 / CMP #$03
    JSR      c0                     ; LDA $40
    CMP      #$03
    JSR      c2                     ; CMP #$03
    JMP      SPR_END_RET

; The lent slot's bytes kept (X the slot) and put back.
slot_save:
    LDA      OBJ_TYPE,X
    STA      WV_SAVE
    LDA      OBJ_FLAGS,X
    STA      WV_SAVE + 1
    LDA      OBJ_ACTION,X
    STA      WV_SAVE + 2
    LDA      OBJ_ANIM,X
    STA      WV_SAVE + 3
    LDA      OBJ_FRAME,X
    STA      WV_SAVE + 4
    LDA      OBJ_BLINK,X
    STA      WV_SAVE + 5
    LDA      OBJ_X,X
    STA      WV_SAVE + 6
    LDA      OBJ_X_PAGE,X
    STA      WV_SAVE + 7
    LDA      OBJ_Y,X
    STA      WV_SAVE + 8
    LDA      OBJ_Y_PAGE,X
    STA      WV_SAVE + 9
    LDA      OBJ_RANK,X
    STA      WV_SAVE + 10
    LDA      OBJ_HANDLER,X
    STA      WV_SAVE + 11
    LDA      OBJ_0418,X
    STA      WV_SAVE + 12
    LDA      OBJ_HANDLER_LO,X
    STA      WV_SAVE + 13
    RTS

slot_restore:
    LDA      WV_SAVE
    STA      OBJ_TYPE,X
    LDA      WV_SAVE + 1
    STA      OBJ_FLAGS,X
    LDA      WV_SAVE + 2
    STA      OBJ_ACTION,X
    LDA      WV_SAVE + 3
    STA      OBJ_ANIM,X
    LDA      WV_SAVE + 4
    STA      OBJ_FRAME,X
    LDA      WV_SAVE + 5
    STA      OBJ_BLINK,X
    LDA      WV_SAVE + 6
    STA      OBJ_X,X
    LDA      WV_SAVE + 7
    STA      OBJ_X_PAGE,X
    LDA      WV_SAVE + 8
    STA      OBJ_Y,X
    LDA      WV_SAVE + 9
    STA      OBJ_Y_PAGE,X
    LDA      WV_SAVE + 10
    STA      OBJ_RANK,X
    LDA      WV_SAVE + 11
    STA      OBJ_HANDLER,X
    LDA      WV_SAVE + 12
    STA      OBJ_0418,X
    LDA      WV_SAVE + 13
    STA      OBJ_HANDLER_LO,X
    RTS

; Firebrand's distance across to slot X (the fixed bank's $F117, a JMP in place of its first
; LDA $0328): with a margin, the game's 8-bit |dx| made 16-bit, $FF past 255 (an enemy in a
; margin can be more than 256 pixels away, the game's byte would wrap); the carry set when
; Firebrand is right of it. Within 255 pixels, or without a margin, the game's own result and
; flags (its byte wrapped). The game's routine to its RTS charged instruction by instruction (the
; site's JMP the first LDA's first three cycles).
wide_dx:
    JSR      zone_on
    JSR      c1                     ; LDA $0328
    JSR      c2                     ; SEC
    JSR      c4                     ; SBC $0328,X
    JSR      cw21                   ; PHA
    JSR      c4                     ; LDA $033C
    JSR      c4                     ; SBC $033C,X
    JSR      c4                     ; PLA
    LDA      OBJ_X
    SEC
    SBC      OBJ_X,X
    STA      WV_T0
    LDA      OBJ_X_PAGE
    SBC      OBJ_X_PAGE,X
    BCC      @left
    JSR      c3                     ; BCS taken
    JSR      c6                     ; RTS
    BEQ      @right
    LDA      WV_OM
    BEQ      @right
    LDA      #$FF                   ; past 255 on the right
    SEC
    RTS
@right:
    LDA      WV_T0
    SEC
    RTS
@left:
    JSR      c2                     ; BCS not taken
    JSR      c2                     ; EOR #$FF
    JSR      c2                     ; ADC #$01
    JSR      c2                     ; CLC
    JSR      c6                     ; RTS
    CMP      #$FF
    BNE      @far_left
    LDA      WV_T0
    BNE      @near_left
@far_left:
    LDA      WV_OM
    BEQ      @near_left
    LDA      #$FF                   ; past 255 on the left
    CLC
    RTS
@near_left:
    LDA      WV_T0
    EOR      #$FF
    CLC
    ADC      #$01
    CLC
    RTS

; The block breaker's x on the screen (bank 12 $8B90, a JMP in place of LDA $0328,X / SEC / SBC
; $FC, each charged): with a margin, 16-bit: off the 4:3 screen it reads 0
; (the game's CMP #$14 / BCC then skips it, as for an object at the screen's left edge). Without
; a margin the game's own byte.
wide_brk:
    JSR      zone_on
    JSR      c1                     ; LDA $0328,X: its last cycle
    JSR      c2                     ; SEC
    JSR      c3                     ; SBC $FC
    LDA      OBJ_X,X
    SEC
    SBC      CAM_X
    STA      WV_T0
    LDA      OBJ_X_PAGE,X
    SBC      CAM_X_PAGE
    BEQ      @screen
    LDA      WV_OM
    BEQ      @screen
    LDA      #$00
    JMP      BRK_RET
@screen:
    LDA      WV_T0
    JMP      BRK_RET

; Whether enemy X is in the collisions by the hack's draw alone (Z clear when it is): the last
; sprite build drew it in a margin (bit 7 of $04CC set there, the game's own draw of it leaving it
; clear). Keeps X and Y.
in_margin:
    LDA      OBJ_FLAGS,X
    BPL      @no
    LDA      WV_MRG,X
    RTS
@no:
    LDA      #$00
    RTS
; A shot's hit on enemy X (bank 12 $882A, in place of JSR $F478, the same cycles). In a held slot
; (an enemy the original game has not) the test sees Firebrand's hidden shots too. An enemy drawn
; in a margin: the game's miss of an enemy out of the collisions paid ($F478 to its RTS at $F44D:
; SEC 2, LDA / BEQ 6, LDA / BPL taken 7, RTS 6), the hack's test held; with Firebrand's attacks
; 4:3 it is missed (the carry set, as $F478's miss). Otherwise the game's test, in the game's time,
; and on its miss the hack's held, the hidden shots seen (shots kept in a margin).
wide_hit:
    JSR      zone_on
    JSR      c0                     ; the game's JSR $F478 (the site's JSR)
    LDA      WV_HELD
    BEQ      @own
    JSR      shots_out
    JSR      HIT_TEST
    JMP      shots_in
@own:
    JSR      in_margin
    BEQ      @game
    JSR      c2                     ; SEC
    JSR      c4                     ; LDA $0300,X
    JSR      c2                     ; BEQ not taken
    JSR      c4                     ; LDA $04CC,X
    JSR      c3                     ; BPL taken
    JSR      c6                     ; RTS
    LDA      WIDE_OPTIONS
    AND      #OPT_ATTACKS
    BEQ      @test
    SEC
    RTS
@test:
    JSR      shots_out
    HOLD_ON
    JSR      HIT_TEST
    HOLD_OFF
    JMP      shots_in
@game:
    LDA      WV_HID + 1
    ORA      WV_HID + 2
    ORA      WV_HID + 3
    BNE      :+
    JMP      HIT_TEST
:   JSR      HIT_TEST               ; the game's, in its time
    BCC      :+
    JSR      shots_out
    HOLD_ON
    JSR      HIT_TEST
    HOLD_OFF
    JMP      shots_in
:   RTS

; Firebrand's shots (slots 1-3) hidden from the game shown (shots_out) or hidden again (shots_in,
; after a hit test: the flags kept, the shot that hit, Y, left shown for the game to remove). Keep
; X and Y.
shots_out:
    STX      WV_SX
    LDX      #$03
:   JSR      unhide
    DEX
    BNE      :-
    LDX      WV_SX
    RTS
shots_in:
    PHP
    STX      WV_SX
    LDA      #$00
    BCS      :+
    TYA
:   STA      WV_T2
    LDX      #$03
@next:
    CPX      WV_T2
    BEQ      :+
    JSR      hide
:   DEX
    BNE      @next
    LDX      WV_SX
    PLP
    RTS

; Hidden: an object the original game has not is out of the game's own code but for its turns,
; the hack's (its handler, its draw, its hits): its slot holds what the original game's holds
; (WV_KST: the game's removal left it so, or the slot was empty), the object's own bytes kept in
; WV_KST, swapped for its turns. hide_new (slot X: the slot as the original game has it in
; WV_SNAP) makes one; hide (slot X marked WV_GONE, shown) hides it again: removed in its turn, the
; slot is the original game's again; unhide shows it (Z clear when it is back): a slot the game
; made an object in, even one gone again (its x, flags or rank changed), is the game's. Keep X, Y.
hide_new:
    LDA      #$01
    STA      WV_GONE,X
    LDA      #$00
    STA      WV_MRG,X
    JSR      game_to_kst
    JSR      snap_to_game
    JMP      hide_sign
hide:
    LDA      WV_GONE,X
    BEQ      hide_done
    LDA      WV_HID,X
    BNE      hide_done
    LDA      OBJ_TYPE,X
    BNE      @swap
    JSR      kst_to_game            ; removed in its turn
    LDA      #$00
    STA      WV_GONE,X
    STA      WV_MRG,X
    STA      WV_MADEM,X
    RTS
@swap:
    JSR      kst_swap
hide_sign:
    LDA      OBJ_X,X
    STA      WV_SIGX,X
    LDA      OBJ_FLAGS,X
    STA      WV_SIGF,X
    LDA      OBJ_RANK,X
    STA      WV_SIGR,X
    LDA      #$01
    STA      WV_HID,X
hide_done:
    RTS

unhide:
    LDA      WV_HID,X
    BEQ      @none
    LDA      #$00
    STA      WV_HID,X
    LDA      OBJ_TYPE,X
    BNE      @lost
    LDA      OBJ_X,X
    CMP      WV_SIGX,X
    BNE      @lost
    LDA      OBJ_FLAGS,X
    CMP      WV_SIGF,X
    BNE      @lost
    LDA      OBJ_RANK,X
    CMP      WV_SIGR,X
    BNE      @lost
    JSR      kst_swap
    LDA      #$01
    RTS
@lost:
    LDA      #$00
    STA      WV_GONE,X
    STA      WV_MRG,X
    STA      WV_MADEM,X
@none:
    LDA      #$00
    RTS

; Every hidden object forgotten (a room's start, a map's change: the game's objects gone).
forget_all:
    LDX      #$13
    LDA      #$00
:   STA      WV_HID,X
    STA      WV_GONE,X
    DEX
    BPL      :-
    RTS

; Firebrand's touch of enemy X (bank 12 $88E2, in place of JSR $F3DC, the same cycles). An enemy
; drawn in a margin, Firebrand in the collisions: the game's miss paid ($F3DC to its RTS: SEC 2,
; LDA / BPL 6, LDA / BPL taken across a page 8, RTS 6), the hack's test held. Otherwise the game's
; test.
wide_touch:
    JSR      zone_on
    JSR      c0                     ; the game's JSR $F3DC (the site's JSR)
    LDA      WV_HELD                ; an object the original game has not, not of the margin's
    BEQ      :+                     ; making: the original game's removed it (or never had it)
    LDA      WV_MADEM,X
    BNE      :+
    SEC
    RTS
:   LDA      OBJ_FLAGS
    BPL      @game
    JSR      in_margin
    BEQ      @game
    JSR      c2                     ; SEC
    JSR      c4                     ; LDA $04CC
    JSR      c2                     ; BPL not taken
    JSR      c4                     ; LDA $04CC,X
    JSR      c4                     ; BPL taken across a page
    JSR      c6                     ; RTS
    HOLD_ON
    JSR      TOUCH_TEST
    HOLD_OFF
    RTS
@game:
    JMP      TOUCH_TEST

; The hold kept through the game's code, and its end (see HOLD_ON). A and the flags kept.
hold_on:
    PHP
    PHA
    LDA      #$01
    STA      WIDE_HOLD
    PLA
    PLP
    RTS
hold_off:
    PHP
    PHA
    LDA      WV_HELD
    STA      WIDE_HOLD
    PLA
    PLP
    RTS

; The charges, one game instruction each (A and the flags kept): c0-c6 an instruction whose cycles
; are all reads ($501E n; c0 one the site's JMP or JSR stood for whole), w2 the two write cycles
; ending an INC / DEC zp whose reads the site's JMP stood for ($5023), cw21 / cw31 / cw41 a store of 2, 3 or 4 reads and a write
; (PHA, STA zp; STA abs; STA abs,X), cw11 the last read and the write of an STA abs,X whose first
; three the site's JMP stood for, cw32 an INC / DEC zp (3 reads, 2 writes), cjsr a JSR (3 reads,
; 2 writes, a read).
c0:
    PHP
    PHA
    LDA      #$00
    BEQ      cgo
c1:
    PHP
    PHA
    LDA      #$01
    BNE      cgo
c2:
    PHP
    PHA
    LDA      #$02
    BNE      cgo
c3:
    PHP
    PHA
    LDA      #$03
    BNE      cgo
c4:
    PHP
    PHA
    LDA      #$04
    BNE      cgo
c5:
    PHP
    PHA
    LDA      #$05
    BNE      cgo
c6:
    PHP
    PHA
    LDA      #$06
cgo:
    STA      WIDE_CHARGE
    PLA
    PLP
    RTS
cjsr:
    PHP
    PHA
    LDA      #$03
    STA      WIDE_GO
    LDA      #$82
    STA      WIDE_GO
    LDA      #$01
    BNE      cgo
cw21:
    PHP
    PHA
    LDA      #$02
    BNE      cwgo
cw31:
    PHP
    PHA
    LDA      #$03
    BNE      cwgo
cw41:
    PHP
    PHA
    LDA      #$04
    BNE      cwgo
cw11:
    PHP
    PHA
    LDA      #$01
cwgo:
    STA      WIDE_GO
    LDA      #$01
    BNE      wgo
cw32:
    PHP
    PHA
    LDA      #$03
    STA      WIDE_GO
    LDA      #$02
    BNE      wgo
w2:
    PHP
    PHA
    LDA      #$02
wgo:
    STA      WIDE_WRITE
    PLA
    PLP
    RTS

wide_end:
```

### B. `tools/build.py`

```python
"""Builds the Gargoyle's Quest II (USA) widescreen hack pack.

Usage: python -I tools/build.py <Gargoyle's Quest II (USA).nes> --pack <out.zxpk>

A Zaxnes hack pack, format 2, written by Zaxnes' shared builder (tools/hackpack.py of Zaxnes, its
folder in the environment variable ZAXNES_TOOLS): NTSC, MMC3 (128 KiB of PRG in 8 KiB banks, PRG
mode 0: the file's bank 14 fixed at $C000, 15 at $E000). A hook's place is written here as an
8 KiB bank of the file and a CPU address, or a CPU address of the fixed banks; the pack counts in
16 KiB banks, of which only the low 14 bits of the address are the offset. Each hook carries the
game's bytes it replaces, checked by Zaxnes before it applies them, with checks of the game's
code the hack relies on. src/wide.s is assembled (ca65 + ld65, run through WSL when not on the
PATH) for $2000: the zone fantome, which Zaxnes shows to instruction fetches from power-on, the
extension unlocked, its registers and RAM at $3000-$3FFF. Nothing goes in the game's free space
and the ROM keeps its size. The margins are the decoder's (Zaxnes, wide_decode/gargoylesquest2.rs).
"""

NAME = "Gargoyle's Quest II (USA) widescreen"
SOURCE_CRC = 0xF0E9971B         # Gargoyle's Quest II (USA), data without the header
# Red Arremer II (Japan): bank 10 four bytes earlier (its sprite build has no INC $95 / DEC $95:
# its start's hook two bytes earlier), the play loop 16 bytes later, the fixed bank's last
# routines 1042 bytes later; wide.s assembled with -D JAPAN for its calls.
JAPAN_PLACES = {
    (10, 0x8062): (10, 0x805E), (10, 0x8230): (10, 0x822C), (10, 0x807F): (10, 0x807B),
    (10, 0x80AD): (10, 0x80A9), (10, 0x8052): (10, 0x804E),
    (10, 0x8065): (10, 0x8061), (10, 0x8012): (10, 0x8010), (10, 0x8041): (10, 0x803D),
    0xF117: 0xF529, 0xF318: 0xF72A, 0xF521: 0xF933, 0xF692: 0xFAA4, 0xFF18: 0xFF48,
    0xFDD0: 0xFE00, 0xE408: 0xE418, 0xE380: 0xE390, 0xE388: 0xE398, 0xE3AE: 0xE3BE, 0xE479: 0xE489, 0xE49D: 0xE4AD,
}
# The hooks whose bytes differ in the Japanese build: (USA place) -> (its place, its bytes).
JAPAN_HOOKS = {
    0xE479: (0xE489, '20 48 ff'),                       # JSR $FF48, its wait for the frame
    0xFFFC: (0xFFFC, '00 fe'),                          # the reset vector, $FE00
    (12, 0x882A): ((12, 0x882A), '20 8a f8'),           # JSR $F88A, a shot's hit
    (13, 0xB5C3): ((13, 0xB5C3), '20 33 f9'),           # JSR $F933, the list's free slot
    0xE311: (0xE321, '20 1e e0'),                       # JSR $E01E, the pause
    (10, 0x801B): ((10, 0x8019), 'bd 00 03 f0 03 20 4e 80'),  # a slot of the sprite build,
    (10, 0x8031): ((10, 0x802F), 'bd 00 03 f0 03 20 4e 80'),  # both ways (JSR $804E)
    (12, 0x88E2): ((12, 0x88E2), '20 ee f7'),           # JSR $F7EE, Firebrand's touch
}
# The builds: (name, region, places moved from the USA's, wide.s defines, hooks of other bytes).
BUILDS = {
    0xF0E9971B: (NAME, 'ntsc', {}, (), {}),
    # Europe: the USA's code at every place the hack uses (its sounds, speeds and text differ).
    0x86C495C6: ("Gargoyle's Quest II (Europe) widescreen", 'pal', {}, (), {}),
    0x530BCCB4: ('Red Arremer II (Japan) widescreen', 'ntsc', JAPAN_PLACES, ('JAPAN',), JAPAN_HOOKS),
}
BUILD = BUILDS[SOURCE_CRC]       # set by main() for the build being made
MAPPERS = (4,)
PRG_BANKS = 8                   # of 16 KiB
FIXED = 0x0F                    # the last 8 KiB bank, at $E000 (the one before it at $C000)

# The widescreen's patches: (place, the game's bytes, the new bytes).
HOOKS = [
    # The reset vector: the margin asked for once, the reset going on on the game's own cycle.
    # Nothing else is in the core: with every option off the hack runs no code.
    (0xFFFC, 'd0 fd', lambda s: bytes([s['wide_boot'] & 0xFF, s['wide_boot'] >> 8])),
]
# The game's code the hack relies on: (place, length): the play loop around the level select's
# hook and its door path, the dead debug code the level select runs, the list's spawn and its
# exits, the sprite build's paths the enemies' hooks go on to, the free slot and the removal.
CHECKS = [(0xFDD0, 0x08), (0xE380, 0x08), (0xE3AE, 0x02), (0xE49D, 0x41), (0xFF18, 0x03), ((13, 0xB5D1), 0x06),
          ((13, 0xB5DA), 0x09), ((10, 0x807F), 0x04), ((10, 0x80AD), 0x04), ((10, 0x8052), 0x04),
          (0xF521, 0x10), (0xF692, 0x05), ((13, 0xB58D), 0x36), ((10, 0x8065), 0x1A)]
# The components: (component, label, label_fr, hooks). margin_enemies is a widescreen option
# applied as a component: its hooks are not there with the option off (the original game).
AIDS = [
    # Enemies in the margins: the list's start and its entries' test (bank 13), the object loop
    # and its next slot (bank 12), the sprite build's start, its slots, its x test, its sprites'
    # x and its end (bank 10), and Firebrand's two 8-bit distance tests made 16-bit (the fixed
    # bank). The code reads the asleep, grey, attacks, reserve and slotless options' bits. Its
    # code runs held (the zone's hold): each hook gives back the game's instructions it replaces
    # one by one. A hook is a JMP in place of an instruction of at least 3 cycles, or a JSR in
    # place of the game's JSR: the game's boundaries are never inside the patch (no branch lands
    # inside its bytes either, probes/hookscan.py).
    ('margin_enemies', 'Enemies in the margins', 'Ennemis dans les marges', [
        # The frame's settings: the NMI's frame count (INC $92 / LDX #$FF), on both of its paths.
        (0xC0E8, 'e6 92 a2 ff', lambda s: jmp(s['wide_nmi'])),
        ((13, 0xB520), 'a6 40 e0 03', lambda s: jmp(s['wide_list_start'])),
        ((13, 0xB587), 'a5 05 e5 f9', lambda s: jmp(s['wide_entry'])),
        ((13, 0xB5C3), '20 21 f5', lambda s: jsr(s['wide_spawn'])),
        ((12, 0x87E4), 'bc 00 03', lambda s: jmp(s['wide_loop'])),
        ((12, 0x880F), 'a6 a6 e0 14', lambda s: jmp(s['wide_next'])),
        ((10, 0x8012), 'a5 9d 4a', lambda s: jmp(s['wide_spr_start'])),
        ((10, 0x801B), 'bd 00 03 f0 03 20 52 80', lambda s: jmp(s['wide_slot_a'])),
        ((10, 0x8031), 'bd 00 03 f0 03 20 52 80', lambda s: jmp(s['wide_slot_b'])),
        ((10, 0x8062), 'bd 28 03', lambda s: jmp(s['wide_vis'])),
        ((10, 0x8230), '9d 03 02', lambda s: jmp(s['wide_spr_x'])),
        ((10, 0x8041), 'a5 40 c9 03', lambda s: jmp(s['wide_spr_end'])),
        (0xF117, 'ad 28 03', lambda s: jmp(s['wide_dx'])),
        (0xF318, '29 01', '29 ff'),
        # The block breaker's x on the screen made 16-bit (bank 12), a shot's hit and Firebrand's
        # touch of an enemy drawn in a margin (bank 12: missed with Firebrand's attacks 4:3).
        ((12, 0x8B90), 'bd 28 03 38 e5 fc', lambda s: jmp(s['wide_brk'])),
        ((12, 0x882A), '20 78 f4', lambda s: jsr(s['wide_hit'])),
        ((12, 0x88E2), '20 dc f3', lambda s: jsr(s['wide_touch'])),
        # The pause (the play loop's JSR $E00E): marked, the margins' sprites kept while it runs.
        (0xE311, '20 0e e0', lambda s: jsr(s['wide_pause'])),
    ]),
    # No slowdown: the NMI's STX $90 / INX, after the core's settings: the overclock 255.
    ('no_slowdown', 'No slowdown', 'Sans ralentissements', [
        (0xC0EC, '86 90 e8', lambda s: jmp(s['wide_clock'])),
    ]),
    # Smooth scrolling: the play loop's wait for the frame (JSR $FF18), its camera final.
    ('smooth_scroll', 'Smooth scrolling (from game RAM)', 'D\u00e9filement liss\u00e9 (RAM du jeu)', [
        (0xE479, '20 18 ff', lambda s: jsr(s['wide_smooth'])),
    ]),
    # Invincible, bytes only: the hurt state's DEC $38 (bank 12, the touch of an enemy or its
    # shot, the hurting floors $E0) and the touch's DEC $38 of the hurting kinds made LDA $38: the
    # hit knocks Firebrand back, his life kept. The floors of instant death ($F0) made hurting ones
    # (the play loop's INY to the dying state 6 at $E408 made a NOP: the hurt state 5).
    ('invincible', 'Invincible (hits and deadly floors only knock back)',
     'Invincible (coups et sols mortels : recul seulement)', [
        ((12, 0x8390), 'c6 38', 'a5 38'),
        ((12, 0x88F5), 'c6 38', 'a5 38'),
        (0xE408, 'c8', 'ea'),
    ]),
    # Level select: Select in play runs the game's dead debug code (next map, Left: previous).
    ('level_select', 'Level select (Select in play: next map, Left + Select: previous)',
     'Choix du niveau (Select en jeu : carte suivante, Gauche + Select : pr\u00e9c\u00e9dente)', [
        (0xE388, 'a5 b1 d0 22', lambda s: jmp(s['wide_level'])),
    ]),
]

# ---------------------------------------------------------------------------------------------
# The builder (MMC3: places in 8 KiB banks, the pack's in 16 KiB ones).

import os
import shutil
import subprocess
import sys
import zlib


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


def assemble(defines=()):
    build = os.path.join(ROOT, 'build')
    os.makedirs(build, exist_ok=True)
    cfg = os.path.join(build, 'wide.cfg')
    open(cfg, 'w', newline='\n').write(
        f'MEMORY {{ CODE: start = ${PACK_START:04X}, size = ${PACK_SIZE:04X}, '
        'fill = yes, fillval = $FF, file = %O; }\n'
        'SEGMENTS { CODE: load = CODE, type = ro; }\n')
    obj = os.path.join(build, 'wide.o')
    binary = os.path.join(build, 'wide.bin')
    labels = os.path.join(build, 'wide.labels')
    subprocess.run(tool('ca65') + ['-g'] + [a for d in defines for a in ('-D', d)]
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
    name, region, moved, defines, other_hooks = BUILD
    extra = list(defines) + [d for d in os.environ.get('WIDE_DEFINES', '').split(',') if d]
    code, sym = assemble(extra)
    used = (sym['wide_end'] - PACK_START + 0xFF) & ~0xFF
    result = hackpack.Pack(name, code[:used], region=region, mappers=MAPPERS)

    def hook(group, place, original, new):
        if place in other_hooks:
            place, original = other_hooks[place]
        else:
            place = moved.get(place, place)
        original = bytes.fromhex(original)
        new = new_bytes(new, sym)
        new = new + bytes([NOP]) * (len(original) - len(new))
        assert len(new) == len(original), place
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
            hook(group, place, original, new)
    # Portable savestates: a state made with or without the hack goes on the same in the other
    # mode. The hack's own records (asleep pictures, waiting spawns) are lost going to the
    # original, which makes those entries again at their columns.
    result.states(to_off=True, to_on=True)
    built = result.build(data, PRG_BANKS * 0x4000)
    open(out, 'wb').write(built)
    print(f'{out}: {len(built)} bytes ({used} of code, {len(core.hooks)} hooks), '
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
