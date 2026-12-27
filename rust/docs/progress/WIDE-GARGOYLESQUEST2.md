# WIDE: Gargoyle's Quest II (USA)

Night lot of 2026-12-27, game 33 of the list (`widescreen-nuit/PROMPT.md`), done by a widescreen
agent in its own worktrees (`feat/wag-gargoylesquest2`, packs `wag-gargoylesquest2`).

## State: done for every build here (USA, Europe, Japan); judged CHANGES twice, the changes made

A top-down overworld, towns and castle (maps 0-2) and 27 side-view maps (3-29), all from the same
screen layouts. The disassembly (`G:/LB/FakeCatalog/nes/gargoylesquest2-disasm`, copied into
`gargoylesquest2wide/disasm/zaxnes-local`, rebuilt byte for byte) has x and y swapped in its
HANDOFF and `ram.inc`: across is `$0328`/`$033C` and the camera `$FC`/`$F9`.

| | |
|---|---|
| A1 margins | done: decoder `wide_decode/gargoylesquest2.rs` from the map's layouts as `$C9A7`/`$CACA`/`$CEF5` read them, the changeable places' bits `$0680` as `$CF58`; rows modulo 30, columns modulo 32 (side) or 64 (top-down); kept when the 31 visible columns match (tiles and colours, all, or 12 non-blank with 3 misses) |
| A2 enemies in the margins | done (component `margin_enemies`): the spawn list's view (bank 13 `$B584`), the sprite build's screen and band (bank 10 `$8062`), margin sprites on the second page (`$822B`), `$F117` (the game's own result within 255 pixels or at margin 0: 400,000 pairs compared), `$F2F8` and the block breaker's screen x (bank 12 `$8B90`) made 16-bit; the town people drawn in the margins |
| A3 asleep, tint | done: margin entries skipped by the object loop (bank 12 `$87E4`), out of the collisions (bit 7 cleared at `$803F`), grey on the second page, woken by the game's own spawn test |
| A4 attacks 4:3 | done (`firebrand_attacks_4_3`): shots slots 1-3 removed at the 4:3 edge (257) or past the wide view (386); with it on an enemy off the 4:3 screen is not hit (bank 12 `$882A`). Staged on map 5: a shootable enemy at screen x 258 and 277 hit with it off, not with it on nor in the original |
| A5 edge spawns | not here: no generator; every enemy from the spawn lists or from another object at its position (PRG scanned for camera reads) |
| A6 reserve, slotless | done: two slots kept, waiting entries retried, an asleep enemy evicted for the game's own spawn; slotless pictures drawn in a lent slot |
| A7 invincible | done: `DEC $38` at bank 12 `$8390` and `$88F5` made `LDA $38`; deadly floors (kind `$F0`) made hurting ones (`$E408` `INY` made `NOP`: state 5, not 6). Map 4: life 3 kept over 1500 frames, off 3 to 1 and a death; `$68` = `$F0` poked: state 5, life kept (off: state 6, a life lost) |
| A8 no slowdown | done (`$C0EC`, 255); off: the hack runs in the core's timeless zone (`$5007` bit 6), each hook giving back the cycles of the game's code it replaces (`$501E` charges, `$5020` debts, in pieces of 4 cycles), the game's work for what the original has not held (`$501F`: margin spawns, pictures, objects the game removed or never made, hidden from the game's searches between their turns), the game's work the hack stands in for paid as the game's path (list tests remade, free-slot search, the game's own draw of an object off the 4:3 screen run first and undone), the hidden slots holding the original's leftover bytes, a kept enemy in the wide view standing in for the game's spawn (C3). Lag over 2000 frames at the judge's 8 phases, original / margin 0 / margin 128: map 4 450 / 450 / 450, map 6 401 / 401 / 401, map 7 153 / 153 / 153, map 8 43 / 43 / 43, every lag frame the original's one for one in all 64 runs; the judge's input: margin 0 32 of 32, margin 128 29 of 32 (3 one for one until a stand-in); options `01` and `21` at margin 128 one for one on maps 4 and 6; a state made without the pack (`$5007` 0) takes the hold at the first hook (`zone_on`, a debt of 28): 424 / 424 one for one |
| A9 smooth scrolling | done (`$E479`): x, y, the playfield's bottom 192 in side maps; x: 538 moving frames offset 0 (or 256, the ring); y: the next picture's playfield y on all 7 moving frames of a vertical sweep |
| A10 level select | done: the game's dead debug code `$E49D` reached by Select in play (Left + Select: previous); all 30 maps visited |
| A11 parity | done: the core is the reset vector alone (21 cycles, a multiple of the `$2002` wait), every per-frame hook in its option's component; options off, nothing pinned, 6000 frames from power-on (margin 0 and 128) and from a map 9 state: all RAM byte for byte (stack, `$E4`-`$E8`, `$A8` included, the boot's debt written with no push) and nametables; the same from power-on for Europe and Japan |
| A12 builds | done: Europe `86C495C6` (same places, PAL pack), Red Arremer II (Japan) `530BCCB4` (own pack, `-D JAPAN`, `JAPAN_PLACES`/`JAPAN_HOOKS`): both run into map 9 at margin 128, every part found, level select into maps 10 and 11 |
| A13 | disassembly, doc, probes and the accessors patch in `gargoylesquest2wide/` |

Blocks in the margins are not broken (staged on map 8: the claw shot leaves a block at screen x 336, breaks it at 208), as a broken block is redrawn through the 32-column nametable ring. The lent slot's handler is the game's removal while it holds a picture; the pause keeps the margins' sprites.

Not checked: a shot's hit and a block's break in a margin in unstaged play, the Japanese build past its first maps, the owner's movies (none). Found: a state taken on a late frame (the CPU in the hack's code) loaded without the pack does not go on (the states section promises only states at the game's wait).

The branch has feat/wide-new merged in four times (the judges' requests; the catalogue 250 long after the fourth, which brings the interrupt entry counted as the game's time).
